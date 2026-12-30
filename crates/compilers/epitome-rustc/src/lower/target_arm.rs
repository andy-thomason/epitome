//! The AArch64 vector intrinsics `core::arch::aarch64` declares by
//! `link_name` (`llvm.aarch64.neon.*`, `llvm.aarch64.crypto.*`, the CRC
//! ones), and the generic LLVM ones it uses on vectors (`llvm.roundeven.
//! v4f32`): each worked out lane by lane, as the x86 ones are (see
//! `target_simd.rs`).

use super::Repr;
use super::body::{Fx, Operand, Pv, R, Val};
use super::simd::{Kind, Shape};
use super::target_x86b::{inverse_sbox, sbox};
use crate::ty::Ty;
use epitome_ir::module::{BinOp, CastOp, FCmpPred, ICmpPred, Value};
use epitome_ir::types::TypeId;

/// A type written in an intrinsic's name: `v4i32`, `i32`, `f32`, `v2f64`.
fn is_type_token(s: &str) -> bool {
    let s = s.strip_prefix('v').map(|r| r.trim_start_matches(|c: char| c.is_ascii_digit())).unwrap_or(s);
    let Some(rest) = s.strip_prefix(['i', 'f']) else { return false };
    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())
}

impl Fx<'_, '_, '_, '_> {
    /// The signed integer type of twice `bits` bits (wide enough that the
    /// arithmetic of two lanes does not overflow).
    fn wide_t(&mut self, bits: u32) -> TypeId {
        self.int_t((bits * 2).min(64))
    }

    /// Lane `i` of the vector at `base`, widened to 64 bits.
    fn lane64(&mut self, base: Value, i: u32, s: &Shape, signed: bool) -> Value {
        let x = self.lane_at(base, i, s);
        self.to64(x, signed)
    }

    pub(super) fn to64(&mut self, x: Value, signed: bool) -> Value {
        let t = self.int_t(64);
        if self.b.type_of(x) == t {
            x
        } else if signed {
            self.b.sext(x, t)
        } else {
            self.b.zext(x, t)
        }
    }

    /// `x` (a 64-bit value) clamped to the lane type of `s`, signed or not.
    fn narrow_sat(&mut self, x: Value, bits: u32, signed: bool) -> Value {
        self.clamp_to(x, bits, signed)
    }

    /// A shift of `x` (64-bit, in the signed or unsigned lane's range) by
    /// the signed count `n` (positive: left): with `round` the bits
    /// shifted out right are rounded; with `sat` a left shift saturates to
    /// `bits` bits.
    fn var_shift(&mut self, x: Value, n: Value, bits: u32, signed: bool, round: bool, sat: bool) -> Value {
        let i64t = self.int_t(64);
        let zero = self.b.const_int(i64t, 0);
        let one = self.b.const_int(i64t, 1);
        let neg = self.b.icmp(ICmpPred::Slt, n, zero);
        let right = self.b.sub(zero, n);
        // Right: arithmetic or logical, with the rounding bit added first.
        let big = self.b.const_int(i64t, 63);
        let rc = self.b.icmp(ICmpPred::Ugt, right, big);
        let rcount = self.b.select(rc, big, right);
        let mut v = x;
        if round {
            // Add half of the unit shifted out (a count of 0 adds none).
            let r1 = self.b.sub(rcount, one);
            let half = self.b.shl(one, r1);
            let is0 = self.b.icmp(ICmpPred::Eq, rcount, zero);
            let half = self.b.select(is0, zero, half);
            v = self.b.add(v, half);
        }
        let shifted_right = if signed { self.b.ashr(v, rcount) } else { self.b.lshr(v, rcount) };
        // A right count of 64 or more: everything shifted out.
        let right_val = {
            let all_out = if signed {
                let s = self.b.ashr(x, big);
                if round { zero } else { s }
            } else {
                zero
            };
            let rc2 = self.b.icmp(ICmpPred::Ugt, right, big);
            self.b.select(rc2, all_out, shifted_right)
        };
        // Left.
        let lc = self.b.icmp(ICmpPred::Ugt, n, big);
        let lcount = self.b.select(lc, big, n);
        let shl = self.b.shl(x, lcount);
        let left_val = if sat {
            // Saturated when shifting back does not give `x` again.
            let back = if signed { self.b.ashr(shl, lcount) } else { self.b.lshr(shl, lcount) };
            let same = self.b.icmp(ICmpPred::Eq, back, x);
            let in_range = self.b.icmp(ICmpPred::Ule, n, big);
            let fits = self.b.and(same, in_range);
            let (lo, hi) = if signed { (-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1) } else { (0, if bits == 64 { -1 } else { (1i64 << bits) - 1 }) };
            let (lo, hi) = (self.b.const_int(i64t, lo), self.b.const_int(i64t, hi));
            let negx = self.b.icmp(ICmpPred::Slt, x, zero);
            let sat_val = if signed { self.b.select(negx, lo, hi) } else { hi };
            let nonzero = self.b.icmp(ICmpPred::Ne, x, zero);
            let t1 = self.cint(1, 1);
            let ov = self.b.xor(fits, t1);
            let ov = self.b.and(ov, nonzero);
            let clamped = self.b.select(ov, sat_val, shl);
            // And the result clamped into range.
            let c1 = self.b.icmp(ICmpPred::Slt, clamped, lo);
            let c = self.b.select(c1, lo, clamped);
            let c2 = self.b.icmp(ICmpPred::Sgt, c, hi);
            self.b.select(c2, hi, c)
        } else {
            let lz = self.b.icmp(ICmpPred::Ugt, n, big);
            self.b.select(lz, zero, shl)
        };
        self.b.select(neg, right_val, left_val)
    }

    /// A scratch slot of `n` bytes.
    fn scratch_bytes(&mut self, n: u64, elem: Ty) -> R<Value> {
        let ety = self.int_t(8);
        let s = Shape { lanes: 1, elem, ety, esize: n };
        self.scratch_lane(&s)
    }

    /// An `f32` or `f64` from a lane's bits.
    fn float_bits(&mut self, v: Value, fty: TypeId) -> Value {
        self.b.bitcast(v, fty)
    }

    /// The AArch64 `FRECPE` of one single, by the architecture's estimate
    /// (for the normal inputs; zero, infinity and not-a-number as they
    /// are).
    fn recip_estimate(&mut self, x: Value) -> R<Value> {
        let i32t = self.int_t(32);
        let i64t = self.int_t(64);
        let f32t = self.b.type_of(x);
        let bits = self.b.bitcast(x, i32t);
        let c = |fx: &mut Self, v: i64| fx.b.const_int(i32t, v);
        let sign = {
            let m = c(self, 0x8000_0000u32 as i32 as i64);
            self.b.and(bits, m)
        };
        let (e8, f23) = {
            let sh = c(self, 23);
            let e = self.b.lshr(bits, sh);
            let m = c(self, 0xff);
            let e = self.b.and(e, m);
            let m2 = c(self, 0x7f_ffff);
            (e, self.b.and(bits, m2))
        };
        // scaled = 1 : fraction<22:15> (a 9-bit number).
        let sh15 = c(self, 15);
        let top = self.b.lshr(f23, sh15);
        let m8 = c(self, 0xff);
        let top = self.b.and(top, m8);
        let hi = c(self, 0x100);
        let scaled = self.b.or(top, hi);
        // estimate = (((2^19 / (scaled * 2 + 1)) + 1) / 2).
        let two = c(self, 2);
        let one = c(self, 1);
        let a = self.b.mul(scaled, two);
        let a = self.b.add(a, one);
        let num = c(self, 1 << 19);
        let q = self.b.binary(BinOp::UDiv, num, a);
        let r = self.b.add(q, one);
        let r = self.b.binary(BinOp::UDiv, r, two);
        let frac = {
            let m = c(self, 0xff);
            let r8 = self.b.and(r, m);
            let sh = c(self, 15);
            self.b.shl(r8, sh)
        };
        let k253 = c(self, 253);
        let rexp = self.b.sub(k253, e8);
        // A result exponent of 0 or below is a denormal, or too small.
        let zero = c(self, 0);
        let rexp_le0 = self.b.icmp(ICmpPred::Sle, rexp, zero);
        let denorm_frac = {
            let is0 = self.b.icmp(ICmpPred::Eq, rexp, zero);
            let h = c(self, 0x40_0000);
            let one_frac = {
                let s1 = self.b.lshr(frac, one);
                self.b.or(h, s1)
            };
            let q = c(self, 0x20_0000);
            let two_frac = {
                let s2 = self.b.lshr(frac, two);
                self.b.or(q, s2)
            };
            self.b.select(is0, one_frac, two_frac)
        };
        let frac = self.b.select(rexp_le0, denorm_frac, frac);
        let rexp = self.b.select(rexp_le0, zero, rexp);
        let sh23 = c(self, 23);
        let e = self.b.shl(rexp, sh23);
        let res = self.b.or(e, frac);
        let res = self.b.or(res, sign);
        // Specials: zero → infinity, infinity → zero, not-a-number → quiet.
        let f255 = c(self, 255);
        let is_special = self.b.icmp(ICmpPred::Eq, e8, f255);
        let is_zero_or_denorm = self.b.icmp(ICmpPred::Eq, e8, zero);
        let inf = {
            let m = c(self, 0x7f80_0000);
            self.b.or(m, sign)
        };
        let nan_q = {
            let q = c(self, 0x40_0000);
            self.b.or(bits, q)
        };
        let is_nan = {
            let nz = self.b.icmp(ICmpPred::Ne, f23, zero);
            self.b.and(is_special, nz)
        };
        let zero_signed = sign;
        let r1 = self.b.select(is_special, zero_signed, res);
        let r2 = self.b.select(is_zero_or_denorm, inf, r1);
        let r3 = self.b.select(is_nan, nan_q, r2);
        let _ = i64t;
        Ok(self.b.bitcast(r3, f32t))
    }

