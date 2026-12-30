//! The `simd_*` compiler intrinsics (`core::intrinsics::simd`): operations
//! on `repr(simd)` vectors, which are kept in memory like any aggregate.
//!
//! Each works lane by lane: the lanes of its operands are loaded from their
//! addresses, the scalar operation is built with the IR's scalar
//! instructions, and the result is stored in a slot (`Pv::Place`). The
//! optimiser turns the straight-line code into registers; vector
//! instructions are not used, so nothing here depends on how well the code
//! generator handles `<N x T>` types.

use super::Repr;
use super::body::{Fx, Operand, Pv, R, Val};
use crate::ty::{Ty, TyKind};
use epitome_ir::module::{BinOp, CastOp, FCmpPred, ICmpPred, Value};
use epitome_ir::types::{Type, TypeId};

/// The shape of a vector type: its lane count and its lanes' type.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub(super) lanes: u32,
    pub(super) elem: Ty,
    /// The IR type of a lane.
    pub(super) ety: TypeId,
    /// A lane's size in bytes.
    pub(super) esize: u64,
}

/// How a lane's type is worked on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Signed,
    Unsigned,
    Float,
    Pointer,
}

impl Fx<'_, '_, '_, '_> {
    /// The lane count and lane type of vector type `t`: the fields of a
    /// `repr(simd)` struct, or the elements of its one array field.
    pub(super) fn simd_shape(&mut self, t: Ty) -> R<Shape> {
        let tcx = self.cx.tcx;
        let TyKind::Adt(d, _) = tcx.kind(t) else {
            return Err(format!("a vector was wanted, not {}", tcx.display(self.cx.r, t)));
        };
        let n = tcx.adts.get(&d).and_then(|a| a.variants.first()).map_or(0, |v| v.fields.len());
        let f0 = self.field_ty(t, 0, 0)?;
        let (lanes, elem) = match tcx.kind(f0) {
            TyKind::Array(e, c) if n == 1 => {
                let k = self.cx.lcx.eval_const(c, &Default::default()).ok_or("a vector of an unknown length")?;
                (k as u32, e)
            }
            _ => (n as u32, f0),
        };
        let Repr::Imm(ety) = self.repr(elem)? else { return Err("a vector of lanes that are not scalars".into()) };
        let esize = self.layout(elem)?.size;
        Ok(Shape { lanes, elem, ety, esize })
    }

    pub(super) fn lane_kind(&self, elem: Ty) -> Kind {
        match self.cx.tcx.kind(elem) {
            TyKind::Int(_) => Kind::Signed,
            TyKind::Float(_) => Kind::Float,
            TyKind::Ptr(..) | TyKind::Ref(..) | TyKind::FnPtr(_) => Kind::Pointer,
            _ => Kind::Unsigned,
        }
    }

    pub(super) fn lane_at(&mut self, base: Value, i: u32, s: &Shape) -> Value {
        let a = self.offset(base, i as u64 * s.esize);
        self.load_imm(s.ety, a, s.esize)
    }

    pub(super) fn set_lane(&mut self, v: Value, base: Value, i: u32, s: &Shape) {
        let a = self.offset(base, i as u64 * s.esize);
        self.store_imm(v, a, s.esize);
    }

    /// The address of lane `i` (a value) of the vector at `base`.
    pub(super) fn lane_at_dyn(&mut self, base: Value, i: Value, s: &Shape) -> Value {
        let i64t = self.b.module().types.int(64);
        let i = self.int_to(i, i64t, false);
        let sz = self.b.const_int(i64t, s.esize as i64);
        let off = self.b.mul(i, sz);
        let i8t = self.i8t();
        self.b.gep(i8t, base, &[off])
    }

    pub(super) fn bits_of(&mut self, t: TypeId) -> u32 {
        match self.b.module().types.get(t) {
            Type::Int(n) => *n,
            Type::Half => 16,
            Type::Float => 32,
            Type::Double => 64,
            _ => 64,
        }
    }

