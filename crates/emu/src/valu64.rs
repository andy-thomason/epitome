//! The vector ALU's operations on 64-bit values: double-precision floats, 64-bit
//! integers, and pairs of single-precision floats.
//!
//! As `valu.rs`, by name, for the entries the description gives no body: the generator
//! (`generate::instr_valu64`) finds from the entry's operands where each value is.
//!
//! Arithmetic is IEEE binary64 in round-to-nearest-even, denormals kept. `v_rcp_f64`
//! and `v_rsq_f64` are the host's nearly exact results, where silicon's are
//! approximations a program refines. A literal of a double is its high 32 bits. The
//! comparisons that write EXEC (`v_cmpx_*`) write their mask as well.
//!
//! The output modifiers `mul:` and `div:` do nothing, as AMD's reference has it where
//! denormals are kept (6.2.2). What is not done is an error, not a guess: `clamp` on a
//! 64-bit integer sum, and the high half of a constant in a packed operation.
//!
//! The reference's pseudocode for the division helpers cannot be right as printed, and is
//! not followed in three places (see [`div_scale`], [`Op::DivFmas`] and `div_fixup`); the whole sequence
//! of instructions that divides is tested to give the nearest quotient.

use crate::error::Error;
use crate::rt::Wave;
use crate::valu::{Cmp, NONE};

/// What a source is, which says its width, and whether `-` and `| |` apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ty {
    F64,
    F32,
    B32,
    /// 64 bits; a 32-bit literal extends by its sign (`I64`) or by zeros (`U64`).
    I64,
    U64,
}

/// What an instruction computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Mul,
    Max,
    Min,
    /// `a*b + c`, fused.
    Fma,
    /// `a*b + d` (the destination is also an input).
    Fmac,
    /// Scales a numerator or denominator out of the way of overflow and denormals.
    DivScale,
    /// `a*b + c`, and where VCC is set scaled back by 2^128, up if `c` (the quotient so
    /// far) is large, or down. (The reference says by 2^64, and always up, which undoes
    /// no scaling `v_div_scale_f64` does.)
    DivFmas,
    DivFixup,
    /// 53 bits of 2/pi.
    TrigPreop,
    Ldexp,
    Rcp,
    Rsq,
    Sqrt,
    Floor,
    Ceil,
    Trunc,
    Fract,
    RndNe,
    FrexpExp,
    FrexpMant,
    CvtI32F64,
    CvtU32F64,
    CvtF64I32,
    CvtF64U32,
    CvtF32F64,
    CvtF64F32,
    CmpF(Cmp),
    CmpI(Cmp),
    CmpU(Cmp),
    /// Whether the number is of a class the mask in `b` names.
    Class,
    // Integer:
    Mov,
    /// `b << a`, and so on: the count comes first.
    LshlRev,
    LshrRev,
    AshrRev,
    /// `(a << b) + c`.
    LshlAdd,
    /// `a*b + c` of two 32-bit numbers and a 64-bit one; the carry goes to `sdst`.
    MadU,
    MadI,
    // Two single-precision floats:
    PkAdd,
    PkMul,
    PkFma,
    PkMov,
}

