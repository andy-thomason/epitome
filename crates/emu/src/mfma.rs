//! The matrix unit of the MI355X: `v_mfma_*`, which multiply two small matrices held
//! across the lanes of a wave and add a third.
//!
//! The description (`crates/codegen/targets/gfx950`) gives each instruction's encoding and
//! text, and the *name* gives its shape: `V_MFMA_F32_32X32X8_F16` is a 32×32 result of
//! 32-bit floats, a 32×8 matrix A and an 8×32 matrix B of half floats; `_2B_`,
//! `_4B_`, `_16B_` say it does that many independent blocks. What the description
//! cannot say is where in the registers each element is: the ISA documents that as a
//! table, and it is written here, once, for every shape (`Spec`).
//!
//! ## Layout (wave64)
//!
//! A lane holds `ea = M*K*blocks/64` elements of A in consecutive bits of its register
//! tuple (and likewise of B, with N). Element `(i, k)` of block `b` of A is in lane
//! `i + M*(b*K/ea + k/ea)`, element `k % ea`; of B, `(k, j)` is in lane
//! `j + N*(b*K/ea + k/ea)`.
//!
//! The result (and the accumulator input) is `M*N*blocks/64` elements a lane, in
//! consecutive registers, element `e` of lane `l` being, for 32×32, row
//! `8*((e%16)/4) + 4*(l/32) + e%4`, column `l%32`, block `e/16`; for 16×16, row
//! `4*(l/16) + e%4`, column `l%16`, block `e/4`; for 4×4, row `e`, column `l%4`,
//! block `l/4`.
//!
//! ## Arithmetic
//!
//! The products and their sum are done in `f64` (exact for the 16-bit and 8-bit
//! inputs; for `f32` inputs and `f64` the sum is formed in that order) and the sum is
//! added to C and rounded once. Real hardware's order of summation, and so the last
//! bit of a long sum of unlike magnitudes, may differ: the tests use values whose
//! sums are exact. Integer forms wrap at 32 bits. The 8-bit floats are the OCP
//! formats gfx950 uses: `fp8` is E4M3 (no infinities, `S.1111.111` is NaN), `bf8` is
//! E5M2 (IEEE-like). EXEC is ignored, as it is in hardware.
//!
//! Not emulated, and refused with [`Error::Unsupported`]: the broadcast controls
//! (`cbsz`, `abid`) and lane-group controls (`blgp`) other than 0; the sparse
//! SMFMAC forms; `v_mfma_f64_4x4x4_4b_f64`, whose layout is not what the other 4×4
//! forms' is. (The double-precision forms' `neg:[a,b,c]` are done.)

use crate::error::Error;
use crate::rt::Wave;

/// How an input element is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum In {
    F32,
    F16,
    Bf16,
    F64,
    I8,
    Fp8,
    Bf8,
}

impl In {
    pub fn bits(self) -> u32 {
        match self {
            In::F32 => 32,
            In::F16 | In::Bf16 => 16,
            In::F64 => 64,
            In::I8 | In::Fp8 | In::Bf8 => 8,
        }
    }

    fn parse(s: &str) -> Option<In> {
        Some(match s {
            "F32" => In::F32,
            "F16" => In::F16,
            "BF16" => In::Bf16,
            "F64" => In::F64,
            "I8" => In::I8,
            "FP8" => In::Fp8,
            "BF8" => In::Bf8,
            _ => return None,
        })
    }

    /// The element's value (an integer is exact in an `f64`).
    pub fn value(self, bits: u64) -> f64 {
        match self {
            In::F32 => f32::from_bits(bits as u32) as f64,
            In::F16 => half(bits as u16),
            In::Bf16 => f32::from_bits((bits as u32) << 16) as f64,
            In::F64 => f64::from_bits(bits),
            In::I8 => bits as u8 as i8 as f64,
            In::Fp8 => minifloat(bits as u8, 4, 3, 7, false),
            In::Bf8 => minifloat(bits as u8, 5, 2, 15, true),
        }
    }
}