    /// A call of the LLVM intrinsic `llvm.<op>.<suffix>` on `vals` (of one
    /// type, the result's).
    pub(super) fn simd_call(&mut self, op: &str, ty: TypeId, vals: &[Value], extra: &[Value]) -> R<Value> {
        let suffix = match self.b.module().types.get(ty).clone() {
            Type::Int(n) => format!("i{n}"),
            Type::Half => "f16".to_string(),
            Type::Float => "f32".to_string(),
            Type::Double => "f64".to_string(),
            Type::Fp128 => "f128".to_string(),
            _ => return Err(format!("`{op}` of a lane type not supported")),
        };
        let mut tys: Vec<TypeId> = vals.iter().map(|&v| self.b.type_of(v)).collect();
        let mut args = vals.to_vec();
        for &e in extra {
            tys.push(self.b.type_of(e));
            args.push(e);
        }
        let g = self.b.module().declare(&format!("llvm.{op}.{suffix}"), ty, &tys, false);
        self.b.call(g, &args).ok_or_else(|| "an intrinsic without a value".into())
    }

    /// The value of `name` on one lane of each operand.
    pub(super) fn lane_op(&mut self, name: &str, s: &Shape, k: Kind, v: &[Value]) -> R<Value> {
        let float = k == Kind::Float;
        let signed = k == Kind::Signed;
        Ok(match name {
            "add" => self.b.binary(if float { BinOp::FAdd } else { BinOp::Add }, v[0], v[1]),
            "sub" => self.b.binary(if float { BinOp::FSub } else { BinOp::Sub }, v[0], v[1]),
            "mul" => self.b.binary(if float { BinOp::FMul } else { BinOp::Mul }, v[0], v[1]),
            "div" => self.b.binary(if float { BinOp::FDiv } else if signed { BinOp::SDiv } else { BinOp::UDiv }, v[0], v[1]),
            "rem" => self.b.binary(if float { BinOp::FRem } else if signed { BinOp::SRem } else { BinOp::URem }, v[0], v[1]),
            "shl" => self.b.shl(v[0], v[1]),
            "shr" => {
                if signed {
                    self.b.ashr(v[0], v[1])
                } else {
                    self.b.lshr(v[0], v[1])
                }
            }
            "and" => self.b.and(v[0], v[1]),
            "or" => self.b.or(v[0], v[1]),
            "xor" => self.b.xor(v[0], v[1]),
            "neg" => {
                if float {
                    self.b.fneg(v[0])
                } else {
                    let z = self.b.const_int(s.ety, 0);
                    self.b.sub(z, v[0])
                }
            }
            "fabs" | "fsqrt" | "floor" | "ceil" | "trunc" | "round" | "fsin" | "fcos" | "fexp" | "fexp2" | "flog" | "flog2" | "flog10" => {
                let op = match name {
                    "fsqrt" => "sqrt",
                    "fsin" => "sin",
                    "fcos" => "cos",
                    "fexp" => "exp",
                    "fexp2" => "exp2",
                    "flog" => "log",
                    "flog2" => "log2",
                    "flog10" => "log10",
                    n => n,
                };
                self.simd_call(op, s.ety, &[v[0]], &[])?
            }
            "fmax" => self.simd_call("maxnum", s.ety, &[v[0], v[1]], &[])?,
            "fmin" => self.simd_call("minnum", s.ety, &[v[0], v[1]], &[])?,
            "round_ties_even" => self.simd_call("roundeven", s.ety, &[v[0]], &[])?,
            "fma" | "relaxed_fma" => self.simd_call("fma", s.ety, &[v[0], v[1], v[2]], &[])?,
            "minimum_number_nsz" => self.simd_call("minnum", s.ety, &[v[0], v[1]], &[])?,
            "maximum_number_nsz" => self.simd_call("maxnum", s.ety, &[v[0], v[1]], &[])?,
            "saturating_add" | "saturating_sub" => {
                let op = format!("{}{}.sat", if signed { 's' } else { 'u' }, if name.ends_with("add") { "add" } else { "sub" });
                self.simd_call(&op, s.ety, &[v[0], v[1]], &[])?
            }
            "bswap" | "bitreverse" | "ctpop" => self.simd_call(name, s.ety, &[v[0]], &[])?,
            "ctlz" | "cttz" => {
                let i1 = self.b.module().types.int(1);
                let no = self.b.const_int(i1, 0);
                self.simd_call(name, s.ety, &[v[0]], &[no])?
            }
            "funnel_shl" => self.simd_call("fshl", s.ety, &[v[0], v[1], v[2]], &[])?,
            "funnel_shr" => self.simd_call("fshr", s.ety, &[v[0], v[1], v[2]], &[])?,
            "carryless_mul" => {
                // The product of polynomials over GF(2): for each bit of
                // `b`, `a` shifted by it, if the bit is set.
                let bits = self.bits_of(s.ety);
                let zero = self.b.const_int(s.ety, 0);
                let one = self.b.const_int(s.ety, 1);
                let mut acc = zero;
                for j in 0..bits {
                    let amount = self.b.const_int(s.ety, j as i64);
                    let bit = {
                        let sh = self.b.lshr(v[1], amount);
                        self.b.and(sh, one)
                    };
                    let mask = self.b.sub(zero, bit);
                    let shifted = self.b.shl(v[0], amount);
                    let term = self.b.and(shifted, mask);
                    acc = self.b.xor(acc, term);
                }
                acc
            }
            _ => return Err(format!("intrinsic `simd_{name}` is not supported yet")),
        })
    }

