//! The vector operations on 64-bit values run (`valu64.rs`): assembled with the
//! description, executed on a wave, each lane's result compared with Rust's arithmetic,
//! or the C library's.

use epitome_codegen::abi::Syntax;
use epitome_codegen::assembler::Assembler;
use epitome_codegen::object::SectionKind;
use epitome_codegen::target::Target;
use epitome_emu::rt::Wave;
use epitome_emu::{Error, Gpu, Stop, generated::gfx950};
use std::cell::RefCell;

const CODE: u64 = 0x1000;

unsafe extern "C" {
    safe fn ldexp(x: f64, n: i32) -> f64;
    fn frexp(x: f64, n: *mut i32) -> f64;
}

/// Doubles that are special, and some that are not.
const DOUBLES: [f64; 16] = [
    0.0,
    -0.0,
    1.0,
    -1.5,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    f64::MIN_POSITIVE,
    5e-324,
    -2.2e-310,
    f64::MAX,
    -1.7e300,
    4294967296.5,
    -2147483649.25,
    2.5,
    0.1,
];

/// Every pair of `DOUBLES` is in some lane of one of the rounds.
fn pair(round: usize, lane: usize) -> (f64, f64) {
    (DOUBLES[lane % 16], DOUBLES[(lane / 16 + 4 * round) % 16])
}

