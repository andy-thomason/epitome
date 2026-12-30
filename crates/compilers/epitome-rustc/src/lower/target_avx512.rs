//! The x86 intrinsics `target_simd.rs` and `target_x86b.rs` leave: AVX-512's
//! masked conversions, compress and expand, permutes and narrowing moves,
//! the dot product and multiply-add families (VNNI, IFMA, BF16), the SHA
//! extensions, SSE4A, GFNI, and the carries and counters that return
//! pairs. Each is worked out lane by lane, as the others are.
//!
//! The AVX-512 intrinsics take the mask as an integer, one bit a lane, and
//! a `src` vector: a lane whose bit is clear keeps the lane of `src`.

use super::body::{Fx, Operand, Pv, R, Val};
use super::simd::Shape;
use crate::ty::Ty;
use epitome_ir::module::{BinOp, CastOp, FCmpPred, ICmpPred, Value};
use epitome_ir::types::TypeId;

/// How a conversion rounds: to nearest even, down, up or toward zero.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Round {
    Nearest,
    Down,
    Up,
    Zero,
}

/// The rounding an immediate asks for: its low two bits, unless bit 2 says
/// the control register's (to nearest even).
fn round_of(imm: Option<u64>) -> Round {
    match imm {
        None => Round::Nearest,
        Some(v) if v & 4 != 0 && v & 8 == 0 => Round::Nearest,
        Some(v) => match v & 3 {
            0 => Round::Nearest,
            1 => Round::Down,
            2 => Round::Up,
            _ => Round::Zero,
        },
    }
}

impl Fx<'_, '_, '_, '_> {
    /// An `i1` constant.
    fn bit(&mut self, v: i64) -> Value {
        let t = self.int_t(1);
        self.b.const_int(t, v)
    }

    /// Bit `i` of the integer mask `m`, as an `i1`.
    fn mbit(&mut self, m: Value, i: u32) -> Value {
        let t = self.b.type_of(m);
        let sh = self.b.const_int(t, i as i64);
        let x = self.b.lshr(m, sh);
        let one = self.b.const_int(t, 1);
        let x = self.b.and(x, one);
        let zero = self.b.const_int(t, 0);
        self.b.icmp(ICmpPred::Ne, x, zero)
    }

    /// The integer type of `v`'s width as a plain integer value (a mask may
    /// arrive as `i8`, `i16`, `i32` or `i64`).
    fn mask_arg(&mut self, o: Operand) -> R<Value> {
        self.imm(o)
    }

    /// A float of `x`'s type with the integral value of `x` rounded as `mode`.
    fn round_float(&mut self, x: Value, mode: Round) -> R<Value> {
        let fty = self.b.type_of(x);
        let op = match mode {
            Round::Nearest => "roundeven",
            Round::Down => "floor",
            Round::Up => "ceil",
            Round::Zero => "trunc",
        };
        self.simd_call(op, fty, &[x], &[])
    }

    /// A float as an integer of `bits` bits, rounded as `mode`: one out of
    /// range, or not a number, is the "integer indefinite" value (the most
    /// negative integer, or for unsigned ones all ones).
    fn f2i(&mut self, x: Value, mode: Round, bits: u32, signed: bool) -> R<Value> {
        let fty = self.b.type_of(x);
        let r = self.round_float(x, mode)?;
        let it = self.int_t(bits);
        let i64t = self.int_t(64);
        let top = 2f64.powi(bits as i32 - if signed { 1 } else { 0 });
        let lo = self.b.const_float(fty, if signed { -top } else { 0.0 });
        let hi = self.b.const_float(fty, top);
        let a = self.b.fcmp(FCmpPred::Oge, r, lo);
        let b = self.b.fcmp(FCmpPred::Olt, r, hi);
        let ok = self.b.and(a, b);
        let conv = if signed {
            self.b.cast(CastOp::FPToSI, r, it)
        } else if bits == 64 {
            // Past 2^63 the signed conversion is out of range: take 2^63 off.
            let half = self.b.const_float(fty, 2f64.powi(63));
            let big = self.b.fcmp(FCmpPred::Oge, r, half);
            let small = self.b.binary(BinOp::FSub, r, half);
            let pick = self.b.select(big, small, r);
            let v = self.b.cast(CastOp::FPToSI, pick, i64t);
            let add = self.b.const_int(i64t, i64::MIN);
            let wrapped = self.b.xor(v, add);
            self.b.select(big, wrapped, v)
        } else {
            let v = self.b.cast(CastOp::FPToSI, r, i64t);
            self.b.trunc(v, it)
        };
        let indefinite = self.b.const_int(it, if signed { if bits == 64 { i64::MIN } else { -(1i64 << (bits - 1)) } } else { -1 });
        Ok(self.b.select(ok, conv, indefinite))
    }

    /// An integer (`signed` or not) as a float of type `fty`, rounded as
    /// `mode`. (The conversion rounds to nearest; for the other modes the
    /// result is nudged a step when it landed on the wrong side.)
    fn i2f(&mut self, x: Value, fty: TypeId, mode: Round, signed: bool) -> R<Value> {
        let cast = if signed { CastOp::SIToFP } else { CastOp::UIToFP };
        let r = self.b.cast(cast, x, fty);
        if mode == Round::Nearest {
            return Ok(r);
        }
        // Where did it land: compare the float, converted back, with `x`.
        let it = self.b.type_of(x);
        let bits = self.bits_of(it);
        let fbits = self.bits_of(fty);
        let wide = self.int_t(128.min(bits * 2).max(64));
        let (xw, _) = (if signed { self.b.sext(x, wide) } else { self.b.zext(x, wide) }, 0);
        let back = self.b.cast(CastOp::FPToSI, r, wide);
        // A float that is exactly the integer needs no change.
        let exact = self.b.icmp(ICmpPred::Eq, back, xw);
        let above = self.b.icmp(ICmpPred::Sgt, back, xw);
        let below = self.b.icmp(ICmpPred::Slt, back, xw);
        let want_down = match mode {
            Round::Down => above,
            Round::Zero => {
                // Toward zero: down for a positive result, up for a negative.
                let zero = self.b.const_float(fty, 0.0);
                let pos = self.b.fcmp(FCmpPred::Ogt, r, zero);
                let negr = self.b.fcmp(FCmpPred::Olt, r, zero);
                let pa = self.b.and(pos, above);
                let nb = self.b.and(negr, below);
                let _ = nb;
                pa
            }
            _ => self.bit(0),
        };
        let want_up = match mode {
            Round::Up => below,
            Round::Zero => {
                let zero = self.b.const_float(fty, 0.0);
                let negr = self.b.fcmp(FCmpPred::Olt, r, zero);
                self.b.and(negr, below)
            }
            _ => self.bit(0),
        };
        let fi = self.int_t(fbits);
        let rb = self.b.bitcast(r, fi);
        let one = self.b.const_int(fi, 1);
        // Positive floats: the next one down has the bits one less.
        let zero = self.b.const_float(fty, 0.0);
        let nonneg = self.b.fcmp(FCmpPred::Oge, r, zero);
        let dec = self.b.sub(rb, one);
        let inc = self.b.add(rb, one);
        let down_bits = self.b.select(nonneg, dec, inc);
        let up_bits = self.b.select(nonneg, inc, dec);
        let down = self.b.bitcast(down_bits, fty);
        let up = self.b.bitcast(up_bits, fty);
        let not_exact = {
            let t = self.bit(1);
            self.b.xor(exact, t)
        };
        let dn = self.b.and(want_down, not_exact);
        let upc = self.b.and(want_up, not_exact);
        let r = self.b.select(dn, down, r);
        Ok(self.b.select(upc, up, r))
    }