impl Op {
    /// The operation an instruction (its name without the encoding) is, if this module
    /// does it, and whether it writes EXEC.
    pub fn parse(base: &str) -> Option<(Op, bool)> {
        for (prefix, exec) in [("V_CMP_", false), ("V_CMPX_", true)] {
            let Some(rest) = base.strip_prefix(prefix) else { continue };
            let (cond, ty) = rest.rsplit_once('_')?;
            // (The integer comparisons write "not equal" and "true" their own way.)
            let int = || Cmp::parse(match cond {
                "NE" => "LG",
                "T" => "TRU",
                c => c,
            });
            let op = match ty {
                "F64" if cond == "CLASS" => Op::Class,
                "F64" => Op::CmpF(Cmp::parse(cond)?),
                "I64" => Op::CmpI(int()?),
                "U64" => Op::CmpU(int()?),
                _ => return None,
            };
            return Some((op, exec));
        }
        let op = match base {
            "V_ADD_F64" => Op::Add,
            "V_MUL_F64" => Op::Mul,
            "V_MAX_F64" => Op::Max,
            "V_MIN_F64" => Op::Min,
            "V_FMA_F64" => Op::Fma,
            "V_FMAC_F64" => Op::Fmac,
            "V_DIV_SCALE_F64" => Op::DivScale,
            "V_DIV_FMAS_F64" => Op::DivFmas,
            "V_DIV_FIXUP_F64" => Op::DivFixup,
            "V_TRIG_PREOP_F64" => Op::TrigPreop,
            "V_LDEXP_F64" => Op::Ldexp,
            "V_RCP_F64" => Op::Rcp,
            "V_RSQ_F64" => Op::Rsq,
            "V_SQRT_F64" => Op::Sqrt,
            "V_FLOOR_F64" => Op::Floor,
            "V_CEIL_F64" => Op::Ceil,
            "V_TRUNC_F64" => Op::Trunc,
            "V_FRACT_F64" => Op::Fract,
            "V_RNDNE_F64" => Op::RndNe,
            "V_FREXP_EXP_I32_F64" => Op::FrexpExp,
            "V_FREXP_MANT_F64" => Op::FrexpMant,
            "V_CVT_I32_F64" => Op::CvtI32F64,
            "V_CVT_U32_F64" => Op::CvtU32F64,
            "V_CVT_F64_I32" => Op::CvtF64I32,
            "V_CVT_F64_U32" => Op::CvtF64U32,
            "V_CVT_F32_F64" => Op::CvtF32F64,
            "V_CVT_F64_F32" => Op::CvtF64F32,
            "V_MOV_B64" => Op::Mov,
            "V_LSHLREV_B64" => Op::LshlRev,
            "V_LSHRREV_B64" => Op::LshrRev,
            "V_ASHRREV_I64" => Op::AshrRev,
            "V_LSHL_ADD_U64" => Op::LshlAdd,
            "V_MAD_U64_U32" => Op::MadU,
            "V_MAD_I64_I32" => Op::MadI,
            "V_PK_ADD_F32" => Op::PkAdd,
            "V_PK_MUL_F32" => Op::PkMul,
            "V_PK_FMA_F32" => Op::PkFma,
            "V_PK_MOV_B32" => Op::PkMov,
            _ => return None,
        };
        Some((op, false))
    }

    /// What its sources are, in order.
    fn sources(self) -> &'static [Ty] {
        use Ty::*;
        match self {
            Op::Add | Op::Mul | Op::Max | Op::Min | Op::Fmac | Op::CmpF(_) => &[F64, F64],
            Op::Fma | Op::DivScale | Op::DivFmas | Op::DivFixup => &[F64, F64, F64],
            Op::Ldexp | Op::TrigPreop | Op::Class => &[F64, B32],
            Op::Rcp | Op::Rsq | Op::Sqrt | Op::Floor | Op::Ceil | Op::Trunc | Op::Fract | Op::RndNe => &[F64],
            Op::FrexpExp | Op::FrexpMant | Op::CvtI32F64 | Op::CvtU32F64 | Op::CvtF32F64 => &[F64],
            Op::CvtF64I32 | Op::CvtF64U32 => &[B32],
            Op::CvtF64F32 => &[F32],
            Op::CmpI(_) => &[I64, I64],
            Op::CmpU(_) => &[U64, U64],
            Op::Mov => &[U64],
            Op::LshlRev | Op::LshrRev | Op::AshrRev => &[B32, U64],
            Op::LshlAdd => &[U64, B32, U64],
            Op::MadU | Op::MadI => &[B32, B32, U64],
            // (Read by halves: see `half`.)
            Op::PkAdd | Op::PkMul | Op::PkMov => &[U64, U64],
            Op::PkFma => &[U64, U64, U64],
        }
    }

    /// How many sources it has.
    pub fn arity(self) -> usize {
        self.sources().len()
    }

    pub fn is_cmp(self) -> bool {
        matches!(self, Op::CmpF(_) | Op::CmpI(_) | Op::CmpU(_) | Op::Class)
    }

    pub fn is_packed(self) -> bool {
        matches!(self, Op::PkAdd | Op::PkMul | Op::PkFma | Op::PkMov)
    }

    /// Whether it writes a bit for each lane to `sdst`: a carry, or that it scaled.
    pub fn has_carry(self) -> bool {
        matches!(self, Op::MadU | Op::MadI | Op::DivScale)
    }

    /// Whether the result is 32 bits wide.
    fn narrow(self) -> bool {
        matches!(self, Op::FrexpExp | Op::CvtI32F64 | Op::CvtU32F64 | Op::CvtF32F64)
    }
}