/// A half float.
fn half(h: u16) -> f64 {
    let (s, e, m) = ((h >> 15) & 1, (h >> 10) & 31, (h & 1023) as f64);
    let v = match e {
        0 => m * 2f64.powi(-24),
        31 if m == 0.0 => f64::INFINITY,
        31 => f64::NAN,
        _ => (1.0 + m / 1024.0) * 2f64.powi(e as i32 - 15),
    };
    if s == 1 { -v } else { v }
}

/// An 8-bit float of `eb` exponent bits and `mb` mantissa bits; `ieee` if its top
/// exponent is infinity and NaN (E5M2), not (all but the top mantissa of it) a number
/// and the one NaN (E4M3).
fn minifloat(x: u8, eb: u32, mb: u32, bias: i32, ieee: bool) -> f64 {
    if eb == 0 {
        return 0.0;
    }
    let s = x >> 7;
    let e = ((x >> mb) & ((1 << eb) - 1)) as i32;
    let m = (x & ((1 << mb) - 1)) as f64;
    let top = (1 << eb) - 1;
    let v = if e == top && ieee {
        if m == 0.0 { f64::INFINITY } else { f64::NAN }
    } else if e == top && m as u32 == (1 << mb) - 1 {
        f64::NAN
    } else if e == 0 {
        m / (1 << mb) as f64 * 2f64.powi(1 - bias)
    } else {
        (1.0 + m / (1 << mb) as f64) * 2f64.powi(e - bias)
    };
    if s == 1 { -v } else { v }
}

/// The type of the result and accumulator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    F32,
    I32,
    F64,
}

/// The shape of one instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub out: Out,
    pub a: In,
    pub b: In,
    pub m: u32,
    pub n: u32,
    pub k: u32,
    pub blocks: u32,
}

impl Spec {
    /// The shape from an instruction's name (`V_MFMA_F32_16X16X32_BF8_FP8`, with
    /// anything after the first `.`, the entry's tag, ignored); `None` for a
    /// name that is not a dense matrix multiply this module does.
    pub fn parse(name: &str) -> Option<Spec> {
        let name = name.split('.').next()?;
        let p: Vec<&str> = name.split('_').collect();
        if p.len() < 5 || p[0] != "V" || p[1] != "MFMA" {
            return None;
        }
        let out = match p[2] {
            "F32" => Out::F32,
            "I32" => Out::I32,
            "F64" => Out::F64,
            _ => return None,
        };
        let dims: Vec<u32> = p[3].split('X').map(|d| d.parse().ok()).collect::<Option<_>>()?;
        let [m, n, k] = dims[..] else { return None };
        let (blocks, rest) = match p[4].strip_suffix('B').and_then(|b| b.parse::<u32>().ok()) {
            Some(b) => (b, &p[5..]),
            None => (1, &p[4..]),
        };
        let a = In::parse(rest.first()?)?;
        let b = match rest.get(1) {
            Some(s) => In::parse(s)?,
            None => a,
        };
        if rest.len() > 2 || (m == 4 && out == Out::F64) {
            return None;
        }
        Some(Spec { out, a, b, m, n, k, blocks })
    }

    /// The elements of A a lane holds.
    fn ea(&self) -> u32 {
        (self.m * self.k * self.blocks / 64).max(1)
    }

    fn eb(&self) -> u32 {
        (self.n * self.k * self.blocks / 64).max(1)
    }

    /// The elements of the result a lane holds.
    fn ed(&self) -> u32 {
        self.m * self.n * self.blocks / 64
    }

    fn out_bits(&self) -> u32 {
        if self.out == Out::F64 { 64 } else { 32 }
    }

