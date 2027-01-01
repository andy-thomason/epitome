//! The vector ALU's single-precision float instructions (and a few integer ones the
//! description's pseudocode does not give a body).
//!
//! AMD's pseudocode for these is floating point, which the translator
//! (`crates/codegen/targets/gfx950/sem_gfx950.py`) does not read, so the description has the
//! encodings and text of `v_add_f32`, `v_exp_f32`, `v_cmp_lt_f32`, `v_fma_f32`... and
//! no meaning. Here is the meaning, by name (as `mfma.rs` does for the matrix unit): the
//! generator (`generate::instr_valu`) finds out from the entry's operands where each
//! value is, and writes an executor that calls [`run`] with that and the [`Op`].
//!
//! Each runs for the lanes EXEC has on. Arithmetic is IEEE binary32 in the host's
//! round-to-nearest-even, denormals kept; `v_exp_f32`, `v_log_f32`, `v_rcp_f32`,
//! `v_rsq_f32` and `v_sqrt_f32` are the correctly rounded (or nearly: `exp2`, `log2`)
//! results, where silicon's are within one unit in the last place. A VOP3 form's source
//! modifiers (bit 9 of the source field is "negate", bit 10 "absolute value", as the
//! description numbers them), `clamp` and `omod` are done.
//!
//! Not done: `v_cmpx_*` (they write EXEC), the SDWA and DPP forms, the 16-bit float
//! forms, and denormal and NaN-payload details. The 64-bit ones are in `valu64.rs`.

use std::cmp::Ordering;

use crate::error::Error;
use crate::rt::Wave;

/// "No such operand".
pub const NONE: usize = usize::MAX;

/// A float comparison's condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    F,
    Lt,
    Eq,
    Le,
    Gt,
    Lg,
    Ge,
    O,
    U,
    Nge,
    Nlg,
    Ngt,
    Nle,
    Neq,
    Nlt,
    Tru,
}

impl Cmp {
    pub fn parse(s: &str) -> Option<Cmp> {
        Some(match s {
            "F" => Cmp::F,
            "LT" => Cmp::Lt,
            "EQ" => Cmp::Eq,
            "LE" => Cmp::Le,
            "GT" => Cmp::Gt,
            "LG" => Cmp::Lg,
            "GE" => Cmp::Ge,
            "O" => Cmp::O,
            "U" => Cmp::U,
            "NGE" => Cmp::Nge,
            "NLG" => Cmp::Nlg,
            "NGT" => Cmp::Ngt,
            "NLE" => Cmp::Nle,
            "NEQ" => Cmp::Neq,
            "NLT" => Cmp::Nlt,
            "TRU" => Cmp::Tru,
            _ => return None,
        })
    }

    fn test(self, a: f32, b: f32) -> bool {
        self.holds(a.partial_cmp(&b))
    }

    pub fn test64(self, a: f64, b: f64) -> bool {
        self.holds(a.partial_cmp(&b))
    }

    /// Whether it holds of two values in this order.
    pub fn test_ord(self, order: Ordering) -> bool {
        self.holds(Some(order))
    }

    /// As `test_ord`; no order is a NaN among them.
    fn holds(self, order: Option<Ordering>) -> bool {
        let (lt, eq, gt) = (order == Some(Ordering::Less), order == Some(Ordering::Equal), order == Some(Ordering::Greater));
        match self {
            Cmp::F => false,
            Cmp::Lt => lt,
            Cmp::Eq => eq,
            Cmp::Le => lt || eq,
            Cmp::Gt => gt,
            Cmp::Lg => lt || gt,
            Cmp::Ge => gt || eq,
            Cmp::O => order.is_some(),
            Cmp::U => order.is_none(),
            Cmp::Nge => !(gt || eq),
            Cmp::Nlg => !(lt || gt),
            Cmp::Ngt => !gt,
            Cmp::Nle => !(lt || eq),
            Cmp::Neq => !eq,
            Cmp::Nlt => !lt,
            Cmp::Tru => true,
        }
    }
}

/// What an instruction computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    SubRev,
    Mul,
    Max,
    Min,
    /// `a*b + c`, fused.
    Fma,
    /// `a*b + d` (the destination is also an input).
    Fmac,
    /// `a*b + K` with the literal `K`.
    Fmaak,
    /// `a*K + b`.
    Fmamk,
    Med3,
    /// `vcc ? b : a` (the mask is VCC in the short form, a pair of SGPRs in `c` in the long).
    CndMask,
    Exp,
    Log,
    Rcp,
    Rsq,
    Sqrt,
    Floor,
    Ceil,
    Trunc,
    Fract,
    RndNe,
    CvtF32I32,
    CvtF32U32,
    CvtI32F32,
    CvtU32F32,
    Cmp(Cmp),
    // Integer:
    Bfi,
    MadU32U24,
    MulLoU32,
    LshlAddU32,
    Add3U32,
    LshlOrB32,
}