/// Where an executor finds its operands, by index into the decoded values.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub op: Op,
    /// Whether EXEC is written too (`v_cmpx_*`).
    pub exec: bool,
    /// `vdst`: a VGPR number; for a VOP3 comparison, the first of a pair of SGPRs; none for VOPC.
    pub d: usize,
    /// `sdst`, for the bit `has_carry` tells of.
    pub sd: usize,
    /// The sources, or none where the literal is the first.
    pub src: [usize; 3],
    pub lit: usize,
    pub mods: usize,
    /// The second source is `vsrc1`, the number of a VGPR.
    pub b_vgpr: bool,
}

fn source(s: &Wave, ty: Ty, field: u32, lane: usize) -> u64 {
    let (x, sign) = match ty {
        Ty::B32 => return s.vsrc32(field & 511, lane, 0) as u64,
        Ty::I64 | Ty::U64 => return s.vsrc64(field & 511, lane, (ty == Ty::I64) as u32),
        Ty::F32 => (s.vsrc32(field & 511, lane, 0) as u64, 1u64 << 31),
        Ty::F64 => (s.vsrc64(field & 511, lane, 0), 1u64 << 63),
    };
    let x = if field & 1024 != 0 { x & !sign } else { x };
    if field & 512 != 0 { x ^ sign } else { x }
}

fn literal(ty: Ty, x: u32) -> u64 {
    match ty {
        Ty::F64 => (x as u64) << 32,
        Ty::I64 => x as i32 as i64 as u64,
        Ty::F32 | Ty::B32 | Ty::U64 => x as u64,
    }
}

/// One half of a packed operation's source; none for the high half of a constant.
fn half(s: &Wave, field: u32, lane: usize, high: bool) -> Option<u32> {
    let field = field & 511;
    match field {
        0..=127 | 256..=511 => Some((s.vsrc64(field, lane, 0) >> if high { 32 } else { 0 }) as u32),
        _ if high => None,
        _ => Some(s.ssrc32(field, 0)),
    }
}

fn pow2(e: i32) -> f64 {
    f64::from_bits(((1023 + e) as u64) << 52)
}

/// `x` as a number of magnitude in [0.5, 1) and a power of two (a zero, an infinity or
/// a NaN is itself, with 0).
fn frexp(x: f64) -> (f64, i32) {
    if x == 0.0 || !x.is_finite() {
        return (x, 0);
    }
    let (x, less) = if x.abs() < f64::MIN_POSITIVE { (x * pow2(64), 64) } else { (x, 0) };
    let bits = x.to_bits();
    let e = (bits >> 52 & 0x7ff) as i32;
    (f64::from_bits(bits & !(0x7ff << 52) | 1022 << 52), e - 1022 - less)
}

/// `x * 2^n`, rounded once.
pub fn ldexp(x: f64, n: i32) -> f64 {
    let (m, e) = frexp(x);
    if m == 0.0 || !m.is_finite() {
        return x;
    }
    let e = e as i64 + n as i64;
    if e > 1024 {
        f64::INFINITY.copysign(x)
    } else if e >= -1021 {
        m * 2.0 * pow2(e as i32 - 1)
    } else if e < -1080 {
        0f64.copysign(x)
    } else {
        // (The first product is exact; the second rounds to a denormal.)
        m * pow2(-1021) * pow2(e as i32 + 1021)
    }
}

/// The lesser of two: a number before a NaN, and -0 before +0.
fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        b
    } else if b.is_nan() || a < b || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}

/// The bit of `v_cmp_class_f64`'s mask for a number.
fn class(x: f64) -> u32 {
    use std::num::FpCategory::*;
    let negative = x.is_sign_negative();
    match x.classify() {
        Nan => (x.to_bits() >> 51 & 1) as u32,
        Infinite => if negative { 2 } else { 9 },
        Normal => if negative { 3 } else { 8 },
        Subnormal => if negative { 4 } else { 7 },
        Zero => if negative { 5 } else { 6 },
    }
}