    /// A double as a single, rounded as `mode`.
    fn f64_to_f32(&mut self, x: Value, fty: TypeId, mode: Round) -> R<Value> {
        let r = self.b.cast(CastOp::FPTrunc, x, fty);
        if mode == Round::Nearest {
            return Ok(r);
        }
        let dty = self.b.type_of(x);
        let back = self.b.cast(CastOp::FPExt, r, dty);
        let same = self.b.fcmp(FCmpPred::Oeq, back, x);
        let high = self.b.fcmp(FCmpPred::Ogt, back, x);
        let low = self.b.fcmp(FCmpPred::Olt, back, x);
        let fi = self.int_t(32);
        let rb = self.b.bitcast(r, fi);
        let one = self.b.const_int(fi, 1);
        let zero = self.b.const_float(fty, 0.0);
        let nonneg = self.b.fcmp(FCmpPred::Oge, r, zero);
        let dec = self.b.sub(rb, one);
        let inc = self.b.add(rb, one);
        let down = {
            let b = self.b.select(nonneg, dec, inc);
            self.b.bitcast(b, fty)
        };
        let up = {
            let b = self.b.select(nonneg, inc, dec);
            self.b.bitcast(b, fty)
        };
        let never = self.bit(0);
        let (want_down, want_up) = match mode {
            Round::Down => (high, never),
            Round::Up => (never, low),
            _ => {
                // Toward zero: down when positive and it rose, up when negative and it fell.
                let zf = self.b.const_float(dty, 0.0);
                let negx = self.b.fcmp(FCmpPred::Olt, x, zf);
                let posx = self.b.fcmp(FCmpPred::Ogt, x, zf);
                let t1 = self.b.and(posx, high);
                let t2 = self.b.and(negx, low);
                (t1, t2)
            }
        };
        let _ = same;
        let finite = self.b.fcmp(FCmpPred::Ord, x, x);
        let wd = self.b.and(want_down, finite);
        let wu = self.b.and(want_up, finite);
        let r = self.b.select(wd, down, r);
        Ok(self.b.select(wu, up, r))
    }

    /// A zero of a lane's type (an integer's, or a float's).
    fn zero_lane(&mut self, s: &Shape) -> Value {
        if let crate::ty::TyKind::Float(_) = self.cx.tcx.kind(s.elem) { self.b.const_float(s.ety, 0.0) } else { self.b.const_int(s.ety, 0) }
    }

    /// A half-precision lane's bits as a single, by the bits.
    fn half_bits_to_f32(&mut self, h: Value) -> Value {
        let half = self.b.module().types.half();
        let f32t = self.b.module().types.float();
        let x = self.b.bitcast(h, half);
        self.b.cast(CastOp::FPExt, x, f32t)
    }

    /// The pair of values an intrinsic that returns a tuple gives: a
    /// temporary of type `output` with its fields stored.
    fn pair(&mut self, output: Ty, first: Value, second: Value) -> R<Pv> {
        let out = self.temp(output)?;
        let l = self.layout(output)?;
        let (o0, o1) = (l.offset(0), l.offset(1));
        let a = self.offset(out.addr, o0);
        let ft = self.b.type_of(first);
        let sz0 = self.bits_of(ft) as u64 / 8;
        self.store_imm(first, a, sz0.max(1));
        let b = self.offset(out.addr, o1);
        let st = self.b.type_of(second);
        let sz1 = self.bits_of(st) as u64 / 8;
        self.store_imm(second, b, sz1.max(1));
        Ok(Pv::Place(out))
    }

    /// The vector at `o` and its lanes' shape, or the scalar the vector's
    /// lane 0 would be.
    fn arg_lane0(&mut self, o: Operand) -> R<Value> {
        let (a, s) = self.vec_arg(o)?;
        Ok(self.lane_at(a, 0, &s))
    }