impl Op {
    /// The operation an instruction (its name without the encoding) is, if this module does it.
    pub fn parse(base: &str) -> Option<Op> {
        if let Some(c) = base.strip_prefix("V_CMP_").and_then(|r| r.strip_suffix("_F32")) {
            return Cmp::parse(c).map(Op::Cmp);
        }
        Some(match base {
            "V_ADD_F32" => Op::Add,
            "V_SUB_F32" => Op::Sub,
            "V_SUBREV_F32" => Op::SubRev,
            "V_MUL_F32" => Op::Mul,
            "V_MAX_F32" => Op::Max,
            "V_MIN_F32" => Op::Min,
            "V_FMA_F32" => Op::Fma,
            "V_FMAC_F32" => Op::Fmac,
            "V_FMAAK_F32" => Op::Fmaak,
            "V_FMAMK_F32" => Op::Fmamk,
            "V_MED3_F32" => Op::Med3,
            "V_CNDMASK_B32" => Op::CndMask,
            "V_EXP_F32" => Op::Exp,
            "V_LOG_F32" => Op::Log,
            "V_RCP_F32" => Op::Rcp,
            "V_RSQ_F32" => Op::Rsq,
            "V_SQRT_F32" => Op::Sqrt,
            "V_FLOOR_F32" => Op::Floor,
            "V_CEIL_F32" => Op::Ceil,
            "V_TRUNC_F32" => Op::Trunc,
            "V_FRACT_F32" => Op::Fract,
            "V_RNDNE_F32" => Op::RndNe,
            "V_CVT_F32_I32" => Op::CvtF32I32,
            "V_CVT_F32_U32" => Op::CvtF32U32,
            "V_CVT_I32_F32" => Op::CvtI32F32,
            "V_CVT_U32_F32" => Op::CvtU32F32,
            "V_BFI_B32" => Op::Bfi,
            "V_MAD_U32_U24" => Op::MadU32U24,
            "V_MUL_LO_U32" => Op::MulLoU32,
            "V_LSHL_ADD_U32" => Op::LshlAddU32,
            "V_ADD3_U32" => Op::Add3U32,
            "V_LSHL_OR_B32" => Op::LshlOrB32,
            _ => return None,
        })
    }

    /// Whether the sources (and result) are floats, so that modifiers apply.
    fn float(self) -> bool {
        !matches!(self, Op::Bfi | Op::MadU32U24 | Op::MulLoU32 | Op::LshlAddU32 | Op::Add3U32 | Op::LshlOrB32 | Op::CndMask)
    }

    /// How many sources it has (`b` and `c` are ignored below that).
    pub fn arity(self) -> usize {
        match self {
            Op::Exp | Op::Log | Op::Rcp | Op::Rsq | Op::Sqrt | Op::Floor | Op::Ceil | Op::Trunc | Op::Fract | Op::RndNe | Op::CvtF32I32 | Op::CvtF32U32 | Op::CvtI32F32 | Op::CvtU32F32 => 1,
            Op::Fma | Op::Med3 | Op::Bfi | Op::MadU32U24 | Op::LshlAddU32 | Op::Add3U32 | Op::LshlOrB32 => 3,
            Op::CndMask => 2,
            _ => 2,
        }
    }

    pub fn is_cmp(self) -> bool {
        matches!(self, Op::Cmp(_))
    }
}

/// Where an executor finds its operands, by index into the decoded values.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub op: Op,
    /// `vdst`: a VGPR number; for a VOP3 comparison, the first of a pair of SGPRs; none for VOPC.
    pub d: usize,
    /// `src0`, or none where the literal is the first source.
    pub a: usize,
    /// `src1`, or `vsrc1` (`b_vgpr`).
    pub b: usize,
    pub c: usize,
    pub lit: usize,
    pub mods: usize,
    pub b_vgpr: bool,
}

#[inline]
fn src(s: &Wave, field: u32, lane: usize, float: bool) -> u32 {
    let x = s.vsrc32(field & 511, lane, 0);
    if !float || field & 1536 == 0 {
        return x;
    }
    let x = if field & 1024 != 0 { x & 0x7fff_ffff } else { x };
    if field & 512 != 0 { x ^ 0x8000_0000 } else { x }
}

