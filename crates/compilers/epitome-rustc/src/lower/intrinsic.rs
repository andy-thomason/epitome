//! Compiler intrinsics (`#[rustc_intrinsic]` functions of `core`),
//! lowered to IR instructions at the call.

use super::Repr;
use super::body::{Fx, Operand, Place, Pv, R, Val};
use crate::resolve::DefId;
use crate::ty::{Mutbl, Ty, TyKind};
use epitome_ir::module::{BinOp, Ordering, Value};

impl Fx<'_, '_, '_, '_> {
    /// A call of intrinsic `d` at `targs`.
    pub fn intrinsic(&mut self, d: DefId, targs: Vec<Ty>, args: Vec<Operand>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let name = self.cx.r.defs[d.0 as usize].name;
        let (_, output, _, _) = self.cx.signature(&mut self.solver, d, &targs)?;
        let t0 = targs.first().copied();
        let isz = self.isize_t();
        let imm = |v: Value| Ok(Pv::Val(Operand { ty: output, v: Val::Imm(v) }));
        match name {
            "size_of" | "align_of" | "min_align_of" | "pref_align_of" => {
                let l = self.layout(t0.ok_or("no type argument")?)?;
                let v = if name == "size_of" { l.size } else { l.align };
                let c = self.b.const_int(isz, v as i64);
                imm(c)
            }
            "size_of_val" | "align_of_val" | "min_align_of_val" => {
                let t = t0.ok_or("no type argument")?;
                let l = self.layout(t)?;
                if l.is_sized() {
                    let v = if name == "size_of_val" { l.size } else { l.align };
                    let c = self.b.const_int(isz, v as i64);
                    return imm(c);
                }
                let p = self.deref(args[0])?;
                let meta = p.meta.ok_or("unsized value without metadata")?;
                if let TyKind::Dyn(_) = tcx.kind(t) {
                    // The vtable's second and third words.
                    let ps = self.cx.lcx.target.ptr_size;
                    let at = self.offset(meta, if name == "size_of_val" { ps } else { 2 * ps });
                    let v = self.load_imm(isz, at, ps);
                    return imm(v);
                }
                if let TyKind::Adt(..) = tcx.kind(t) {
                    let (size, align) = self.unsized_size_align(t, meta)?;
                    return imm(if name == "size_of_val" { size } else { align });
                }
                let elem = match tcx.kind(t) {
                    TyKind::Slice(e) => self.layout(e)?,
                    TyKind::Str => self.layout(tcx.mk(TyKind::Uint(crate::ty::UintTy::U8)))?,
                    _ => return Err("size of an unsized type other than a slice".into()),
                };
                if name == "size_of_val" {
                    let s = self.b.const_int(isz, elem.size as i64);
                    let v = self.b.mul(meta, s);
                    imm(v)
                } else {
                    let c = self.b.const_int(isz, elem.align as i64);
                    imm(c)
                }
            }
            // The next variable argument of a C variadic function.
            "va_arg" => {
                let t = t0.ok_or("no type argument")?;
                let list = self.imm(args[0])?;
                let Repr::Imm(it) = self.repr(t)? else { return Err("`va_arg` of a type that is not a scalar".into()) };
                let triple = self.cx.target.triple;
                let v = if self.cx.const_eval {
                    let ptr = self.ptr_t();
                    let f = self.b.module().declare(&format!("{}.{it:?}", super::image::VA_ARG), it, &[ptr], false);
                    self.b.call(f, &[list]).ok_or("va_arg call")?
                } else if triple.starts_with("x86_64") && !triple.contains("windows") && !triple.contains("uefi") {
                    self.va_arg_sysv(list, it, matches!(tcx.kind(t), TyKind::Float(_)))
                } else {
                    self.b.va_arg(list, it)
                };
                imm(v)
            }
            // The end of a variable argument list, and a copy of one.
            "va_end" => {
                if self.cx.const_eval {
                    let list = self.imm(args[0])?;
                    let ptr = self.ptr_t();
                    let void = self.b.module().types.void();
                    let f = self.b.module().declare(super::image::VA_END, void, &[ptr], false);
                    self.b.call(f, &[list]);
                }
                Ok(Pv::Val(Operand { ty: output, v: Val::Zst }))
            }
            "va_copy" => {
                let src = self.imm(args[0])?;
                let slot = self.temp(output)?;
                if self.cx.const_eval {
                    let ptr = self.ptr_t();
                    let void = self.b.module().types.void();
                    let f = self.b.module().declare(super::image::VA_COPY, void, &[ptr, ptr], false);
                    self.b.call(f, &[slot.addr, src]);
                } else {
                    let size = self.layout(output)?.size;
                    self.memcpy(slot.addr, src, size);
                }
                Ok(Pv::Val(Operand { ty: output, v: Val::Mem(slot.addr) }))
            }
            // How many variants an enum has (0 for what is not one).
            "variant_count" => {
                let t = t0.ok_or("no type argument")?;
                let n = match tcx.kind(t) {
                    TyKind::Adt(d, _) if tcx.adts.get(&d).is_some_and(|a| a.kind == crate::ty::AdtKind::Enum) => tcx.adts[&d].variants.len(),
                    _ => 0,
                };
                let c = self.b.const_int(isz, n as i64);
                imm(c)
            }
            "vtable_size" | "vtable_align" => {
                // A vtable's second and third words.
                let vt = self.imm(args[0])?;
                let ps = self.cx.lcx.target.ptr_size;
                let at = self.offset(vt, if name == "vtable_size" { ps } else { 2 * ps });
                let v = self.load_imm(isz, at, ps);
                imm(v)
            }
            "transmute" | "transmute_unchecked" => {
                let src = args[0];
                let p = self.place_of(Pv::Val(src))?;
                let from = self.layout(src.ty)?.size;
                let to = self.layout(output)?.size;
                if from != to {
                    return Err("transmute between types of different sizes".into());
                }
                let o = self.load(Place { addr: p.addr, meta: None, ty: output })?;
                if let Val::Mem(_) = o.v {
                    // A copy, so the result does not share the argument's
                    // slot.
                    let t = self.temp(output)?;
                    self.store(o, t)?;
                    return Ok(Pv::Place(t));
                }
                Ok(Pv::Val(o))
            }
            // `ptr & mask`, as an address (its provenance kept).
            "ptr_mask" => {
                let p = self.imm(args[0])?;
                let m = self.imm(args[1])?;
                let isz = self.isize_t();
                let a = self.b.cast(epitome_ir::module::CastOp::PtrToInt, p, isz);
                let a = self.b.and(a, m);
                let ptr = self.ptr_t();
                let r = self.b.cast(epitome_ir::module::CastOp::IntToPtr, a, ptr);
                imm(r)
            }
            // `x` written into the box's memory, and the box given back
            // (what `vec!` and `Box::new` of a literal build with).
            "write_box_via_move" => {
                let t = t0.ok_or("no type argument")?;
                let p = self.deref(args[0])?;
                self.store(Operand { ty: t, v: args[1].v }, Place { ty: t, ..p })?;
                Ok(Pv::Val(Operand { ty: output, v: args[0].v }))
            }
            // Panics abort, so nothing unwinds to be caught: `try_fn(data)`,
            // and no panic (0).
            "catch_unwind" if !self.cx.unwinds => {
                self.call_fn_ptr(args[0], vec![args[1]])?;
                let i8t = self.i8t();
                let z = self.b.const_int(i8t, 0);
                imm(z)
            }
            // `try_fn(data)`, called so that an unwind lands at a handler
            // that calls `catch_fn(data, exception)`; 1 if one was caught.
            "catch_unwind" => {
                let tcx = self.cx.tcx;
                let pad = self.new_block("catch");
                let join = self.new_block("catch.done");
                let slot = self.temp(output)?;
                let i8t = self.i8t();
                self.catch_pad = Some(pad);
                let called = self.call_fn_ptr(args[0], vec![args[1]]);
                self.catch_pad = None;
                called?;
                let zero = self.b.const_int(i8t, 0);
                self.store(Operand { ty: output, v: Val::Imm(zero) }, slot)?;
                self.goto(join);
                self.b.at(pad);
                let ptr = self.ptr_t();
                let i32t = self.b.module().types.int(32);
                let sty = self.b.module().types.struct_of(&[ptr, i32t]);
                let null = self.b.module().const_zero(ptr);
                let lp = self
                    .b
                    .push(epitome_ir::module::Op::LandingPad { cleanup: false, clauses: Box::new([epitome_ir::module::Clause::Catch(null)]) }, Some(sty))
                    .unwrap();
                let ex = self.b.extract_value(lp, &[0]);
                let u8t = tcx.mk(TyKind::Uint(crate::ty::UintTy::U8));
                let exty = tcx.mk(TyKind::Ptr(Mutbl::Mut, u8t));
                let was = std::mem::replace(&mut self.in_pad, true);
                let handled = self.call_fn_ptr(args[2], vec![args[1], Operand { ty: exty, v: Val::Imm(ex) }]);
                self.in_pad = was;
                handled?;
                let one = self.b.const_int(i8t, 1);
                self.store(Operand { ty: output, v: Val::Imm(one) }, slot)?;
                self.goto(join);
                self.b.at(join);
                Ok(Pv::Val(Operand { ty: output, v: Val::Mem(slot.addr) }))
            }
            "abort" => {
                self.trap();
                Ok(Pv::Val(Operand { ty: output, v: Val::Zst }))
            }
            "unreachable" => {
                if self.cx.const_eval {
                    // (A call the evaluator takes as a panic.)
                    let void = self.b.module().types.void();
                    let f = self.b.module().declare(super::image::UNREACHABLE, void, &[], false);
                    self.b.call(f, &[]);
                }
                self.b.unreachable();
                self.dead();
                Ok(Pv::Val(Operand { ty: output, v: Val::Zst }))
            }
            "assume" | "cold_path" | "forget" | "assert_inhabited" | "assert_zero_valid" | "assert_mem_uninitialized_valid" => {
                if self.cx.const_eval {
                    let void = self.b.module().types.void();
                    if name == "assume" {
                        let c = self.imm(args[0])?;
                        let ct = self.b.type_of(c);
                        let f = self.b.module().declare(&format!("{}assume", super::body::PTRCHECK), void, &[ct], false);
                        self.b.call(f, &[c]);
                    } else if let Some(t) = t0 {
                        let l = self.layout(t)?;
                        let niche = l.niche.is_some_and(|n| n.scalar.available(8) > 0);
                        let zero_ok = l.niche.is_none_or(|n| n.scalar.start == 0 || n.scalar.start > n.scalar.end);
                        let bad = match name {
                            "assert_inhabited" => l.is_uninhabited().then_some("attempted to instantiate an uninhabited type"),
                            "assert_zero_valid" => (l.is_uninhabited() || !zero_ok).then_some("attempted to zero-initialize a type, which is invalid"),
                            "assert_mem_uninitialized_valid" => (l.is_uninhabited() || niche).then_some("attempted to leave a type uninitialized, which is invalid"),
                            _ => None,
                        };
                        if let Some(msg) = bad {
                            let f = self.b.module().declare(&format!("{}fail.aborted_execution:_{}", super::body::PTRCHECK, msg.replace(' ', "_")), void, &[], false);
                            self.b.call(f, &[]);
                        }
                    }
                }
                Ok(Pv::Val(self.unit()))
            }
            // `llvm.expect.i1` of what is expected: the optimiser turns it
            // into weights on the branch that tests it.
            "likely" | "unlikely" => {
                let x = self.imm(args[0])?;
                let it = self.b.type_of(x);
                let i1 = self.b.module().types.int(1);
                let c = self.int_to(x, i1, false);
                let g = self.b.module().declare("llvm.expect.i1", i1, &[i1, i1], false);
                let want = self.b.const_int(i1, (name == "likely") as i64);
                let r = self.b.call(g, &[c, want]).unwrap();
                let r = self.int_to(r, it, false);
                imm(r)
            }
            "black_box" => Ok(Pv::Val(args[0])),
            // Allocation at compile time: at run time, none (null), and
            // nothing to free.
            "const_allocate" | "const_deallocate" | "const_make_global" if self.cx.const_eval => {
                // The evaluator's heap (`image.rs`) does these.
                let ptr = self.ptr_t();
                let isz = self.isize_t();
                let loc = self.caller_location().map_err(|e| e.to_string())?;
                let lt = self.b.type_of(loc);
                let mut a = Vec::new();
                for x in args {
                    a.push(self.imm(x)?);
                }
                a.push(loc);
                let (ret, tys) = match name {
                    "const_allocate" => (ptr, vec![isz, isz, lt]),
                    "const_deallocate" => (self.b.module().types.void(), vec![ptr, isz, isz, lt]),
                    _ => (ptr, vec![ptr, lt]),
                };
                let f = self.b.module().declare(&format!("{}heap.{name}", super::body::PTRCHECK), ret, &tys, false);
                match self.b.call(f, &a) {
                    Some(r) => imm(r),
                    None => Ok(Pv::Val(self.unit())),
                }
            }
            // Allocation at compile time: at run time, none (null), and
            // nothing to free.
            "const_allocate" => {
                let ptr = self.ptr_t();
                let z = self.b.module().const_zero(ptr);
                imm(z)
            }
            "const_deallocate" => Ok(Pv::Val(self.unit())),
            "const_make_global" => Ok(Pv::Val(Operand { ty: output, v: args[0].v })),
            // The checks of a build without debug assertions.
            "ub_checks" | "contract_checks" | "overflow_checks" | "is_val_statically_known" => {
                let i8t = self.i8t();
                // (Evaluating a constant, the preconditions of `unsafe` functions are checked.)
                let z = self.b.const_int(i8t, (name == "ub_checks" && self.cx.const_eval) as i64);
                imm(z)
            }
            "needs_drop" => {
                let t = t0.ok_or("no type argument")?;
                let b = self.needs_drop(t);
                let i8t = self.i8t();
                let v = self.b.const_int(i8t, b as i64);
                imm(v)
            }
            // `Location::caller()`: the caller's, in a `#[track_caller]`
            // function; else where the intrinsic is called.
            "caller_location" => {
                let v = self.caller_location()?;
                imm(v)
            }
            "add_with_overflow" | "sub_with_overflow" | "mul_with_overflow" => {
                let t = t0.ok_or("no type argument")?;
                let signed = self.signed(t);
                let op = &name[..3];
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let it = self.b.type_of(x);
                let bits = match self.b.module().types.get(it) {
                    epitome_ir::types::Type::Int(n) => *n,
                    _ => 64,
                };
                let i1 = self.b.module().types.int(1);
                let pair = self.b.module().types.struct_of(&[it, i1]);
                let f = format!("llvm.{}{op}.with.overflow.i{bits}", if signed { 's' } else { 'u' });
                let g = self.b.module().declare(&f, pair, &[it, it], false);
                let r = self.b.call(g, &[x, y]).unwrap();
                let v = self.b.extract_value(r, &[0]);
                let ov = self.b.extract_value(r, &[1]);
                let ov = self.bool_of(ov);
                let p = self.temp(output)?;
                let f0 = self.field(p, 0, 0)?;
                self.store(Operand { ty: t, v: Val::Imm(v) }, f0)?;
                let f1 = self.field(p, 0, 1)?;
                self.store_imm(ov, f1.addr, 1);
                Ok(Pv::Place(p))
            }
            // (The unchecked ones are errors in a constant where they overflow.)
            "unchecked_add" | "unchecked_sub" | "unchecked_mul" | "unchecked_shl" | "unchecked_shr" if self.cx.const_eval => {
                let op = match name {
                    "unchecked_add" => "+",
                    "unchecked_sub" => "-",
                    "unchecked_mul" => "*",
                    "unchecked_shl" => "<<",
                    _ => ">>",
                };
                self.check_arith(op, args[0], args[1])?;
                self.arith2(op, args)
            }
            "unchecked_add" | "wrapping_add" => self.arith2("+", args),
            "unchecked_sub" | "wrapping_sub" => self.arith2("-", args),
            "unchecked_mul" | "wrapping_mul" => self.arith2("*", args),
            "unchecked_div" | "exact_div" => self.arith2("/", args),
            "unchecked_rem" => self.arith2("%", args),
            "unchecked_shl" => self.arith2("<<", args),
            "unchecked_shr" => self.arith2(">>", args),
            "saturating_add" | "saturating_sub" => {
                let t = t0.ok_or("no type argument")?;
                let signed = self.signed(t);
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let it = self.b.type_of(x);
                let bits = match self.b.module().types.get(it) {
                    epitome_ir::types::Type::Int(n) => *n,
                    _ => 64,
                };
                let f = format!("llvm.{}{}.sat.i{bits}", if signed { 's' } else { 'u' }, if name.ends_with("add") { "add" } else { "sub" });
                let g = self.b.module().declare(&f, it, &[it, it], false);
                let r = self.b.call(g, &[x, y]).unwrap();
                imm(r)
            }
            "rotate_left" | "rotate_right" => {
                let x = self.imm(args[0])?;
                let s = self.imm(args[1])?;
                let it = self.b.type_of(x);
                let s = self.int_to(s, it, false);
                let f = format!("llvm.{}.i{}", if name == "rotate_left" { "fshl" } else { "fshr" }, self.bits(it));
                let g = self.b.module().declare(&f, it, &[it, it, it], false);
                let r = self.b.call(g, &[x, x, s]).unwrap();
                imm(r)
            }
            "unchecked_funnel_shl" | "unchecked_funnel_shr" => {
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let s = self.imm(args[2])?;
                let it = self.b.type_of(x);
                let s = self.int_to(s, it, false);
                let f = format!("llvm.{}.i{}", if name.ends_with("shl") { "fshl" } else { "fshr" }, self.bits(it));
                let g = self.b.module().declare(&f, it, &[it, it, it], false);
                let r = self.b.call(g, &[x, y, s]).unwrap();
                imm(r)
            }
            // No bit is set in both: an `or`.
            "disjoint_bitor" => {
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let r = self.b.or(x, y);
                imm(r)
            }
            "carrying_mul_add" => {
                // `a × b + c + d` at twice the width, which cannot
                // overflow: its low half (unsigned) and its high half.
                let t = t0.ok_or("no type argument")?;
                let signed = self.signed(t);
                let vals = args.iter().map(|&a| self.imm(a)).collect::<R<Vec<Value>>>()?;
                let it = self.b.type_of(vals[0]);
                let bits = self.bits(it);
                let (lo, hi) = if bits <= 64 {
                    let wt = self.b.module().types.int(bits * 2);
                    let w: Vec<Value> = vals.iter().map(|&v| self.int_to(v, wt, signed)).collect();
                    let p = self.b.mul(w[0], w[1]);
                    let p = self.b.add(p, w[2]);
                    let p = self.b.add(p, w[3]);
                    let lo = self.int_to(p, it, false);
                    let sh = self.b.const_int(wt, bits as i64);
                    let hi = if signed { self.b.ashr(p, sh) } else { self.b.lshr(p, sh) };
                    (lo, self.int_to(hi, it, false))
                } else {
                    self.mul_add_128(&vals, signed)
                };
                let pt = self.temp(output)?;
                for (i, v) in [lo, hi].into_iter().enumerate() {
                    let f = self.field(pt, 0, i)?;
                    let ft = self.field_ty(output, 0, i)?;
                    self.store(Operand { ty: ft, v: Val::Imm(v) }, f)?;
                }
                Ok(Pv::Place(pt))
            }
            "carryless_mul" => {
                // `a` shifted left by each bit set in `b`, all xored: a
                // loop over the bits.
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let it = self.b.type_of(x);
                let bits = self.bits(it);
                let from = self.b.current_block().ok_or("no block")?;
                let body = self.new_block("clmul");
                let exit = self.new_block("clmul.end");
                self.b.br(body);
                self.b.at(body);
                let zero = self.b.const_int(it, 0);
                let one = self.b.const_int(it, 1);
                let i = self.b.phi(it, &[(zero, from)]);
                let acc = self.b.phi(it, &[(zero, from)]);
                let bit = self.b.lshr(y, i);
                let bit = self.b.and(bit, one);
                let mask = self.b.sub(zero, bit);
                let part = self.b.shl(x, i);
                let part = self.b.and(part, mask);
                let next = self.b.xor(acc, part);
                let i1 = self.b.add(i, one);
                let n = self.b.const_int(it, bits as i64);
                let more = self.b.icmp(epitome_ir::module::ICmpPred::Ult, i1, n);
                self.b.add_incoming(i, i1, body);
                self.b.add_incoming(acc, next, body);
                self.b.cond_br(more, body, exit);
                self.b.at(exit);
                imm(next)
            }
            "ctpop" | "ctlz" | "cttz" | "ctlz_nonzero" | "cttz_nonzero" | "bswap" | "bitreverse" => {
                let x = self.imm(args[0])?;
                let it = self.b.type_of(x);
                if name.ends_with("_nonzero") && self.cx.const_eval {
                    let z = self.b.const_int(it, 0);
                    let signed = self.signed(args[0].ty);
                    self.overflow_check(if name == "ctlz_nonzero" { "ctlz" } else { "cttz" }, signed, x, z);
                }
                let base = name.trim_end_matches("_nonzero");
                let f = format!("llvm.{base}.i{}", self.bits(it));
                let r = if matches!(base, "ctlz" | "cttz") {
                    let i1 = self.b.module().types.int(1);
                    let g = self.b.module().declare(&f, it, &[it, i1], false);
                    let poison = self.b.const_int(i1, name.ends_with("_nonzero") as i64);
                    self.b.call(g, &[x, poison]).unwrap()
                } else {
                    let g = self.b.module().declare(&f, it, &[it], false);
                    self.b.call(g, &[x]).unwrap()
                };
                // The count is a `u32`.
                let r = match self.repr(output)? {
                    Repr::Imm(ot) => self.int_to(r, ot, false),
                    _ => r,
                };
                imm(r)
            }
            "three_way_compare" => {
                let t = t0.ok_or("no type argument")?;
                let lt = self.compare("<", args[0], args[1])?;
                let gt = self.compare(">", args[0], args[1])?;
                let i8t = self.i8t();
                let m1 = self.b.const_int(i8t, -1);
                let one = self.b.const_int(i8t, 1);
                let zero = self.b.const_int(i8t, 0);
                let a = self.b.select(gt, one, zero);
                let r = self.b.select(lt, m1, a);
                let _ = t;
                imm(r)
            }
            "offset" | "arith_offset" => {
                let p = self.imm(args[0])?;
                let n = self.imm(args[1])?;
                let pointee = self.pointee(args[0].ty).ok_or("offset of something not a pointer")?;
                let size = self.layout(pointee)?.size;
                let s = self.b.const_int(isz, size as i64);
                let n = self.int_to(n, isz, true);
                if name == "offset" && self.cx.const_eval {
                    let void = self.b.module().types.void();
                    let pt = self.b.type_of(p);
                    let loc = self.caller_location().map_err(|e| e.to_string())?;
                    let lt = self.b.type_of(loc);
                    let f = self.b.module().declare(&format!("{}offset", super::body::PTRCHECK), void, &[pt, isz, isz, lt], false);
                    self.b.call(f, &[p, n, s, loc]);
                }
                let bytes = self.b.mul(n, s);
                let i8t = self.i8t();
                let r = self.b.gep(i8t, p, &[bytes]);
                imm(r)
            }
            "ptr_offset_from" | "ptr_offset_from_unsigned" => {
                let a = self.imm(args[0])?;
                let b = self.imm(args[1])?;
                let pointee = self.pointee(args[0].ty).ok_or("not a pointer")?;
                let size = self.layout(pointee)?.size.max(1);
                if self.cx.const_eval {
                    let void = self.b.module().types.void();
                    let (pa, pb) = (self.b.type_of(a), self.b.type_of(b));
                    let sz = self.b.const_int(isz, size as i64);
                    let loc = self.caller_location().map_err(|e| e.to_string())?;
                    let lt = self.b.type_of(loc);
                    let f = self.b.module().declare(&format!("{}{name}", super::body::PTRCHECK), void, &[pa, pb, isz, lt], false);
                    self.b.call(f, &[a, b, sz, loc]);
                }
                let ai = self.b.cast(epitome_ir::module::CastOp::PtrToInt, a, isz);
                let bi = self.b.cast(epitome_ir::module::CastOp::PtrToInt, b, isz);
                let d = self.b.sub(ai, bi);
                let s = self.b.const_int(isz, size as i64);
                let r = if name.ends_with("unsigned") { self.b.udiv(d, s) } else { self.b.sdiv(d, s) };
                imm(r)
            }
            "slice_get_unchecked" => {
                // Element `i` of the slice a fat pointer points at.
                let elem = targs.get(2).copied().ok_or("no element type")?;
                let p = self.deref(args[0])?;
                let i = self.imm(args[1])?;
                let size = self.layout(elem)?.size;
                let s = self.b.const_int(isz, size as i64);
                let off = self.b.mul(i, s);
                let i8t = self.i8t();
                let r = self.b.gep(i8t, p.addr, &[off]);
                imm(r)
            }
            "ptr_metadata" => {
                let pointee = self.pointee(args[0].ty).ok_or("metadata of something not a pointer")?;
                if !self.is_unsized(pointee)? {
                    return Ok(Pv::Val(Operand { ty: output, v: Val::Zst }));
                }
                let p = self.deref(args[0])?;
                imm(p.meta.ok_or("no metadata")?)
            }
            "aggregate_raw_ptr" => {
                let addr = self.imm(args[0])?;
                let pointee = self.pointee(output).ok_or("not a pointer")?;
                if !self.is_unsized(pointee)? {
                    return imm(addr);
                }
                let meta = self.imm(args[1])?;
                Ok(Pv::Val(self.fat(output, addr, meta)?))
            }
            "copy_nonoverlapping" | "copy" | "write_bytes" | "volatile_copy_nonoverlapping_memory" | "volatile_copy_memory" | "volatile_set_memory" => {
                let t = t0.ok_or("no type argument")?;
                let size = self.layout(t)?.size;
                // (`copy`'s are `(src, dst, n)`, the volatile ones' `(dst, src, n)`.)
                let (dst, src_or_val) = if name == "write_bytes" || name.starts_with("volatile_") { (args[0], args[1]) } else { (args[1], args[0]) };
                let volatile = name.starts_with("volatile_");
                let d = self.imm(dst)?;
                let s = self.imm(src_or_val)?;
                let n = self.imm(args[2])?;
                let k = self.b.const_int(isz, size as i64);
                if self.cx.const_eval {
                    let void = self.b.module().types.void();
                    let loc = self.caller_location().map_err(|e| e.to_string())?;
                    let (dt, st, lt) = (self.b.type_of(d), self.b.type_of(s), self.b.type_of(loc));
                    let nt = self.b.type_of(n);
                    let op = if name.contains("set") || name == "write_bytes" { "write" } else { "copy" };
                    let f = self.b.module().declare(&format!("{}{op}.{name}", super::body::PTRCHECK), void, &[dt, st, nt, isz, lt], false);
                    self.b.call(f, &[d, s, n, k, loc]);
                }
                let bytes = self.b.mul(n, k);
                let ptr = self.ptr_t();
                let i1 = self.b.module().types.int(1);
                let void = self.b.module().types.void();
                let no = self.b.const_int(i1, volatile as i64);
                let (f, second) = match name {
                    "copy_nonoverlapping" | "volatile_copy_nonoverlapping_memory" => ("llvm.memcpy.p0.p0.i64", ptr),
                    "copy" | "volatile_copy_memory" => ("llvm.memmove.p0.p0.i64", ptr),
                    _ => ("llvm.memset.p0.i64", self.i8t()),
                };
                let g = self.b.module().declare(f, void, &[ptr, second, isz, i1], false);
                self.b.call(g, &[d, s, bytes, no]);
                Ok(Pv::Val(self.unit()))
            }
            "read_via_copy" | "volatile_load" | "unaligned_volatile_load" => {
                let p = self.deref(args[0])?;
                let o = self.load(p)?;
                let t = self.temp(o.ty)?;
                self.store(o, t)?;
                Ok(Pv::Place(t))
            }
            "write_via_move" | "volatile_store" | "unaligned_volatile_store" | "nontemporal_store" => {
                let p = self.deref(args[0])?;
                self.store(Operand { ty: p.ty, v: args[1].v }, p)?;
                Ok(Pv::Val(self.unit()))
            }
            "discriminant_value" => {
                let p = self.deref(args[0])?;
                let d = self.discriminant(p)?;
                let r = match self.repr(output)? {
                    Repr::Imm(ot) => self.int_to(d, ot, true),
                    _ => return Err("discriminant of a type in memory".into()),
                };
                imm(r)
            }
            "const_eval_select" => {
                // The run-time function, with the tuple's fields.
                // (At compile time, the function for that.)
                let g = if self.cx.const_eval { targs.get(1).or(targs.get(2)) } else { targs.get(2) };
                let g = g.copied().ok_or("no run-time function")?;
                let TyKind::FnDef(f, l) = tcx.kind(g) else { return Err("run-time function not a function item".into()) };
                let tuple = self.place_of(Pv::Val(args[0]))?;
                let n = match tcx.kind(tuple.ty) {
                    TyKind::Tuple(l) => tcx.tys(l).len(),
                    _ => return Err("arguments not a tuple".into()),
                };
                let mut inner = Vec::new();
                for i in 0..n {
                    let fp = self.field(tuple, 0, i)?;
                    inner.push(self.load(fp)?);
                }
                self.call_def(f, tcx.tys(l).to_vec(), inner, None)
            }
            "compare_bytes" => {
                // libc's `memcmp`.
                let a = self.imm(args[0])?;
                let b = self.imm(args[1])?;
                let n = self.imm(args[2])?;
                let ptr = self.ptr_t();
                let i32t = self.b.module().types.int(32);
                if self.cx.const_eval {
                    let void = self.b.module().types.void();
                    let loc = self.caller_location().map_err(|e| e.to_string())?;
                    let (nt, lt) = (self.b.type_of(n), self.b.type_of(loc));
                    let f = self.b.module().declare(&format!("{}compare", super::body::PTRCHECK), void, &[ptr, ptr, nt, lt], false);
                    self.b.call(f, &[a, b, n, loc]);
                }
                let g = self.b.module().declare("memcmp", i32t, &[ptr, ptr, isz], false);
                let r = self.b.call(g, &[a, b, n]).unwrap();
                imm(r)
            }
            "raw_eq" => {
                // The bytes of `*a` and `*b` alike.
                let t = t0.ok_or("no type argument")?;
                let size = self.layout(t)?.size;
                let r = if size == 0 {
                    let i1 = self.b.module().types.int(1);
                    self.b.const_int(i1, 1)
                } else {
                    let a = self.imm(args[0])?;
                    let b = self.imm(args[1])?;
                    let ptr = self.ptr_t();
                    let i32t = self.b.module().types.int(32);
                    let g = self.b.module().declare("memcmp", i32t, &[ptr, ptr, isz], false);
                    let n = self.b.const_int(isz, size as i64);
                    if self.cx.const_eval {
                        let void = self.b.module().types.void();
                        let loc = self.caller_location().map_err(|e| e.to_string())?;
                        let lt = self.b.type_of(loc);
                        let f = self.b.module().declare(&format!("{}compare", super::body::PTRCHECK), void, &[ptr, ptr, isz, lt], false);
                        self.b.call(f, &[a, b, n, loc]);
                    }
                    let c = self.b.call(g, &[a, b, n]).unwrap();
                    let zero = self.b.const_int(i32t, 0);
                    self.b.icmp(epitome_ir::module::ICmpPred::Eq, c, zero)
                };
                let r = self.bool_of(r);
                imm(r)
            }
            "typed_swap_nonoverlapping" => {
                let t = t0.ok_or("no type argument")?;
                let size = self.layout(t)?.size;
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let tmp = self.temp(t)?;
                self.memcpy(tmp.addr, x, size);
                self.memcpy(x, y, size);
                self.memcpy(y, tmp.addr, size);
                Ok(Pv::Val(self.unit()))
            }
            "breakpoint" => {
                // x86-64's `int3`, as inline assembly.
                use epitome_ir::module::{ConstKind, Constant, InlineAsm};
                let void = self.b.module().types.void();
                let fn_ty = self.b.module().types.function(void, &[], false);
                let a = InlineAsm {
                    fn_ty,
                    side_effect: true,
                    align_stack: false,
                    intel_dialect: false,
                    unwind: false,
                    asm: b"int3".to_vec(),
                    constraints: Vec::new(),
                };
                let ptr = self.ptr_t();
                let callee = Value::Const(self.b.module().consts.intern(Constant { ty: ptr, kind: ConstKind::InlineAsm(a) }));
                self.b.call_indirect(fn_ty, callee, &[]);
                Ok(Pv::Val(self.unit()))
            }
            "type_name" => {
                // The type written out, with the paths of its items.
                let t = t0.ok_or("no type argument")?;
                let text = self.type_name_of(t);
                let init = self.b.module().const_bytes(text.as_bytes());
                let name = format!("{}.type_name.{}", self.fname, self.strings);
                self.strings += 1;
                let g = epitome_ir::module::Global::builder(&name).init(init).constant().linkage(epitome_ir::module::Linkage::Private).align(1).build(self.b.module());
                let addr = self.b.module().global_value(g);
                let l = self.usize_const(text.len() as u64);
                let o = self.fat(output, addr, l)?;
                Ok(Pv::Val(o))
            }
            "type_id" => {
                // A 128-bit hash of the type: of its key, which names
                // every item in it by path and place, so two types have
                // the same one only if they are the same.
                let t = t0.ok_or("no type argument")?;
                let mut key = String::new();
                self.cx.type_key(t, &mut key);
                let h = fnv128(key.as_bytes());
                super::reflect::note(self.cx, t, h);
                super::image::TYPE_IDS.lock().unwrap().insert(h);
                let i128t = self.b.module().types.int(128);
                let v = self.int_const(i128t, h);
                let p = self.temp(output)?;
                self.store_imm(v, p.addr, 8);
                Ok(Pv::Place(p))
            }
            // What `TypeId` says of its type (`reflect.rs`): the answer is
            // a constant, made for each type the program names.
            "type_of" | "size_of_type_id" | "type_id_variants" | "type_id_fields" | "type_id_is_signed" | "non_exhaustive"
            | "type_id_generics" | "type_id_field_representing_type" | "field_representing_type_actual_type_id"
            | "field_representing_type_name" | "field_representing_type_offset" => {
                self.cx.reflect.store(true, std::sync::atomic::Ordering::Relaxed);
                let q = match name {
                    "type_of" => "type_of",
                    "size_of_type_id" => {
                        *self.cx.option_usize.lock().unwrap() = Some(output);
                        "size"
                    }
                    "type_id_variants" => "variants",
                    "type_id_fields" => "fields",
                    "type_id_is_signed" => "signed",
                    "non_exhaustive" => "non_exhaustive",
                    "type_id_generics" => "generics",
                    "type_id_field_representing_type" => "frt",
                    "field_representing_type_actual_type_id" => "frt_type",
                    "field_representing_type_name" => "frt_name",
                    _ => "frt_offset",
                };
                let id = self.mem(args[0])?;
                let i64t = self.b.module().types.int(64);
                let lo = self.load_imm(i64t, id, 8);
                let hi_at = self.offset(id, 8);
                let hi = self.load_imm(i64t, hi_at, 8);
                let zero = self.b.const_int(i64t, 0);
                let a = if args.len() > 1 { self.imm(args[1])? } else { zero };
                let b = if args.len() > 2 { self.imm(args[2])? } else { zero };
                let out = self.temp(output)?;
                let (void, ptr) = (self.b.module().types.void(), self.ptr_t());
                let g = self.b.module().declare(&format!("epitome.q.{q}"), void, &[ptr, i64t, i64t, i64t, i64t], false);
                self.b.call(g, &[out.addr, lo, hi, a, b]);
                Ok(Pv::Place(out))
            }
            "type_id_eq" => {
                let i128t = self.b.module().types.int(128);
                let a = self.mem(args[0])?;
                let b = self.mem(args[1])?;
                if self.cx.const_eval {
                    let ptr = self.ptr_t();
                    let loc = self.caller_location().map_err(|e| e.to_string())?;
                    let lt = self.b.type_of(loc);
                    let void = self.b.module().types.void();
                    let f = self.b.module().declare(&format!("{}typeid", super::body::PTRCHECK), void, &[ptr, ptr, lt], false);
                    self.b.call(f, &[a, b, loc]);
                }
                let a = self.load_imm(i128t, a, 8);
                let b = self.load_imm(i128t, b, 8);
                let c = self.b.icmp(epitome_ir::module::ICmpPred::Eq, a, b);
                let r = self.bool_of(c);
                imm(r)
            }
            "ptr_guaranteed_cmp" => {
                // At compile time the answer may be "unknown", which
                // the evaluator does not work out: it gives up.
                let mut unknown = None;
                if self.cx.const_eval {
                    // The evaluator says when the answer cannot be known.
                    let ptr = self.ptr_t();
                    let loc = self.caller_location().map_err(|e| e.to_string())?;
                    let lt = self.b.type_of(loc);
                    let i8t = self.i8t();
                    let (a, b) = (self.imm(args[0])?, self.imm(args[1])?);
                    let f = self.b.module().declare(&format!("{}cmp", super::body::PTRCHECK), i8t, &[ptr, ptr, lt], false);
                    unknown = self.b.call(f, &[a, b, loc]);
                }
                let c = self.compare("==", args[0], args[1])?;
                let mut r = self.bool_of(c);
                if let Some(u) = unknown {
                    // 2: not known.
                    let i8t = self.i8t();
                    let zero = self.int_const(i8t, 0);
                    let two = self.int_const(i8t, 2);
                    let q = self.b.icmp(epitome_ir::module::ICmpPred::Ne, u, zero);
                    r = self.b.select(q, two, r);
                }
                imm(r)
            }
            "select_unpredictable" => {
                let c = self.imm(args[0])?;
                let c = self.truthy(c);
                match self.repr(output)? {
                    Repr::Imm(_) => {
                        let a = self.imm(args[1])?;
                        let b = self.imm(args[2])?;
                        let r = self.b.select(c, a, b);
                        imm(r)
                    }
                    Repr::Zst => Ok(Pv::Val(Operand { ty: output, v: Val::Zst })),
                    Repr::Mem => {
                        let a = self.mem(args[1])?;
                        let b = self.mem(args[2])?;
                        let r = self.b.select(c, a, b);
                        let t = self.temp(output)?;
                        self.store(Operand { ty: output, v: Val::Mem(r) }, t)?;
                        Ok(Pv::Place(t))
                    }
                }
            }
            _ if name.starts_with("atomic_") => self.atomic(name, &targs, args, output),
            "float_to_int_unchecked" => {
                // Not saturating: the value is known to fit.
                let v = self.imm(args[0])?;
                let Repr::Imm(it) = self.repr(output)? else { return Err("float_to_int_unchecked to a type in memory".into()) };
                let op = if self.signed(output) { epitome_ir::module::CastOp::FPToSI } else { epitome_ir::module::CastOp::FPToUI };
                let r = self.b.cast(op, v, it);
                imm(r)
            }
            // Algebraic: free to reassociate, which the plain operation
            // does not need to.
            // (And the fast ones, which also assume no NaN or infinity.)
            "fadd_algebraic" | "fsub_algebraic" | "fmul_algebraic" | "fdiv_algebraic" | "frem_algebraic" | "fadd_fast" | "fsub_fast" | "fmul_fast" | "fdiv_fast" | "frem_fast" => {
                let x = self.imm(args[0])?;
                let y = self.imm(args[1])?;
                let op = match &name[..4] {
                    "fadd" => BinOp::FAdd,
                    "fsub" => BinOp::FSub,
                    "fmul" => BinOp::FMul,
                    "fdiv" => BinOp::FDiv,
                    _ => BinOp::FRem,
                };
                let r = self.b.binary(op, x, y);
                imm(r)
            }
            _ if float_math(name).is_some() => {
                let (op, _) = float_math(name).unwrap();
                let vals = args.iter().map(|&a| self.imm(a)).collect::<R<Vec<Value>>>()?;
                let ft = self.b.type_of(vals[0]);
                let fbits = match self.b.module().types.get(ft) {
                    epitome_ir::types::Type::Half => 16,
                    epitome_ir::types::Type::Float => 32,
                    epitome_ir::types::Type::Double => 64,
                    epitome_ir::types::Type::Fp128 => 128,
                    _ => return Err(format!("`{name}` of a type not supported")),
                };
                let tys: Vec<epitome_ir::types::TypeId> = vals.iter().map(|&v| self.b.type_of(v)).collect();
                let f = if op == "powi" { format!("llvm.powi.f{fbits}.i32") } else { format!("llvm.{op}.f{fbits}") };
                let g = self.b.module().declare(&f, ft, &tys, false);
                let r = self.b.call(g, &vals).unwrap();
                imm(r)
            }
            n if n.starts_with("simd_") => self.simd(n, &targs, args, output),
            _ => Err(format!("intrinsic `{name}` is not supported yet")),
        }
    }

