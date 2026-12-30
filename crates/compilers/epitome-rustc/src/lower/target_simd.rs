//! Target-specific vector intrinsics: the `llvm.x86.*` functions that
//! `core::arch` declares by `link_name`, where an operation is not a plain
//! lane-wise one (`simd_*` covers those).
//!
//! Like the `simd_*` intrinsics (see `simd.rs`) each is built from scalar
//! instructions on the lanes of its operands, which are in memory. The
//! work is the same at every vector width, so `sse2.packsswb.128` and
//! `avx2.packsswb` are one case, found by the name with its family and its
//! width taken off.

use super::body::{Fx, Operand, Pv, R, Val};
use super::simd::Shape;
use crate::ty::Ty;
use epitome_ir::module::{CastOp, ConstKind, FCmpPred, ICmpPred, Value};
use epitome_ir::types::TypeId;

/// `crc32c`'s polynomial, bit-reversed.
const CRC32C: i64 = 0x82F6_3B78;

/// The predicate `cmpps` and its kin make of their immediate.
pub(super) fn cmp_predicate(imm: u64) -> FCmpPred {
    match imm & 31 {
        0 | 16 => FCmpPred::Oeq,
        1 | 17 => FCmpPred::Olt,
        2 | 18 => FCmpPred::Ole,
        3 | 19 => FCmpPred::Uno,
        4 | 20 => FCmpPred::Une,
        5 | 21 => FCmpPred::Uge,
        6 | 22 => FCmpPred::Ugt,
        7 | 23 => FCmpPred::Ord,
        8 | 24 => FCmpPred::Ueq,
        9 | 25 => FCmpPred::Ult,
        10 | 26 => FCmpPred::Ule,
        11 | 27 => FCmpPred::False,
        12 | 28 => FCmpPred::One,
        13 | 29 => FCmpPred::Oge,
        14 | 30 => FCmpPred::Ogt,
        _ => FCmpPred::True,
    }
}

impl Fx<'_, '_, '_, '_> {
    pub(super) fn int_t(&mut self, bits: u32) -> TypeId {
        self.b.module().types.int(bits)
    }

    pub(super) fn cint(&mut self, bits: u32, v: i64) -> Value {
        let t = self.int_t(bits);
        self.b.const_int(t, v)
    }

    /// The value of an operand that is a constant integer (an immediate
    /// operand of an instruction), through the casts that made it.
    pub(super) fn const_arg(&mut self, o: Operand) -> Option<u64> {
        let Val::Imm(v) = o.v else { return None };
        self.const_value(v)
    }

    fn const_value(&mut self, v: Value) -> Option<u64> {
        use epitome_ir::module::{LocalDef, Op};
        use epitome_ir::types::Type;
        match v {
            Value::Const(c) => match &self.b.module().consts.get(c).kind {
                ConstKind::Int(a) => Some(a.low_u64()),
                ConstKind::Zero | ConstKind::Null => Some(0),
                _ => None,
            },
            Value::Local(l) => {
                let f = self.b.function();
                let LocalDef::Inst(i) = f.locals[l.index()].def else { return None };
                let (cast, value) = match &f.insts[i.index()].op {
                    Op::Cast { op, value, .. } => (*op, *value),
                    _ => return None,
                };
                let dst = f.locals[l.index()].ty;
                let src = self.b.type_of(value);
                let bits = |fx: &mut Self, t: TypeId| match fx.b.module().types.get(t) {
                    Type::Int(n) => Some(*n),
                    _ => None,
                };
                let (dbits, sbits) = (bits(self, dst)?, bits(self, src)?);
                let r = self.const_value(value)?;
                let mask = |n: u32| if n >= 64 { u64::MAX } else { (1u64 << n) - 1 };
                Some(match cast {
                    CastOp::Trunc => r & mask(dbits),
                    CastOp::ZExt => r & mask(sbits),
                    CastOp::SExt => {
                        let r = r & mask(sbits);
                        let neg = sbits < 64 && r >> (sbits - 1) & 1 != 0;
                        (if neg { r | !mask(sbits) } else { r }) & mask(dbits)
                    }
                    _ => return None,
                })
            }
            _ => None,
        }
    }