    /// The intrinsics of AVX-512 and the later extensions.
    pub fn target_intrinsic_avx512(&mut self, key: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let scalar = |v: Value| Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(v) })));
        match key {
            // A comparison of floats by an immediate, as a mask.
            "mask.cmp.ps" | "mask.cmp.pd" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let imm = self.const_arg(args[2]).ok_or("a predicate that is not constant")?;
                let m = self.mask_arg(args[3])?;
                let ot = match self.repr(output)? {
                    super::Repr::Imm(t) => t,
                    _ => return Ok(None),
                };
                let mut acc = self.b.const_int(ot, 0);
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let c = self.b.fcmp(super::target_simd::cmp_predicate(imm), x, y);
                    let set = self.mbit(m, i);
                    let c = self.b.and(c, set);
                    let z = self.b.zext(c, ot);
                    let sh = self.b.const_int(ot, i as i64);
                    let bit = self.b.shl(z, sh);
                    acc = self.b.or(acc, bit);
                }
                scalar(acc)
            }
            // The lanes the mask picks, packed to the front (the rest from `src`).
            k if k.starts_with("mask.compress.") && !k.starts_with("mask.compress.store.") => {
                let (a, s) = self.vec_arg(args[0])?;
                let (src, _) = self.vec_arg(args[1])?;
                let m = self.mask_arg(args[2])?;
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, src, &s);
                let i32t = self.int_t(32);
                let mut idx = self.b.const_int(i32t, 0);
                for i in 0..s.lanes {
                    let set = self.mbit(m, i);
                    let x = self.lane_at(a, i, &s);
                    let at = self.lane_at_dyn(out.addr, idx, &s);
                    let old = self.load_imm(s.ety, at, s.esize);
                    let v = self.b.select(set, x, old);
                    self.store_imm(v, at, s.esize);
                    let one = self.b.const_int(i32t, 1);
                    let zero = self.b.const_int(i32t, 0);
                    let step = self.b.select(set, one, zero);
                    idx = self.b.add(idx, step);
                }
                Ok(Some(Pv::Place(out)))
            }
            k if k.starts_with("mask.compress.store.") => {
                let p = self.imm(args[0])?;
                let (a, s) = self.vec_arg(args[1])?;
                let m = self.mask_arg(args[2])?;
                let scratch = self.scratch_lane(&s)?;
                let i64t = self.int_t(64);
                let mut idx = self.b.const_int(i64t, 0);
                for i in 0..s.lanes {
                    let set = self.mbit(m, i);
                    let x = self.lane_at(a, i, &s);
                    let at = self.lane_at_dyn(p, idx, &s);
                    let at = self.b.select(set, at, scratch);
                    self.store_imm(x, at, 1);
                    let one = self.b.const_int(i64t, 1);
                    let zero = self.b.const_int(i64t, 0);
                    let step = self.b.select(set, one, zero);
                    idx = self.b.add(idx, step);
                }
                Ok(Some(Pv::Val(self.unit())))
            }
            // Consecutive lanes of `a` spread to the lanes the mask picks.
            k if k.starts_with("mask.expand.") && !k.starts_with("mask.expand.load.") => {
                let (a, s) = self.vec_arg(args[0])?;
                let (src, _) = self.vec_arg(args[1])?;
                let m = self.mask_arg(args[2])?;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                let mut idx = self.b.const_int(i64t, 0);
                for i in 0..s.lanes {
                    let set = self.mbit(m, i);
                    let at = self.lane_at_dyn(a, idx, &s);
                    let x = self.load_imm(s.ety, at, s.esize);
                    let y = self.lane_at(src, i, &s);
                    let v = self.b.select(set, x, y);
                    self.set_lane(v, out.addr, i, &s);
                    let one = self.b.const_int(i64t, 1);
                    let zero = self.b.const_int(i64t, 0);
                    let step = self.b.select(set, one, zero);
                    idx = self.b.add(idx, step);
                }
                Ok(Some(Pv::Place(out)))
            }
            k if k.starts_with("mask.expand.load.") => {
                let p = self.imm(args[0])?;
                let (src, s) = self.vec_arg(args[1])?;
                let m = self.mask_arg(args[2])?;
                let out = self.temp(output)?;
                let scratch = self.scratch_lane(&s)?;
                let i64t = self.int_t(64);
                let mut idx = self.b.const_int(i64t, 0);
                for i in 0..s.lanes {
                    let set = self.mbit(m, i);
                    let at = self.lane_at_dyn(p, idx, &s);
                    let at = self.b.select(set, at, scratch);
                    let x = self.load_imm(s.ety, at, 1);
                    let y = self.lane_at(src, i, &s);
                    let v = self.b.select(set, x, y);
                    self.set_lane(v, out.addr, i, &s);
                    let one = self.b.const_int(i64t, 1);
                    let zero = self.b.const_int(i64t, 0);
                    let step = self.b.select(set, one, zero);
                    idx = self.b.add(idx, step);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Lanes narrowed (cut, or saturated to signed or unsigned).
            k if k.starts_with("mask.pmov.") || k.starts_with("mask.pmovs.") || k.starts_with("mask.pmovus.") => {
                let to_mem = k.ends_with(".mem");
                let sat = if k.starts_with("mask.pmovus.") { 2 } else if k.starts_with("mask.pmovs.") { 1 } else { 0 };
                let (ptr, first) = if to_mem { (Some(self.imm(args[0])?), 1) } else { (None, 0) };
                let (a, sa) = self.vec_arg(args[first])?;
                let (src, m) = if to_mem { (None, self.mask_arg(args[2])?) } else { (Some(self.vec_arg(args[1])?.0), self.mask_arg(args[2])?) };
                let so = if to_mem {
                    // A narrow lane's size: the second letter of the pair.
                    let pair = k.trim_end_matches(".mem").rsplit('.').next().unwrap_or("");
                    let esize: u64 = match pair.as_bytes().get(1) {
                        Some(b'b') => 1,
                        Some(b'w') => 2,
                        _ => 4,
                    };
                    let ety = self.int_t(esize as u32 * 8);
                    Shape { lanes: sa.lanes, elem: sa.elem, ety, esize }
                } else {
                    self.simd_shape(output)?
                };
                let bits = so.esize as u32 * 8;
                let out = if to_mem { None } else { Some(self.temp(output)?) };
                let scratch = if to_mem { Some(self.scratch_lane(&so)?) } else { None };
                for i in 0..sa.lanes {
                    let x = self.lane_at(a, i, &sa);
                    let r = match sat {
                        0 => self.b.trunc(x, so.ety),
                        1 => {
                            let w = self.to64(x, true);
                            self.clamp_to(w, bits, true)
                        }
                        _ => {
                            let w = self.to64(x, false);
                            // Unsigned: above the top of the narrow range is the top.
                            let wt = w_type(self, w);
                            let top = self.b.const_int(wt, (1i64 << bits) - 1);
                            let over = self.b.icmp(ICmpPred::Ugt, w, top);
                            let c = self.b.select(over, top, w);
                            self.b.trunc(c, so.ety)
                        }
                    };
                    let set = self.mbit(m, i);
                    match (&out, ptr) {
                        (Some(o), _) => {
                            let old = self.lane_at(src.unwrap(), i, &so);
                            let v = self.b.select(set, r, old);
                            self.set_lane(v, o.addr, i, &so);
                        }
                        (None, Some(p)) => {
                            let at = self.offset(p, i as u64 * so.esize);
                            let at = self.b.select(set, at, scratch.unwrap());
                            self.store_imm(r, at, 1);
                        }
                        _ => {}
                    }
                }
                if let Some(o) = &out {
                    // The lanes the narrow ones do not reach are zero.
                    let total = self.layout(output)?.size / so.esize;
                    let zero = self.b.const_int(so.ety, 0);
                    for i in sa.lanes as u64..total {
                        self.set_lane(zero, o.addr, i as u32, &so);
                    }
                    return Ok(Some(Pv::Place(*o)));
                }
                Ok(Some(Pv::Val(self.unit())))
            }
            // Floats to integers, integers to floats, and floats to floats,
            // by lanes, with the lanes of `src` where the mask is clear.
            k if k.starts_with("mask.cvt") && !k.ends_with(".round") => self.masked_convert(k, args, output),
            "mask.cvtsd2ss.round" | "mask.cvtss2sd.round" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, sb) = self.vec_arg(args[1])?;
                let (src, _) = self.vec_arg(args[2])?;
                let m = self.mask_arg(args[3])?;
                let mode = round_of(self.const_arg(args[4]));
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, a, &sa);
                let x = self.lane_at(b, 0, &sb);
                let r = if key == "mask.cvtsd2ss.round" {
                    self.f64_to_f32(x, sa.ety, mode)?
                } else {
                    self.b.cast(CastOp::FPExt, x, sa.ety)
                };
                let old = self.lane_at(src, 0, &sa);
                let set = self.mbit(m, 0);
                let v = self.b.select(set, r, old);
                self.set_lane(v, out.addr, 0, &sa);
                Ok(Some(Pv::Place(out)))
            }
            // Scalar operations on lane 0 of `b`, the rest from `a`.
            "mask.sqrt.ss" | "mask.sqrt.sd" | "mask.max.ss.round" | "mask.max.sd.round" | "mask.min.ss.round" | "mask.min.sd.round" | "mask.getexp.ss"
            | "mask.getexp.sd" | "mask.scalef.ss" | "mask.scalef.sd" | "rcp14.ss" | "rcp14.sd" | "rsqrt14.ss" | "rsqrt14.sd" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let (src, _) = self.vec_arg(args[2])?;
                let m = self.mask_arg(args[3])?;
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, a, &s);
                let (x, y) = (self.lane_at(a, 0, &s), self.lane_at(b, 0, &s));
                let r = self.avx512_lane_op(key, x, y, &s)?;
                let old = self.lane_at(src, 0, &s);
                let set = self.mbit(m, 0);
                let v = self.b.select(set, r, old);
                self.set_lane(v, out.addr, 0, &s);
                Ok(Some(Pv::Place(out)))
            }
            // The same on every lane, with a mask and `src`.
            "mask.getexp.ps" | "mask.getexp.pd" | "rcp14.ps" | "rcp14.pd" | "rsqrt14.ps" | "rsqrt14.pd" | "mask.scalef.ps" | "mask.scalef.pd" => {
                let binary = key.starts_with("mask.scalef");
                let (a, s) = self.vec_arg(args[0])?;
                let (b, src_at) = if binary { (Some(self.vec_arg(args[1])?.0), 2) } else { (None, 1) };
                let (src, _) = self.vec_arg(args[src_at])?;
                let m = self.mask_arg(args[src_at + 1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let y = match b {
                        Some(b) => self.lane_at(b, i, &s),
                        None => x,
                    };
                    let r = self.avx512_lane_op(key, x, y, &s)?;
                    let old = self.lane_at(src, i, &s);
                    let set = self.mbit(m, i);
                    let v = self.b.select(set, r, old);
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Half to single.
            "mask.vcvtph2ps" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (src, ss) = self.vec_arg(args[1])?;
                let m = self.mask_arg(args[2])?;
                let out = self.temp(output)?;
                for i in 0..ss.lanes {
                    let h = self.lane_at(a, i, &sa);
                    let r = self.half_bits_to_f32(h);
                    let old = self.lane_at(src, i, &ss);
                    let set = self.mbit(m, i);
                    let v = self.b.select(set, r, old);
                    self.set_lane(v, out.addr, i, &ss);
                }
                Ok(Some(Pv::Place(out)))
            }
            // An integer vector to floats, with a rounding.
            k if k.starts_with("sitofp.round.") || k.starts_with("uitofp.round.") => {
                let signed = k.starts_with("sitofp");
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let mode = round_of(self.const_arg(args[1]));
                let out = self.temp(output)?;
                for i in 0..so.lanes {
                    let r = if i < sa.lanes {
                        let x = self.lane_at(a, i, &sa);
                        self.i2f(x, so.ety, mode, signed)?
                    } else {
                        self.b.const_float(so.ety, 0.0)
                    };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Lane 0 to an integer, rounded.
            "vcvtsd2si32" | "vcvtss2si32" | "vcvtsd2usi32" | "vcvtsd2usi64" | "vcvtss2usi32" | "vcvtss2usi64" | "cvttsd2usi" | "cvttsd2usi64" | "cvttss2usi"
            | "cvttss2usi64" | "vcvtsd2si64" | "vcvtss2si64" => {
                let x = self.arg_lane0(args[0])?;
                let signed = !key.contains("usi");
                let bits = if key.ends_with("64") { 64 } else { 32 };
                let mode = if key.starts_with("cvtt") { Round::Zero } else { round_of(self.const_arg(args[1])) };
                let r = self.f2i(x, mode, bits, signed)?;
                scalar(r)
            }
            // Lanes picked by an index.
            k if k.starts_with("permvar.") => {
                let (a, s) = self.vec_arg(args[0])?;
                let (idx, si) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let ix = self.lane_at(idx, i, &si);
                    let m = self.b.const_int(si.ety, s.lanes as i64 - 1);
                    let ix = self.b.and(ix, m);
                    let at = self.lane_at_dyn(a, ix, &s);
                    let v = self.load_imm(s.ety, at, s.esize);
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Lanes of two vectors picked by an index (its top bit says which).
            k if k.starts_with("vpermi2var.") => {
                let (a, s) = self.vec_arg(args[0])?;
                let (idx, si) = self.vec_arg(args[1])?;
                let (b, _) = self.vec_arg(args[2])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let ix = self.lane_at(idx, i, &si);
                    let m = self.b.const_int(si.ety, s.lanes as i64 - 1);
                    let low = self.b.and(ix, m);
                    let from_a = {
                        let at = self.lane_at_dyn(a, low, &s);
                        self.load_imm(s.ety, at, s.esize)
                    };
                    let from_b = {
                        let at = self.lane_at_dyn(b, low, &s);
                        self.load_imm(s.ety, at, s.esize)
                    };
                    let bit = self.b.const_int(si.ety, s.lanes as i64);
                    let sel = self.b.and(ix, bit);
                    let z = self.b.const_int(si.ety, 0);
                    let use_b = self.b.icmp(ICmpPred::Ne, sel, z);
                    let v = self.b.select(use_b, from_b, from_a);
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Dot products, added to an accumulator, of bytes or words.
            k if k.starts_with("vpdp") => self.dot_product(k, args, output),
            // 52-bit multiply-add, the low or high half of the 104-bit product.
            "vpmadd52l.uq" | "vpmadd52h.uq" => {
                let (acc, s) = self.vec_arg(args[0])?;
                let (x, _) = self.vec_arg(args[1])?;
                let (y, _) = self.vec_arg(args[2])?;
                let out = self.temp(output)?;
                let high = key == "vpmadd52h.uq";
                for i in 0..s.lanes {
                    let (d, a, b) = (self.lane_at(acc, i, &s), self.lane_at(x, i, &s), self.lane_at(y, i, &s));
                    let m52 = self.b.const_int(s.ety, (1i64 << 52) - 1);
                    let (a, b) = (self.b.and(a, m52), self.b.and(b, m52));
                    let m32 = self.b.const_int(s.ety, 0xffff_ffff);
                    let c32 = self.b.const_int(s.ety, 32);
                    let (al, ah) = (self.b.and(a, m32), self.b.lshr(a, c32));
                    let (bl, bh) = (self.b.and(b, m32), self.b.lshr(b, c32));
                    let p00 = self.b.mul(al, bl);
                    let p01 = self.b.mul(al, bh);
                    let p10 = self.b.mul(ah, bl);
                    let p11 = self.b.mul(ah, bh);
                    let mid = self.b.add(p01, p10);
                    let mid_lo = self.b.shl(mid, c32);
                    let lo = self.b.add(p00, mid_lo);
                    let carry = self.b.icmp(ICmpPred::Ult, lo, p00);
                    let c64 = self.b.zext(carry, s.ety);
                    let mid_hi = self.b.lshr(mid, c32);
                    let hi = self.b.add(p11, mid_hi);
                    let hi = self.b.add(hi, c64);
                    let part = if high {
                        let c52 = self.b.const_int(s.ety, 52);
                        let c12 = self.b.const_int(s.ety, 12);
                        let l = self.b.lshr(lo, c52);
                        let h = self.b.shl(hi, c12);
                        let v = self.b.or(l, h);
                        self.b.and(v, m52)
                    } else {
                        self.b.and(lo, m52)
                    };
                    let r = self.b.add(d, part);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // For each lane, the bits of the earlier lanes that are equal.
            "conflict.d" | "conflict.q" => {
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let mut acc = self.b.const_int(s.ety, 0);
                    for j in 0..i {
                        let y = self.lane_at(a, j, &s);
                        let eq = self.b.icmp(ICmpPred::Eq, x, y);
                        let z = self.b.zext(eq, s.ety);
                        let sh = self.b.const_int(s.ety, j as i64);
                        let bit = self.b.shl(z, sh);
                        acc = self.b.or(acc, bit);
                    }
                    self.set_lane(acc, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Bytes picked as 8-bit fields, at any bit offset, of each qword.
            "pmultishift.qb" => {
                let (ctl, s) = self.vec_arg(args[0])?;
                let (data, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                for i in 0..s.lanes {
                    let c = self.lane_at(ctl, i, &s);
                    let c = self.int_to(c, i64t, false);
                    let m = self.b.const_int(i64t, 63);
                    let c = self.b.and(c, m);
                    let q = self.offset(data, (i / 8 * 8) as u64);
                    let w = self.load_imm(i64t, q, 8);
                    // Rotate right by `c`.
                    let c64 = self.b.const_int(i64t, 64);
                    let back = self.b.sub(c64, c);
                    let back = self.b.and(back, m);
                    let (r, l) = (self.b.lshr(w, c), self.b.shl(w, back));
                    let zero = self.b.const_int(i64t, 0);
                    let nz = self.b.icmp(ICmpPred::Ne, c, zero);
                    let l = self.b.select(nz, l, zero);
                    let rot = self.b.or(r, l);
                    let v = self.b.trunc(rot, s.ety);
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Bits of each qword picked by the bytes of the other operand.
            "vpshufbitqmb" | "mask.vpshufbitqmb" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let (c, sc) = self.vec_arg(args[1])?;
                let m = match args.get(2) {
                    Some(&o) => self.mask_arg(o)?,
                    None => self.cint(64, -1),
                };
                let ot = match self.repr(output)? {
                    super::Repr::Imm(t) => t,
                    _ => return Ok(None),
                };
                let i64t = self.int_t(64);
                let mut acc = self.b.const_int(ot, 0);
                let _ = sa;
                for i in 0..sc.lanes {
                    let q = self.offset(a, (i / 8 * 8) as u64);
                    let w = self.load_imm(i64t, q, 8);
                    let ctl = self.lane_at(c, i, &sc);
                    let ctl = self.int_to(ctl, i64t, false);
                    let m63 = self.b.const_int(i64t, 63);
                    let ctl = self.b.and(ctl, m63);
                    let bit = self.b.lshr(w, ctl);
                    let one = self.b.const_int(i64t, 1);
                    let bit = self.b.and(bit, one);
                    let i1t = self.int_t(1);
                    let z = self.b.trunc(bit, i1t);
                    let set = self.mbit(m, i);
                    let v = self.b.and(z, set);
                    let wide = self.b.zext(v, ot);
                    let sh = self.b.const_int(ot, i as i64);
                    let placed = self.b.shl(wide, sh);
                    acc = self.b.or(acc, placed);
                }
                scalar(acc)
            }
            // Multiplication of bytes in GF(2^8), modulo x^8 + x^4 + x^3 + x + 1.
            "vgf2p8mulb" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let (mut x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let mut acc = self.b.const_int(s.ety, 0);
                    let (zero, one, seven) = (self.b.const_int(s.ety, 0), self.b.const_int(s.ety, 1), self.b.const_int(s.ety, 7));
                    let poly = self.b.const_int(s.ety, 0x1b);
                    for j in 0..8 {
                        let sh = self.b.const_int(s.ety, j);
                        let bit = self.b.lshr(y, sh);
                        let bit = self.b.and(bit, one);
                        let mask = self.b.sub(zero, bit);
                        let term = self.b.and(x, mask);
                        acc = self.b.xor(acc, term);
                        let hi = self.b.lshr(x, seven);
                        let red = self.b.mul(hi, poly);
                        let sh1 = self.b.shl(x, one);
                        x = self.b.xor(sh1, red);
                    }
                    self.set_lane(acc, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Single to bfloat16: the top half, rounded to nearest even.
            "avx512bf16.cvtneps2bf16" | "avx512bf16.cvtne2ps2bf16" | "cvtneps2bf16" | "cvtne2ps2bf16" => {
                let two = key.contains("ne2");
                let (a, sa) = self.vec_arg(args[0])?;
                let b = if two { Some(self.vec_arg(args[1])?.0) } else { None };
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let zero = self.b.const_int(so.ety, 0);
                for i in 0..so.lanes {
                    let r = if two {
                        // Lanes of `b` first, then those of `a`.
                        let (src, j) = if i < sa.lanes { (b.unwrap(), i) } else { (a, i - sa.lanes) };
                        let x = self.lane_at(src, j, &sa);
                        self.f32_to_bf16(x, &so)
                    } else if i < sa.lanes {
                        let x = self.lane_at(a, i, &sa);
                        self.f32_to_bf16(x, &so)
                    } else {
                        zero
                    };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // A dot product of bfloat16 pairs added to singles.
            "avx512bf16.dpbf16ps" | "dpbf16ps" => {
                let (src, s) = self.vec_arg(args[0])?;
                let (a, sa) = self.vec_arg(args[1])?;
                let (b, _) = self.vec_arg(args[2])?;
                let out = self.temp(output)?;
                let i32t = self.int_t(32);
                for i in 0..s.lanes {
                    let mut acc = self.lane_at(src, i, &s);
                    // The odd pair member first, as the architecture adds them.
                    for k in [1u32, 0] {
                        let (x, y) = (self.lane_at(a, 2 * i + k, &sa), self.lane_at(b, 2 * i + k, &sa));
                        let (x, y) = (self.bf16_to_f32(x, i32t, &s), self.bf16_to_f32(y, i32t, &s));
                        let p = self.b.binary(BinOp::FMul, x, y);
                        acc = self.b.binary(BinOp::FAdd, acc, p);
                    }
                    self.set_lane(acc, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Horizontal adds and subtracts of words, saturating.
            "phadd.sw" | "phsub.sw" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let per = 8u32;
                let wide = self.int_t(32);
                for g in 0..s.lanes / per {
                    for k in 0..per {
                        let (src, j) = if k < per / 2 { (a, g * per + 2 * k) } else { (b, g * per + 2 * (k - per / 2)) };
                        let (x, y) = (self.lane_at(src, j, &s), self.lane_at(src, j + 1, &s));
                        let (x, y) = (self.b.sext(x, wide), self.b.sext(y, wide));
                        let t = if key == "phadd.sw" { self.b.add(x, y) } else { self.b.sub(x, y) };
                        let r = self.clamp_to(t, 16, true);
                        self.set_lane(r, out.addr, g * per + k, &s);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // Arithmetic shift of qwords by a count in a vector's low qword.
            "psra.q" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, sc) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let count = self.lane_at(c, 0, &sc);
                let (m63, lim) = (self.b.const_int(s.ety, 63), self.b.const_int(s.ety, 63));
                let over = self.b.icmp(ICmpPred::Ugt, count, lim);
                let count = self.b.select(over, m63, count);
                for i in 0..s.lanes {
                    let x = self.lane_at(a, i, &s);
                    let r = self.b.ashr(x, count);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            "addcarry.32" | "addcarry.64" | "subborrow.32" | "subborrow.64" => {
                let bits = if key.ends_with("64") { 64 } else { 32 };
                let sub = key.starts_with("sub");
                let (c, x, y) = (self.imm(args[0])?, self.imm(args[1])?, self.imm(args[2])?);
                let wide = self.int_t(bits + 1);
                let t = self.int_t(bits);
                let i8t = self.int_t(8);
                let zero8 = self.b.const_int(i8t, 0);
                let cin = self.b.icmp(ICmpPred::Ne, c, zero8);
                let cw = self.b.zext(cin, wide);
                let (xw, yw) = (self.b.zext(x, wide), self.b.zext(y, wide));
                let sum = if sub { self.b.sub(xw, yw) } else { self.b.add(xw, yw) };
                let sum = if sub { self.b.sub(sum, cw) } else { self.b.add(sum, cw) };
                let sh = self.b.const_int(wide, bits as i64);
                let top = self.b.lshr(sum, sh);
                let one = self.b.const_int(wide, 1);
                let flag = self.b.and(top, one);
                let flag8 = self.b.trunc(flag, i8t);
                let low = self.b.trunc(sum, t);
                Ok(Some(self.pair(output, flag8, low)?))
            }
            "rdtscp" => {
                let t = self.int_t(64);
                let g = self.b.module().declare("llvm.x86.rdtsc", t, &[], false);
                let v = self.b.call(g, &[]).ok_or("rdtsc without a value")?;
                let aux = self.cint(32, 0);
                Ok(Some(self.pair(output, v, aux)?))
            }
            // AVX-NE-CONVERT: half or bfloat16 elements of memory as singles
            // (the even ones, the odd ones, or one to all lanes).
            k if k.starts_with("vbcstne") || k.starts_with("vcvtnee") || k.starts_with("vcvtneo") => {
                let p = self.imm(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let (i16t, i32t) = (self.int_t(16), self.int_t(32));
                let brain = k.contains("bf16");
                for i in 0..so.lanes {
                    let idx = if k.starts_with("vbcst") { 0 } else { 2 * i + u32::from(k.starts_with("vcvtneo")) };
                    let at = self.offset(p, idx as u64 * 2);
                    let h = self.load_imm(i16t, at, 2);
                    let r = if brain { self.bf16_to_f32(h, i32t, &so) } else { self.half_bits_to_f32(h) };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            "sha1nexte" | "sha1msg1" | "sha1msg2" | "sha256msg1" | "sha256msg2" | "sha256rnds2" | "sha1rnds4" => self.sha_ni(key, args, output),
            // Bit fields of a qword, by a length and an index in a byte.
            "sse4a.extrq" | "sse4a.insertq" | "sse4a.extrqi" | "sse4a.insertqi" => {
                let imm_form = key.ends_with('i');
                let extract = key.starts_with("sse4a.extrq");
                let (x, sx) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                let q0 = self.lane_at(x, 0, &sx);
                // The field's length and index: immediates, or bytes of the control vector.
                let (len, idx, y) = if imm_form {
                    let (li, ii) = if extract { (1, 2) } else { (2, 3) };
                    let l = self.const_arg(args[li]).ok_or("a length that is not constant")? & 63;
                    let i = self.const_arg(args[ii]).ok_or("an index that is not constant")? & 63;
                    let y = if extract { x } else { self.vec_arg(args[1])?.0 };
                    (self.cint(64, l as i64), self.cint(64, i as i64), y)
                } else {
                    let (y, _) = self.vec_arg(args[1])?;
                    let (len_at, idx_at) = if extract { (0u64, 1u64) } else { (8, 9) };
                    let ctl = |fx: &mut Self, at: u64| -> Value {
                        let p = fx.offset(y, at);
                        let i8t = fx.int_t(8);
                        let v = fx.load_imm(i8t, p, 1);
                        let w = fx.b.zext(v, i64t);
                        let m = fx.b.const_int(i64t, 63);
                        fx.b.and(w, m)
                    };
                    (ctl(self, len_at), ctl(self, idx_at), y)
                };
                // A length of 0 means 64: a mask of `len` ones, or all of them.
                let ones = self.b.const_int(i64t, -1);
                let zero = self.b.const_int(i64t, 0);
                let c64 = self.b.const_int(i64t, 64);
                let sh = self.b.sub(c64, len);
                let m = self.b.lshr(ones, sh);
                let is0 = self.b.icmp(ICmpPred::Eq, len, zero);
                let mask = self.b.select(is0, ones, m);
                let r = if extract {
                    let v = self.b.lshr(q0, idx);
                    self.b.and(v, mask)
                } else {
                    let q1 = self.lane_at(y, 0, &sx);
                    let field = self.b.and(q1, mask);
                    let placed = self.b.shl(field, idx);
                    let hole = self.b.shl(mask, idx);
                    let nh = self.b.xor(hole, ones);
                    let kept = self.b.and(q0, nh);
                    self.b.or(kept, placed)
                };
                self.set_lane(r, out.addr, 0, &sx);
                self.set_lane(zero, out.addr, 1, &sx);
                Ok(Some(Pv::Place(out)))
            }
            _ => Ok(None),
        }
    }

    /// One lane of the operations that have a single, floating form.
    fn avx512_lane_op(&mut self, key: &str, x: Value, y: Value, s: &Shape) -> R<Value> {
        let one = self.b.const_float(s.ety, 1.0);
        Ok(match key {
            "mask.sqrt.ss" | "mask.sqrt.sd" => self.simd_call("sqrt", s.ety, &[y], &[])?,
            "mask.max.ss.round" | "mask.max.sd.round" => {
                let c = self.b.fcmp(FCmpPred::Ogt, x, y);
                self.b.select(c, x, y)
            }
            "mask.min.ss.round" | "mask.min.sd.round" => {
                let c = self.b.fcmp(FCmpPred::Olt, x, y);
                self.b.select(c, x, y)
            }
            "rcp14.ss" | "rcp14.sd" => self.b.binary(BinOp::FDiv, one, y),
            "rcp14.ps" | "rcp14.pd" => self.b.binary(BinOp::FDiv, one, x),
            "rsqrt14.ss" | "rsqrt14.sd" => {
                let r = self.simd_call("sqrt", s.ety, &[y], &[])?;
                self.b.binary(BinOp::FDiv, one, r)
            }
            "rsqrt14.ps" | "rsqrt14.pd" => {
                let r = self.simd_call("sqrt", s.ety, &[x], &[])?;
                self.b.binary(BinOp::FDiv, one, r)
            }
            "mask.getexp.ss" | "mask.getexp.sd" => self.getexp(y, s)?,
            "mask.getexp.ps" | "mask.getexp.pd" => self.getexp(x, s)?,
            // `a * 2^floor(b)`: the scalar forms scale lane 0 of `a` by lane 0 of `b`.
            _ => self.scalef(x, y, s)?,
        })
    }

    /// The exponent of `x` as a float: `floor(log2 |x|)`; for zero minus
    /// infinity, for infinity infinity, and a not-a-number made quiet.
    fn getexp(&mut self, x: Value, s: &Shape) -> R<Value> {
        let (bits, mant, bias): (u32, u32, i64) = if s.esize == 8 { (64, 52, 1023) } else { (32, 23, 127) };
        let it = self.int_t(bits);
        let b = self.b.bitcast(x, it);
        let emax = (1i64 << (bits - 1 - mant)) - 1;
        let msh = self.b.const_int(it, mant as i64);
        let e = {
            let sh = self.b.lshr(b, msh);
            let m = self.b.const_int(it, emax);
            self.b.and(sh, m)
        };
        let frac = {
            let m = self.b.const_int(it, (1i64 << mant) - 1);
            self.b.and(b, m)
        };
        let zero = self.b.const_int(it, 0);
        let e_is0 = self.b.icmp(ICmpPred::Eq, e, zero);
        let e_max = {
            let m = self.b.const_int(it, emax);
            self.b.icmp(ICmpPred::Eq, e, m)
        };
        let frac0 = self.b.icmp(ICmpPred::Eq, frac, zero);
        // A normal number: the biased exponent less the bias.
        let normal = {
            let k = self.b.const_int(it, bias);
            self.b.sub(e, k)
        };
        // A subnormal one: where its top bit is.
        let lz = {
            let no = self.bit(0);
            self.simd_call("ctlz", it, &[frac], &[no])?
        };
        let sub = {
            // exponent = (1 - bias) - (lz - (bits - mant))
            let k = self.b.const_int(it, 1 - bias + (bits - mant) as i64);
            self.b.sub(k, lz)
        };
        let ex = self.b.select(e_is0, sub, normal);
        let r = self.b.cast(CastOp::SIToFP, ex, s.ety);
        let ninf = self.b.const_float(s.ety, f64::NEG_INFINITY);
        let pinf = self.b.const_float(s.ety, f64::INFINITY);
        let zero_in = self.b.and(e_is0, frac0);
        let r = self.b.select(zero_in, ninf, r);
        let inf_in = self.b.and(e_max, frac0);
        let r = self.b.select(inf_in, pinf, r);
        // Not a number: quiet.
        let nan_in = {
            let nz = self.b.icmp(ICmpPred::Ne, frac, zero);
            self.b.and(e_max, nz)
        };
        let quiet = {
            let q = self.b.const_int(it, 1i64 << (mant - 1));
            let v = self.b.or(b, q);
            self.b.bitcast(v, s.ety)
        };
        Ok(self.b.select(nan_in, quiet, r))
    }

    /// `x * 2^floor(y)`, in steps so the power of two is always a float.
    fn scalef(&mut self, x: Value, y: Value, s: &Shape) -> R<Value> {
        let (bits, mant, bias, step): (u32, u32, i64, i64) = if s.esize == 8 { (64, 52, 1023, 1000) } else { (32, 23, 127, 100) };
        let it = self.int_t(bits);
        let fl = self.simd_call("floor", s.ety, &[y], &[])?;
        // Clamped to what three steps can reach.
        let lim = (3 * step) as f64;
        let lo = self.b.const_float(s.ety, -lim);
        let hi = self.b.const_float(s.ety, lim);
        let c1 = self.b.fcmp(FCmpPred::Olt, fl, lo);
        let fl = self.b.select(c1, lo, fl);
        let c2 = self.b.fcmp(FCmpPred::Ogt, fl, hi);
        let fl = self.b.select(c2, hi, fl);
        let nan = self.b.fcmp(FCmpPred::Uno, fl, fl);
        let n0 = self.b.cast(CastOp::FPToSI, fl, it);
        let z = self.b.const_int(it, 0);
        let mut n = self.b.select(nan, z, n0);
        let mut r = x;
        for _ in 0..3 {
            let (lo, hi) = (self.b.const_int(it, -step), self.b.const_int(it, step));
            let c = self.b.icmp(ICmpPred::Slt, n, lo);
            let p = self.b.select(c, lo, n);
            let c = self.b.icmp(ICmpPred::Sgt, p, hi);
            let p = self.b.select(c, hi, p);
            n = self.b.sub(n, p);
            let biased = {
                let k = self.b.const_int(it, bias);
                self.b.add(p, k)
            };
            let sh = self.b.const_int(it, mant as i64);
            let pb = self.b.shl(biased, sh);
            let pow = self.b.bitcast(pb, s.ety);
            r = self.b.binary(BinOp::FMul, r, pow);
        }
        // A not-a-number count makes a not-a-number.
        let q = self.b.const_float(s.ety, f64::NAN);
        let ynan = self.b.fcmp(FCmpPred::Uno, y, y);
        Ok(self.b.select(ynan, q, r))
    }

    /// A single as a bfloat16 (its top half), rounded to nearest even.
    fn f32_to_bf16(&mut self, x: Value, so: &Shape) -> Value {
        let i32t = self.int_t(32);
        let b = self.b.bitcast(x, i32t);
        let c16 = self.b.const_int(i32t, 16);
        let one = self.b.const_int(i32t, 1);
        let top = self.b.lshr(b, c16);
        let lsb = self.b.and(top, one);
        let bias = self.b.const_int(i32t, 0x7fff);
        let rounded = {
            let t = self.b.add(b, bias);
            let t = self.b.add(t, lsb);
            self.b.lshr(t, c16)
        };
        let nan = self.b.fcmp(FCmpPred::Uno, x, x);
        let quiet = {
            let q = self.b.const_int(i32t, 0x40);
            self.b.or(top, q)
        };
        let r = self.b.select(nan, quiet, rounded);
        self.b.trunc(r, so.ety)
    }

    /// A bfloat16 lane as a single (its bits shifted up).
    fn bf16_to_f32(&mut self, h: Value, i32t: TypeId, s: &Shape) -> Value {
        let w = self.b.zext(h, i32t);
        let c16 = self.b.const_int(i32t, 16);
        let b = self.b.shl(w, c16);
        self.b.bitcast(b, s.ety)
    }

    /// The conversions of the `mask.cvt*` intrinsics, by name:
    /// `cvt<t?><src>2<dst>`, with `t` for truncation.
    fn masked_convert(&mut self, k: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let name = k.trim_start_matches("mask.cvt");
        let (trunc, name) = match name.strip_prefix('t') {
            Some(n) if !n.is_empty() && !n.starts_with("2") => (true, n),
            _ => (false, name),
        };
        let Some((from, to)) = name.split_once('2') else { return Ok(None) };
        let (a, sa) = self.vec_arg(args[0])?;
        let (src, _) = self.vec_arg(args[1])?;
        let m = self.mask_arg(args[2])?;
        let so = self.simd_shape(output)?;
        // The rounding is an operand of the widest forms; the narrow ones use the default.
        let mode = if trunc { Round::Zero } else { round_of(args.get(3).and_then(|&o| self.const_arg(o))) };
        let out = self.temp(output)?;
        let float_from = matches!(from, "pd" | "ps");
        let float_to = matches!(to, "pd" | "ps");
        let signed = !to.starts_with('u');
        let zero = self.zero_lane(&so);
        for i in 0..so.lanes {
            if i >= sa.lanes {
                self.set_lane(zero, out.addr, i, &so);
                continue;
            }
            let x = self.lane_at(a, i, &sa);
            let r = match (float_from, float_to) {
                (true, false) => self.f2i(x, mode, so.esize as u32 * 8, signed)?,
                (false, true) => {
                    let signed_in = !from.starts_with('u');
                    self.i2f(x, so.ety, mode, signed_in)?
                }
                (true, true) => {
                    if sa.esize < so.esize {
                        self.b.cast(CastOp::FPExt, x, so.ety)
                    } else {
                        self.f64_to_f32(x, so.ety, mode)?
                    }
                }
                _ => return Ok(None),
            };
            let old = self.lane_at(src, i, &so);
            let set = self.mbit(m, i);
            let v = self.b.select(set, r, old);
            self.set_lane(v, out.addr, i, &so);
        }
        Ok(Some(Pv::Place(out)))
    }

    /// `vpdp{b,w}{s,u}{s,u}d[s]`: groups of bytes (four) or words (two)
    /// multiplied in pairs and added to a dword of the accumulator; the
    /// operands' signs are the letters, and a trailing `s` saturates.
    fn dot_product(&mut self, k: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let rest = k.strip_prefix("vpdp").unwrap_or(k);
        let b = rest.as_bytes();
        let (bytes, a_signed, b_signed, sat) = match (b.first(), b.get(1), b.get(2), b.get(3), b.get(4)) {
            (Some(&w), Some(&sa), Some(&sb), Some(b'd'), tail) if (w == b'b' || w == b'w') && (sa == b's' || sa == b'u') && (sb == b's' || sb == b'u') => {
                (w == b'b', sa == b's', sb == b's', tail == Some(&b's'))
            }
            _ => return Ok(None),
        };
        let (acc, s) = self.vec_arg(args[0])?;
        let (x, sx) = self.vec_arg(args[1])?;
        let (y, _) = self.vec_arg(args[2])?;
        let out = self.temp(output)?;
        let per = if bytes { 4 } else { 2 };
        let i64t = self.int_t(64);
        let unsigned_sat = !a_signed && !b_signed;
        for i in 0..s.lanes {
            let d = self.lane_at(acc, i, &s);
            let mut sum = if unsigned_sat { self.b.zext(d, i64t) } else { self.b.sext(d, i64t) };
            for j in 0..per {
                let (p, q) = (self.lane_at(x, per * i + j, &sx), self.lane_at(y, per * i + j, &sx));
                let p = if a_signed { self.b.sext(p, i64t) } else { self.b.zext(p, i64t) };
                let q = if b_signed { self.b.sext(q, i64t) } else { self.b.zext(q, i64t) };
                let t = self.b.mul(p, q);
                sum = self.b.add(sum, t);
            }
            let r = if sat { self.clamp_to_sign(sum, 32, !unsigned_sat) } else { self.b.trunc(sum, s.ety) };
            self.set_lane(r, out.addr, i, &s);
        }
        Ok(Some(Pv::Place(out)))
    }

    /// `v` (a signed 64-bit value) saturated to `bits` bits, signed or not.
    fn clamp_to_sign(&mut self, v: Value, bits: u32, signed: bool) -> Value {
        self.clamp_to(v, bits, signed)
    }

    /// The SHA-1 and SHA-256 instructions.
    fn sha_ni(&mut self, key: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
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
        // Dwords are indexed from the low end: [0] is bits 31:0.
        let a = load4(self, args[0])?;
        let b = load4(self, args[1])?;
        let sigma = |fx: &mut Self, x: Value, r1: i64, r2: i64, third: i64, shift_not_rot: bool| -> Value {
            let (a1, a2) = (fx.ror32(x, r1), fx.ror32(x, r2));
            let c = if shift_not_rot {
                let sh = fx.b.const_int(i32t, third);
                fx.b.lshr(x, sh)
            } else {
                fx.ror32(x, third)
            };
            let t = fx.b.xor(a1, a2);
            fx.b.xor(t, c)
        };
        match key {
            "sha1nexte" => {
                let e = self.rol32(a[3], 30);
                let top = self.b.add(b[3], e);
                Ok(Some(store4(self, [b[0], b[1], b[2], top])?))
            }
            "sha1msg1" => {
                // W0..W3 are a's dwords from the top; W4, W5 are b's top two.
                let (w0, w1, w2, w3, w4, w5) = (a[3], a[2], a[1], a[0], b[3], b[2]);
                let r3 = self.b.xor(w2, w0);
                let r2 = self.b.xor(w3, w1);
                let r1 = self.b.xor(w4, w2);
                let r0 = self.b.xor(w5, w3);
                Ok(Some(store4(self, [r0, r1, r2, r3])?))
            }
            "sha1msg2" => {
                let (w13, w14, w15) = (b[2], b[1], b[0]);
                let t16 = self.b.xor(a[3], w13);
                let w16 = self.rol32(t16, 1);
                let t17 = self.b.xor(a[2], w14);
                let w17 = self.rol32(t17, 1);
                let t18 = self.b.xor(a[1], w15);
                let w18 = self.rol32(t18, 1);
                let t19 = self.b.xor(a[0], w16);
                let w19 = self.rol32(t19, 1);
                Ok(Some(store4(self, [w19, w18, w17, w16])?))
            }
            "sha1rnds4" => {
                let func = self.const_arg(args[2]).ok_or("a round function that is not constant")? & 3;
                let (mut va, mut vb, mut vc, mut vd) = (a[3], a[2], a[1], a[0]);
                let mut e = self.b.const_int(i32t, 0);
                let w = [b[3], b[2], b[1], b[0]];
                let kconst = [0x5A82_7999u32, 0x6ED9_EBA1, 0x8F1B_BCDC, 0xCA62_C1D6][func as usize];
                for i in 0..4 {
                    let f = match func {
                        0 => {
                            let ones = self.b.const_int(i32t, -1);
                            let nb = self.b.xor(vb, ones);
                            let (t1, t2) = (self.b.and(vb, vc), self.b.and(nb, vd));
                            self.b.xor(t1, t2)
                        }
                        2 => {
                            let (t1, t2, t3) = (self.b.and(vb, vc), self.b.and(vb, vd), self.b.and(vc, vd));
                            let t = self.b.xor(t1, t2);
                            self.b.xor(t, t3)
                        }
                        _ => {
                            let t = self.b.xor(vb, vc);
                            self.b.xor(t, vd)
                        }
                    };
                    let ra = self.rol32(va, 5);
                    let kv = self.b.const_int(i32t, kconst as i32 as i64);
                    let mut t = self.b.add(f, ra);
                    t = self.b.add(t, w[i]);
                    t = self.b.add(t, e);
                    t = self.b.add(t, kv);
                    e = vd;
                    vd = vc;
                    vc = self.rol32(vb, 30);
                    vb = va;
                    va = t;
                }
                Ok(Some(store4(self, [vd, vc, vb, va])?))
            }
            "sha256msg1" => {
                // W0..W3 are a's dwords from the low end; W4 is b's lowest.
                let w = [a[0], a[1], a[2], a[3], b[0]];
                let mut r = [w[0]; 4];
                for i in 0..4 {
                    let s0 = sigma(self, w[i + 1], 7, 18, 3, true);
                    r[i] = self.b.add(w[i], s0);
                }
                Ok(Some(store4(self, r)?))
            }
            "sha256msg2" => {
                let (w14, w15) = (b[2], b[3]);
                let s16 = sigma(self, w14, 17, 19, 10, true);
                let w16 = self.b.add(a[0], s16);
                let s17 = sigma(self, w15, 17, 19, 10, true);
                let w17 = self.b.add(a[1], s17);
                let s18 = sigma(self, w16, 17, 19, 10, true);
                let w18 = self.b.add(a[2], s18);
                let s19 = sigma(self, w17, 17, 19, 10, true);
                let w19 = self.b.add(a[3], s19);
                Ok(Some(store4(self, [w16, w17, w18, w19])?))
            }
            "sha256rnds2" => {
                // `a` is CDGH, `b` is ABEF, `k` the two round constants added to W.
                let wk = load4(self, args[2])?;
                let (mut va, mut vb, mut vc, mut vd) = (b[3], b[2], a[3], a[2]);
                let (mut ve, mut vf, mut vg, mut vh) = (b[1], b[0], a[1], a[0]);
                for i in 0..2 {
                    let s1 = sigma(self, ve, 6, 11, 25, false);
                    let ones = self.b.const_int(i32t, -1);
                    let ne = self.b.xor(ve, ones);
                    let (t1, t2) = (self.b.and(ve, vf), self.b.and(ne, vg));
                    let ch = self.b.xor(t1, t2);
                    let s0 = sigma(self, va, 2, 13, 22, false);
                    let (m1, m2, m3) = (self.b.and(va, vb), self.b.and(va, vc), self.b.and(vb, vc));
                    let mj = self.b.xor(m1, m2);
                    let maj = self.b.xor(mj, m3);
                    let mut t = self.b.add(ch, s1);
                    t = self.b.add(t, wk[i]);
                    t = self.b.add(t, vh);
                    let new_e = self.b.add(t, vd);
                    let t2 = self.b.add(maj, s0);
                    let new_a = self.b.add(t, t2);
                    vh = vg;
                    vg = vf;
                    vf = ve;
                    ve = new_e;
                    vd = vc;
                    vc = vb;
                    vb = va;
                    va = new_a;
                }
                Ok(Some(store4(self, [vf, ve, vb, va])?))
            }
            _ => Ok(None),
        }
    }
}

/// The type of `v`.
fn w_type(fx: &mut Fx<'_, '_, '_, '_>, v: Value) -> TypeId {
    fx.b.type_of(v)
}