    /// The atomic intrinsics: loads, stores, read-modify-writes,
    /// compare-exchanges and fences, with the orderings their const
    /// arguments name. A pointer is worked on as the integer of its size.
    fn atomic(&mut self, name: &str, targs: &[Ty], args: Vec<Operand>, output: Ty) -> R<Pv> {
        use epitome_ir::module::{Atomic, Op, RmwOp};
        let tcx = self.cx.tcx;
        // The orderings are the last arguments.
        let orderings: Vec<Ordering> = targs.iter().filter_map(|&t| match tcx.kind(t) {
            TyKind::ConstArg(c) => Some(c),
            _ => None,
        }).map(|c| self.atomic_ordering(c)).collect::<R<_>>()?;
        let ord = |i: usize| orderings.get(i).copied().ok_or_else(|| format!("`{name}` without its ordering"));
        if name == "atomic_fence" || name == "atomic_singlethreadfence" {
            let scope = (name == "atomic_singlethreadfence").then(|| b"singlethread".to_vec().into_boxed_slice());
            self.b.push(Op::Fence { scope, ordering: ord(0)? }, None);
            return Ok(Pv::Val(self.unit()));
        }
        let t = *targs.first().ok_or("atomic without a type")?;
        let size = self.layout(t)?.size;
        let align = epitome_ir::module::Align::new(size.max(1));
        let it = self.b.module().types.int(size as u32 * 8);
        let is_ptr = matches!(tcx.kind(t), TyKind::Ptr(..) | TyKind::Ref(..) | TyKind::FnPtr(_));
        let dst = self.imm(args[0])?;
        // A value as the integer the operation works on, and back.
        let to_int = |fx: &mut Self, o: Operand| -> R<Value> {
            let v = fx.imm(o)?;
            let vt = fx.b.type_of(v);
            let ptr = fx.ptr_t();
            Ok(if vt == ptr { fx.b.cast(epitome_ir::module::CastOp::PtrToInt, v, it) } else { fx.int_to(v, it, false) })
        };
        let from_int = |fx: &mut Self, v: Value| -> Value {
            if is_ptr {
                let ptr = fx.ptr_t();
                fx.b.cast(epitome_ir::module::CastOp::IntToPtr, v, ptr)
            } else {
                v
            }
        };
        let atomic = |o: Ordering| Some(Atomic { elementwise: false, scope: None, ordering: o });
        match name {
            "atomic_load" => {
                let v = self.b.push(Op::Load { volatile: false, atomic: atomic(ord(0)?), ptr: dst, align }, Some(it)).unwrap();
                let v = from_int(self, v);
                Ok(Pv::Val(Operand { ty: output, v: Val::Imm(v) }))
            }
            "atomic_store" => {
                let v = to_int(self, args[1])?;
                self.b.push(Op::Store { volatile: false, atomic: atomic(ord(0)?), value: v, ptr: dst, align }, None);
                Ok(Pv::Val(self.unit()))
            }
            "atomic_cxchg" | "atomic_cxchgweak" => {
                let cmp = to_int(self, args[1])?;
                let new = to_int(self, args[2])?;
                let i1 = self.b.module().types.int(1);
                let pair = self.b.module().types.struct_of(&[it, i1]);
                let op = Op::CmpXchg {
                    weak: name == "atomic_cxchgweak",
                    volatile: false,
                    ptr: dst,
                    cmp,
                    new,
                    scope: None,
                    success: ord(0)?,
                    failure: ord(1)?,
                    align,
                };
                let r = self.b.push(op, Some(pair)).unwrap();
                let old = self.b.extract_value(r, &[0]);
                let old = from_int(self, old);
                let ok = self.b.extract_value(r, &[1]);
                let ok = self.bool_of(ok);
                // `(T, bool)`.
                let p = self.temp(output)?;
                let f0 = self.field(p, 0, 0)?;
                self.store(Operand { ty: t, v: Val::Imm(old) }, f0)?;
                let f1 = self.field(p, 0, 1)?;
                self.store_imm(ok, f1.addr, 1);
                Ok(Pv::Place(p))
            }
            _ => {
                let op = match name {
                    "atomic_xchg" => RmwOp::Xchg,
                    "atomic_xadd" => RmwOp::Add,
                    "atomic_xsub" => RmwOp::Sub,
                    "atomic_and" => RmwOp::And,
                    "atomic_nand" => RmwOp::Nand,
                    "atomic_or" => RmwOp::Or,
                    "atomic_xor" => RmwOp::Xor,
                    "atomic_max" => RmwOp::Max,
                    "atomic_min" => RmwOp::Min,
                    "atomic_umax" => RmwOp::UMax,
                    "atomic_umin" => RmwOp::UMin,
                    _ => return Err(format!("intrinsic `{name}` is not supported yet")),
                };
                let v = to_int(self, args[1])?;
                let op = Op::AtomicRmw { op, volatile: false, elementwise: false, ptr: dst, value: v, scope: None, ordering: ord(0)?, align };
                let r = self.b.push(op, Some(it)).unwrap();
                let r = from_int(self, r);
                Ok(Pv::Val(Operand { ty: output, v: Val::Imm(r) }))
            }
        }
    }