/// The quotient `q` of `n / d`, or what the division is where one is not a plain number.
fn div_fixup(q: f64, d: f64, n: f64) -> f64 {
    let sign = if n.is_sign_negative() != d.is_sign_negative() { -1.0 } else { 1.0 };
    let quiet = |x: f64| f64::from_bits(x.to_bits() | 1 << 51);
    if n.is_nan() {
        quiet(n)
    } else if d.is_nan() {
        quiet(d)
    } else if (n == 0.0 && d == 0.0) || (n.is_infinite() && d.is_infinite()) {
        // (The NaN the hardware makes.)
        f64::from_bits(0xfff8_0000_0000_0000)
    } else if d == 0.0 || n.is_infinite() {
        f64::INFINITY * sign
    } else if d.is_infinite() || n == 0.0 {
        0.0 * sign
    } else if exponent(n) - exponent(d) < -1075 {
        // (Under half the least denormal number.)
        0.0 * sign
    } else if exponent(n) - exponent(d) > 1024 {
        // (Over the largest number, where `q` can be a NaN. The reference has an overflow
        // here where the exponent of `d` is 2047, which cannot be: it was dealt with.)
        f64::INFINITY * sign
    } else {
        q.abs() * sign
    }
}

/// The biased exponent, as AMD's pseudocode has it.
fn exponent(x: f64) -> i32 {
    (x.to_bits() >> 52 & 0x7ff) as i32
}

/// The number `x` (the denominator `d` or the numerator `n`) scaled for a division by
/// successive approximation, and whether the quotient is to be scaled back.
fn div_scale(x: f64, d: f64, n: f64) -> (f64, bool) {
    if n == 0.0 || d == 0.0 {
        (f64::NAN, false)
    } else if exponent(n) - exponent(d) >= 768 {
        // The quotient is near the largest number: only the denominator is scaled.
        (if x == d { ldexp(x, 128) } else { x }, true)
    } else if d.is_subnormal() {
        (ldexp(x, 128), false)
    } else if (1.0 / d).is_subnormal() && (n / d).is_subnormal() {
        // Only the denominator: down, as it is near the largest number. (The reference
        // says up, which makes it an infinity and the quotient a NaN.)
        (if x == d { ldexp(x, -128) } else { x }, true)
    } else if (1.0 / d).is_subnormal() {
        (ldexp(x, -128), false)
    } else if (n / d).is_subnormal() {
        (if x == n { ldexp(x, 128) } else { x }, true)
    } else if exponent(n) <= 53 {
        (ldexp(x, 128), false)
    } else {
        (x, false)
    }
}

/// `(a*b + c) * 2^n`, rounded once: where the result is denormal, rounding the sum and
/// then the product could go the wrong way at a tie.
fn fma_scaled(a: f64, b: f64, c: f64, n: i32) -> f64 {
    let sum = a.mul_add(b, c);
    let r = ldexp(sum, n);
    let back = |x: f64| ldexp(x, -n);
    let off = sum - back(r);
    if !r.is_finite() || off == 0.0 {
        return r;
    }
    let next = if off > 0.0 { r.next_up() } else { r.next_down() };
    if back(next) - sum != off {
        return r;
    }
    // A tie: what the sum's own rounding left out decides it.
    let two_sum = |x: f64, y: f64| {
        let s = x + y;
        let z = s - x;
        (s, (x - (s - z)) + (y - z))
    };
    let p = a * b;
    let (s, t) = two_sum(p, c);
    let (u, w) = two_sum(s - sum, t);
    let (x, y) = two_sum(u, a.mul_add(b, -p));
    let left = x + (y + w);
    if left != 0.0 && (left > 0.0) == (off > 0.0) { next } else { r }
}

/// 2/pi: the 1201 bits after the point, the first the highest of the first word.
const TWO_OVER_PI: [u64; 19] = [
    0xa2f9_836e_4e44_1529,
    0xfc27_57d1_f534_ddc0,
    0xdb62_9599_3c43_9041,
    0xfe51_63ab_debb_c561,
    0xb724_6e3a_424d_d2e0,
    0x0649_2eea_09d1_921c,
    0xfe1d_eb1c_b129_a73e,
    0xe882_35f5_2ebb_4484,
    0xe99c_7026_b45f_7e41,
    0x3991_d639_8353_39f4,
    0x9c84_5f8b_bdf9_283b,
    0x1ff8_97ff_de05_980f,
    0xef2f_118b_5a0a_6d1f,
    0x6d36_7ecf_27cb_09b7,
    0x4f46_3f66_9e5f_ea2d,
    0x7527_bac7_ebe5_f17b,
    0x3d07_39f7_8a52_92ea,
    0x6bfb_5fb1_1f8d_5d08,
    0x5603_3046_fc7b_0000,
];