    /// Whether the top bit of lane `i` of the vector at `base` is set
    /// (the lane read as an integer, whatever its type).
    pub(super) fn lane_msb(&mut self, base: Value, i: u32, s: &Shape) -> Value {
        let it = self.int_t(s.esize as u32 * 8);
        let at = self.offset(base, i as u64 * s.esize);
        let bits = self.load_imm(it, at, s.esize);
        let zero = self.b.const_int(it, 0);
        self.b.icmp(ICmpPred::Slt, bits, zero)
    }

    /// Operand `o`, a vector: its address and shape.
    pub(super) fn vec_arg(&mut self, o: Operand) -> R<(Value, Shape)> {
        let s = self.simd_shape(o.ty)?;
        Ok((self.mem(o)?, s))
    }

    /// `v` clamped to the range of an `n`-bit integer, signed or not, and
    /// cut to `n` bits. (`v` is a signed integer wider than that.)
    pub(super) fn clamp_to(&mut self, v: Value, n: u32, signed: bool) -> Value {
        let vt = self.b.type_of(v);
        let (lo, hi) = if signed { (-(1i64 << (n - 1)), (1i64 << (n - 1)) - 1) } else { (0, (1i64 << n) - 1) };
        let (lo, hi) = (self.b.const_int(vt, lo), self.b.const_int(vt, hi));
        let c = self.b.icmp(ICmpPred::Slt, v, lo);
        let v = self.b.select(c, lo, v);
        let c = self.b.icmp(ICmpPred::Sgt, v, hi);
        let v = self.b.select(c, hi, v);
        let nt = self.int_t(n);
        self.b.trunc(v, nt)
    }

    /// A mask lane, from a comparison: all ones or none, in the lane's
    /// type (an integer or a float's bits).
    pub(super) fn mask_bits(&mut self, c: Value, s: &Shape) -> Value {
        let it = self.int_t(s.esize as u32 * 8);
        let m = self.b.sext(c, it);
        if it == s.ety { m } else { self.b.bitcast(m, s.ety) }
    }

    /// A float lane (of type `fty`) as an integer of `bits` bits, as
    /// `cvtps2dq` makes it: rounded (to nearest, even) or truncated; one
    /// out of range, or not a number, is the "integer indefinite" value.
    pub(super) fn float_to_int(&mut self, x: Value, round: bool, bits: u32) -> R<Value> {
        let fty = self.b.type_of(x);
        let r = if round { self.simd_call("roundeven", fty, &[x], &[])? } else { x };
        let it = self.int_t(bits);
        let limit = (1u128 << (bits - 1)) as f64;
        let lo = self.b.const_float(fty, -limit);
        let hi = self.b.const_float(fty, limit);
        let a = self.b.fcmp(FCmpPred::Oge, r, lo);
        let b = self.b.fcmp(FCmpPred::Olt, r, hi);
        let ok = self.b.and(a, b);
        let conv = self.b.cast(CastOp::FPToSI, r, it);
        let indefinite = self.b.const_int(it, if bits == 64 { i64::MIN } else { -(1i64 << (bits - 1)) });
        Ok(self.b.select(ok, conv, indefinite))
    }

    /// Lane `i` of `a` copied to lane `i` of `out`, for every lane.
    pub(super) fn copy_lanes(&mut self, out: Value, a: Value, s: &Shape) {
        for i in 0..s.lanes {
            let v = self.lane_at(a, i, s);
            self.set_lane(v, out, i, s);
        }
    }