    /// The ordering an `AtomicOrdering` const argument names (`{
    /// AO::Relaxed }`, or `Relaxed` through a const parameter), as IR's:
    /// Rust's `Relaxed` is `monotonic`.
    fn atomic_ordering(&mut self, c: crate::ty::ConstId) -> R<Ordering> {
        let name = match self.cx.tcx.const_of(c) {
            crate::ty::Const::Expr(k, f, n) => {
                let ast = &self.cx.crates[k as usize].files[f as usize].ast;
                // The last name in it: `{ AO::Relaxed }` names `Relaxed`.
                let text = ast.text(n);
                text.rsplit(|c: char| !c.is_alphanumeric() && c != '_').find(|w| !w.is_empty()).unwrap_or("").to_string()
            }
            crate::ty::Const::Value(v) => ["Relaxed", "Release", "Acquire", "AcqRel", "SeqCst"].get(v as usize).copied().unwrap_or("").to_string(),
            c => return Err(format!("an atomic ordering not known: {c:?}")),
        };
        Ok(match name.as_str() {
            "Relaxed" => Ordering::Monotonic,
            "Release" => Ordering::Release,
            "Acquire" => Ordering::Acquire,
            "AcqRel" => Ordering::AcqRel,
            "SeqCst" => Ordering::SeqCst,
            _ => return Err(format!("an atomic ordering not known: `{name}`")),
        })
    }

