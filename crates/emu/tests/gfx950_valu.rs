//! The vector float instructions run (`valu.rs`): assembled with the description, executed on
//! a wave, each lane's result compared with the same arithmetic in Rust.

use epitome_codegen::abi::Syntax;
use epitome_codegen::assembler::Assembler;
use epitome_codegen::object::SectionKind;
use epitome_codegen::target::Target;
use epitome_emu::{Stop, generated::gfx950};

const CODE: u64 = 0x1000;

fn t() -> Target {
    Target::load_path(&format!("{}/../codegen/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn xs(l: usize) -> f32 {
    (l as f32 - 20.0) * 0.37 + if l % 5 == 0 { 0.0 } else { 0.011 }
}

fn run(text: &str, cache: bool) -> epitome_emu::Gpu {
    let mut gpu = gfx950::gpu(t());
    if cache {
        gpu.cache_decoding(true);
    }
    gpu.launch(64, 0);
    for l in 0..64 {
        gpu.wave.vset(1, l, xs(l).to_bits());
        gpu.wave.vset(2, l, (3.0f32 + (l % 7) as f32).to_bits());
        gpu.wave.vset(3, l, l as u32 * 3 + 1);
    }
    let asm = Assembler::new(&gpu.target).assemble(text, Some(Syntax::Elf)).unwrap_or_else(|e| panic!("{e}\n{text}"));
    let code = asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone();
    gpu.mem.write_bytes(CODE, &code);
    gpu.wave.pc = CODE;
    assert_eq!(gpu.run(None, 10_000).unwrap(), Stop::Reached, "{text}");
    gpu
}

fn f(gpu: &epitome_emu::Gpu, r: u32, l: usize) -> f32 {
    f32::from_bits(gpu.wave.vget(r, l))
}

#[test]
fn float_arithmetic() {
    let text = "
v_add_f32_e32 v10, v1, v2
v_sub_f32_e32 v11, v1, v2
v_subrev_f32_e32 v12, v1, v2
v_mul_f32_e32 v13, v1, v2
v_max_f32_e32 v14, v1, v2
v_min_f32_e32 v15, v1, v2
v_fma_f32 v16, v1, v2, v1
v_mov_b32_e32 v17, v2
v_fmac_f32_e32 v17, v1, v2
v_fmaak_f32 v18, v1, v2, 0x40490fdb
v_fmamk_f32 v19, v1, 0x40490fdb, v2
v_exp_f32_e32 v20, v1
v_rcp_f32_e32 v21, v2
v_rsq_f32_e32 v22, v2
v_sqrt_f32_e32 v23, v2
v_floor_f32_e32 v24, v1
v_fract_f32_e32 v25, v1
v_add_f32_e64 v26, v1, -v2
v_mul_f32_e64 v27, |v1|, v2
v_add_f32_e64 v28, v1, v2 clamp
v_add_f32_e64 v29, v1, v2 mul:2
v_log_f32_e32 v30, v2
v_mul_f32_e32 v31, 0x3fb8aa3b, v1
s_endpgm
";
    let gpu = run(text, false);
    for l in 0..64 {
        let (x, y) = (xs(l), 3.0f32 + (l % 7) as f32);
        let pi = f32::from_bits(0x40490fdb);
        let want: [(u32, f32); 22] = [
            (10, x + y),
            (11, x - y),
            (12, y - x),
            (13, x * y),
            (14, x.max(y)),
            (15, x.min(y)),
            (16, x.mul_add(y, x)),
            (17, x.mul_add(y, y)),
            (18, x.mul_add(y, pi)),
            (19, x.mul_add(pi, y)),
            (20, x.exp2()),
            (21, 1.0 / y),
            (22, 1.0 / y.sqrt()),
            (23, y.sqrt()),
            (24, x.floor()),
            (25, x - x.floor()),
            (26, x + -y),
            (27, x.abs() * y),
            (28, (x + y).clamp(0.0, 1.0)),
            (29, (x + y) * 2.0),
            (30, y.log2()),
            (31, x * f32::from_bits(0x3fb8aa3b)),
        ];
        for (r, w) in want {
            assert_eq!(f(&gpu, r, l).to_bits(), w.to_bits(), "v{r} lane {l}: {} vs {w}", f(&gpu, r, l));
        }
    }
}

#[test]
fn compares_select_and_integers() {
    let text = "
v_cmp_lt_f32_e32 vcc, v1, v2
v_cndmask_b32_e32 v10, v1, v2, vcc
v_cmp_gt_f32_e32 vcc, 0, v1
v_cndmask_b32_e32 v11, v1, v2, vcc
v_cmp_lt_f32_e64 s[20:21], v2, v1
v_cndmask_b32_e64 v12, v1, v2, s[20:21]
v_bfi_b32 v13, v3, v2, v1
v_mad_u32_u24 v14, v3, v3, v3
v_mul_lo_u32 v15, v3, v3
v_lshl_add_u32 v16, v3, 2, v3
v_cvt_f32_u32_e32 v17, v3
v_cvt_u32_f32_e32 v18, v2
v_cvt_i32_f32_e32 v19, v1
s_endpgm
";
    let gpu = run(text, false);
    for l in 0..64 {
        let (x, y, n) = (xs(l), 3.0f32 + (l % 7) as f32, l as u32 * 3 + 1);
        assert_eq!(f(&gpu, 10, l), if x < y { y } else { x }, "lane {l}");
        assert_eq!(f(&gpu, 11, l), if 0.0 > x { y } else { x }, "lane {l}");
        assert_eq!(f(&gpu, 12, l), if y < x { y } else { x }, "lane {l}");
        assert_eq!(gpu.wave.vget(13, l), (n & y.to_bits()) | (!n & x.to_bits()));
        assert_eq!(gpu.wave.vget(14, l), n * n + n);
        assert_eq!(gpu.wave.vget(15, l), n * n);
        assert_eq!(gpu.wave.vget(16, l), (n << 2) + n);
        assert_eq!(f(&gpu, 17, l), n as f32);
        assert_eq!(gpu.wave.vget(18, l), y as u32);
        assert_eq!(gpu.wave.vget(19, l) as i32, x as i32);
    }
}

#[test]
fn a_loop_with_the_decoding_remembered() {
    // v10 += v2 for 5 rounds, with a scalar loop counter.
    let text = "
s_mov_b32 s20, 0
v_mov_b32_e32 v10, 0
again:
v_add_f32_e32 v10, v10, v2
s_add_u32 s20, s20, 1
s_cmp_lt_u32 s20, 5
s_cbranch_scc1 again
s_endpgm
";
    for cache in [false, true] {
        let gpu = run(text, cache);
        for l in 0..64 {
            assert_eq!(f(&gpu, 10, l), 5.0 * (3.0 + (l % 7) as f32));
        }
    }
}