/// 53 bits of 2/pi, the `segment`th such group, or further on for a large `x`. (The
/// reference writes that the low 53 bits of the shifted number are kept, and says that
/// its whole part is: the high ones.)
fn trig_preop(x: f64, segment: u32) -> f64 {
    let e = exponent(x);
    let shift = (segment & 31) as i32 * 53 + (e - 1077).max(0);
    let word = |i: usize| TWO_OVER_PI.get(i).copied().unwrap_or(0) as u128;
    let (i, bit) = (shift as usize / 64, shift as usize % 64);
    let bits = (word(i) << 64 | word(i + 1)) << bit >> 75;
    ldexp(bits as u64 as f64, -53 - shift + if e >= 1968 { 128 } else { 0 })
}

fn clamped(x: f64, clamp: bool) -> f64 {
    match clamp {
        false => x,
        true if x.is_nan() => 0.0,
        true => x.clamp(0.0, 1.0),
    }
}

fn unsupported(name: &str, what: &str) -> Error {
    Error::Unsupported { instr: name.to_string(), what: what.into() }
}

/// Runs the instruction for the lanes EXEC has on.
pub fn run(s: &mut Wave, name: &str, sp: &Spec, v: &[i64]) -> Result<(), Error> {
    let op = sp.op;
    let mods = if sp.mods != NONE { v[sp.mods] as u32 } else { 0 };
    if op.is_packed() {
        return packed(s, name, sp, v, mods);
    }
    let clamp = mods & 1 != 0;
    if clamp && matches!(op, Op::MadU | Op::MadI) {
        return Err(unsupported(name, "clamp on a 64-bit integer"));
    }
    let types = op.sources();
    // A bit for each lane: a comparison's result, or for `sdst`.
    let mut mask = 0u64;
    for lane in 0..64usize {
        if s.exec >> lane & 1 == 0 {
            continue;
        }
        let mut x = [0u64; 3];
        for (k, &ty) in types.iter().enumerate() {
            x[k] = match sp.src[k] {
                NONE => literal(ty, v[sp.lit] as u32),
                i if k == 1 && sp.b_vgpr && ty == Ty::B32 => s.vget(v[i] as u32, lane) as u64,
                i if k == 1 && sp.b_vgpr => s.vget64(v[i] as u32, lane),
                i => source(s, ty, v[i] as u32, lane),
            };
        }
        let [a, b, c] = x;
        let (fa, fb, fc) = (f64::from_bits(a), f64::from_bits(b), f64::from_bits(c));
        let f = |x: f64| clamped(x, clamp).to_bits();
        let r: u64 = match op {
            Op::Add => f(fa + fb),
            Op::Mul => f(fa * fb),
            Op::Max => f(-min(-fa, -fb)),
            Op::Min => f(min(fa, fb)),
            Op::Fma => f(fa.mul_add(fb, fc)),
            Op::Fmac => f(fa.mul_add(fb, f64::from_bits(s.vget64(v[sp.d] as u32, lane)))),
            Op::DivScale => {
                let (r, scaled) = div_scale(fa, fb, fc);
                mask |= (scaled as u64) << lane;
                f(r)
            }
            Op::DivFmas if s.vcc >> lane & 1 != 0 => f(fma_scaled(fa, fb, fc, if exponent(fc) > 1023 { 128 } else { -128 })),
            Op::DivFmas => f(fa.mul_add(fb, fc)),
            Op::TrigPreop => f(trig_preop(fa, b as u32)),
            Op::DivFixup => f(div_fixup(fa, fb, fc)),
            Op::Ldexp => f(ldexp(fa, b as u32 as i32)),
            Op::Rcp => f(1.0 / fa),
            Op::Rsq => f(1.0 / fa.sqrt()),
            Op::Sqrt => f(fa.sqrt()),
            Op::Floor => f(fa.floor()),
            Op::Ceil => f(fa.ceil()),
            Op::Trunc => f(fa.trunc()),
            Op::Fract => f(fa - fa.floor()),
            Op::RndNe => f(fa.round_ties_even()),
            Op::FrexpExp => frexp(fa).1 as u32 as u64,
            Op::FrexpMant => f(frexp(fa).0),
            Op::CvtI32F64 => fa as i32 as u32 as u64,
            Op::CvtU32F64 => fa as u32 as u64,
            Op::CvtF64I32 => f(a as u32 as i32 as f64),
            Op::CvtF64U32 => f(a as u32 as f64),
            Op::CvtF32F64 => (clamped((fa as f32) as f64, clamp) as f32).to_bits() as u64,
            Op::CvtF64F32 => f(f32::from_bits(a as u32) as f64),
            Op::CmpF(k) => k.test64(fa, fb) as u64,
            Op::CmpI(k) => k.test_ord((a as i64).cmp(&(b as i64))) as u64,
            Op::CmpU(k) => k.test_ord(a.cmp(&b)) as u64,
            Op::Class => b >> class(fa) & 1,
            Op::Mov => a,
            Op::LshlRev => b << (a & 63),
            Op::LshrRev => b >> (a & 63),
            Op::AshrRev => ((b as i64) >> (a & 63)) as u64,
            Op::LshlAdd => (a << (b & 7)).wrapping_add(c),
            Op::MadU => {
                let (r, carry) = (a * b).overflowing_add(c);
                mask |= (carry as u64) << lane;
                r
            }
            Op::MadI => {
                // (The carry is the 65th bit of the sum.)
                let r = (a as u32 as i32 as i128) * (b as u32 as i32 as i128) + c as i64 as i128;
                mask |= ((r >> 64) as u64 & 1) << lane;
                r as u64
            }
            Op::PkAdd | Op::PkMul | Op::PkFma | Op::PkMov => unreachable!(),
        };
        if op.is_cmp() {
            mask |= r << lane;
        } else if op.narrow() {
            s.vset(v[sp.d] as u32, lane, r as u32);
        } else {
            s.vset64(v[sp.d] as u32, lane, r);
        }
    }
    if op.is_cmp() {
        if sp.d == NONE {
            s.vcc = mask;
        } else {
            s.sdst64(v[sp.d] as u32, mask);
        }
        if sp.exec {
            s.exec = mask;
        }
    } else if op.has_carry() {
        s.sdst64(v[sp.sd] as u32, mask);
    }
    Ok(())
}