    /// `a × b + c + d` of 128-bit integers, as its low and high halves,
    /// from products of 64-bit halves: the back end has no arithmetic on
    /// integers wider than 128 bits. Signed, the high half is corrected by
    /// what the signs of the four take away.
    fn mul_add_128(&mut self, v: &[Value], signed: bool) -> (Value, Value) {
        use epitome_ir::module::ICmpPred;
        let t = self.b.type_of(v[0]);
        let m = self.int_const(t, u64::MAX as u128);
        let s64 = self.b.const_int(t, 64);
        let halves = |fx: &mut Self, x: Value| (fx.b.and(x, m), fx.b.lshr(x, s64));
        let (a0, a1) = halves(self, v[0]);
        let (b0, b1) = halves(self, v[1]);
        let p00 = self.b.mul(a0, b0);
        let p01 = self.b.mul(a0, b1);
        let p10 = self.b.mul(a1, b0);
        let p11 = self.b.mul(a1, b1);
        let (p00l, p00h) = halves(self, p00);
        let (p01l, p01h) = halves(self, p01);
        let (p10l, p10h) = halves(self, p10);
        let mid = self.b.add(p00h, p01l);
        let mid = self.b.add(mid, p10l);
        let (midl, midh) = halves(self, mid);
        let lo = self.b.shl(midl, s64);
        let mut lo = self.b.or(lo, p00l);
        let hi = self.b.add(p11, p01h);
        let hi = self.b.add(hi, p10h);
        let mut hi = self.b.add(hi, midh);
        let s127 = self.b.const_int(t, 127);
        if signed {
            let sa = self.b.ashr(v[0], s127);
            let sb = self.b.ashr(v[1], s127);
            let x = self.b.mul(sa, v[1]);
            let y = self.b.mul(v[0], sb);
            hi = self.b.add(hi, x);
            hi = self.b.add(hi, y);
        }
        for &c in &v[2..4] {
            let sum = self.b.add(lo, c);
            let carry = self.b.icmp(ICmpPred::Ult, sum, lo);
            let carry = self.int_to(carry, t, false);
            hi = self.b.add(hi, carry);
            if signed {
                let sc = self.b.ashr(c, s127);
                hi = self.b.add(hi, sc);
            }
            lo = sum;
        }
        (lo, hi)
    }