    /// A call of a target intrinsic: `None` if this is not one that is
    /// lowered here.
    pub fn target_intrinsic(&mut self, name: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let Some(rest) = name.strip_prefix("llvm.x86.") else { return self.target_arm(name, args, output) };
        let mut parts: Vec<&str> = rest.split('.').collect();
        // The family (`sse2`, `avx2`...) and the width (`128`...) are the
        // same operation at another size.
        if parts.len() > 1
            && (matches!(parts[0], "sse" | "sse2" | "sse3" | "ssse3" | "sse41" | "sse42" | "avx" | "avx2" | "aesni" | "bmi") || parts[0].starts_with("avx512"))
        {
            parts.remove(0);
        }
        while parts.len() > 1 && matches!(parts.last(), Some(&"128" | &"256" | &"512")) {
            parts.pop();
        }
        let key = parts.join(".");
        let key = key.as_str();
        let unit = |fx: &mut Self| Ok(Some(Pv::Val(fx.unit())));
        let scalar = |v: Value| Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(v) })));
        match key {
            // Fences, hints and the control register: nothing to do (the
            // register reads as its power-on value).
            "pause" | "lfence" | "mfence" | "sfence" | "clflush" | "ldmxcsr" => unit(self),
            "stmxcsr" => {
                let p = self.imm(args[0])?;
                let v = self.cint(32, 0x1f80);
                self.store_imm(v, p, 4);
                unit(self)
            }
            // Pairs of lanes multiplied and the products added.
            "pmadd.wd" | "pmadd.ub.sw" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let wide = self.int_t(32);
                let bytes = key == "pmadd.ub.sw";
                for i in 0..so.lanes {
                    let mut acc: Option<Value> = None;
                    for k in 0..2 {
                        let (x, y) = (self.lane_at(a, 2 * i + k, &sa), self.lane_at(b, 2 * i + k, &sa));
                        let x = if bytes { self.b.zext(x, wide) } else { self.b.sext(x, wide) };
                        let y = self.b.sext(y, wide);
                        let p = self.b.mul(x, y);
                        acc = Some(match acc {
                            None => p,
                            Some(q) => self.b.add(q, p),
                        });
                    }
                    let r = acc.unwrap();
                    let r = if bytes { self.clamp_to(r, 16, true) } else { r };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // `(a * b >> 14) + 1 >> 1`: a rounded product's high half.
            "pmul.hr.sw" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let wide = self.int_t(32);
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let (x, y) = (self.b.sext(x, wide), self.b.sext(y, wide));
                    let p = self.b.mul(x, y);
                    let (c14, one) = (self.cint(32, 14), self.cint(32, 1));
                    let p = self.b.ashr(p, c14);
                    let p = self.b.add(p, one);
                    let p = self.b.ashr(p, one);
                    let r = self.b.trunc(p, s.ety);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // The sums of the absolute differences of groups of 8 bytes.
            "psad.bw" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                for j in 0..so.lanes {
                    let mut acc = self.cint(64, 0);
                    for k in 0..8 {
                        let (x, y) = (self.lane_at(a, 8 * j + k, &sa), self.lane_at(b, 8 * j + k, &sa));
                        let (x, y) = (self.b.zext(x, i64t), self.b.zext(y, i64t));
                        let c = self.b.icmp(ICmpPred::Ult, x, y);
                        let (hi, lo) = (self.b.select(c, y, x), self.b.select(c, x, y));
                        let d = self.b.sub(hi, lo);
                        acc = self.b.add(acc, d);
                    }
                    self.set_lane(acc, out.addr, j, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Two vectors narrowed to one, with saturation, in each 128-bit
            // group: `a`'s lanes, then `b`'s.
            "packsswb" | "packssdw" | "packuswb" | "packusdw" => {
                let signed = key.starts_with("packss");
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let in_bits = sa.esize as u32 * 8;
                let per = 128 / in_bits;
                for g in 0..sa.lanes / per {
                    for half in 0..2 {
                        let src = if half == 0 { a } else { b };
                        for i in 0..per {
                            let x = self.lane_at(src, g * per + i, &sa);
                            let r = self.clamp_to(x, in_bits / 2, signed);
                            self.set_lane(r, out.addr, g * 2 * per + half * per + i, &so);
                        }
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // Shifts by a count in the low 64 bits of the second operand:
            // one that is too big gives zero (or the sign, for `psra`).
            "psll.w" | "psll.d" | "psll.q" | "psrl.w" | "psrl.d" | "psrl.q" | "psra.w" | "psra.d" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                let cnt = self.load_imm(i64t, c, 8);
                let bits = s.esize as i64 * 8;
                let limit = self.b.const_int(i64t, bits);
                let big = self.b.icmp(ICmpPred::Uge, cnt, limit);
                let cnt = self.int_to(cnt, s.ety, false);
                let zero = self.b.const_int(s.ety, 0);
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let r = match &key[..4] {
                        "psll" => {
                            let amt = self.b.select(big, zero, cnt);
                            let r = self.b.shl(x, amt);
                            self.b.select(big, zero, r)
                        }
                        "psrl" => {
                            let amt = self.b.select(big, zero, cnt);
                            let r = self.b.lshr(x, amt);
                            self.b.select(big, zero, r)
                        }
                        _ => {
                            let top = self.b.const_int(s.ety, bits - 1);
                            let amt = self.b.select(big, top, cnt);
                            self.b.ashr(x, amt)
                        }
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Shifts by a count in each lane.
            "psllv.d" | "psllv.q" | "psrlv.d" | "psrlv.q" | "psrav.d" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let bits = s.esize as i64 * 8;
                let limit = self.b.const_int(s.ety, bits);
                let zero = self.b.const_int(s.ety, 0);
                for i in 0..s.lanes {
                    let (x, n) = (self.lane_at(a, i, &s), self.lane_at(c, i, &s));
                    let big = self.b.icmp(ICmpPred::Uge, n, limit);
                    let r = match &key[..5] {
                        "psllv" => {
                            let amt = self.b.select(big, zero, n);
                            let r = self.b.shl(x, amt);
                            self.b.select(big, zero, r)
                        }
                        "psrlv" => {
                            let amt = self.b.select(big, zero, n);
                            let r = self.b.lshr(x, amt);
                            self.b.select(big, zero, r)
                        }
                        _ => {
                            let top = self.b.const_int(s.ety, bits - 1);
                            let amt = self.b.select(big, top, n);
                            self.b.ashr(x, amt)
                        }
                    };
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // `min` and `max`: the second operand if either is not a
            // number (or both are zeros). The `s` forms do lane 0 only.
            "min.ps" | "max.ps" | "min.pd" | "max.pd" | "min.ss" | "max.ss" | "min.sd" | "max.sd" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let n = if key.ends_with("ss") || key.ends_with("sd") { 1 } else { s.lanes };
                self.copy_lanes(out.addr, a, &s);
                let p = if key.starts_with("min") { FCmpPred::Olt } else { FCmpPred::Ogt };
                for i in 0..n {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let c = self.b.fcmp(p, x, y);
                    let r = self.b.select(c, x, y);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Approximate reciprocals (here exact ones).
            "rcp.ps" | "rcp.ss" | "rsqrt.ps" | "rsqrt.ss" => {
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, a, &s);
                let n = if key.ends_with(".ss") { 1 } else { s.lanes };
                let one = self.b.const_float(s.ety, 1.0);
                for i in 0..n {
                    let x = self.lane_at(a, i, &s);
                    let x = if key.starts_with("rsqrt") { self.simd_call("sqrt", s.ety, &[x], &[])? } else { x };
                    let r = self.b.binary(epitome_ir::module::BinOp::FDiv, one, x);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // A comparison chosen by an immediate, making masks.
            "cmp.ps" | "cmp.pd" | "cmp.ss" | "cmp.sd" => {
                let imm = self.const_arg(args[2]).ok_or("a comparison with a predicate that is not constant")?;
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, a, &s);
                let n = if key.ends_with("ss") || key.ends_with("sd") { 1 } else { s.lanes };
                for i in 0..n {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let c = self.b.fcmp(cmp_predicate(imm), x, y);
                    let m = self.mask_bits(c, &s);
                    self.set_lane(m, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Floats to 32-bit integers (and the two of a `pd` to the low
            // lanes, the others zero).
            "cvtps2dq" | "cvttps2dq" | "cvtpd2dq" | "cvttpd2dq" | "cvt.ps2dq" | "cvtt.ps2dq" | "cvt.pd2dq" | "cvtt.pd2dq" => {
                let round = !key.starts_with("cvtt");
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                for i in 0..so.lanes {
                    let r = if i < sa.lanes {
                        let x = self.lane_at(a, i, &sa);
                        self.float_to_int(x, round, 32)?
                    } else {
                        self.cint(32, 0)
                    };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Lane 0 to an integer.
            "cvtss2si" | "cvttss2si" | "cvtsd2si" | "cvttsd2si" | "cvtss2si64" | "cvttss2si64" | "cvtsd2si64" | "cvttsd2si64" => {
                let (a, s) = self.vec_arg(args[0])?;
                let x = self.lane_at(a, 0, &s);
                let bits = if key.ends_with("64") { 64 } else { 32 };
                let r = self.float_to_int(x, !key.starts_with("cvtt"), bits)?;
                scalar(r)
            }
            // `a` with lane 0 made a single from `b`'s double.
            "cvtsd2ss" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, sb) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, a, &sa);
                let x = self.lane_at(b, 0, &sb);
                let r = self.b.cast(CastOp::FPTrunc, x, sa.ety);
                self.set_lane(r, out.addr, 0, &sa);
                Ok(Some(Pv::Place(out)))
            }
            // Rounding by an immediate: its low bits say how (nearest even,
            // down, up, towards zero), unless bit 2 sends it to the control
            // register (nearest).
            "round.ps" | "round.pd" | "round.ss" | "round.sd" => {
                let imm = self.const_arg(*args.last().unwrap()).ok_or("a rounding mode that is not constant")?;
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                let scalar_form = key.ends_with("ss") || key.ends_with("sd");
                let src = if scalar_form { self.vec_arg(args[1])?.0 } else { a };
                self.copy_lanes(out.addr, a, &s);
                let op = ["roundeven", "floor", "ceil", "trunc"][if imm & 4 != 0 { 0 } else { (imm & 3) as usize }];
                for i in 0..if scalar_form { 1 } else { s.lanes } {
                    let x = self.lane_at(src, i, &s);
                    let r = self.simd_call(op, s.ety, &[x], &[])?;
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Bytes picked by the low bits of the control's bytes, within
            // each 16 (zero if its top bit is set).
            "pshuf.b" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let zero = self.b.const_int(s.ety, 0);
                for g in 0..s.lanes / 16 {
                    let base = self.offset(a, g as u64 * 16);
                    for i in 0..16 {
                        let ctl = self.lane_at(c, g * 16 + i, &s);
                        let z = self.cint(8, 0);
                        let neg = self.b.icmp(ICmpPred::Slt, ctl, z);
                        let m15 = self.cint(8, 15);
                        let low = self.b.and(ctl, m15);
                        let at = self.lane_at_dyn(base, low, &s);
                        let v = self.load_imm(s.ety, at, 1);
                        let r = self.b.select(neg, zero, v);
                        self.set_lane(r, out.addr, g * 16 + i, &s);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // `a` negated, kept or zeroed by the sign of `b`.
            "psign.b" | "psign.w" | "psign.d" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let zero = self.b.const_int(s.ety, 0);
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let neg = self.b.sub(zero, x);
                    let isneg = self.b.icmp(ICmpPred::Slt, y, zero);
                    let iszero = self.b.icmp(ICmpPred::Eq, y, zero);
                    let r = self.b.select(isneg, neg, x);
                    let r = self.b.select(iszero, zero, r);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // `ptest`: the two flags it sets, as an integer.
            "ptestz" | "ptestc" | "ptestnzc" => {
                let (a, b) = (self.mem(args[0])?, self.mem(args[1])?);
                let size = self.layout(args[0].ty)?.size;
                let i64t = self.int_t(64);
                let (mut and_any, mut andn_any) = (self.cint(64, 0), self.cint(64, 0));
                for w in 0..size / 8 {
                    let (pa, pb) = (self.offset(a, w * 8), self.offset(b, w * 8));
                    let (x, y) = (self.load_imm(i64t, pa, 8), self.load_imm(i64t, pb, 8));
                    let both = self.b.and(x, y);
                    and_any = self.b.or(and_any, both);
                    let ones = self.cint(64, -1);
                    let nx = self.b.xor(x, ones);
                    let only = self.b.and(nx, y);
                    andn_any = self.b.or(andn_any, only);
                }
                let zero = self.cint(64, 0);
                let zf = self.b.icmp(ICmpPred::Eq, and_any, zero);
                let cf = self.b.icmp(ICmpPred::Eq, andn_any, zero);
                let r = match key {
                    "ptestz" => zf,
                    "ptestc" => cf,
                    _ => {
                        let t = self.cint(1, 1);
                        let (nz, nc) = (self.b.xor(zf, t), self.b.xor(cf, t));
                        self.b.and(nz, nc)
                    }
                };
                let it = self.int_t(32);
                let r = self.b.zext(r, it);
                scalar(r)
            }
            // The sign bits of the lanes, gathered.
            "movmsk.ps" | "movmsk.pd" => {
                let (a, s) = self.vec_arg(args[0])?;
                let it = self.int_t(s.esize as u32 * 8);
                let i32t = self.int_t(32);
                let mut acc = self.cint(32, 0);
                for i in 0..s.lanes {
                    let at = self.offset(a, i as u64 * s.esize);
                    let bits = self.load_imm(it, at, s.esize);
                    let z = self.b.const_int(it, 0);
                    let neg = self.b.icmp(ICmpPred::Slt, bits, z);
                    let bit = self.b.zext(neg, i32t);
                    let sh = self.cint(32, i as i64);
                    let bit = self.b.shl(bit, sh);
                    acc = self.b.or(acc, bit);
                }
                scalar(acc)
            }
            // `crc32c`, a byte, a half, a word or a double at a time.
            "crc32.32.8" | "crc32.32.16" | "crc32.32.32" | "crc32.64.64" => {
                let mut nums = key.split('.').skip(1).map(|n| n.parse::<u32>().unwrap());
                let (width, bits) = (nums.next().unwrap(), nums.next().unwrap());
                let ct = self.int_t(width);
                let (crc, data) = (self.imm(args[0])?, self.imm(args[1])?);
                let data = self.int_to(data, ct, false);
                let mut x = self.b.xor(crc, data);
                let poly = self.b.const_int(ct, CRC32C);
                let (one, zero) = (self.b.const_int(ct, 1), self.b.const_int(ct, 0));
                for _ in 0..bits {
                    let lsb = self.b.and(x, one);
                    let mask = self.b.sub(zero, lsb);
                    let shifted = self.b.lshr(x, one);
                    let term = self.b.and(poly, mask);
                    x = self.b.xor(shifted, term);
                }
                scalar(x)
            }
            _ => {
                // Ordered and unordered scalar comparisons: `comieq.ss`...
                let base = key.strip_prefix("ucomi").or_else(|| key.strip_prefix("comi"));
                if let Some(b) = base
                    && let Some((op, ty)) = b.split_once('.')
                    && matches!(ty, "ss" | "sd")
                {
                    let (a, s) = self.vec_arg(args[0])?;
                    let (bb, _) = self.vec_arg(args[1])?;
                    let (x, y) = (self.lane_at(a, 0, &s), self.lane_at(bb, 0, &s));
                    let p = match op {
                        "eq" => FCmpPred::Oeq,
                        "lt" => FCmpPred::Olt,
                        "le" => FCmpPred::Ole,
                        "gt" => FCmpPred::Ogt,
                        "ge" => FCmpPred::Oge,
                        "neq" => FCmpPred::Une,
                        _ => return Ok(None),
                    };
                    let c = self.b.fcmp(p, x, y);
                    let it = self.int_t(32);
                    let r = self.b.zext(c, it);
                    return scalar(r);
                }
                self.target_intrinsic_more(key, args, output)
            }
        }
    }
}