    /// `FRSQRTE` of one single, by the architecture's estimate.
    fn rsqrt_estimate(&mut self, x: Value) -> R<Value> {
        let i32t = self.int_t(32);
        let i64t = self.int_t(64);
        let f32t = self.b.type_of(x);
        let bits = self.b.bitcast(x, i32t);
        let c = |fx: &mut Self, v: i64| fx.b.const_int(i32t, v);
        let c64 = |fx: &mut Self, v: i64| fx.b.const_int(i64t, v);
        let sh23 = c(self, 23);
        let e8 = {
            let e = self.b.lshr(bits, sh23);
            let m = c(self, 0xff);
            self.b.and(e, m)
        };
        let f23 = {
            let m = c(self, 0x7f_ffff);
            self.b.and(bits, m)
        };
        let sign_bit = {
            let sh = c(self, 31);
            self.b.lshr(bits, sh)
        };
        let (zero, one, two) = (c(self, 0), c(self, 1), c(self, 2));
        // scaled: even exponent: 1:fraction<22:15>; odd: 01:fraction<22:16>.
        let odd = {
            let b0 = self.b.and(e8, one);
            self.b.icmp(ICmpPred::Ne, b0, zero)
        };
        let scaled_even = {
            let sh = c(self, 15);
            let t = self.b.lshr(f23, sh);
            let m = c(self, 0xff);
            let t = self.b.and(t, m);
            let h = c(self, 0x100);
            self.b.or(t, h)
        };
        let scaled_odd = {
            let sh = c(self, 16);
            let t = self.b.lshr(f23, sh);
            let m = c(self, 0x7f);
            let t = self.b.and(t, m);
            let h = c(self, 0x80);
            self.b.or(t, h)
        };
        let scaled = self.b.select(odd, scaled_odd, scaled_even);
        // RecipSqrtEstimate.
        let lt256 = {
            let k = c(self, 256);
            self.b.icmp(ICmpPred::Ult, scaled, k)
        };
        let a_lo = {
            let t = self.b.mul(scaled, two);
            self.b.add(t, one)
        };
        let a_hi = {
            let t = self.b.lshr(scaled, one);
            let t = self.b.shl(t, one);
            let t = self.b.add(t, one);
            self.b.mul(t, two)
        };
        let a = self.b.select(lt256, a_lo, a_hi);
        let a64 = self.b.zext(a, i64t);
        // The smallest `b' = b + 1` with a * b'^2 >= 2^28, found from a
        // square root and nudged.
        let limit = c64(self, 1 << 28);
        let f64t = self.b.module().types.double();
        let af = self.b.cast(CastOp::UIToFP, a64, f64t);
        let lf = self.b.cast(CastOp::UIToFP, limit, f64t);
        let q = self.b.binary(BinOp::FDiv, lf, af);
        let sq = self.simd_call("sqrt", f64t, &[q], &[])?;
        let guess = self.b.cast(CastOp::FPToSI, sq, i64t);
        let one64 = c64(self, 1);
        let mut bp = self.b.sub(guess, one64);
        for _ in 0..4 {
            // If a * bp^2 < 2^28 then bp + 1.
            let sqr = self.b.mul(bp, bp);
            let p = self.b.mul(a64, sqr);
            let below = self.b.icmp(ICmpPred::Ult, p, limit);
            let next = self.b.add(bp, one64);
            bp = self.b.select(below, next, bp);
        }
        let r64 = {
            let t = self.b.add(bp, one64);
            let two64 = c64(self, 2);
            // (b + 1) DIV 2 where b = bp - 1.
            let _ = t;
            self.b.binary(BinOp::UDiv, bp, two64)
        };
        let r = self.b.trunc(r64, i32t);
        let frac = {
            let m = c(self, 0xff);
            let r8 = self.b.and(r, m);
            let sh = c(self, 15);
            self.b.shl(r8, sh)
        };
        let rexp = {
            let k = c(self, 380);
            let t = self.b.sub(k, e8);
            self.b.binary(BinOp::UDiv, t, two)
        };
        let res = {
            let e = self.b.shl(rexp, sh23);
            self.b.or(e, frac)
        };
        // Specials.
        let f255 = c(self, 255);
        let is_special = self.b.icmp(ICmpPred::Eq, e8, f255);
        let is_zero = self.b.icmp(ICmpPred::Eq, e8, zero);
        let neg = self.b.icmp(ICmpPred::Ne, sign_bit, zero);
        let inf = {
            let m = c(self, 0x7f80_0000);
            let k31 = c(self, 31);
            let s = self.b.shl(sign_bit, k31);
            self.b.or(m, s)
        };
        let default_nan = c(self, 0x7fc0_0000);
        let nz = self.b.icmp(ICmpPred::Ne, f23, zero);
        let is_nan = self.b.and(is_special, nz);
        let nan_q = {
            let q = c(self, 0x40_0000);
            self.b.or(bits, q)
        };
        let r1 = self.b.select(is_special, zero, res);
        let r2 = self.b.select(neg, default_nan, r1);
        let r3 = self.b.select(is_zero, inf, r2);
        let r4 = self.b.select(is_nan, nan_q, r3);
        Ok(self.b.bitcast(r4, f32t))
    }

    /// One lane of `fmax`/`fmin`/`fmaxnm`/`fminnm`.
    fn arm_minmax(&mut self, x: Value, y: Value, max: bool, num: bool, s: &Shape) -> R<Value> {
        let it = self.int_t(s.esize as u32 * 8);
        let (xb, yb) = (self.b.bitcast(x, it), self.b.bitcast(y, it));
        let (xn, yn) = (self.b.fcmp(FCmpPred::Uno, x, x), self.b.fcmp(FCmpPred::Uno, y, y));
        let gt = self.b.fcmp(if max { FCmpPred::Ogt } else { FCmpPred::Olt }, x, y);
        let eq = self.b.fcmp(FCmpPred::Oeq, x, y);
        // Equal: the bits agree, except zeros of both signs: `max` takes
        // the positive, `min` the negative.
        let eqv = if max { self.b.and(xb, yb) } else { self.b.or(xb, yb) };
        let picked = self.b.select(gt, xb, yb);
        let r = self.b.select(eq, eqv, picked);
        let r = self.b.bitcast(r, s.ety);
        // Not a number: propagated, or (for the `nm` forms) the other one.
        let (qx, qy) = {
            let q = self.b.const_int(it, 1i64 << (s.esize * 8 - if s.esize == 4 { 10 } else { 13 }));
            let (xq, yq) = (self.b.or(xb, q), self.b.or(yb, q));
            (self.b.bitcast(xq, s.ety), self.b.bitcast(yq, s.ety))
        };
        Ok(if num {
            let r = self.b.select(yn, x, r);
            self.b.select(xn, y, r)
        } else {
            let r = self.b.select(yn, qy, r);
            self.b.select(xn, qx, r)
        })
    }