    fn bits(&mut self, t: epitome_ir::types::TypeId) -> u32 {
        match self.b.module().types.get(t) {
            epitome_ir::types::Type::Int(n) => *n,
            _ => 64,
        }
    }

    fn arith2(&mut self, op: &str, args: Vec<Operand>) -> R<Pv> {
        if op == "/" || op == "%" {
            // Unchecked: no test for zero (but a constant says it).
            let x = self.imm(args[0])?;
            let y = self.imm(args[1])?;
            let signed = self.signed(args[0].ty);
            if self.cx.const_eval {
                self.overflow_check(if op == "/" { "div" } else { "rem" }, signed, x, y);
            }
            let bop = match (op, signed) {
                ("/", true) => BinOp::SDiv,
                ("/", false) => BinOp::UDiv,
                (_, true) => BinOp::SRem,
                _ => BinOp::URem,
            };
            let v = self.b.binary(bop, x, y);
            return Ok(Pv::Val(Operand { ty: args[0].ty, v: Val::Imm(v) }));
        }
        Ok(Pv::Val(self.arith(op, args[0], args[1])?))
    }
}

/// A float maths intrinsic of `core` (`sqrtf32`, `fabs`,
/// `round_ties_even_f64`, `fmaf16`): the LLVM intrinsic it is, and its
/// type's width if the name says it.
fn float_math(name: &str) -> Option<(&'static str, Option<u32>)> {
    let (base, bits) = ["f16", "f32", "f64", "f128"]
        .iter()
        .find_map(|w| name.strip_suffix(w).map(|b| (b.trim_end_matches('_'), w[1..].parse().ok())))
        .unwrap_or((name, None));
    let op = match base {
        "sqrt" => "sqrt",
        "floor" => "floor",
        "ceil" => "ceil",
        "trunc" => "trunc",
        "round" => "round",
        "round_ties_even" | "rint" | "nearbyint" => "roundeven",
        "fabs" => "fabs",
        "copysign" => "copysign",
        "fma" => "fma",
        "fmuladd" => "fmuladd",
        // `maximum_number_nsz`: NaN loses, and either zero may win.
        "minnum" | "minimum_number_nsz" => "minnum",
        "maxnum" | "maximum_number_nsz" => "maxnum",
        "minimum" => "minimum",
        "maximum" => "maximum",
        "powi" => "powi",
        // The C library's, through the back end.
        "sin" => "sin",
        "cos" => "cos",
        "tan" => "tan",
        "exp" => "exp",
        "exp2" => "exp2",
        "log" => "log",
        "log2" => "log2",
        "log10" => "log10",
        "pow" => "pow",
        _ => return None,
    };
    Some((op, bits))
}