/// The operations on two single-precision floats. `mods` has, from its lowest bit,
/// `clamp`, then three bits each (one a source) of `neg_lo`, `neg_hi`, `op_sel` and
/// `op_sel_hi`: which half of a source the low and the high result read.
fn packed(s: &mut Wave, name: &str, sp: &Spec, v: &[i64], mods: u32) -> Result<(), Error> {
    let op = sp.op;
    let clamp = mods & 1 != 0;
    let bit = |at: u32, k: usize| mods >> (at as usize + k) & 1 != 0;
    if op == Op::PkMov && mods & 0x7f != 0 {
        return Err(unsupported(name, "a modifier on a move"));
    }
    for lane in 0..64usize {
        if s.exec >> lane & 1 == 0 {
            continue;
        }
        let mut out = [0u32; 2];
        for (h, out) in out.iter_mut().enumerate() {
            let get = |k: usize, high: bool| half(s, v[sp.src[k]] as u32, lane, high).ok_or_else(|| unsupported(name, "the high half of a constant"));
            if op == Op::PkMov {
                // The low result is from the first source, the high from the second.
                *out = get(h, bit(7, h))?;
                continue;
            }
            let (neg, sel) = if h == 0 { (1, 7) } else { (4, 10) };
            let mut x = [0f32; 3];
            for (k, x) in x.iter_mut().enumerate().take(op.arity()) {
                let y = f32::from_bits(get(k, bit(sel, k))?);
                *x = if bit(neg, k) { -y } else { y };
            }
            let r = match op {
                Op::PkAdd => x[0] + x[1],
                Op::PkMul => x[0] * x[1],
                _ => x[0].mul_add(x[1], x[2]),
            };
            *out = match clamp {
                false => r,
                true if r.is_nan() => 0.0,
                true => r.clamp(0.0, 1.0),
            }
            .to_bits();
        }
        s.vset64(v[sp.d] as u32, lane, out[0] as u64 | (out[1] as u64) << 32);
    }
    Ok(())
}
