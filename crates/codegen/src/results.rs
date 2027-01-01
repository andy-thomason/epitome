//! Results of several values (`ret { double, double, double } %r`) in the
//! registers the convention returns them in, where selection does not do it
//! by itself: where the convention counts them (`"result-counts"`, x86's).
//!
//! An aggregate's leaves are taken in order, an `i128` as its halves and a
//! wide vector as registers' worths of it:
//!
//! - integers go in the result registers (rax, rdx, rcx), in turn;
//! - `float`s and `double`s, while fewer than two values are in them, and
//!   vectors, while fewer than four are, in the vector registers;
//! - further `float`s and `double`s on the x87 stack, the first on top;
//! - and if any is left over, all go in memory: the caller passes the
//!   address of room for them as a first argument, which the function
//!   returns.
//!
//! So the function returns, and its caller takes, a flat struct of what is
//! in registers, and the x87 stack is loaded just before the return and
//! stored just after the call. Both sides are rewritten here, each from the
//! function type alone.
//!
//! (C's and Rust's structs seldom come to this: clang and rustc return
//! those of more than 16 bytes in memory by themselves.)

use epitome_ir::module::*;
use epitome_ir::types::{Type, TypeId};

use crate::aggregates::{Leaf, leaves, leaves_of, rebuild};
use crate::prepare::{Ctx, Seq, callee_name, shuffle_lanes};

/// How many values a convention returns where: integers, `float`s and
/// `double`s in vector registers and then on the x87 stack, and vectors.
#[derive(Clone, Copy, Debug)]
pub struct Counts {
    pub ints: usize,
    pub scalars: usize,
    pub x87: usize,
    pub vectors: usize,
}

/// A register's worth of a leaf: its type, and the leaf and which part of
/// it, lowest first.
#[derive(Clone, Copy)]
struct Piece {
    leaf: usize,
    part: u32,
    ty: TypeId,
    x87: bool,
}

enum Plan {
    /// The pieces, and the type of those not on the x87 stack (none if
    /// there is one, which is returned as it is).
    Registers {
        leaves: Vec<Leaf>,
        pieces: Vec<Piece>,
        ty: TypeId,
    },
    Memory {
        leaves: Vec<Leaf>,
    },
}

/// How many pieces a leaf is in.
fn parts(cx: &Ctx, leaf: TypeId) -> Option<u32> {
    match *cx.m.types.get(leaf) {
        Type::Int(128) => Some(2),
        Type::Int(1..=64) | Type::Ptr(0) | Type::Float | Type::Double => Some(1),
        Type::Vector { len, elem, scalable: false } => {
            let e = match cx.m.types.get(elem) {
                Type::Int(b @ (8 | 16 | 32 | 64)) => *b,
                Type::Float => 32,
                Type::Double | Type::Ptr(0) => 64,
                _ => return None,
            };
            let (bits, reg) = (len * e, cx.vector_bits());
            (len > 1 && reg > 0 && bits.is_power_of_two()).then(|| (bits / reg).max(1))
        }
        _ => None,
    }
}

/// How a result of type `ty` is returned, if not as selection does.
fn plan(cx: &mut Ctx, c: Counts, ty: TypeId) -> Option<Plan> {
    if !matches!(cx.m.types.get(ty), Type::Struct { .. } | Type::Named(_) | Type::Array { .. } | Type::Vector { .. }) {
        return None;
    }
    let ls = if matches!(cx.m.types.get(ty), Type::Vector { .. }) {
        vec![Leaf { path: vec![], ty, offset: 0 }]
    } else {
        leaves(cx, ty)?
    };
    let i64t = cx.m.types.int(64);
    let mut pieces = Vec::new();
    let (mut ints, mut fps, mut x87) = (0, 0, 0);
    // (Nothing but what selection has one register for, in a flat struct?)
    let mut plain = ls.iter().all(|l| l.path.len() <= 1) && !matches!(cx.m.types.get(ty), Type::Array { .. });
    for (k, l) in ls.iter().enumerate() {
        let n = parts(cx, l.ty)?;
        plain &= n == 1;
        for part in 0..n {
            let ty = match *cx.m.types.get(l.ty) {
                Type::Int(128) => i64t,
                Type::Vector { len, elem, .. } if n > 1 => {
                    cx.m.types.intern(Type::Vector { len: len / n, elem, scalable: false })
                }
                _ => l.ty,
            };
            let scalar = matches!(cx.m.types.get(ty), Type::Float | Type::Double);
            let on_x87 = scalar && fps >= c.scalars;
            match cx.m.types.get(ty) {
                _ if on_x87 => x87 += 1,
                Type::Float | Type::Double | Type::Vector { .. } => fps += 1,
                _ => ints += 1,
            }
            pieces.push(Piece { leaf: k, part, ty, x87: on_x87 });
        }
    }
    if ints > c.ints || fps > c.vectors || x87 > c.x87 {
        return Some(Plan::Memory { leaves: ls });
    }
    // (`[2 x i64]` too is selection's.)
    let words = matches!(cx.m.types.get(ty), Type::Array { len: 1..=2, elem } if *elem == i64t);
    if ls.is_empty() || words || plain && x87 == 0 {
        return None;
    }
    let fields: Vec<TypeId> = pieces.iter().filter(|p| !p.x87).map(|p| p.ty).collect();
    let ty = match fields[..] {
        [one] => one,
        _ => cx.m.types.intern(Type::Struct { fields, packed: false }),
    };
    Some(Plan::Registers { leaves: ls, pieces, ty })
}