    /// Where element `e` of the result of lane `l` is: (block, row, column).
    fn at(&self, e: u32, l: u32) -> (u32, u32, u32) {
        match self.m {
            4 => (l / 4, e, l % 4),
            16 => (e / 4, 4 * (l / 16) + e % 4, l % 16),
            _ => (e / 16, 8 * ((e % 16) / 4) + 4 * (l / 32) + e % 4, l % 32),
        }
    }

    /// As Rust source, for the generated executors.
    pub fn to_rust(&self) -> String {
        format!(
            "crate::mfma::Spec {{ out: crate::mfma::Out::{:?}, a: crate::mfma::In::{:?}, b: crate::mfma::In::{:?}, m: {}, n: {}, k: {}, blocks: {} }}",
            self.out, self.a, self.b, self.m, self.n, self.k, self.blocks
        )
    }
}

/// Element `j` (of `bits` bits) of the register tuple starting at `r0` in `file`, in a lane.
fn element(file: &[[u32; 64]], r0: usize, lane: usize, j: u32, bits: u32) -> u64 {
    let off = j * bits;
    let (w, sh) = ((off / 32) as usize, off % 32);
    match bits {
        64 => file[r0 + w][lane] as u64 | (file[r0 + w + 1][lane] as u64) << 32,
        32 => file[r0 + w][lane] as u64,
        _ => ((file[r0 + w][lane] >> sh) as u64) & ((1u64 << bits) - 1),
    }
}

fn file(s: &Wave, acc: bool) -> &Vec<[u32; 64]> {
    if acc { &s.agpr } else { &s.vgpr }
}