/// The 128-bit FNV-1a hash of `bytes`.
pub(super) fn fnv128(bytes: &[u8]) -> u128 {
    let mut h: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    for &b in bytes {
        h ^= b as u128;
        h = h.wrapping_mul((1 << 88) + 0x13b);
    }
    h
}

impl Fx<'_, '_, '_, '_> {
    /// The size and alignment of a value of the unsized type `t` (a struct
    /// whose last field is unsized, or a slice, `str` or `dyn`) with
    /// metadata `meta`.
    pub(super) fn unsized_size_align(&mut self, t: Ty, meta: Value) -> R<(Value, Value)> {
        let tcx = self.cx.tcx;
        let isz = self.isize_t();
        match tcx.kind(t) {
            TyKind::Slice(e) => {
                let el = self.layout(e)?;
                let s = self.b.const_int(isz, el.size as i64);
                let size = self.b.mul(meta, s);
                Ok((size, self.b.const_int(isz, el.align as i64)))
            }
            TyKind::Str => Ok((meta, self.b.const_int(isz, 1))),
            TyKind::Dyn(_) => {
                let ps = self.cx.lcx.target.ptr_size;
                let at = self.offset(meta, ps);
                let size = self.load_imm(isz, at, ps);
                let at = self.offset(meta, 2 * ps);
                let align = self.load_imm(isz, at, ps);
                Ok((size, align))
            }
            TyKind::Adt(..) => {
                let l = self.layout(t)?;
                let n = match &l.fields {
                    crate::layout::Fields::Arbitrary { offsets, .. } => offsets.len(),
                    _ => return Err("size of an unsized type that is not a struct".into()),
                };
                let last = n.checked_sub(1).ok_or("unsized type with no fields")?;
                let ft = self.field_ty(t, 0, last)?;
                let (ts, mut ta) = self.unsized_size_align(ft, meta)?;
                // `repr(packed(n))`: no field is more aligned than that.
                if let TyKind::Adt(d, _) = tcx.kind(t) {
                    let def = &self.cx.r.defs[d.0 as usize];
                    let ast = &self.cx.crates[def.krate as usize].files[def.file as usize].ast;
                    let packed = ast.children(def.node).iter().filter(|&&c| ast.kind(c) == crate::ast::Kind::Attribute).find_map(|&c| {
                        let text = ast.text(c);
                        let i = text.find("packed")?;
                        let rest = &text[i + 6..];
                        let n = rest.strip_prefix('(').and_then(|r| r.split(')').next()).and_then(|n| n.trim().parse::<u64>().ok());
                        Some(n.unwrap_or(1))
                    });
                    if let Some(p) = packed {
                        let pc = self.b.const_int(isz, p as i64);
                        let gt = self.b.icmp(epitome_ir::module::ICmpPred::Ugt, ta, pc);
                        ta = self.b.select(gt, pc, ta);
                    }
                }
                let off = self.b.const_int(isz, l.offset(last) as i64);
                let one = self.b.const_int(isz, 1);
                let mask_of = |fx: &mut Self, a: Value| {
                    let m = fx.b.sub(a, one);
                    let ones = fx.b.const_int(isz, -1);
                    (m, fx.b.xor(m, ones))
                };
                // The tail starts at its own alignment.
                let (m, nm) = mask_of(self, ta);
                let o = self.b.add(off, m);
                let off = self.b.and(o, nm);
                // The whole is as aligned as the greater of the two.
                let sa = self.b.const_int(isz, l.align as i64);
                let gt = self.b.icmp(epitome_ir::module::ICmpPred::Ugt, ta, sa);
                let align = self.b.select(gt, ta, sa);
                let end = self.b.add(off, ts);
                let (m, nm) = mask_of(self, align);
                let e = self.b.add(end, m);
                let size = self.b.and(e, nm);
                Ok((size, align))
            }
            _ => Err("size of an unsized type other than a slice".into()),
        }
    }