fn x87(cx: &mut Ctx, s: &mut Seq, op: &str, ty: TypeId, at: Value) {
    let void = cx.m.types.void();
    let size = if matches!(cx.m.types.get(ty), Type::Float) { "s" } else { "l" };
    let ptr = cx.m.types.ptr(0);
    let name = format!("llvm.epitome.x87.{op}{size}");
    let callee = crate::legalize::declare(cx, &name, void, &[ptr]);
    let fn_ty = cx.m.types.intern(Type::Function { ret: void, params: vec![ptr], varargs: false });
    s.op_void(Op::Call(Box::new(Call {
        tail: TailKind::None,
        fmf: FastMath::default(),
        cconv: CallConv::default(),
        ret_attrs: vec![],
        addrspace: None,
        fn_ty,
        callee,
        args: vec![CallArg { value: at, attrs: vec![] }],
        fn_attrs: vec![],
        bundles: vec![],
    })));
}

/// Room for `bytes`, among the entry block's first instructions.
fn room(cx: &mut Ctx, f: &mut Function, slots: &mut Vec<InstId>, bytes: u64, align: u64) -> Value {
    let (i8t, i64t, ptr) = (cx.m.types.int(8), cx.m.types.int(64), cx.m.types.ptr(0));
    let count = Some(cx.int(i64t, bytes as i64));
    let op = Op::Alloca { inalloca: false, ty: i8t, count, align: Some(Align::of(align)), addrspace: None };
    let i = f.add_inst(op, Some((None, ptr)));
    slots.push(i);
    f.result(i)
}

fn at_offset(cx: &mut Ctx, s: &mut Seq, p: Value, off: u64) -> Value {
    if off == 0 {
        return p;
    }
    let (i8t, i64t, ptr) = (cx.m.types.int(8), cx.m.types.int(64), cx.m.types.ptr(0));
    let n = cx.int(i64t, off as i64);
    s.op(Op::Gep { flags: GepFlags::default(), source_ty: i8t, ptr: p, indices: vec![n].into() }, ptr)
}

/// The size and alignment of the room a result of type `ty` is returned in.
fn size_align(cx: &Ctx, ty: TypeId) -> Result<(u64, u64), String> {
    Ok((cx.size_of(ty)?, cx.dl.abi_align(&cx.m.types, ty).unwrap_or(16).max(16)))
}

/// A result of type `ty`, made again of its leaves.
fn whole(cx: &mut Ctx, s: &mut Seq, ty: TypeId, vals: &[Value], ls: &[Leaf]) -> Value {
    if ls[0].path.is_empty() { vals[0] } else { rebuild(cx, s, ty, vals, ls, 0) }
}