fn int(lane: usize) -> u64 {
    (lane as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

thread_local! {
    /// The machine, made once a thread: reading the description takes most of a test's time.
    static GPU: RefCell<Gpu> = RefCell::new(gfx950::gpu(
        Target::load_path(&format!("{}/../codegen/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap(),
    ));
}

/// Runs the text with the pair in v[2:3] and v[4:5], integers in v[6:7] and v[8:9], and
/// the lane's number in v1.
fn try_run(text: &str, round: usize) -> Result<Wave, Error> {
    run_given(text, &(0..64).map(|l| pair(round, l)).collect::<Vec<_>>())
}

fn run_given(text: &str, given: &[(f64, f64)]) -> Result<Wave, Error> {
    GPU.with_borrow_mut(|gpu| {
        gpu.wave = Wave::default();
        gpu.launch(64, 0);
        for l in 0..64 {
            let (x, y) = given[l];
            gpu.wave.vset(1, l, l as u32);
            gpu.wave.vset64(2, l, x.to_bits());
            gpu.wave.vset64(4, l, y.to_bits());
            gpu.wave.vset64(6, l, int(l));
            gpu.wave.vset64(8, l, int(l + 64) >> (l % 3));
        }
        let text = format!("{text}\ns_endpgm\n");
        let asm = Assembler::new(&gpu.target).assemble(&text, Some(Syntax::Elf)).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let code = asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone();
        gpu.mem.write_bytes(CODE, &code);
        gpu.wave.pc = CODE;
        assert_eq!(gpu.run(None, 10_000)?, Stop::Reached, "{text}");
        Ok(std::mem::take(&mut gpu.wave))
    })
}

fn run(text: &str, round: usize) -> Wave {
    try_run(text, round).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The same bits, or both a NaN.
fn same(got: u64, want: f64) -> bool {
    got == want.to_bits() || (f64::from_bits(got).is_nan() && want.is_nan())
}

/// Checks an instruction that writes a double to v[10:11].
fn double(line: &str, want: impl Fn(f64, f64) -> f64) {
    for round in 0..4 {
        let g = run(line, round);
        for l in 0..64 {
            let (x, y) = pair(round, l);
            let (got, want) = (g.vget64(10, l), want(x, y));
            assert!(same(got, want), "{line}: {x:e} {y:e}: {:e}, not {want:e}", f64::from_bits(got));
        }
    }
}

fn max(x: f64, y: f64) -> f64 {
    if x == y { if x.is_sign_positive() { x } else { y } } else { x.max(y) }
}

fn min(x: f64, y: f64) -> f64 {
    if x == y { if x.is_sign_negative() { x } else { y } } else { x.min(y) }
}

#[test]
fn double_arithmetic() {
    double("v_add_f64 v[10:11], v[2:3], v[4:5]", |x, y| x + y);
    double("v_add_f64 v[10:11], v[2:3], -v[4:5]", |x, y| x - y);
    double("v_mul_f64 v[10:11], |v[2:3]|, v[4:5]", |x, y| x.abs() * y);
    double("v_mul_f64 v[10:11], -|v[2:3]|, v[4:5]", |x, y| -x.abs() * y);
    double("v_mul_f64 v[10:11], v[2:3], -4.0", |x, _| x * -4.0);
    double("v_add_f64 v[10:11], v[2:3], v[4:5] clamp", |x, y| if (x + y).is_nan() { 0.0 } else { (x + y).clamp(0.0, 1.0) });
    // (Ignored where denormals are kept.)
    double("v_add_f64 v[10:11], v[2:3], v[4:5] div:2", |x, y| x + y);
    double("v_max_f64 v[10:11], v[2:3], v[4:5]", max);
    double("v_min_f64 v[10:11], v[2:3], v[4:5]", min);
    double("v_fma_f64 v[10:11], v[2:3], v[4:5], v[2:3]", |x, y| x.mul_add(y, x));
    double("v_fma_f64 v[10:11], -v[2:3], v[4:5], 1.0", |x, y| (-x).mul_add(y, 1.0));
    double("v_mov_b64_e32 v[10:11], v[4:5]\nv_fmac_f64_e32 v[10:11], v[2:3], v[4:5]", |x, y| x.mul_add(y, y));
    double("v_mov_b64_e64 v[10:11], v[4:5]\nv_fmac_f64_e64 v[10:11], v[2:3], -v[4:5]", |x, y| x.mul_add(-y, y));
    // A literal is a double's high half.
    double("v_mov_b64_e32 v[10:11], v[4:5]\nv_fmac_f64_e32 v[10:11], 0x40080000, v[4:5]", |_, y| 3f64.mul_add(y, y));
    double("s_mov_b32 s2, 0\ns_mov_b32 s3, 0x40080000\nv_add_f64 v[10:11], s[2:3], v[4:5]", |_, y| 3.0 + y);
}

#[test]
fn double_functions() {
    double("v_rcp_f64_e32 v[10:11], v[2:3]", |x, _| 1.0 / x);
    double("v_rsq_f64_e64 v[10:11], |v[2:3]|", |x, _| 1.0 / x.abs().sqrt());
    double("v_sqrt_f64_e32 v[10:11], v[2:3]", |x, _| x.sqrt());
    double("v_floor_f64_e32 v[10:11], v[2:3]", |x, _| x.floor());
    double("v_ceil_f64_e32 v[10:11], v[2:3]", |x, _| x.ceil());
    double("v_trunc_f64_e64 v[10:11], -v[2:3]", |x, _| (-x).trunc());
    double("v_rndne_f64_e32 v[10:11], v[2:3]", |x, _| x.round_ties_even());
    double("v_fract_f64_e32 v[10:11], v[2:3]", |x, _| x - x.floor());
    double("v_frexp_mant_f64_e32 v[10:11], v[2:3]", |x, _| unsafe { frexp(x, &mut 0) });
    for round in 0..40 {
        // (Around each end of a double's range, and far past it.)
        let n = [-1100, -1074, -1060, -1023, -540, -52, 0, 1, 52, 1000, 1023, 1024, 2100, -2200, i32::MAX, i32::MIN][round % 16] + (round / 16) as i32 * 3 * if round % 16 == 14 { -1 } else { 1 };
        double(&format!("v_mov_b32_e32 v12, {:#x}\nv_ldexp_f64 v[10:11], v[2:3], v12", n as u32), |x, _| ldexp(x, n));
    }
}

#[test]
fn conversions() {
    let text = "v_cvt_i32_f64_e32 v10, v[2:3]
v_cvt_u32_f64_e32 v11, v[2:3]
v_cvt_f32_f64_e32 v12, v[2:3]
v_cvt_f64_i32_e32 v[14:15], v6
v_cvt_f64_u32_e32 v[16:17], v6
v_cvt_f64_f32_e64 v[18:19], -v12
v_frexp_exp_i32_f64_e32 v20, v[2:3]";
    let g = run(text, 0);
    for l in 0..64 {
        let (x, _) = pair(0, l);
        let n = int(l) as u32;
        assert_eq!(g.vget(10, l), x as i32 as u32, "{x:e}");
        assert_eq!(g.vget(11, l), x as u32, "{x:e}");
        let single = f32::from_bits(g.vget(12, l));
        assert!(single.to_bits() == (x as f32).to_bits() || x.is_nan() && single.is_nan(), "{x:e}");
        assert_eq!(f64::from_bits(g.vget64(14, l)), n as i32 as f64);
        assert_eq!(f64::from_bits(g.vget64(16, l)), n as f64);
        assert!(same(g.vget64(18, l), -(x as f32) as f64));
        let mut e = 0;
        unsafe { frexp(x, &mut e) };
        assert_eq!(g.vget(20, l) as i32, if x.is_finite() { e } else { 0 }, "{x:e}");
    }
}

#[test]
fn comparisons() {
    type Test = fn(f64, f64) -> bool;
    let floats: [(&str, Test); 16] = [
        ("f", |_, _| false),
        ("lt", |x, y| x < y),
        ("eq", |x, y| x == y),
        ("le", |x, y| x <= y),
        ("gt", |x, y| x > y),
        ("lg", |x, y| x < y || x > y),
        ("ge", |x, y| x >= y),
        ("o", |x, y| !x.is_nan() && !y.is_nan()),
        ("u", |x, y| x.is_nan() || y.is_nan()),
        ("nge", |x, y| !(x >= y)),
        ("nlg", |x, y| !(x < y || x > y)),
        ("ngt", |x, y| !(x > y)),
        ("nle", |x, y| !(x <= y)),
        ("neq", |x, y| x != y),
        ("nlt", |x, y| !(x < y)),
        ("tru", |_, _| true),
    ];
    for (c, test) in floats {
        for round in 0..4 {
            let want = (0..64).fold(0u64, |m, l| m | (test(pair(round, l).0, pair(round, l).1) as u64) << l);
            let g = run(&format!("v_cmp_{c}_f64_e32 vcc, v[2:3], v[4:5]\nv_cmp_{c}_f64_e64 s[20:21], v[2:3], v[4:5]"), round);
            assert_eq!(g.vcc, want, "{c}");
            assert_eq!(g.ssrc64(20, 0), want, "{c}");
        }
    }
    type Order = fn(std::cmp::Ordering) -> bool;
    let ints: [(&str, Order); 8] = [
        ("f", |_| false),
        ("lt", |o| o.is_lt()),
        ("eq", |o| o.is_eq()),
        ("le", |o| o.is_le()),
        ("gt", |o| o.is_gt()),
        ("ne", |o| o.is_ne()),
        ("ge", |o| o.is_ge()),
        ("t", |_| true),
    ];
    for (c, test) in ints {
        // (Two lanes in three differ; the others compare a number with itself.)
        let b = |l: usize| if l % 3 == 0 { int(l) } else { int(l + 64) >> (l % 3) };
        let text = format!("v_mov_b64_e32 v[12:13], v[8:9]\ns_mov_b64 s[2:3], exec\ns_mov_b32 s4, 0x49249249\ns_mov_b32 s5, 0x92492492\ns_mov_b64 exec, s[4:5]\nv_mov_b64_e32 v[12:13], v[6:7]\ns_mov_b64 exec, s[2:3]\nv_cmp_{c}_i64_e64 s[20:21], v[6:7], v[12:13]\nv_cmp_{c}_u64_e64 s[22:23], v[6:7], v[12:13]");
        let g = run(&text, 0);
        for l in 0..64 {
            assert_eq!(g.ssrc64(20, 0) >> l & 1 != 0, test((int(l) as i64).cmp(&(b(l) as i64))), "{c} i64 lane {l}");
            assert_eq!(g.ssrc64(22, 0) >> l & 1 != 0, test(int(l).cmp(&b(l))), "{c} u64 lane {l}");
        }
    }
}

#[test]
fn comparisons_that_write_exec() {
    let want = (0..64).fold(0u64, |m, l| m | ((pair(1, l).0 < pair(1, l).1) as u64) << l);
    // The lanes that are off stay off, and the addition runs only where the test holds.
    let on = 0xffff_ffff_ffff_0000u64;
    let g = run("s_mov_b32 exec_lo, 0xffff0000\nv_cmpx_lt_f64_e64 s[20:21], v[2:3], v[4:5]\nv_mov_b32_e32 v10, 7", 1);
    assert_eq!((g.exec, g.ssrc64(20, 0)), (want & on, want & on));
    for l in 0..64 {
        assert_eq!(g.vget(10, l) == 7, (want & on) >> l & 1 != 0);
    }
    let g = run("v_cmpx_gt_u64_e32 vcc, v[6:7], v[8:9]", 0);
    let want = (0..64).fold(0u64, |m, l| m | ((int(l) > int(l + 64) >> (l % 3)) as u64) << l);
    assert_eq!((g.exec, g.vcc), (want, want));
}

#[test]
fn classes() {
    // Each number is of one class: -inf, -normal, -denormal, -0, +0, +denormal, +normal,
    // +inf are bits 2 to 9, and NaNs 0 and 1.
    let want = [6, 5, 8, 3, 9, 2, 1, 8, 7, 4, 8, 3, 8, 3, 8, 8];
    for bit in 0..10 {
        let g = run(&format!("s_movk_i32 s2, {:#x}\nv_mov_b32_e32 v12, s2\nv_cmp_class_f64_e64 s[20:21], v[2:3], v12\nv_cmp_class_f64_e32 vcc, v[2:3], v12", 1 << bit), 0);
        for l in 0..64 {
            assert_eq!(g.vcc >> l & 1 != 0, want[l % 16] == bit, "{:e}, lane {l}, bit {bit}: {:x} {:x}", DOUBLES[l % 16], g.vcc, g.vget(12, l));
        }
        assert_eq!(g.ssrc64(20, 0), g.vcc);
    }
}

#[test]
fn integers() {
    let text = "v_lshlrev_b64 v[10:11], v1, v[6:7]
v_lshrrev_b64 v[12:13], v1, v[6:7]
v_ashrrev_i64 v[14:15], v1, v[6:7]
v_lshlrev_b64 v[16:17], 3, v[6:7]
v_lshl_add_u64 v[18:19], v[6:7], 4, v[8:9]
v_mad_u64_u32 v[20:21], s[20:21], v6, v7, v[8:9]
v_mad_i64_i32 v[22:23], s[22:23], v6, v7, v[8:9]
v_mad_u64_u32 v[24:25], vcc, v6, -1, -1";
    let g = run(text, 0);
    for l in 0..64 {
        let (a, b) = (int(l), int(l + 64) >> (l % 3));
        let (lo, hi) = (a as u32, (a >> 32) as u32);
        let at = |r| g.vget64(r, l);
        assert_eq!(at(10), a << l);
        assert_eq!(at(12), a >> l);
        assert_eq!(at(14), (a as i64 >> l) as u64);
        assert_eq!(at(16), a << 3);
        assert_eq!(at(18), (a << 4).wrapping_add(b));
        let wide = lo as u128 * hi as u128 + b as u128;
        assert_eq!((at(20), g.ssrc64(20, 0) >> l & 1), (wide as u64, (wide >> 64) as u64));
        let wide = lo as i32 as i128 * hi as i32 as i128 + b as i64 as i128;
        assert_eq!(at(22), wide as u64);
        let wide = lo as u128 * 0xffff_ffff + u64::MAX as u128;
        assert_eq!((at(24), g.vcc >> l & 1), (wide as u64, (wide >> 64) as u64));
    }
}

#[test]
fn lanes_that_are_off_are_left_alone() {
    let g = run("s_mov_b64 exec, 5\nv_add_f64 v[2:3], v[2:3], 1.0\nv_mad_u64_u32 v[6:7], vcc, -1, -1, -1", 0);
    for l in 0..64 {
        let on = l == 0 || l == 2;
        let x = pair(0, l).0;
        assert!(same(g.vget64(2, l), if on { x + 1.0 } else { x }));
        assert_eq!(g.vget64(6, l) == int(l), !on);
    }
    assert_eq!(g.vcc, 5, "the carry of a lane that is off is 0");
}

#[test]
fn pairs_of_singles() {
    // v[6:7] and v[8:9], as two floats each, in a range where nothing overflows.
    let setup = "v_cvt_f32_i32_e32 v12, v6\nv_cvt_f32_i32_e32 v13, v7\nv_cvt_f32_i32_e32 v14, v8\nv_cvt_f32_i32_e32 v15, v9\n";
    let text = "v_pk_add_f32 v[20:21], v[12:13], v[14:15]
v_pk_mul_f32 v[22:23], v[12:13], v[14:15] neg_lo:[1,0]
v_pk_fma_f32 v[24:25], v[12:13], v[14:15], v[12:13]
v_pk_add_f32 v[26:27], v[12:13], v[14:15] op_sel:[1,0] op_sel_hi:[0,1]
v_pk_add_f32 v[28:29], v[12:13], 1.0 op_sel_hi:[1,0]
v_pk_mov_b32 v[30:31], v[12:13], v[14:15] op_sel:[1,0]
v_pk_mov_b32 v[32:33], v[12:13], v[14:15] op_sel:[0,1]";
    let g = run(&format!("{setup}{text}"), 0);
    for l in 0..64 {
        let f = |r| f32::from_bits(g.vget(r, l));
        let (a, b) = ([f(12), f(13)], [f(14), f(15)]);
        for h in 0..2 {
            assert_eq!(f(20 + h as u32), a[h] + b[h]);
            assert_eq!(f(22 + h as u32), (if h == 0 { -a[h] } else { a[h] }) * b[h]);
            assert_eq!(f(24 + h as u32), a[h].mul_add(b[h], a[h]));
            assert_eq!(f(26 + h as u32), a[1 - h] + b[h]);
            assert_eq!(f(28 + h as u32), a[h] + 1.0);
        }
        assert_eq!([f(30), f(31)], [a[1], b[0]]);
        assert_eq!([f(32), f(33)], [a[0], b[1]]);
    }
}

#[test]
fn what_is_not_done_is_refused() {
    for line in ["v_pk_add_f32 v[10:11], v[2:3], 1.0", "v_mad_u64_u32 v[10:11], vcc, v1, v1, v[6:7] clamp"] {
        assert!(matches!(try_run(line, 0), Err(Error::Unsupported { .. })), "{line}");
    }
}

/// The sequence llc writes for a division, n in v[2:3] and d in v[4:5].
const DIVIDE: &str = "v_div_scale_f64 v[20:21], s[20:21], v[4:5], v[4:5], v[2:3]
v_rcp_f64_e32 v[22:23], v[20:21]
v_fma_f64 v[24:25], -v[20:21], v[22:23], 1.0
v_fmac_f64_e32 v[22:23], v[22:23], v[24:25]
v_fma_f64 v[24:25], -v[20:21], v[22:23], 1.0
v_fmac_f64_e32 v[22:23], v[22:23], v[24:25]
v_div_scale_f64 v[24:25], vcc, v[2:3], v[4:5], v[2:3]
v_mul_f64 v[26:27], v[24:25], v[22:23]
v_fma_f64 v[20:21], -v[20:21], v[26:27], v[24:25]
v_div_fmas_f64 v[20:21], v[20:21], v[22:23], v[26:27]
v_div_fixup_f64 v[10:11], v[20:21], v[4:5], v[2:3]";

#[test]
fn division() {
    double(DIVIDE, |x, y| x / y);
    // Numbers of every exponent, so that each way of scaling is met, denormal results too.
    let mut seed = 1u64;
    let mut next = || {
        seed = seed.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        seed ^ seed >> 29
    };
    for round in 0..1000 {
        let mut given = Vec::new();
        for _ in 0..64 {
            let (mut n, mut d) = (next(), next());
            match round % 4 {
                // A quotient near or under the least normal number.
                1 => d = (n >> 52 & 0x7ff).wrapping_add(1000 + next() % 76).min(2046) << 52 | d & !(0x7ff << 52),
                // A large divisor.
                2 => d |= 0x7fe << 52,
                // Denormals, and exact ties among the results.
                3 => (n, d) = (n & !(0x7fc << 52), (1023 + next() % 54) << 52 | if next() % 2 == 0 { 0 } else { d & 0xfff }),
                _ => {}
            }
            given.push((f64::from_bits(n), f64::from_bits(d)));
        }
        let g = run_given(DIVIDE, &given).unwrap();
        for (l, (n, d)) in given.iter().enumerate() {
            let got = g.vget64(10, l);
            assert!(same(got, n / d), "{n:e} / {d:e} = {:e}, not {:e}", f64::from_bits(got), n / d);
        }
    }
}

#[test]
fn bits_of_two_over_pi() {
    // The same number in groups of 24 bits, as the tables of C libraries have it.
    const DIGITS: [u128; 15] = [
        0xa2f983, 0x6e4e44, 0x1529fc, 0x2757d1, 0xf534dd, 0xc0db62, 0x95993c, 0x439041, 0xfe5163, 0xabdebb, 0xc561b7, 0x246e3a,
        0x424dd2, 0xe00649, 0x2eea09,
    ];
    let bits = |from: usize| (from..from + 53).fold(0u64, |x, i| x << 1 | (DIGITS[i / 24] >> (23 - i % 24) & 1) as u64);
    for segment in 0..5 {
        // (A number under 2^54 has all of 2/pi; one of 2^100, exponent 1123, from bit 46.)
        for (x, skip) in [("1.0", 0), ("v[12:13]", 46)] {
            let g = run(&format!("v_mov_b32_e32 v12, 0\nv_mov_b32_e32 v13, 0x46300000\nv_trig_preop_f64 v[10:11], {x}, {segment}"), 0);
            let from = 53 * segment + skip;
            assert_eq!(f64::from_bits(g.vget64(10, 0)), ldexp(bits(from) as f64, -53 - from as i32), "{x} {segment}");
        }
    }
}