    /// System V x86-64's `va_arg` of a scalar `it` (a float if `float`): from
    /// the register save area while `gp_offset` (`fp_offset`) is within it,
    /// else from the overflow area. The `va_list` is `{ gp_offset: u32,
    /// fp_offset: u32, overflow_arg_area: ptr, reg_save_area: ptr }`.
    pub(super) fn va_arg_sysv(&mut self, ap: Value, it: epitome_ir::types::TypeId, float: bool) -> Value {
        let i32t = self.b.module().types.int(32);
        let isz = self.isize_t();
        let ptr = self.ptr_t();
        let i8t = self.i8t();
        let off_at = if float { self.offset(ap, 4) } else { ap };
        let off = self.load_imm(i32t, off_at, 4);
        let limit = self.b.const_int(i32t, if float { 160 } else { 40 });
        let in_regs = self.b.icmp(epitome_ir::module::ICmpPred::Ule, off, limit);
        let reg = self.new_block("va.reg");
        let stack = self.new_block("va.stack");
        let done = self.new_block("va.done");
        self.b.cond_br(in_regs, reg, stack);
        self.b.at(reg);
        let area_at = self.offset(ap, 16);
        let area = self.load_imm(ptr, area_at, 8);
        let offz = self.b.zext(off, isz);
        let from_regs = self.b.gep(i8t, area, &[offz]);
        let step = self.b.const_int(i32t, if float { 16 } else { 8 });
        let next = self.b.add(off, step);
        self.store_imm(next, off_at, 4);
        self.b.br(done);
        self.b.at(stack);
        let ov_at = self.offset(ap, 8);
        let ov = self.load_imm(ptr, ov_at, 8);
        let eight = self.b.const_int(isz, 8);
        let ov_next = self.b.gep(i8t, ov, &[eight]);
        self.store_imm(ov_next, ov_at, 8);
        self.b.br(done);
        self.b.at(done);
        let addr = self.b.phi(ptr, &[(from_regs, reg), (ov, stack)]);
        self.load_imm(it, addr, 8)
    }