/// Results put where the convention has them, in `f` and in its calls.
pub fn lower(cx: &mut Ctx, f: &mut Function) -> Result<(), String> {
    let Some(c) = cx.results else { return Ok(()) };
    let (i64t, i128t, ptr) = (cx.m.types.int(64), cx.m.types.int(128), cx.m.types.ptr(0));
    let Type::Function { ret, params, varargs } = cx.m.types.get(f.ty).clone() else { return Ok(()) };
    let mut slots = Vec::new();

    let own = plan(cx, c, ret);
    let mut out = None;
    match &own {
        Some(Plan::Registers { ty, .. }) => {
            f.ty = cx.m.types.intern(Type::Function { ret: *ty, params, varargs });
        }
        Some(Plan::Memory { .. }) => {
            let p = f.add_local(None, ptr, LocalDef::Param(0));
            f.params.insert(0, Param { local: p, attrs: vec![] });
            for (k, p) in f.params.iter().enumerate() {
                f.locals[p.local.index()].def = LocalDef::Param(k as u32);
            }
            let params = [vec![ptr], params].concat();
            f.ty = cx.m.types.intern(Type::Function { ret: ptr, params, varargs });
            out = Some(Value::Local(p));
        }
        None => {}
    }

    for b in f.layout.clone() {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            k += 1;
            match f.insts[i.index()].op.clone() {
                Op::Ret(Some(v)) if own.is_some() => {
                    let split = Default::default();
                    let mut s = Seq { f, new: Vec::new() };
                    let values = |cx: &mut Ctx, s: &mut Seq, ls: &[Leaf]| {
                        if ls[0].path.is_empty() { Ok(vec![v]) } else { leaves_of(cx, s, &split, v, ret) }
                    };
                    let r = match own.as_ref().unwrap() {
                        Plan::Memory { leaves } => {
                            for (v, l) in values(cx, &mut s, leaves)?.into_iter().zip(leaves) {
                                let at = at_offset(cx, &mut s, out.unwrap(), l.offset);
                                let align = Some(Align::of(1));
                                s.op_void(Op::Store { volatile: false, atomic: None, value: v, ptr: at, align });
                            }
                            out.unwrap()
                        }
                        Plan::Registers { leaves, pieces, ty } => {
                            let vals = values(cx, &mut s, leaves)?;
                            let (mut regs, mut stack) = (Vec::new(), Vec::new());
                            for p in pieces {
                                let (v, lt) = (vals[p.leaf], leaves[p.leaf].ty);
                                let v = match (cx.m.types.get(lt).clone(), cx.m.types.get(p.ty).clone()) {
                                    (Type::Int(128), _) => {
                                        let by = cx.int(i128t, 64);
                                        let v = if p.part == 0 { v } else { s.bin(BinOp::LShr, v, by, i128t) };
                                        s.cast(CastOp::Trunc, v, i64t)
                                    }
                                    (Type::Vector { len, .. }, Type::Vector { len: n, .. }) if n < len => {
                                        let none = Value::Const(
                                            cx.m.consts.intern(Constant { ty: lt, kind: ConstKind::Poison }),
                                        );
                                        let lanes: Vec<u32> = (p.part * n..(p.part + 1) * n).collect();
                                        shuffle_lanes(cx, &mut s, v, none, &lanes, p.ty)
                                    }
                                    _ => v,
                                };
                                if p.x87 { stack.push((v, p.ty)) } else { regs.push((v, p.ty)) }
                            }
                            // (The last first, which the others go above.)
                            for (v, ty) in stack.into_iter().rev() {
                                let at = room(cx, s.f, &mut slots, 8, 8);
                                let align = Some(Align::of(8));
                                s.op_void(Op::Store { volatile: false, atomic: None, value: v, ptr: at, align });
                                x87(cx, &mut s, "fld", ty, at);
                            }
                            if let [(v, _)] = regs[..] {
                                v
                            } else {
                                let poison = ConstKind::Poison;
                                let mut agg = Value::Const(cx.m.consts.intern(Constant { ty: *ty, kind: poison }));
                                for (n, (v, _)) in regs.into_iter().enumerate() {
                                    let indices = vec![n as u32].into();
                                    agg = s.op(Op::InsertValue { aggregate: agg, element: v, indices }, *ty);
                                }
                                agg
                            }
                        }
                    };
                    let new = std::mem::take(&mut s.new);
                    f.insts[i.index()].op = Op::Ret(Some(r));
                    k += new.len();
                    let at = k - 1 - new.len();
                    f.blocks[b.index()].insts.splice(at..at, new);
                }
                Op::Call(call) | Op::Invoke { call, .. } => {
                    let asm = matches!(call.callee, Value::Const(c)
                        if matches!(cx.m.constant(c).kind, ConstKind::InlineAsm(_)));
                    if asm || callee_name(cx.m, &call).is_some_and(|n| n.starts_with("llvm.")) {
                        continue;
                    }
                    let Type::Function { ret, params, varargs } = cx.m.types.get(call.fn_ty).clone() else { continue };
                    let Some(plan) = plan(cx, c, ret) else { continue };
                    if call.tail == TailKind::MustTail {
                        return Err("a musttail call whose result is not in plain registers".into());
                    }
                    let mut call = call;
                    let result = f.insts[i.index()].result;
                    let mut memory = None;
                    let new_ret = match &plan {
                        Plan::Registers { ty, .. } => {
                            call.fn_ty = cx.m.types.intern(Type::Function { ret: *ty, params, varargs });
                            *ty
                        }
                        Plan::Memory { .. } => {
                            let (size, align) = size_align(cx, ret)?;
                            let p = room(cx, f, &mut slots, size, align);
                            call.args.insert(0, CallArg { value: p, attrs: vec![] });
                            // (The callee writes to this frame.)
                            call.tail = TailKind::None;
                            let params = [vec![ptr], params].concat();
                            call.fn_ty = cx.m.types.intern(Type::Function { ret: ptr, params, varargs });
                            memory = Some(p);
                            ptr
                        }
                    };
                    if let Some(c) = f.insts[i.index()].op.call_mut() {
                        *c = *call;
                    }
                    let r = f.add_local(None, new_ret, LocalDef::Inst(i));
                    f.insts[i.index()].result = Some(r);
                    // What comes after: an invoke's result is taken on its
                    // normal edge, in a block of its own.
                    let (to, at) = match f.insts[i.index()].op {
                        Op::Invoke { normal, .. } => {
                            let e = f.add_block(None);
                            let at = f.layout.iter().position(|&x| x == b).unwrap();
                            f.layout.insert(at + 1, e);
                            f.push_inst(e, Op::Br(normal), None);
                            if let Op::Invoke { normal: n, .. } = &mut f.insts[i.index()].op {
                                *n = e;
                            }
                            f.retarget_phis(normal, b, e);
                            (e, 0)
                        }
                        _ => (b, k),
                    };
                    let mut s = Seq { f, new: Vec::new() };
                    let (vals, ls): (Vec<Value>, _) = match &plan {
                        Plan::Memory { leaves } => {
                            let mut vals = Vec::new();
                            for l in leaves {
                                let at = at_offset(cx, &mut s, memory.unwrap(), l.offset);
                                let align = Some(Align::of(1));
                                vals.push(s.op(Op::Load { volatile: false, atomic: None, ptr: at, align }, l.ty));
                            }
                            (vals, leaves)
                        }
                        Plan::Registers { leaves, pieces, ty } => {
                            // (The x87 stack first: it must be empty for
                            // whatever is next.)
                            let mut got = Vec::new();
                            for p in pieces.iter().filter(|p| p.x87) {
                                let at = room(cx, s.f, &mut slots, 8, 8);
                                x87(cx, &mut s, "fstp", p.ty, at);
                                got.push(at);
                            }
                            let one = pieces.iter().filter(|p| !p.x87).count() == 1;
                            let (mut n, mut m) = (0, 0);
                            let mut vals: Vec<Option<Value>> = vec![None; leaves.len()];
                            for p in pieces {
                                let v = if p.x87 {
                                    m += 1;
                                    let (at, align) = (got[m - 1], Some(Align::of(8)));
                                    s.op(Op::Load { volatile: false, atomic: None, ptr: at, align }, p.ty)
                                } else if one {
                                    Value::Local(r)
                                } else {
                                    n += 1;
                                    let (aggregate, indices) = (Value::Local(r), vec![n - 1].into());
                                    debug_assert_eq!(cx.m.types.member(*ty, u64::from(n - 1)), Some(p.ty));
                                    s.op(Op::ExtractValue { aggregate, indices }, p.ty)
                                };
                                let lt = leaves[p.leaf].ty;
                                let low = vals[p.leaf];
                                let v = match (cx.m.types.get(lt).clone(), cx.m.types.get(p.ty).clone()) {
                                    (Type::Int(128), _) => {
                                        let v = s.cast(CastOp::ZExt, v, i128t);
                                        match low {
                                            None => v,
                                            Some(low) => {
                                                let by = cx.int(i128t, 64);
                                                let v = s.bin(BinOp::Shl, v, by, i128t);
                                                s.bin(BinOp::Or, v, low, i128t)
                                            }
                                        }
                                    }
                                    // Widened with lanes of nothing, then
                                    // put after those before it.
                                    (Type::Vector { len, .. }, Type::Vector { len: n, .. }) if n < len => {
                                        let none = Value::Const(
                                            cx.m.consts.intern(Constant { ty: p.ty, kind: ConstKind::Poison }),
                                        );
                                        let wide: Vec<u32> = (0..len).map(|l| l.min(n)).collect();
                                        let v = shuffle_lanes(cx, &mut s, v, none, &wide, lt);
                                        match low {
                                            None => v,
                                            Some(low) => {
                                                let from = p.part * n;
                                                let mix: Vec<u32> = (0..len)
                                                    .map(|l| if l < from { l } else { len + (l - from).min(n) })
                                                    .collect();
                                                shuffle_lanes(cx, &mut s, low, v, &mix, lt)
                                            }
                                        }
                                    }
                                    _ => v,
                                };
                                vals[p.leaf] = Some(v);
                            }
                            (vals.into_iter().map(|v| v.unwrap()).collect(), leaves)
                        }
                    };
                    if let Some(old) = result {
                        let v = whole(cx, &mut s, ret, &vals, ls);
                        s.f.replace_uses(Value::Local(old), v);
                    }
                    let new = std::mem::take(&mut s.new);
                    if to == b {
                        k += new.len();
                    }
                    f.blocks[to.index()].insts.splice(at..at, new);
                }
                _ => {}
            }
        }
    }
    let entry = f.layout[0];
    f.blocks[entry.index()].insts.splice(0..0, slots);
    Ok(())
}