    /// The target intrinsics of AArch64 and the generic vector ones.
    pub fn target_arm(&mut self, name: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let scalar = |v: Value| Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(v) })));
        let (family, rest) = if let Some(r) = name.strip_prefix("llvm.aarch64.neon.") {
            ("neon", r)
        } else if let Some(r) = name.strip_prefix("llvm.aarch64.crypto.") {
            ("crypto", r)
        } else if let Some(r) = name.strip_prefix("llvm.aarch64.") {
            ("a64", r)
        } else if let Some(r) = name.strip_prefix("llvm.") {
            ("generic", r)
        } else {
            return Ok(None);
        };
        let mut op_parts = Vec::new();
        for seg in rest.split('.') {
            if is_type_token(seg) {
                break;
            }
            op_parts.push(seg);
        }
        let op = op_parts.join(".");
        let op = op.as_str();
        match family {
            "a64" => {
                // CRC32 and CRC32C of a byte, half, word or double word.
                let castag = op.starts_with("crc32c");
                let kind = op.trim_start_matches("crc32c").trim_start_matches("crc32");
                if !op.starts_with("crc32") {
                    return self.arm_neon_more(op, args, output);
                }
                let bits = match kind {
                    "b" => 8,
                    "h" => 16,
                    "w" => 32,
                    "x" => 64,
                    _ => return Ok(None),
                };
                let poly: i64 = if castag { 0x82F6_3B78 } else { 0xEDB8_8320u32 as i64 };
                let reg = if bits == 64 { 64 } else { 32 };
                let rt = self.int_t(reg);
                let (crc, data) = (self.imm(args[0])?, self.imm(args[1])?);
                let crc = self.int_to(crc, rt, false);
                let data = self.int_to(data, rt, false);
                let data = if bits < reg {
                    let m = self.b.const_int(rt, (1i64 << bits) - 1);
                    self.b.and(data, m)
                } else {
                    data
                };
                let mut x = self.b.xor(crc, data);
                let (one, zero) = (self.b.const_int(rt, 1), self.b.const_int(rt, 0));
                let poly = self.b.const_int(rt, poly);
                for _ in 0..bits {
                    let lsb = self.b.and(x, one);
                    let mask = self.b.sub(zero, lsb);
                    let sh = self.b.lshr(x, one);
                    let term = self.b.and(poly, mask);
                    x = self.b.xor(sh, term);
                }
                let it = self.int_t(32);
                let x = if reg == 64 { self.b.trunc(x, it) } else { x };
                scalar(x)
            }
            "crypto" => self.arm_crypto(op, args, output),
            "generic" => self.llvm_vector_generic(op, args, output),
            _ => self.arm_neon(op, args, output),
        }
    }

    /// The generic LLVM intrinsics on vectors (`roundeven`, `fptosi.sat`...).
    fn llvm_vector_generic(&mut self, op: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        // Only vectors: an intrinsic of scalars is declared as it is.
        if !self.is_vector(output) {
            return Ok(None);
        }
        let name = match op {
            "sqrt" => "fsqrt",
            "roundeven" => "round_ties_even",
            "minnum" => "minimum_number_nsz",
            "maxnum" => "maximum_number_nsz",
            "sadd.sat" | "uadd.sat" => "saturating_add",
            "ssub.sat" | "usub.sat" => "saturating_sub",
            "fshl" => "funnel_shl",
            "fshr" => "funnel_shr",
            "fabs" | "floor" | "ceil" | "trunc" | "round" | "fma" | "ctpop" | "ctlz" | "cttz" | "bswap" | "bitreverse" => op,
            "fptosi.sat" | "fptoui.sat" => {
                let signed = op == "fptosi.sat";
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let bits = so.esize as u32 * 8;
                for i in 0..so.lanes {
                    let x = self.lane_at(a, i, &sa);
                    let r = self.float_to_int_sat(x, bits, signed)?;
                    self.set_lane(r, out.addr, i, &so);
                }
                return Ok(Some(Pv::Place(out)));
            }
            _ => return Ok(None),
        };
        let s = self.simd_shape(output)?;
        let k = self.lane_kind(s.elem);
        let k = if op.starts_with('u') && op.ends_with(".sat") { Kind::Unsigned } else { k };
        let mut bases = Vec::new();
        for &a in args {
            if self.is_vector(a.ty) {
                bases.push(self.mem(a)?);
            }
        }
        let out = self.temp(output)?;
        for i in 0..s.lanes {
            let v: Vec<Value> = bases.iter().map(|&b| self.lane_at(b, i, &s)).collect();
            let r = self.lane_op(name, &s, k, &v)?;
            self.set_lane(r, out.addr, i, &s);
        }
        Ok(Some(Pv::Place(out)))
    }

    /// Whether `t` is a `repr(simd)` vector.
    fn is_vector(&mut self, t: Ty) -> bool {
        matches!(self.cx.tcx.kind(t), crate::ty::TyKind::Adt(..)) && self.simd_shape(t).is_ok()
    }

    /// A float converted to a `bits`-bit integer, saturating (a not-a-number
    /// is zero).
    fn float_to_int_sat(&mut self, x: Value, bits: u32, signed: bool) -> R<Value> {
        let fty = self.b.type_of(x);
        let it = self.int_t(bits);
        let (lo, hi): (f64, f64) = if signed { (-(2f64.powi(bits as i32 - 1)), 2f64.powi(bits as i32 - 1)) } else { (0.0, 2f64.powi(bits as i32)) };
        let (lof, hif) = (self.b.const_float(fty, lo), self.b.const_float(fty, hi));
        let conv = self.b.cast(if signed { CastOp::FPToSI } else { CastOp::FPToUI }, x, it);
        let (min, max) = if signed {
            (self.b.const_int(it, if bits == 64 { i64::MIN } else { -(1i64 << (bits - 1)) }), self.b.const_int(it, if bits == 64 { i64::MAX } else { (1i64 << (bits - 1)) - 1 }))
        } else {
            (self.b.const_int(it, 0), self.b.const_int(it, if bits == 64 { -1 } else { (1i64 << bits) - 1 }))
        };
        let below = self.b.fcmp(FCmpPred::Ole, x, lof);
        let above = self.b.fcmp(FCmpPred::Oge, x, hif);
        let nan = self.b.fcmp(FCmpPred::Uno, x, x);
        let r = self.b.select(below, min, conv);
        let r = self.b.select(above, max, r);
        let zero = self.b.const_int(it, 0);
        Ok(self.b.select(nan, zero, r))
    }

    fn arm_crypto(&mut self, op: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        match op {
            // One AES round without mixing: add the key, substitute and shift.
            "aese" | "aesd" | "aesmc" | "aesimc" => {
                let inverse = op == "aesd" || op == "aesimc";
                let (s, k) = (self.mem(args[0])?, if args.len() > 1 { Some(self.mem(args[1])?) } else { None });
                let out = self.temp(output)?;
                let bytes = self.load_bytes(s);
                let kb = k.map(|k| self.load_bytes(k));
                let state: Vec<Value> = match &kb {
                    Some(kb) => (0..16).map(|i| self.b.xor(bytes[i], kb[i])).collect(),
                    None => bytes,
                };
                if op == "aese" || op == "aesd" {
                    let table = if inverse { self.byte_table("epitome.aes.isbox", &inverse_sbox()) } else { self.byte_table("epitome.aes.sbox", &sbox()) };
                    for i in 0..16usize {
                        let (r, c) = (i % 4, i / 4);
                        let src = if inverse { r + 4 * ((c + 4 - r) % 4) } else { r + 4 * ((c + r) % 4) };
                        let v = self.table_lookup(table, state[src]);
                        let at = self.offset(out.addr, i as u64);
                        self.store_imm(v, at, 1);
                    }
                } else {
                    let coef: [[u8; 4]; 4] = if inverse { [[14, 11, 13, 9], [9, 14, 11, 13], [13, 9, 14, 11], [11, 13, 9, 14]] } else { [[2, 3, 1, 1], [1, 2, 3, 1], [1, 1, 2, 3], [3, 1, 1, 2]] };
                    for c in 0..4 {
                        let a = [state[4 * c], state[4 * c + 1], state[4 * c + 2], state[4 * c + 3]];
                        for (r, row) in coef.iter().enumerate() {
                            let mut acc: Option<Value> = None;
                            for kk in 0..4 {
                                let p = self.gf_const_mul(a[kk], row[kk]);
                                acc = Some(match acc {
                                    None => p,
                                    Some(x) => self.b.xor(x, p),
                                });
                            }
                            let at = self.offset(out.addr, (4 * c + r) as u64);
                            self.store_imm(acc.unwrap(), at, 1);
                        }
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            _ => self.arm_sha(op, args, output),
        }
    }

    /// `x` rotated left by a constant.
    pub(super) fn rol32(&mut self, x: Value, n: i64) -> Value {
        let t = self.int_t(32);
        let (l, r) = (self.b.const_int(t, n), self.b.const_int(t, 32 - n));
        let (a, b) = (self.b.shl(x, l), self.b.lshr(x, r));
        self.b.or(a, b)
    }

    pub(super) fn ror32(&mut self, x: Value, n: i64) -> Value {
        self.rol32(x, 32 - n)
    }

    fn arm_sha(&mut self, op: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let i32t = self.int_t(32);
        let load4 = |fx: &mut Self, o: Operand| -> R<[Value; 4]> {
            let b = fx.mem(o)?;
            let mut v = [b; 4];
            for (i, slot) in v.iter_mut().enumerate() {
                let at = fx.offset(b, i as u64 * 4);
                *slot = fx.load_imm(i32t, at, 4);
            }
            Ok(v)
        };
        let store4 = |fx: &mut Self, v: [Value; 4]| -> R<Pv> {
            let out = fx.temp(output)?;
            for (i, x) in v.iter().enumerate() {
                let at = fx.offset(out.addr, i as u64 * 4);
                fx.store_imm(*x, at, 4);
            }
            Ok(Pv::Place(out))
        };
        match op {
            "sha1h" => {
                let x = self.imm(args[0])?;
                let r = self.rol32(x, 30);
                Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(r) })))
            }
            "sha1c" | "sha1p" | "sha1m" => {
                let [mut a, mut b, mut c, mut d] = load4(self, args[0])?;
                let mut e = self.imm(args[1])?;
                let wk = load4(self, args[2])?;
                for i in 0..4 {
                    // The mixing function of this round.
                    let f = match op {
                        "sha1c" => {
                            // (b & c) | (!b & d)
                            let ones = self.b.const_int(i32t, -1);
                            let (bc, nb) = (self.b.and(b, c), self.b.xor(b, ones));
                            let nbd = self.b.and(nb, d);
                            self.b.or(bc, nbd)
                        }
                        "sha1p" => {
                            let t = self.b.xor(b, c);
                            self.b.xor(t, d)
                        }
                        _ => {
                            let (bc, bd, cd) = (self.b.and(b, c), self.b.and(b, d), self.b.and(c, d));
                            let t = self.b.or(bc, bd);
                            self.b.or(t, cd)
                        }
                    };
                    let ra = self.rol32(a, 5);
                    let t = self.b.add(f, ra);
                    let t = self.b.add(t, e);
                    let t = self.b.add(t, wk[i]);
                    e = d;
                    d = c;
                    c = self.rol32(b, 30);
                    b = a;
                    a = t;
                }
                let _ = e;
                Ok(Some(store4(self, [a, b, c, d])?))
            }
            "sha1su0" => {
                let (x, y, z) = (load4(self, args[0])?, load4(self, args[1])?, load4(self, args[2])?);
                // (x2, x3, y0, y1) ^ x ^ z, lane by lane.
                let t = [x[2], x[3], y[0], y[1]];
                let r: Vec<Value> = (0..4).map(|i| {
                    let v = self.b.xor(t[i], x[i]);
                    self.b.xor(v, z[i])
                }).collect();
                Ok(Some(store4(self, [r[0], r[1], r[2], r[3]])?))
            }
            "sha1su1" => {
                let (x, y) = (load4(self, args[0])?, load4(self, args[1])?);
                let w0 = self.b.xor(x[0], y[1]);
                let w0 = self.rol32(w0, 1);
                let w1 = self.b.xor(x[1], y[2]);
                let w1 = self.rol32(w1, 1);
                let w2 = self.b.xor(x[2], y[3]);
                let w2 = self.rol32(w2, 1);
                let t = self.b.xor(x[3], w0);
                let w3 = self.rol32(t, 1);
                Ok(Some(store4(self, [w0, w1, w2, w3])?))
            }
            "sha256su0" => {
                let (x, y) = (load4(self, args[0])?, load4(self, args[1])?);
                let t = [x[1], x[2], x[3], y[0]];
                let mut r = [x[0]; 4];
                for i in 0..4 {
                    let (a, b) = (self.ror32(t[i], 7), self.ror32(t[i], 18));
                    let sh = self.b.const_int(i32t, 3);
                    let c = self.b.lshr(t[i], sh);
                    let s0 = self.b.xor(a, b);
                    let s0 = self.b.xor(s0, c);
                    r[i] = self.b.add(x[i], s0);
                }
                Ok(Some(store4(self, r)?))
            }
            "sha256su1" => {
                let (x, y, z) = (load4(self, args[0])?, load4(self, args[1])?, load4(self, args[2])?);
                let mut r = [x[0]; 4];
                let t = [y[1], y[2], y[3], z[0]];
                let mut w = [z[2], z[3], x[0], x[0]];
                for i in 0..4 {
                    let (a, b) = (self.ror32(w[i], 17), self.ror32(w[i], 19));
                    let sh = self.b.const_int(i32t, 10);
                    let c = self.b.lshr(w[i], sh);
                    let s1 = self.b.xor(a, b);
                    let s1 = self.b.xor(s1, c);
                    let sum = self.b.add(x[i], t[i]);
                    r[i] = self.b.add(sum, s1);
                    if i == 0 {
                        w[2] = r[0];
                    }
                    if i == 1 {
                        w[3] = r[1];
                    }
                }
                Ok(Some(store4(self, r)?))
            }
            "sha256h" | "sha256h2" => {
                let (x, y, wk) = (load4(self, args[0])?, load4(self, args[1])?, load4(self, args[2])?);
                // The state: a..d in `x`, e..h in `y`.
                let (mut a, mut b, mut c, mut d) = (x[0], x[1], x[2], x[3]);
                let (mut e, mut f, mut g, mut h) = (y[0], y[1], y[2], y[3]);
                for i in 0..4 {
                    // Sigma1(e) + Ch(e, f, g) + h + wk
                    let (r6, r11, r25) = (self.ror32(e, 6), self.ror32(e, 11), self.ror32(e, 25));
                    let s1 = self.b.xor(r6, r11);
                    let s1 = self.b.xor(s1, r25);
                    let ef = self.b.and(e, f);
                    let ones = self.b.const_int(i32t, -1);
                    let ne = self.b.xor(e, ones);
                    let neg = self.b.and(ne, g);
                    let ch = self.b.xor(ef, neg);
                    let t1 = self.b.add(s1, ch);
                    let t1 = self.b.add(t1, h);
                    let t1 = self.b.add(t1, wk[i]);
                    // Sigma0(a) + Maj(a, b, c)
                    let (r2, r13, r22) = (self.ror32(a, 2), self.ror32(a, 13), self.ror32(a, 22));
                    let s0 = self.b.xor(r2, r13);
                    let s0 = self.b.xor(s0, r22);
                    let (ab, ac, bc) = (self.b.and(a, b), self.b.and(a, c), self.b.and(b, c));
                    let maj = self.b.xor(ab, ac);
                    let maj = self.b.xor(maj, bc);
                    let t2 = self.b.add(s0, maj);
                    h = g;
                    g = f;
                    f = e;
                    e = self.b.add(d, t1);
                    d = c;
                    c = b;
                    b = a;
                    a = self.b.add(t1, t2);
                }
                Ok(Some(if op == "sha256h" { store4(self, [a, b, c, d])? } else { store4(self, [e, f, g, h])? }))
            }
            _ => self.arm_neon_more(op, args, output),
        }
    }

    /// The NEON operations.
    fn arm_neon(&mut self, op: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let scalar = |v: Value| Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(v) })));
        let signed_op = |op: &str| !(op.starts_with('u') || op.starts_with("sqxtun") || op.starts_with("sqshrun") || op.starts_with("sqrshrun"));
        match op {
            // Pairs added (or compared): the pairs of `a`, then of `b`.
            "addp" | "faddp" | "smaxp" | "umaxp" | "sminp" | "uminp" | "fmaxp" | "fminp" | "fmaxnmp" | "fminnmp" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let k = self.lane_kind(s.elem);
                for i in 0..s.lanes {
                    let (src, j) = if i < s.lanes / 2 { (a, 2 * i) } else { (b, 2 * (i - s.lanes / 2)) };
                    let (x, y) = (self.lane_at(src, j, &s), self.lane_at(src, j + 1, &s));
                    let r = match op {
                        "addp" => self.b.add(x, y),
                        "faddp" => self.b.binary(BinOp::FAdd, x, y),
                        "smaxp" | "umaxp" | "sminp" | "uminp" => {
                            let p = match (op.as_bytes()[0], op.contains("max")) {
                                (b's', true) => ICmpPred::Sgt,
                                (b's', false) => ICmpPred::Slt,
                                (_, true) => ICmpPred::Ugt,
                                _ => ICmpPred::Ult,
                            };
                            let c = self.b.icmp(p, x, y);
                            self.b.select(c, x, y)
                        }
                        _ => self.arm_minmax(x, y, op.contains("max"), op.contains("nm"), &s)?,
                    };
                    let _ = k;
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Reductions of a vector to one value.
            "uaddlv" | "saddlv" | "addv" | "faddv" | "smaxv" | "umaxv" | "sminv" | "uminv" | "fmaxv" | "fminv" | "fmaxnmv" | "fminnmv" => {
                let (a, s) = self.vec_arg(args[0])?;
                let signed = signed_op(op) && !op.starts_with("addv");
                let mut vals: Vec<Value> = (0..s.lanes).map(|i| self.lane_at(a, i, &s)).collect();
                let ot = self.layout(output)?;
                let _ = ot;
                let widen = op.ends_with("lv");
                if widen {
                    let rt = match self.repr(output)? {
                        Repr::Imm(t) => t,
                        _ => return Err("a reduction of an odd result".into()),
                    };
                    vals = vals.into_iter().map(|v| if signed { self.b.sext(v, rt) } else { self.b.zext(v, rt) }).collect();
                }
                // The architecture adds pairwise, as a tree.
                let mut level = vals;
                while level.len() > 1 {
                    let mut next = Vec::new();
                    for pair in level.chunks(2) {
                        let (x, y) = (pair[0], pair[1]);
                        let r = match op {
                            "uaddlv" | "saddlv" | "addv" => self.b.add(x, y),
                            "faddv" => self.b.binary(BinOp::FAdd, x, y),
                            "smaxv" | "umaxv" | "sminv" | "uminv" => {
                                let p = match (op.as_bytes()[0], op.contains("max")) {
                                    (b's', true) => ICmpPred::Sgt,
                                    (b's', false) => ICmpPred::Slt,
                                    (_, true) => ICmpPred::Ugt,
                                    _ => ICmpPred::Ult,
                                };
                                let c = self.b.icmp(p, x, y);
                                self.b.select(c, x, y)
                            }
                            _ => self.arm_minmax(x, y, op.contains("max"), op.contains("nm"), &s)?,
                        };
                        next.push(r);
                    }
                    level = next;
                }
                scalar(level[0])
            }
            // Widening multiplies.
            "smull" | "umull" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let signed = op == "smull";
                for i in 0..so.lanes {
                    let (x, y) = (self.lane_at(a, i, &sa), self.lane_at(b, i, &sa));
                    let (x, y) = if signed { (self.b.sext(x, so.ety), self.b.sext(y, so.ety)) } else { (self.b.zext(x, so.ety), self.b.zext(y, so.ety)) };
                    let r = self.b.mul(x, y);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Carry-less products of bytes (to halves) or of 64 bits (to 128).
            "pmull" | "pmull64" => {
                if op == "pmull64" {
                    let (x, y) = (self.imm(args[0])?, self.imm(args[1])?);
                    let i128t = self.int_t(128);
                    let x = self.b.zext(x, i128t);
                    let zero = self.b.const_int(i128t, 0);
                    let one = self.b.const_int(i128t, 1);
                    let mut acc = zero;
                    for j in 0..64i64 {
                        let sh = self.b.const_int(i128t, j);
                        let yz = self.b.zext(y, i128t);
                        let bit = self.b.lshr(yz, sh);
                        let bit = self.b.and(bit, one);
                        let mask = self.b.sub(zero, bit);
                        let term = self.b.shl(x, sh);
                        let term = self.b.and(term, mask);
                        acc = self.b.xor(acc, term);
                    }
                    return scalar(acc);
                }
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                for i in 0..so.lanes {
                    let (x, y) = (self.lane_at(a, i, &sa), self.lane_at(b, i, &sa));
                    let x = self.b.zext(x, so.ety);
                    let mut acc = self.b.const_int(so.ety, 0);
                    let (one, zero) = (self.b.const_int(so.ety, 1), self.b.const_int(so.ety, 0));
                    for j in 0..8i64 {
                        let yz = self.b.zext(y, so.ety);
                        let sh = self.b.const_int(so.ety, j);
                        let bit = self.b.lshr(yz, sh);
                        let bit = self.b.and(bit, one);
                        let mask = self.b.sub(zero, bit);
                        let term = self.b.shl(x, sh);
                        let term = self.b.and(term, mask);
                        acc = self.b.xor(acc, term);
                    }
                    self.set_lane(acc, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Doubling multiplies returning the high half, saturating.
            "sqdmulh" | "sqrdmulh" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let bits = s.esize as u32 * 8;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane64(a, i, &s, true), self.lane64(b, i, &s, true));
                    let p = self.b.mul(x, y);
                    let two = self.cint(64, 1);
                    let mut p = self.b.shl(p, two);
                    if op == "sqrdmulh" {
                        let r = self.cint(64, 1i64 << (bits - 1));
                        p = self.b.add(p, r);
                    }
                    let sh = self.cint(64, bits as i64);
                    let p = self.b.ashr(p, sh);
                    let r = self.narrow_sat(p, bits, true);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Shifts by a count in each lane.
            "srshl" | "urshl" | "sqshl" | "uqshl" | "sqrshl" | "uqrshl" | "sshl" | "ushl" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, sc) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let signed = op.starts_with('s');
                let round = op.contains('r');
                let sat = op.contains('q');
                let bits = s.esize as u32 * 8;
                for i in 0..s.lanes {
                    let x = self.lane64(a, i, &s, signed);
                    // The count is the low byte, as a signed number.
                    let n = self.lane_at(c, i, &sc);
                    let n8 = {
                        let t = self.int_t(8);
                        if self.b.type_of(n) == t { n } else { self.b.trunc(n, t) }
                    };
                    let n = self.to64(n8, true);
                    let r = self.var_shift(x, n, bits, signed, round, sat);
                    let r = if sat { self.narrow_sat(r, bits, signed) } else { self.b.trunc(r, s.ety) };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            "smax" | "umax" | "smin" | "umin" | "sabd" | "uabd" | "shadd" | "uhadd" | "srhadd" | "urhadd" | "shsub" | "uhsub" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let signed = op.starts_with('s');
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let r = match op {
                        "smax" | "umax" | "smin" | "umin" => {
                            let p = match (signed, op.contains("max")) {
                                (true, true) => ICmpPred::Sgt,
                                (true, false) => ICmpPred::Slt,
                                (false, true) => ICmpPred::Ugt,
                                _ => ICmpPred::Ult,
                            };
                            let c = self.b.icmp(p, x, y);
                            self.b.select(c, x, y)
                        }
                        "sabd" | "uabd" => {
                            let c = self.b.icmp(if signed { ICmpPred::Sgt } else { ICmpPred::Ugt }, x, y);
                            let (hi, lo) = (self.b.select(c, x, y), self.b.select(c, y, x));
                            self.b.sub(hi, lo)
                        }
                        _ => {
                            let (xw, yw) = (self.to64(x, signed), self.to64(y, signed));
                            let one = self.cint(64, 1);
                            let t = if op.contains("sub") { self.b.sub(xw, yw) } else { self.b.add(xw, yw) };
                            let t = if op.contains("rhadd") { self.b.add(t, one) } else { t };
                            let t = if signed || op.contains("sub") { self.b.ashr(t, one) } else { self.b.lshr(t, one) };
                            self.b.trunc(t, s.ety)
                        }
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            "fmax" | "fmin" | "fmaxnm" | "fminnm" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let r = self.arm_minmax(x, y, op.contains("max"), op.contains("nm"), &s)?;
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Saturating absolute value and negation.
            "sqabs" | "sqneg" => {
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                let bits = s.esize as u32 * 8;
                for i in 0..s.lanes {
                    let x = self.lane64(a, i, &s, true);
                    let z = self.cint(64, 0);
                    let neg = self.b.sub(z, x);
                    let v = if op == "sqneg" {
                        neg
                    } else {
                        let isneg = self.b.icmp(ICmpPred::Slt, x, z);
                        self.b.select(isneg, neg, x)
                    };
                    let r = self.narrow_sat(v, bits, true);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Narrowing with saturation.
            "sqxtn" | "uqxtn" | "sqxtun" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let in_signed = op != "uqxtn";
                let out_signed = op == "sqxtn";
                for i in 0..sa.lanes {
                    let x = self.lane64(a, i, &sa, in_signed);
                    let r = self.narrow_sat(x, so.esize as u32 * 8, out_signed);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Narrowing right shifts by an immediate.
            "rshrn" | "sqrshrn" | "uqrshrn" | "sqshrn" | "uqshrn" | "sqrshrun" | "sqshrun" => {
                let n = self.const_arg(args[1]).ok_or("a shift that is not constant")? as i64;
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let in_signed = !op.starts_with('u') && op != "rshrn" || op == "rshrn" && false;
                let in_signed = if op == "rshrn" { true } else { in_signed };
                let round = op.contains('r');
                let sat = op.starts_with("sq") || op.starts_with("uq");
                for i in 0..sa.lanes {
                    let x = self.lane64(a, i, &sa, in_signed);
                    let x = if round {
                        let h = self.cint(64, 1i64 << (n - 1));
                        self.b.add(x, h)
                    } else {
                        x
                    };
                    let sh = self.cint(64, n);
                    let x = if in_signed { self.b.ashr(x, sh) } else { self.b.lshr(x, sh) };
                    let r = if sat { self.narrow_sat(x, so.esize as u32 * 8, !op.contains("un") && !op.starts_with("uq")) } else { self.b.trunc(x, so.ety) };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // The high half of a sum or difference, narrowed.
            "addhn" | "raddhn" | "subhn" | "rsubhn" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let bits = sa.esize as i64 * 8;
                for i in 0..sa.lanes {
                    let (x, y) = (self.lane_at(a, i, &sa), self.lane_at(b, i, &sa));
                    let t = if op.contains("sub") { self.b.sub(x, y) } else { self.b.add(x, y) };
                    let t = if op.starts_with('r') {
                        let h = self.b.const_int(sa.ety, 1i64 << (bits / 2 - 1));
                        self.b.add(t, h)
                    } else {
                        t
                    };
                    let sh = self.b.const_int(sa.ety, bits / 2);
                    let t = self.b.lshr(t, sh);
                    let r = self.b.trunc(t, so.ety);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Shift left (or right) and insert, by an immediate.
            "vsli" | "vsri" => {
                let n = self.const_arg(args[2]).ok_or("a shift that is not constant")? as i64;
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let bits = s.esize as i64 * 8;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let sh = self.b.const_int(s.ety, n);
                    let all = self.b.const_int(s.ety, -1);
                    let r = if op == "vsli" {
                        let shifted = self.b.shl(y, sh);
                        let keep = {
                            let m = self.b.shl(all, sh);
                            self.b.xor(m, all)
                        };
                        let kept = self.b.and(x, keep);
                        self.b.or(shifted, kept)
                    } else {
                        let shifted = if n == bits { self.b.const_int(s.ety, 0) } else { self.b.lshr(y, sh) };
                        let mask = if n == bits { self.b.const_int(s.ety, 0) } else { self.b.lshr(all, sh) };
                        let nm = self.b.xor(mask, all);
                        let kept = self.b.and(x, nm);
                        self.b.or(shifted, kept)
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            "cls" => {
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                let bits = s.esize as i64 * 8;
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    // The leading bits equal to the sign, less one: clz of
                    // `x ^ (x >> 1)` less one... computed as clz(x ^ (x >>s 1)) - 1.
                    let one = self.b.const_int(s.ety, 1);
                    let sh = self.b.ashr(x, one);
                    let v = self.b.xor(x, sh);
                    let i1 = self.int_t(1);
                    let no = self.b.const_int(i1, 0);
                    let z = self.simd_call("ctlz", s.ety, &[v], &[no])?;
                    let _ = bits;
                    let r = self.b.sub(z, one);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Dot products of groups of four bytes, added to the accumulator.
            "sdot" | "udot" => {
                let (acc, sacc) = self.vec_arg(args[0])?;
                let (a, sa) = self.vec_arg(args[1])?;
                let (b, _) = self.vec_arg(args[2])?;
                let out = self.temp(output)?;
                let signed = op == "sdot";
                for i in 0..sacc.lanes {
                    let mut sum = self.lane_at(acc, i, &sacc);
                    for k in 0..4 {
                        let (x, y) = (self.lane_at(a, 4 * i + k, &sa), self.lane_at(b, 4 * i + k, &sa));
                        let (x, y) = if signed { (self.b.sext(x, sacc.ety), self.b.sext(y, sacc.ety)) } else { (self.b.zext(x, sacc.ety), self.b.zext(y, sacc.ety)) };
                        let p = self.b.mul(x, y);
                        sum = self.b.add(sum, p);
                    }
                    self.set_lane(sum, out.addr, i, &sacc);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Table lookups: bytes of the tables picked by the indexes.
            "tbl1" | "tbl2" | "tbl3" | "tbl4" | "tbx1" | "tbx2" | "tbx3" | "tbx4" => {
                let tbx = op.starts_with("tbx");
                let n = (op.as_bytes()[3] - b'0') as usize;
                let first = if tbx { 1 } else { 0 };
                let (idx, si) = self.vec_arg(args[first + n])?;
                let fallback = if tbx { Some(self.mem(args[0])?) } else { None };
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                // The tables side by side in a slot.
                let size = self.layout(args[first].ty)?.size;
                let slot = self.scratch_bytes(size * n as u64, args[first].ty)?;
                let i8t = self.int_t(8);
                for t in 0..n {
                    let base = self.mem(args[first + t])?;
                    for byte in 0..size {
                        let src = self.offset(base, byte);
                        let v = self.load_imm(i8t, src, 1);
                        let dst = self.offset(slot, t as u64 * size + byte);
                        self.store_imm(v, dst, 1);
                    }
                }
                let total = size * n as u64;
                for i in 0..so.lanes {
                    let ix = self.lane_at(idx, i, &si);
                    let limit = self.b.const_int(i8t, total as i64);
                    let inside = self.b.icmp(ICmpPred::Ult, ix, limit);
                    let at = self.lane_at_dyn(slot, ix, &so);
                    // (A slot that is read only when inside.)
                    let v = self.load_imm(i8t, at, 1);
                    let other = match fallback {
                        Some(f) => self.lane_at(f, i, &so),
                        None => self.b.const_int(i8t, 0),
                    };
                    let r = self.b.select(inside, v, other);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Floats to integers, rounded as the name says, saturating.
            "fcvtns" | "fcvtnu" | "fcvtms" | "fcvtmu" | "fcvtps" | "fcvtpu" | "fcvtas" | "fcvtau" | "fcvtzs" | "fcvtzu" => {
                let signed = op.ends_with('s');
                let (a, sa) = if self.is_vector(args[0].ty) { self.vec_arg(args[0])? } else { (Value::Const(epitome_ir::module::ConstId(0)), Shape { lanes: 1, elem: args[0].ty, ety: self.int_t(8), esize: 1 }) };
                let mode = &op[4..5];
                let one_lane = !self.is_vector(args[0].ty);
                let (lanes, so) = if one_lane { (1, None) } else { (sa.lanes, Some(self.simd_shape(output)?)) };
                let out = if one_lane { None } else { Some(self.temp(output)?) };
                let mut last = None;
                for i in 0..lanes {
                    let x = if one_lane { self.imm(args[0])? } else { self.lane_at(a, i, &sa) };
                    let fty = self.b.type_of(x);
                    let rounded = match mode {
                        "n" => self.simd_call("roundeven", fty, &[x], &[])?,
                        "m" => self.simd_call("floor", fty, &[x], &[])?,
                        "p" => self.simd_call("ceil", fty, &[x], &[])?,
                        "a" => self.simd_call("round", fty, &[x], &[])?,
                        _ => x,
                    };
                    let bits = match &so {
                        Some(s) => s.esize as u32 * 8,
                        None => self.layout(output)?.size as u32 * 8,
                    };
                    let r = self.float_to_int_sat(rounded, bits, signed)?;
                    match (&so, &out) {
                        (Some(s), Some(o)) => self.set_lane(r, o.addr, i, s),
                        _ => last = Some(r),
                    }
                }
                match out {
                    Some(o) => Ok(Some(Pv::Place(o))),
                    None => scalar(last.unwrap()),
                }
            }
            "frecpe" | "frsqrte" => {
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let r = if op == "frecpe" { self.recip_estimate(x)? } else { self.rsqrt_estimate(x)? };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // `2 - a * b` and `(3 - a * b) / 2`, with infinity times zero
            // giving the constant.
            "frecps" | "frsqrts" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let (c2, c3, half) = (self.b.const_float(s.ety, 2.0), self.b.const_float(s.ety, 3.0), self.b.const_float(s.ety, 0.5));
                    let p = self.b.binary(BinOp::FMul, x, y);
                    let r = if op == "frecps" {
                        self.b.binary(BinOp::FSub, c2, p)
                    } else {
                        let t = self.b.binary(BinOp::FSub, c3, p);
                        self.b.binary(BinOp::FMul, t, half)
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // `a * b`, but infinity times zero is 2.
            "fmulx" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let p = self.b.binary(BinOp::FMul, x, y);
                    // A not-a-number product from two non-NaNs is inf * 0.
                    let (xn, yn) = (self.b.fcmp(FCmpPred::Uno, x, x), self.b.fcmp(FCmpPred::Uno, y, y));
                    let pn = self.b.fcmp(FCmpPred::Uno, p, p);
                    let anyn = self.b.or(xn, yn);
                    let t = self.cint(1, 1);
                    let nan_in = self.b.xor(anyn, t);
                    let special = self.b.and(pn, nan_in);
                    let it = self.int_t(s.esize as u32 * 8);
                    let (xb, yb) = (self.b.bitcast(x, it), self.b.bitcast(y, it));
                    let sx = self.b.xor(xb, yb);
                    let top = self.b.const_int(it, 1i64 << (s.esize * 8 - 1));
                    let sign = self.b.and(sx, top);
                    let two = self.b.const_float(s.ety, 2.0);
                    let twob = self.b.bitcast(two, it);
                    let two_signed = self.b.or(twob, sign);
                    let two_signed = self.b.bitcast(two_signed, s.ety);
                    let r = self.b.select(special, two_signed, p);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            _ => self.arm_neon_more(op, args, output),
        }
    }
}

impl Fx<'_, '_, '_, '_> {
    /// The vectors a struct of vectors holds (the result of `ld2`...): their
    /// shape and how many there are.
    fn struct_of_vectors(&mut self, t: Ty) -> R<(Shape, u32)> {
        let tcx = self.cx.tcx;
        let crate::ty::TyKind::Adt(d, _) = tcx.kind(t) else { return Err("a struct of vectors was wanted".into()) };
        let n = tcx.adts.get(&d).and_then(|a| a.variants.first()).map_or(0, |v| v.fields.len());
        let f0 = self.field_ty(t, 0, 0)?;
        Ok((self.simd_shape(f0)?, n as u32))
    }

    /// The operations `arm_neon` leaves to this one: interleaved loads and
    /// stores, widening and pairwise adds, fixed point, complex numbers, the
    /// SHA-3 operations and the matrix multiplies.
    pub(super) fn arm_neon_more(&mut self, op: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let scalar = |v: Value| Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(v) })));
        match op {
            "dmb" | "dsb" | "isb" | "hint" => Ok(Some(Pv::Val(self.unit()))),
            // Structures loaded from memory, their members de-interleaved.
            "ld2" | "ld3" | "ld4" | "ld2r" | "ld3r" | "ld4r" | "ld2lane" | "ld3lane" | "ld4lane" => {
                let n = (op.as_bytes()[2] - b'0') as u64;
                let (s, count) = self.struct_of_vectors(output)?;
                let vsize = s.lanes as u64 * s.esize;
                let ptr = self.imm(args[args.len() - 1])?;
                let out = self.temp(output)?;
                let at = |fx: &mut Self, k: u64| fx.offset(out.addr, k * vsize);
                let lane = if op.ends_with("lane") { Some(self.const_arg(args[count as usize]).ok_or("a lane that is not constant")? as u32) } else { None };
                for k in 0..n {
                    let base = at(self, k);
                    if let Some(l) = lane {
                        // The vector given, with one lane loaded.
                        let src = self.mem(args[k as usize])?;
                        for i in 0..s.lanes {
                            let x = self.lane_at(src, i, &s);
                            self.set_lane(x, base, i, &s);
                        }
                        let p = self.offset(ptr, k * s.esize);
                        let v = self.load_imm(s.ety, p, s.esize);
                        self.set_lane(v, base, l, &s);
                    } else if op.ends_with('r') {
                        let p = self.offset(ptr, k * s.esize);
                        let v = self.load_imm(s.ety, p, s.esize);
                        for i in 0..s.lanes {
                            self.set_lane(v, base, i, &s);
                        }
                    } else {
                        for i in 0..s.lanes {
                            let p = self.offset(ptr, (i as u64 * n + k) * s.esize);
                            let v = self.load_imm(s.ety, p, s.esize);
                            self.set_lane(v, base, i, &s);
                        }
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // Structures stored to memory, interleaved (or one after another).
            "st2" | "st3" | "st4" | "st2lane" | "st3lane" | "st4lane" | "st1x2" | "st1x3" | "st1x4" => {
                let n = (op.as_bytes()[2] - if op.starts_with("st1x") { b'0' + 0 } else { b'0' }) as u64;
                let n = if op.starts_with("st1x") { (op.as_bytes()[4] - b'0') as u64 } else { n };
                let ptr = self.imm(args[args.len() - 1])?;
                let s = self.simd_shape(args[0].ty)?;
                let lane = if op.ends_with("lane") { Some(self.const_arg(args[n as usize]).ok_or("a lane that is not constant")? as u32) } else { None };
                for k in 0..n {
                    let src = self.mem(args[k as usize])?;
                    if let Some(l) = lane {
                        let v = self.lane_at(src, l, &s);
                        let p = self.offset(ptr, k * s.esize);
                        self.store_imm(v, p, s.esize);
                    } else if op.starts_with("st1x") {
                        for i in 0..s.lanes {
                            let v = self.lane_at(src, i, &s);
                            let p = self.offset(ptr, (k * s.lanes as u64 + i as u64) * s.esize);
                            self.store_imm(v, p, s.esize);
                        }
                    } else {
                        for i in 0..s.lanes {
                            let v = self.lane_at(src, i, &s);
                            let p = self.offset(ptr, (i as u64 * n + k) * s.esize);
                            self.store_imm(v, p, s.esize);
                        }
                    }
                }
                Ok(Some(Pv::Val(self.unit())))
            }
            // Pairs added, to lanes twice as wide.
            "saddlp" | "uaddlp" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let signed = op == "saddlp";
                for i in 0..so.lanes {
                    let (x, y) = (self.lane_at(a, 2 * i, &sa), self.lane_at(a, 2 * i + 1, &sa));
                    let (x, y) = if signed { (self.b.sext(x, so.ety), self.b.sext(y, so.ety)) } else { (self.b.zext(x, so.ety), self.b.zext(y, so.ety)) };
                    let r = self.b.add(x, y);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            "abs" | "fabd" | "pmul" | "famax" | "famin" => {
                let (a, s) = self.vec_arg(args[0])?;
                let b = if args.len() > 1 { Some(self.vec_arg(args[1])?.0) } else { None };
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let r = match op {
                        "abs" => {
                            let z = self.b.const_int(s.ety, 0);
                            let neg = self.b.sub(z, x);
                            let c = self.b.icmp(ICmpPred::Slt, x, z);
                            self.b.select(c, neg, x)
                        }
                        "fabd" => {
                            let y = self.lane_at(b.unwrap(), i, &s);
                            let d = self.b.binary(BinOp::FSub, x, y);
                            self.simd_call("fabs", s.ety, &[d], &[])?
                        }
                        "famax" | "famin" => {
                            let y = self.lane_at(b.unwrap(), i, &s);
                            let (ax, ay) = (self.simd_call("fabs", s.ety, &[x], &[])?, self.simd_call("fabs", s.ety, &[y], &[])?);
                            self.arm_minmax(ax, ay, op == "famax", false, &s)?
                        }
                        _ => {
                            let y = self.lane_at(b.unwrap(), i, &s);
                            let mut acc = self.b.const_int(s.ety, 0);
                            let (one, zero) = (self.b.const_int(s.ety, 1), self.b.const_int(s.ety, 0));
                            for j in 0..(s.esize as i64 * 8) {
                                let sh = self.b.const_int(s.ety, j);
                                let bit = self.b.lshr(y, sh);
                                let bit = self.b.and(bit, one);
                                let mask = self.b.sub(zero, bit);
                                let term = self.b.shl(x, sh);
                                let term = self.b.and(term, mask);
                                acc = self.b.xor(acc, term);
                            }
                            acc
                        }
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Absolute comparisons: a mask of the lanes where |a| >= |b|.
            "facge" | "facgt" => {
                let ge = op == "facge";
                let cmp = |fx: &mut Self, x: Value, y: Value| -> R<Value> {
                    let fty = fx.b.type_of(x);
                    let (ax, ay) = (fx.simd_call("fabs", fty, &[x], &[])?, fx.simd_call("fabs", fty, &[y], &[])?);
                    Ok(fx.b.fcmp(if ge { FCmpPred::Oge } else { FCmpPred::Ogt }, ax, ay))
                };
                if self.is_vector(output) {
                    let (a, sa) = self.vec_arg(args[0])?;
                    let (b, _) = self.vec_arg(args[1])?;
                    let so = self.simd_shape(output)?;
                    let out = self.temp(output)?;
                    for i in 0..sa.lanes {
                        let (x, y) = (self.lane_at(a, i, &sa), self.lane_at(b, i, &sa));
                        let c = cmp(self, x, y)?;
                        let m = self.mask_bits(c, &so);
                        self.set_lane(m, out.addr, i, &so);
                    }
                    Ok(Some(Pv::Place(out)))
                } else {
                    let (x, y) = (self.imm(args[0])?, self.imm(args[1])?);
                    let c = cmp(self, x, y)?;
                    let width = self.layout(output)?.size as u32 * 8;
                    let t = self.int_t(width);
                    scalar(self.b.sext(c, t))
                }
            }
            // Saturating add and subtract, of vectors or of scalars.
            "sqadd" | "sqsub" | "uqadd" | "uqsub" | "suqadd" | "usqadd" => {
                let signed = op.starts_with("sq") || op == "suqadd";
                let sub = op.ends_with("sub");
                let mixed = op == "suqadd" || op == "usqadd";
                let vector = self.is_vector(output);
                let (a, s, b) = if vector {
                    let (a, s) = self.vec_arg(args[0])?;
                    (Some(a), Some(s), Some(self.vec_arg(args[1])?.0))
                } else {
                    (None, None, None)
                };
                let (lanes, bits) = match &s {
                    Some(s) => (s.lanes, s.esize as u32 * 8),
                    None => (1, self.layout(output)?.size as u32 * 8),
                };
                let out = if vector { Some(self.temp(output)?) } else { None };
                let mut last = None;
                for i in 0..lanes {
                    let (x, y) = if vector {
                        let (s, a, b) = (s.as_ref().unwrap(), a.unwrap(), b.unwrap());
                        (self.lane_at(a, i, s), self.lane_at(b, i, s))
                    } else {
                        (self.imm(args[0])?, self.imm(args[1])?)
                    };
                    // `suqadd` adds an unsigned to a signed; `usqadd` the other way.
                    let (xs, ys) = match op {
                        "suqadd" => (true, false),
                        "usqadd" => (false, true),
                        _ => (signed, signed),
                    };
                    let _ = mixed;
                    let (xw, yw) = (self.to64(x, xs), self.to64(y, ys));
                    let t = if sub { self.b.sub(xw, yw) } else { self.b.add(xw, yw) };
                    let r = if bits == 64 {
                        // 64-bit lanes: saturate by the signs of the operands.
                        self.sat64(xw, yw, t, sub, signed)
                    } else {
                        self.narrow_sat(t, bits, signed)
                    };
                    match (&s, &out) {
                        (Some(s), Some(o)) => self.set_lane(r, o.addr, i, s),
                        _ => last = Some(r),
                    }
                }
                match out {
                    Some(o) => Ok(Some(Pv::Place(o))),
                    None => scalar(last.unwrap()),
                }
            }
            // Saturating doubling multiply, long.
            "sqdmull" | "sqdmulls.scalar" => {
                if op == "sqdmulls.scalar" {
                    let (x, y) = (self.imm(args[0])?, self.imm(args[1])?);
                    let (x, y) = (self.to64(x, true), self.to64(y, true));
                    let p = self.b.mul(x, y);
                    let one = self.cint(64, 1);
                    let p = self.b.shl(p, one);
                    // Only -2^31 * -2^31 overflows (to 2^63).
                    let big = self.cint(64, i64::MIN);
                    let max = self.cint(64, i64::MAX);
                    let ov = self.b.icmp(ICmpPred::Eq, p, big);
                    return scalar(self.b.select(ov, max, p));
                }
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                for i in 0..so.lanes {
                    let (x, y) = (self.lane_at(a, i, &sa), self.lane_at(b, i, &sa));
                    let (x, y) = (self.b.sext(x, so.ety), self.b.sext(y, so.ety));
                    let p = self.b.mul(x, y);
                    let one = self.b.const_int(so.ety, 1);
                    let p = self.b.shl(p, one);
                    let bits = so.esize as u32 * 8;
                    let min = self.b.const_int(so.ety, if bits == 64 { i64::MIN } else { -(1i64 << (bits - 1)) });
                    let max = self.b.const_int(so.ety, if bits == 64 { i64::MAX } else { (1i64 << (bits - 1)) - 1 });
                    let ov = self.b.icmp(ICmpPred::Eq, p, min);
                    let r = self.b.select(ov, max, p);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Rounding doubling multiply, accumulating, high half.
            "sqrdmlah" | "sqrdmlsh" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let (c, _) = self.vec_arg(args[2])?;
                let out = self.temp(output)?;
                let bits = s.esize as u32 * 8;
                for i in 0..s.lanes {
                    let (x, y, z) = (self.lane64(a, i, &s, true), self.lane64(b, i, &s, true), self.lane64(c, i, &s, true));
                    // The architecture's `(a << bits) +- 2 * b * c + round`, shifted
                    // down by `bits`, with everything halved so it fits 64 bits.
                    let sh = self.cint(64, bits as i64 - 1);
                    let acc = self.b.shl(x, sh);
                    let p = self.b.mul(y, z);
                    let acc = if op == "sqrdmlah" { self.b.add(acc, p) } else { self.b.sub(acc, p) };
                    let round = self.cint(64, 1i64 << (bits - 2));
                    let acc = self.b.add(acc, round);
                    let hi = self.b.ashr(acc, sh);
                    let r = self.narrow_sat(hi, bits, true);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Shift left of a signed lane, saturating to an unsigned one.
            "sqshlu" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let bits = s.esize as u32 * 8;
                for i in 0..s.lanes {
                    let x = self.lane64(a, i, &s, true);
                    let n = self.lane64(c, i, &s, true);
                    let zero = self.cint(64, 0);
                    let neg = self.b.icmp(ICmpPred::Slt, x, zero);
                    let shifted = self.var_shift(x, n, bits, false, false, true);
                    let r = self.narrow_sat(shifted, bits, false);
                    let z = self.b.const_int(s.ety, 0);
                    let r = self.b.select(neg, z, r);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Fixed point to and from floats: `n` fraction bits.
            "vcvtfxs2fp" | "vcvtfxu2fp" | "vcvtfp2fxs" | "vcvtfp2fxu" => {
                let n = self.const_arg(args[1]).ok_or("a fraction width that is not constant")? as i32;
                let to_float = op.contains("2fp");
                let signed = op == "vcvtfxs2fp" || op == "vcvtfp2fxs";
                let vector = self.is_vector(output);
                let (a, sa) = if vector { let (a, s) = self.vec_arg(args[0])?; (Some(a), Some(s)) } else { (None, None) };
                let so = if vector { Some(self.simd_shape(output)?) } else { None };
                let out = if vector { Some(self.temp(output)?) } else { None };
                let lanes = sa.as_ref().map_or(1, |s| s.lanes);
                let mut last = None;
                for i in 0..lanes {
                    let x = match (&a, &sa) {
                        (Some(a), Some(s)) => self.lane_at(*a, i, s),
                        _ => self.imm(args[0])?,
                    };
                    let r = if to_float {
                        let fty = match &so {
                            Some(s) => s.ety,
                            None => match self.repr(output)? { Repr::Imm(t) => t, _ => return Ok(None) },
                        };
                        let f = self.b.cast(if signed { CastOp::SIToFP } else { CastOp::UIToFP }, x, fty);
                        let scale = self.b.const_float(fty, 2f64.powi(-n));
                        self.b.binary(BinOp::FMul, f, scale)
                    } else {
                        let fty = self.b.type_of(x);
                        let scale = self.b.const_float(fty, 2f64.powi(n));
                        let y = self.b.binary(BinOp::FMul, x, scale);
                        let bits = match &so {
                            Some(s) => s.esize as u32 * 8,
                            None => self.layout(output)?.size as u32 * 8,
                        };
                        self.float_to_int_sat(y, bits, signed)?
                    };
                    match (&so, &out) {
                        (Some(s), Some(o)) => self.set_lane(r, o.addr, i, s),
                        _ => last = Some(r),
                    }
                }
                match out {
                    Some(o) => Ok(Some(Pv::Place(o))),
                    None => scalar(last.unwrap()),
                }
            }
            // The SHA-3 operations, on 64-bit lanes (or the whole register).
            "eor3s" | "eor3u" | "bcaxs" | "bcaxu" | "rax1" | "xar" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let c = if matches!(op, "eor3s" | "eor3u" | "bcaxs" | "bcaxu") { Some(self.vec_arg(args[2])?.0) } else { None };
                let rot = if op == "xar" { self.const_arg(args[2]) } else { None };
                let out = self.temp(output)?;
                let bits = s.esize as i64 * 8;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let r = match op {
                        "eor3s" | "eor3u" => {
                            let z = self.lane_at(c.unwrap(), i, &s);
                            let t = self.b.xor(x, y);
                            self.b.xor(t, z)
                        }
                        "bcaxs" | "bcaxu" => {
                            let z = self.lane_at(c.unwrap(), i, &s);
                            let ones = self.b.const_int(s.ety, -1);
                            let nz = self.b.xor(z, ones);
                            let t = self.b.and(y, nz);
                            self.b.xor(x, t)
                        }
                        "rax1" => {
                            let (l, r) = (self.b.const_int(s.ety, 1), self.b.const_int(s.ety, bits - 1));
                            let (hi, lo) = (self.b.shl(y, l), self.b.lshr(y, r));
                            let rot = self.b.or(hi, lo);
                            self.b.xor(x, rot)
                        }
                        _ => {
                            let n = rot.ok_or("a rotate that is not constant")? as i64 % bits;
                            let t = self.b.xor(x, y);
                            if n == 0 {
                                t
                            } else {
                                let (r, l) = (self.b.const_int(s.ety, n), self.b.const_int(s.ety, bits - n));
                                let (lo, hi) = (self.b.lshr(t, r), self.b.shl(t, l));
                                self.b.or(lo, hi)
                            }
                        }
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Complex numbers in pairs of lanes.
            "vcadd.rot90" | "vcadd.rot270" | "vcmla.rot0" | "vcmla.rot90" | "vcmla.rot180" | "vcmla.rot270" => {
                let mla = op.starts_with("vcmla");
                let rot = &op[op.len() - 3..];
                let (x0, s) = self.vec_arg(args[0])?;
                let (x1, _) = self.vec_arg(args[1])?;
                let x2 = if mla { Some(self.vec_arg(args[2])?.0) } else { None };
                let out = self.temp(output)?;
                for p in 0..s.lanes / 2 {
                    let (re, im) = (2 * p, 2 * p + 1);
                    let fl = |fx: &mut Self, v: Value, i: u32| fx.lane_at(v, i, &s);
                    let (r, i);
                    if mla {
                        let (acc_re, acc_im) = (fl(self, x0, re), fl(self, x0, im));
                        let (a_re, a_im) = (fl(self, x1, re), fl(self, x1, im));
                        let (b_re, b_im) = (fl(self, x2.unwrap(), re), fl(self, x2.unwrap(), im));
                        let mul = |fx: &mut Self, x: Value, y: Value| fx.b.binary(BinOp::FMul, x, y);
                        let (add, sub) = (BinOp::FAdd, BinOp::FSub);
                        // (a term of the real part, one of the imaginary; each added or subtracted)
                        let (tr, ti, rs, is) = match rot {
                            "ot0" | "rot0" => (mul(self, a_re, b_re), mul(self, a_re, b_im), add, add),
                            "t90" => (mul(self, a_im, b_im), mul(self, a_im, b_re), sub, add),
                            "180" => (mul(self, a_re, b_re), mul(self, a_re, b_im), sub, sub),
                            _ => (mul(self, a_im, b_im), mul(self, a_im, b_re), add, sub),
                        };
                        r = self.b.binary(rs, acc_re, tr);
                        i = self.b.binary(is, acc_im, ti);
                    } else {
                        let (a_re, a_im) = (fl(self, x0, re), fl(self, x0, im));
                        let (b_re, b_im) = (fl(self, x1, re), fl(self, x1, im));
                        if rot == "t90" {
                            r = self.b.binary(BinOp::FSub, a_re, b_im);
                            i = self.b.binary(BinOp::FAdd, a_im, b_re);
                        } else {
                            r = self.b.binary(BinOp::FAdd, a_re, b_im);
                            i = self.b.binary(BinOp::FSub, a_im, b_re);
                        }
                    }
                    self.set_lane(r, out.addr, re, &s);
                    self.set_lane(i, out.addr, im, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Matrix multiplies of 8-bit lanes, accumulated into 2 x 2 words.
            "smmla" | "ummla" | "usmmla" | "usdot" => {
                let (acc, sacc) = self.vec_arg(args[0])?;
                let (a, sa) = self.vec_arg(args[1])?;
                let (b, _) = self.vec_arg(args[2])?;
                let out = self.temp(output)?;
                let (a_signed, b_signed) = match op {
                    "smmla" => (true, true),
                    "ummla" => (false, false),
                    _ => (false, true),
                };
                if op == "usdot" {
                    for i in 0..sacc.lanes {
                        let mut sum = self.lane_at(acc, i, &sacc);
                        for k in 0..4 {
                            let (x, y) = (self.lane_at(a, 4 * i + k, &sa), self.lane_at(b, 4 * i + k, &sa));
                            let (x, y) = (self.b.zext(x, sacc.ety), self.b.sext(y, sacc.ety));
                            let p = self.b.mul(x, y);
                            sum = self.b.add(sum, p);
                        }
                        self.set_lane(sum, out.addr, i, &sacc);
                    }
                } else {
                    for r in 0..2u32 {
                        for c in 0..2u32 {
                            let mut sum = self.lane_at(acc, r * 2 + c, &sacc);
                            for k in 0..8 {
                                let (x, y) = (self.lane_at(a, r * 8 + k, &sa), self.lane_at(b, c * 8 + k, &sa));
                                let x = if a_signed { self.b.sext(x, sacc.ety) } else { self.b.zext(x, sacc.ety) };
                                let y = if b_signed { self.b.sext(y, sacc.ety) } else { self.b.zext(y, sacc.ety) };
                                let p = self.b.mul(x, y);
                                sum = self.b.add(sum, p);
                            }
                            self.set_lane(sum, out.addr, r * 2 + c, &sacc);
                        }
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // The reciprocal exponent of a scalar.
            "frecpx" => {
                let x = self.imm(args[0])?;
                let fty = self.b.type_of(x);
                let (bits, mbits): (u32, u32) = if fty == self.b.module().types.double() { (64, 52) } else { (32, 23) };
                let it = self.int_t(bits);
                let b = self.b.bitcast(x, it);
                let sign = {
                    let m = self.b.const_int(it, 1i64 << (bits - 1));
                    self.b.and(b, m)
                };
                let sh = self.b.const_int(it, mbits as i64);
                let e = self.b.lshr(b, sh);
                let emask = (1i64 << (bits - 1 - mbits)) - 1;
                let m = self.b.const_int(it, emask);
                let e = self.b.and(e, m);
                let ne = self.b.xor(e, m);
                let zero = self.b.const_int(it, 0);
                let is0 = self.b.icmp(ICmpPred::Eq, e, zero);
                let max_minus1 = self.b.const_int(it, emask - 1);
                let ne = self.b.select(is0, max_minus1, ne);
                let r = self.b.shl(ne, sh);
                let r = self.b.or(r, sign);
                scalar(self.b.bitcast(r, fty))
            }
            // Rounding to an integer that fits in 32 or 64 bits.
            "frint32x" | "frint32z" | "frint64x" | "frint64z" => {
                let bits: u32 = if op.contains("32") { 32 } else { 64 };
                let toward_zero = op.ends_with('z');
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let r = if toward_zero { self.simd_call("trunc", s.ety, &[x], &[])? } else { self.simd_call("roundeven", s.ety, &[x], &[])? };
                    // Out of range (or not a number): the most negative integer.
                    let lim = self.b.const_float(s.ety, 2f64.powi(bits as i32 - 1));
                    let neg = self.b.const_float(s.ety, -(2f64.powi(bits as i32 - 1)));
                    let below = self.b.fcmp(FCmpPred::Olt, r, neg);
                    let above = self.b.fcmp(FCmpPred::Oge, r, lim);
                    let nan = self.b.fcmp(FCmpPred::Uno, r, r);
                    let bad = self.b.or(below, above);
                    let bad = self.b.or(bad, nan);
                    let r = self.b.select(bad, neg, r);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            _ => Ok(None),
        }
    }

    /// A 64-bit saturating add or subtract of `x` and `y` (`t` is the
    /// wrapped result).
    fn sat64(&mut self, x: Value, y: Value, t: Value, sub: bool, signed: bool) -> Value {
        let zero = self.cint(64, 0);
        if signed {
            // Overflow when the operands' signs say it can and the result's differs.
            let (sx, sy, st) = (self.b.xor(x, t), if sub { self.b.xor(x, y) } else { self.b.xor(y, t) }, t);
            let _ = st;
            let both = self.b.and(sx, sy);
            let ov = self.b.icmp(ICmpPred::Slt, both, zero);
            let neg = self.b.icmp(ICmpPred::Slt, x, zero);
            let (min, max) = (self.cint(64, i64::MIN), self.cint(64, i64::MAX));
            let edge = self.b.select(neg, min, max);
            self.b.select(ov, edge, t)
        } else if sub {
            let borrow = self.b.icmp(ICmpPred::Ult, x, y);
            self.b.select(borrow, zero, t)
        } else {
            let carry = self.b.icmp(ICmpPred::Ult, t, x);
            let ones = self.cint(64, -1);
            self.b.select(carry, ones, t)
        }
    }
}