/// Runs the instruction for the lanes EXEC has on.
pub fn run(s: &mut Wave, name: &str, sp: &Spec, v: &[i64]) -> Result<(), Error> {
    let op = sp.op;
    let float = op.float();
    let (clamp, omod) = if sp.mods != NONE { ((v[sp.mods] & 1) != 0, (v[sp.mods] >> 1) & 3) } else { (false, 0) };
    let lit = if sp.lit != NONE { v[sp.lit] as u32 } else { 0 };
    let mask_src = if op == Op::CndMask {
        // The mask: VCC, or the pair of SGPRs `src2` names.
        Some(if sp.c != NONE { s.ssrc64(v[sp.c] as u32, 0) } else { s.vcc })
    } else {
        None
    };
    let mut mask_out = 0u64;
    for lane in 0..64usize {
        if (s.exec >> lane) & 1 == 0 {
            continue;
        }
        let a = if sp.a != NONE { src(s, v[sp.a] as u32, lane, float) } else { lit };
        let b = if sp.b == NONE {
            0
        } else if sp.b_vgpr {
            s.vget(v[sp.b] as u32, lane)
        } else {
            src(s, v[sp.b] as u32, lane, float)
        };
        let c = if sp.c != NONE && op != Op::CndMask { src(s, v[sp.c] as u32, lane, float) } else { 0 };
        let (fa, fb, fc) = (f32::from_bits(a), f32::from_bits(b), f32::from_bits(c));
        let f = |x: f32| x.to_bits();
        let r: u32 = match op {
            Op::Add => f(fa + fb),
            Op::Sub => f(fa - fb),
            Op::SubRev => f(fb - fa),
            Op::Mul => f(fa * fb),
            Op::Max => f(if fa.is_nan() { fb } else if fb.is_nan() { fa } else { fa.max(fb) }),
            Op::Min => f(if fa.is_nan() { fb } else if fb.is_nan() { fa } else { fa.min(fb) }),
            Op::Fma => f(fa.mul_add(fb, fc)),
            Op::Fmac => f(fa.mul_add(fb, f32::from_bits(s.vget(v[sp.d] as u32, lane)))),
            Op::Fmaak => f(fa.mul_add(fb, f32::from_bits(lit))),
            Op::Fmamk => f(fa.mul_add(f32::from_bits(lit), fb)),
            Op::Med3 => {
                let mut t = [fa, fb, fc];
                t.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
                f(t[1])
            }
            Op::CndMask => {
                let m = mask_src.unwrap();
                // (The sources of the long form may carry modifiers too.)
                let (a, b) = if sp.c != NONE { (src(s, v[sp.a] as u32, lane, true), src(s, v[sp.b] as u32, lane, true)) } else { (a, b) };
                if (m >> lane) & 1 != 0 { b } else { a }
            }
            Op::Exp => f(fa.exp2()),
            Op::Log => f(fa.log2()),
            Op::Rcp => f(1.0 / fa),
            Op::Rsq => f(1.0 / fa.sqrt()),
            Op::Sqrt => f(fa.sqrt()),
            Op::Floor => f(fa.floor()),
            Op::Ceil => f(fa.ceil()),
            Op::Trunc => f(fa.trunc()),
            Op::Fract => f(fa - fa.floor()),
            Op::RndNe => f(fa.round_ties_even()),
            Op::CvtF32I32 => f(a as i32 as f32),
            Op::CvtF32U32 => f(a as f32),
            Op::CvtI32F32 => fa as i32 as u32,
            Op::CvtU32F32 => fa as u32,
            Op::Cmp(k) => {
                if k.test(fa, fb) {
                    mask_out |= 1 << lane;
                }
                continue;
            }
            Op::Bfi => (a & b) | (!a & c),
            Op::MadU32U24 => (a & 0xff_ffff).wrapping_mul(b & 0xff_ffff).wrapping_add(c),
            Op::MulLoU32 => a.wrapping_mul(b),
            Op::LshlAddU32 => (a << (b & 31)).wrapping_add(c),
            Op::Add3U32 => a.wrapping_add(b).wrapping_add(c),
            Op::LshlOrB32 => (a << (b & 31)) | c,
        };
        let r = if float && !matches!(op, Op::CvtI32F32 | Op::CvtU32F32) && (omod != 0 || clamp) {
            let mut x = f32::from_bits(r);
            x *= [1.0, 2.0, 4.0, 0.5][omod as usize];
            if clamp {
                x = if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) };
            }
            x.to_bits()
        } else {
            r
        };
        if sp.d == NONE {
            return Err(Error::Unsupported { instr: name.to_string(), what: "no destination".into() });
        }
        s.vset(v[sp.d] as u32, lane, r);
    }
    if op.is_cmp() {
        if sp.d == NONE {
            s.vcc = mask_out;
        } else {
            s.sdst64(v[sp.d] as u32, mask_out);
        }
    }
    Ok(())
}