    /// `type_name`: a type as `rustc` writes it, items by their paths.
    pub(super) fn type_name_of(&self, t: Ty) -> String {
        let tcx = self.cx.tcx;
        let r = self.cx.r;
        let list = |l: crate::ty::List| tcx.tys(l).into_iter().map(|x| self.type_name_of(x)).collect::<Vec<_>>();
        match tcx.kind(t) {
            TyKind::Adt(d, l) => {
                let args = list(l);
                if args.is_empty() { r.def_path(d) } else { format!("{}<{}>", r.def_path(d), args.join(", ")) }
            }
            TyKind::Ref(m, x) => format!("&{}{}", if m == crate::ty::Mutbl::Mut { "mut " } else { "" }, self.type_name_of(x)),
            TyKind::Ptr(m, x) => format!("*{} {}", if m == crate::ty::Mutbl::Mut { "mut" } else { "const" }, self.type_name_of(x)),
            TyKind::Slice(x) => format!("[{}]", self.type_name_of(x)),
            // `dyn Fn(A) -> R` as written; other traits with their arguments and `Name = Type` bindings; joined by `+`.
            TyKind::Dyn(d) => {
                let parts: Vec<String> = tcx
                    .dyn_of(d)
                    .traits
                    .iter()
                    .map(|tr| {
                        let path = r.def_path(tr.def);
                        let fn_family = ["fn", "fn_mut", "fn_once"].iter().any(|l| tcx.lang.get(l) == Some(&tr.def));
                        if fn_family && let Some(&a) = tcx.tys(tr.args).first() && let TyKind::Tuple(al) = tcx.kind(a) {
                            let args = list(al).join(", ");
                            let out = tr.bindings.first().map(|b| self.type_name_of(b.1)).filter(|o| o != "()");
                            return match out {
                                Some(o) => format!("{path}({args}) -> {o}"),
                                None => format!("{path}({args})"),
                            };
                        }
                        let mut inner = list(tr.args);
                        inner.extend(tr.bindings.iter().map(|b| format!("{} = {}", r.defs[b.0.0 as usize].name, self.type_name_of(b.1))));
                        if inner.is_empty() { path } else { format!("{path}<{}>", inner.join(", ")) }
                    })
                    .collect();
                format!("dyn {}", parts.join(" + "))
            }
            TyKind::Tuple(l) => {
                let a = list(l);
                if a.len() == 1 { format!("({},)", a[0]) } else { format!("({})", a.join(", ")) }
            }
            _ => tcx.display(r, t),
        }
    }
}