    /// A comparison of two lanes, as an `i1`.
    fn lane_cmp(&mut self, name: &str, k: Kind, a: Value, b: Value) -> Value {
        match k {
            Kind::Float => {
                let p = match name {
                    "eq" => FCmpPred::Oeq,
                    "ne" => FCmpPred::Une,
                    "lt" => FCmpPred::Olt,
                    "le" => FCmpPred::Ole,
                    "gt" => FCmpPred::Ogt,
                    _ => FCmpPred::Oge,
                };
                self.b.fcmp(p, a, b)
            }
            _ => {
                let s = k == Kind::Signed;
                let p = match (name, s) {
                    ("eq", _) => ICmpPred::Eq,
                    ("ne", _) => ICmpPred::Ne,
                    ("lt", true) => ICmpPred::Slt,
                    ("lt", false) => ICmpPred::Ult,
                    ("le", true) => ICmpPred::Sle,
                    ("le", false) => ICmpPred::Ule,
                    ("gt", true) => ICmpPred::Sgt,
                    ("gt", false) => ICmpPred::Ugt,
                    (_, true) => ICmpPred::Sge,
                    (_, false) => ICmpPred::Uge,
                };
                self.b.icmp(p, a, b)
            }
        }
    }

    /// Whether a mask lane is set: its top bit.
    pub(super) fn mask_lane(&mut self, m: Value) -> Value {
        let t = self.b.type_of(m);
        let zero = self.b.const_int(t, 0);
        self.b.icmp(ICmpPred::Slt, m, zero)
    }

    /// The address of a scratch lane, for a masked-off access to land on.
    pub(super) fn scratch_lane(&mut self, s: &Shape) -> R<Value> {
        let i8t = self.i8t();
        let arr = self.b.module().types.array(s.esize.max(1), i8t);
        let here = self.b.current_block();
        let e = self.entry(); self.b.at(e);
        let ptr = self.ptr_t();
        let addr = self
            .b
            .push(
                epitome_ir::module::Op::Alloca {
                    inalloca: false,
                    ty: arr,
                    count: None,
                    align: epitome_ir::module::Align::new(s.esize.max(1)),
                    addrspace: None,
                },
                Some(ptr),
            )
            .unwrap();
        if let Some(h) = here {
            self.b.at(h);
        }
        Ok(addr)
    }