/// Runs one matrix instruction. `v` is the decoded operands: `vdst`, `src0`, `src1`,
/// then `src2` unless `zero` (the accumulator input is the constant 0), then
/// `cbsz`, `abid` and `blgp` (or, for `f64`, `neg`). `acc` is whether `vdst` and
/// `src2` are `a` registers; a source's own `a` bit is bit 8 of its value.
pub fn run(s: &mut Wave, name: &str, spec: &Spec, acc: bool, zero: bool, v: &[i64]) -> Result<(), Error> {
    let mut it = v.iter().map(|&x| x as u32);
    let (vdst, src0, src1) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
    let src2 = if zero { None } else { it.next() };
    let (cbsz, abid, last) = (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0));
    let neg = if spec.out == Out::F64 { last } else { 0 };
    if cbsz != 0 || abid != 0 || (spec.out != Out::F64 && last != 0) {
        return Err(Error::Unsupported {
            instr: name.to_string(),
            what: format!("cbsz:{cbsz} abid:{abid} blgp:{last}"),
        });
    }

    // The common case, `v_mfma_f32_16x16x4_f32` (one block): no allocations.
    if spec.out == Out::F32 && spec.a == In::F32 && spec.b == In::F32 && (spec.m, spec.n, spec.k, spec.blocks) == (16, 16, 4, 1) && neg == 0 {
        let (fa, fb) = (file(s, src0 & 256 != 0), file(s, src1 & 256 != 0));
        let (ra, rb) = ((src0 & 255) as usize, (src1 & 255) as usize);
        let rd = (vdst & 255) as usize;
        let mut a = [[0f64; 4]; 16];
        let mut b = [[0f64; 16]; 4];
        for lane in 0..64usize {
            let (i, kk) = (lane % 16, lane / 16);
            a[i][kk] = f32::from_bits(fa[ra][lane]) as f64;
            b[kk][i] = f32::from_bits(fb[rb][lane]) as f64;
        }
        let mut out = [[0u32; 64]; 4];
        {
            let fc = file(s, acc);
            for lane in 0..64usize {
                let (row0, j) = (4 * (lane / 16), lane % 16);
                for e in 0..4 {
                    let c = match src2 {
                        Some(r) => f32::from_bits(fc[(r & 255) as usize + e][lane]) as f64,
                        None => 0.0,
                    };
                    let i = row0 + e;
                    let dot = (0..4).fold(c, |t, kk| t + a[i][kk] * b[kk][j]);
                    out[e][lane] = (dot as f32).to_bits();
                }
            }
        }
        let dst = if acc { &mut s.agpr } else { &mut s.vgpr };
        for e in 0..4 {
            dst[rd + e] = out[e];
        }
        return Ok(());
    }

    let (ea, eb) = (spec.ea(), spec.eb());
    let (m, n, k, nb) = (spec.m as usize, spec.n as usize, spec.k as usize, spec.blocks as usize);
    // The matrices, as numbers: a[b][i][kk], bm[b][kk][j].
    let mut a = vec![0f64; nb * m * k];
    let mut bm = vec![0f64; nb * k * n];
    let (fa, fb) = (file(s, src0 & 256 != 0), file(s, src1 & 256 != 0));
    let (ra, rb) = ((src0 & 255) as usize, (src1 & 255) as usize);
    let kg = (k as u32 / ea).max(1) as usize;
    for lane in 0..64usize {
        let (i, grp) = (lane % m, lane / m);
        let (b, kgi) = (grp / kg, grp % kg);
        for j in 0..ea as usize {
            let kk = kgi * ea as usize + j;
            if b < nb && kk < k {
                a[(b * m + i) * k + kk] = spec.a.value(element(fa, ra, lane, j as u32, spec.a.bits()));
            }
        }
        let (col, grp) = (lane % n, lane / n);
        let (b, kgi) = (grp / kg, grp % kg);
        for j in 0..eb as usize {
            let kk = kgi * eb as usize + j;
            if b < nb && kk < k {
                bm[(b * k + kk) * n + col] = spec.b.value(element(fb, rb, lane, j as u32, spec.b.bits()));
            }
        }
    }
    if neg & 1 != 0 {
        a.iter_mut().for_each(|x| *x = -*x);
    }
    if neg & 2 != 0 {
        bm.iter_mut().for_each(|x| *x = -*x);
    }

    // The accumulator in, the sum, the result out.
    let ob = spec.out_bits();
    let (rc, rd) = (src2.map(|c| (c & 255) as usize), (vdst & 255) as usize);
    let fc = file(s, acc).clone();
    let mut result = vec![[0u32; 64]; (spec.ed() * ob / 32) as usize];
    for lane in 0..64u32 {
        for e in 0..spec.ed() {
            let (b, i, j) = spec.at(e, lane);
            let (b, i, j) = (b as usize, i as usize, j as usize);
            let dot = |c: f64| (0..k).fold(c, |t, kk| t + a[(b * m + i) * k + kk] * bm[(b * k + kk) * n + j]);
            let cin = match rc {
                Some(r) => element(&fc, r, lane as usize, e, ob),
                None => 0,
            };
            let bits = match spec.out {
                Out::F32 => {
                    let c = f32::from_bits(cin as u32) as f64 * if neg & 4 != 0 { -1.0 } else { 1.0 };
                    (dot(c) as f32).to_bits() as u64
                }
                Out::F64 => {
                    let c = f64::from_bits(cin) * if neg & 4 != 0 { -1.0 } else { 1.0 };
                    dot(c).to_bits()
                }
                Out::I32 => {
                    let sum: i64 = (0..k).map(|kk| (a[(b * m + i) * k + kk] * bm[(b * k + kk) * n + j]) as i64).sum();
                    (cin as u32).wrapping_add(sum as u32) as u64
                }
            };
            let w = (e * ob / 32) as usize;
            result[w][lane as usize] = bits as u32;
            if ob == 64 {
                result[w + 1][lane as usize] = (bits >> 32) as u32;
            }
        }
    }
    let dst = if acc { &mut s.agpr } else { &mut s.vgpr };
    for (w, row) in result.into_iter().enumerate() {
        dst[rd + w] = row;
    }
    Ok(())
}