    /// A call of a `simd_*` intrinsic.
    pub fn simd(&mut self, name: &str, targs: &[Ty], args: Vec<Operand>, output: Ty) -> R<Pv> {
        let n = name.strip_prefix("simd_").unwrap_or(name);
        let tcx = self.cx.tcx;
        match n {
            // One value from each operand's lane i, of the result's shape.
            "add" | "sub" | "mul" | "div" | "rem" | "shl" | "shr" | "and" | "or" | "xor" | "neg" | "fabs" | "fsqrt" | "floor" | "ceil"
            | "trunc" | "round" | "round_ties_even" | "fsin" | "fcos" | "fexp" | "fexp2" | "flog" | "flog2" | "flog10" | "fma"
            | "relaxed_fma" | "fmax" | "fmin" | "minimum_number_nsz" | "maximum_number_nsz" | "saturating_add" | "saturating_sub" | "bswap"
            | "bitreverse" | "ctpop" | "ctlz" | "cttz" | "funnel_shl" | "funnel_shr" | "carryless_mul" => {
                let s = self.simd_shape(output)?;
                let k = self.lane_kind(s.elem);
                let bases = args.iter().map(|&a| self.mem(a)).collect::<R<Vec<Value>>>()?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let v: Vec<Value> = bases.iter().map(|&b| self.lane_at(b, i, &s)).collect();
                    let r = self.lane_op(n, &s, k, &v)?;
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Pv::Place(out))
            }
            "eq" | "ne" | "lt" | "le" | "gt" | "ge" => {
                let s = self.simd_shape(args[0].ty)?;
                let k = self.lane_kind(s.elem);
                let so = self.simd_shape(output)?;
                let (a, b) = (self.mem(args[0])?, self.mem(args[1])?);
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let c = self.lane_cmp(n, k, x, y);
                    let m = self.b.sext(c, so.ety);
                    self.set_lane(m, out.addr, i, &so);
                }
                Ok(Pv::Place(out))
            }
            "select" => {
                let sm = self.simd_shape(args[0].ty)?;
                let s = self.simd_shape(output)?;
                let (m, a, b) = (self.mem(args[0])?, self.mem(args[1])?, self.mem(args[2])?);
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let ml = self.lane_at(m, i, &sm);
                    let c = self.mask_lane(ml);
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let r = self.b.select(c, x, y);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Pv::Place(out))
            }
            "select_bitmask" => {
                let s = self.simd_shape(output)?;
                let m = self.mem(args[0])?;
                let (a, b) = (self.mem(args[1])?, self.mem(args[2])?);
                let out = self.temp(output)?;
                let i8t = self.i8t();
                for i in 0..s.lanes {
                    let byte = {
                        let at = self.offset(m, (i / 8) as u64);
                        self.load_imm(i8t, at, 1)
                    };
                    let sh = self.b.const_int(i8t, (i % 8) as i64);
                    let bit = self.b.lshr(byte, sh);
                    let one = self.b.const_int(i8t, 1);
                    let bit = self.b.and(bit, one);
                    let zero = self.b.const_int(i8t, 0);
                    let c = self.b.icmp(ICmpPred::Ne, bit, zero);
                    let (x, y) = (self.lane_at(a, i, &s), self.lane_at(b, i, &s));
                    let r = self.b.select(c, x, y);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Pv::Place(out))
            }
            "bitmask" => {
                let s = self.simd_shape(args[0].ty)?;
                let x = self.mem(args[0])?;
                let out = self.temp(output)?;
                let bytes = self.layout(output)?.size;
                let i8t = self.i8t();
                for byte in 0..bytes {
                    let mut acc = self.b.const_int(i8t, 0);
                    for j in 0..8u32 {
                        let lane = byte as u32 * 8 + j;
                        if lane >= s.lanes {
                            break;
                        }
                        let l = self.lane_at(x, lane, &s);
                        let c = self.mask_lane(l);
                        let c = self.b.zext(c, i8t);
                        let sh = self.b.const_int(i8t, j as i64);
                        let bit = self.b.shl(c, sh);
                        acc = self.b.or(acc, bit);
                    }
                    let at = self.offset(out.addr, byte);
                    self.store_imm(acc, at, 1);
                }
                Ok(Pv::Place(out))
            }
            "extract" | "extract_dyn" => {
                let s = self.simd_shape(args[0].ty)?;
                let x = self.mem(args[0])?;
                let idx = self.imm(args[1])?;
                let at = self.lane_at_dyn(x, idx, &s);
                let v = self.load_imm(s.ety, at, s.esize);
                Ok(Pv::Val(Operand { ty: output, v: Val::Imm(v) }))
            }
            "insert" | "insert_dyn" => {
                let s = self.simd_shape(output)?;
                let x = self.mem(args[0])?;
                let idx = self.imm(args[1])?;
                let v = self.imm(args[2])?;
                let out = self.temp(output)?;
                let size = self.layout(output)?.size;
                self.memcpy(out.addr, x, size);
                let at = self.lane_at_dyn(out.addr, idx, &s);
                self.store_imm(v, at, s.esize);
                Ok(Pv::Place(out))
            }
            "splat" => {
                let s = self.simd_shape(output)?;
                let v = self.imm(args[0])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Pv::Place(out))
            }
            "shuffle" => {
                let s = self.simd_shape(output)?;
                let sx = self.simd_shape(args[0].ty)?;
                let (x, y, idx) = (self.mem(args[0])?, self.mem(args[1])?, self.mem(args[2])?);
                let out = self.temp(output)?;
                let i32t = self.b.module().types.int(32);
                let i64t = self.b.module().types.int(64);
                let i8t = self.i8t();
                let n_lanes = self.b.const_int(i32t, sx.lanes as i64);
                for j in 0..s.lanes {
                    let at = self.offset(idx, j as u64 * 4);
                    let i = self.load_imm(i32t, at, 4);
                    let first = self.b.icmp(ICmpPred::Ult, i, n_lanes);
                    let rel = self.b.sub(i, n_lanes);
                    let k = self.b.select(first, i, rel);
                    let base = self.b.select(first, x, y);
                    let k = self.b.zext(k, i64t);
                    let sz = self.b.const_int(i64t, sx.esize as i64);
                    let off = self.b.mul(k, sz);
                    let p = self.b.gep(i8t, base, &[off]);
                    let v = self.load_imm(s.ety, p, s.esize);
                    self.set_lane(v, out.addr, j, &s);
                }
                Ok(Pv::Place(out))
            }
            "gather" | "scatter" => {
                let (val, ptrs, mask) = (args[0], args[1], args[2]);
                let s = self.simd_shape(val.ty)?;
                let sp = self.simd_shape(ptrs.ty)?;
                let sm = self.simd_shape(mask.ty)?;
                let (v, p, m) = (self.mem(val)?, self.mem(ptrs)?, self.mem(mask)?);
                let dummy = self.scratch_lane(&s)?;
                let out = if n == "gather" { Some(self.temp(output)?) } else { None };
                for i in 0..s.lanes {
                    let ml = self.lane_at(m, i, &sm);
                    let c = self.mask_lane(ml);
                    let ptr = self.lane_at(p, i, &sp);
                    let ptr = self.b.select(c, ptr, dummy);
                    let cur = self.lane_at(v, i, &s);
                    if let Some(out) = out {
                        let loaded = self.load_imm(s.ety, ptr, s.esize);
                        let r = self.b.select(c, loaded, cur);
                        self.set_lane(r, out.addr, i, &s);
                    } else {
                        self.store_imm(cur, ptr, s.esize);
                    }
                }
                Ok(match out {
                    Some(o) => Pv::Place(o),
                    None => Pv::Val(self.unit()),
                })
            }
            "masked_load" | "masked_store" => {
                // `(mask, ptr, val)`: lane i is at `ptr + i` elements.
                let (mask, ptr, val) = (args[0], args[1], args[2]);
                let s = self.simd_shape(val.ty)?;
                let sm = self.simd_shape(mask.ty)?;
                let base = self.imm(ptr)?;
                let (m, v) = (self.mem(mask)?, self.mem(val)?);
                let dummy = self.scratch_lane(&s)?;
                let out = if n == "masked_load" { Some(self.temp(output)?) } else { None };
                for i in 0..s.lanes {
                    let ml = self.lane_at(m, i, &sm);
                    let c = self.mask_lane(ml);
                    let at = {
                        let i8t = self.i8t();
                        let off = self.usize_const(i as u64 * s.esize);
                        self.b.gep(i8t, base, &[off])
                    };
                    let at = self.b.select(c, at, dummy);
                    let cur = self.lane_at(v, i, &s);
                    if let Some(out) = out {
                        let loaded = self.load_imm(s.ety, at, s.esize);
                        let r = self.b.select(c, loaded, cur);
                        self.set_lane(r, out.addr, i, &s);
                    } else {
                        self.store_imm(cur, at, s.esize);
                    }
                }
                Ok(match out {
                    Some(o) => Pv::Place(o),
                    None => Pv::Val(self.unit()),
                })
            }
            "reduce_add_ordered" | "reduce_add_unordered" | "reduce_mul_ordered" | "reduce_mul_unordered" | "reduce_and" | "reduce_or"
            | "reduce_xor" | "reduce_min" | "reduce_max" => {
                let s = self.simd_shape(args[0].ty)?;
                let k = self.lane_kind(s.elem);
                let x = self.mem(args[0])?;
                let ordered = n.ends_with("_ordered");
                let (mut acc, from) = if ordered {
                    (self.imm(args[1])?, 0)
                } else {
                    (self.lane_at(x, 0, &s), 1)
                };
                for i in from..s.lanes {
                    let l = self.lane_at(x, i, &s);
                    acc = match n {
                        "reduce_add_ordered" | "reduce_add_unordered" => self.lane_op("add", &s, k, &[acc, l])?,
                        "reduce_mul_ordered" | "reduce_mul_unordered" => self.lane_op("mul", &s, k, &[acc, l])?,
                        "reduce_and" => self.b.and(acc, l),
                        "reduce_or" => self.b.or(acc, l),
                        "reduce_xor" => self.b.xor(acc, l),
                        _ => {
                            let want = if n == "reduce_min" { "lt" } else { "gt" };
                            if k == Kind::Float {
                                self.simd_call(if n == "reduce_min" { "minnum" } else { "maxnum" }, s.ety, &[acc, l], &[])?
                            } else {
                                let c = self.lane_cmp(want, k, l, acc);
                                self.b.select(c, l, acc)
                            }
                        }
                    };
                }
                Ok(Pv::Val(Operand { ty: output, v: Val::Imm(acc) }))
            }
            "reduce_all" | "reduce_any" => {
                let s = self.simd_shape(args[0].ty)?;
                let x = self.mem(args[0])?;
                let i1 = self.b.module().types.int(1);
                let mut acc = self.b.const_int(i1, (n == "reduce_all") as i64);
                for i in 0..s.lanes {
                    let l = self.lane_at(x, i, &s);
                    let z = self.b.const_int(s.ety, 0);
                    let set = self.b.icmp(ICmpPred::Ne, l, z);
                    acc = if n == "reduce_all" { self.b.and(acc, set) } else { self.b.or(acc, set) };
                }
                let r = self.bool_of(acc);
                Ok(Pv::Val(Operand { ty: output, v: Val::Imm(r) }))
            }
            "cast" | "as" => {
                let si = self.simd_shape(args[0].ty)?;
                let so = self.simd_shape(output)?;
                let x = self.mem(args[0])?;
                let out = self.temp(output)?;
                for i in 0..si.lanes {
                    let l = self.lane_at(x, i, &si);
                    let o = self.cast(Operand { ty: si.elem, v: Val::Imm(l) }, so.elem)?;
                    let r = self.imm(o)?;
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Pv::Place(out))
            }
            "cast_ptr" | "expose_provenance" | "with_exposed_provenance" => {
                let si = self.simd_shape(args[0].ty)?;
                let so = self.simd_shape(output)?;
                let x = self.mem(args[0])?;
                let out = self.temp(output)?;
                let ptr = self.ptr_t();
                for i in 0..si.lanes {
                    let l = self.lane_at(x, i, &si);
                    let r = match n {
                        "expose_provenance" => self.b.cast(CastOp::PtrToInt, l, so.ety),
                        "with_exposed_provenance" => self.b.cast(CastOp::IntToPtr, l, ptr),
                        _ => l,
                    };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Pv::Place(out))
            }
            "arith_offset" => {
                let s = self.simd_shape(output)?;
                let so = self.simd_shape(args[1].ty)?;
                let (p, o) = (self.mem(args[0])?, self.mem(args[1])?);
                let out = self.temp(output)?;
                let pointee = self.pointee(s.elem).ok_or("a vector of something other than pointers")?;
                let size = self.layout(pointee)?.size;
                let i8t = self.i8t();
                let i64t = self.b.module().types.int(64);
                for i in 0..s.lanes {
                    let (pl, ol) = (self.lane_at(p, i, &s), self.lane_at(o, i, &so));
                    let ol = self.int_to(ol, i64t, true);
                    let sz = self.b.const_int(i64t, size as i64);
                    let off = self.b.mul(ol, sz);
                    let r = self.b.gep(i8t, pl, &[off]);
                    self.set_lane(r, out.addr, i, &s);
                }
                Ok(Pv::Place(out))
            }
            _ => {
                let _ = (targs, tcx);
                Err(format!("intrinsic `{name}` is not supported yet"))
            }
        }
    }
}
