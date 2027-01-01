//! Vector type legalisation: vectors are made into what the description's
//! instructions take. Values of vector types wider than a 128-bit register
//! become lists of 128-bit parts; those with lane counts not a power of
//! two, or narrower than a d register, become a scalar for each lane.
//!
//! Each instruction with a split result or operand is replaced by one per
//! part: element-wise operations, comparisons (whose masks are split as
//! their operands are), selects, loads and stores, phis, and calls to
//! element-wise intrinsics (declared again for the part's type). Others
//! need more:
//!
//! - **Widening** (`sext`, `zext`) is done one doubling at a time, each
//!   part giving two: the extension of its low half and of its high half
//!   (`sxtl` and `sxtl2`). Wider steps are made into chains first.
//! - **Narrowing** (`trunc`) also halves at each step: two parts give one,
//!   the truncations of each joined (`xtn` and `xtn2`).
//! - **Shuffles** take each result lane from the part holding it: whole
//!   parts are reused, splats splatted, and other lanes extracted and
//!   inserted one by one. Shuffles of legal vectors with no instruction are
//!   done the same way. `insertelement` and `extractelement` with constant
//!   lanes go to the part holding the lane.
//! - **Reductions** (`llvm.vector.reduce.*`) combine the parts with the
//!   same operation, then reduce one part. A partial reduction adds its
//!   parts to the accumulator, folding halves together to its width.
//!
//! Before splitting, vectors of pointers become vectors of i64, masks are
//! given the lane widths their uses need (`fix_masks`), and operations
//! with no instruction are rewritten (`rewrite_vector_ops`); after it,
//! those still without one are done lane by lane (`expand_lanewise`).
//! Other operations on split vectors are reported as not supported.

use std::collections::HashMap;

use epitome_ir::module::*;
use epitome_ir::types::{Type, TypeId};

use crate::prepare::{Ctx, callee_name};

/// The lanes, element type and element width of a vector type.
fn vec_info(cx: &Ctx, ty: TypeId) -> Option<(u32, TypeId, u32)> {
    match cx.m.types.get(ty) {
        Type::Vector { scalable: false, len, elem } => {
            let eb = match cx.m.types.get(*elem) {
                Type::Int(b) => *b,
                Type::Float => 32,
                Type::Double => 64,
                _ => return None,
            };
            Some((*len, *elem, eb))
        }
        _ => None,
    }
}

/// How many parts a value of type `ty` needs, if it is not legal: 128-bit
/// parts, or, for lane counts not a power of two and vectors narrower than
/// a d register, a scalar for each lane.
/// Masks (vectors of i1) are not decided by their own type.
fn split_count(cx: &Ctx, ty: TypeId) -> Option<usize> {
    let (len, _, eb) = vec_info(cx, ty)?;
    if eb == 1 {
        return None;
    }
    let bits = len * eb;
    let vb = cx.vector_bits();
    if vb == 0 || !len.is_power_of_two() || bits < cx.min_vector_bits() {
        return Some(len as usize);
    }
    (bits > vb).then_some((bits / vb) as usize)
}

/// The type of each part of a split vector of `len` lanes of `elem` (`eb`
/// bits wide): a 128-bit vector, or, for those scalarised, the element
/// itself. For masks, `elem` is i1 and `eb` the width of the
/// lanes compared.
fn part(cx: &mut Ctx, len: u32, elem: TypeId, eb: u32) -> TypeId {
    let vb = cx.vector_bits();
    if vb > 0 && len.is_power_of_two() && len * eb >= cx.min_vector_bits() { vec_ty(cx, vb / eb, elem) } else { elem }
}

fn is_vec(cx: &Ctx, ty: TypeId) -> bool {
    matches!(cx.m.types.get(ty), Type::Vector { .. })
}

fn vec_ty(cx: &mut Ctx, len: u32, elem: TypeId) -> TypeId {
    cx.m.types.intern(Type::Vector { scalable: false, len, elem })
}

/// The LLVM name of a type in an intrinsic's name: `v4i32`, `v2f64`.
pub(crate) fn mangle(cx: &Ctx, ty: TypeId) -> String {
    match cx.m.types.get(ty) {
        Type::Vector { len, elem, scalable } => format!("{}v{len}{}", if *scalable { "nx" } else { "" }, mangle(cx, *elem)),
        Type::Int(b) => format!("i{b}"),
        Type::Float => "f32".into(),
        Type::Double => "f64".into(),
        _ => "?".into(),
    }
}

/// A function declaration (an intrinsic), found or added.
pub fn declare(cx: &mut Ctx, name: &str, ret: TypeId, params: &[TypeId]) -> Value {
    let g = match cx.m.globals.iter().position(|g| g.name.as_deref() == Some(name)) {
        Some(i) => GlobalId(i as u32),
        None => {
            let ty = cx.m.types.intern(Type::Function { ret, params: params.to_vec(), varargs: false });
            let mut f = Function { ty, ..Default::default() };
            for (k, &t) in params.iter().enumerate() {
                let local = f.add_local(None, t, LocalDef::Param(k as u32));
                f.params.push(Param { local, attrs: vec![] });
            }
            let g = GlobalId(cx.m.globals.len() as u32);
            cx.m.globals.push(Global {
                name: Some(name.to_string()),
                props: GlobalProps::default(),
                attachments: vec![],
                kind: GlobalKind::Function(Box::new(f)),
            });
            cx.m.global_order.push(g);
            g
        }
    };
    let ptr = cx.m.types.ptr(0);
    Value::Const(cx.m.consts.intern(Constant { ty: ptr, kind: ConstKind::Global(g) }))
}

struct Builder<'f> {
    f: &'f mut Function,
    new: Vec<InstId>,
}

impl Builder<'_> {
    fn op(&mut self, op: Op, ty: Option<TypeId>) -> Value {
        let i = self.f.add_inst(op, ty.map(|t| (None, t)));
        self.new.push(i);
        if ty.is_some() { self.f.result(i) } else { Value::Const(ConstId(0)) }
    }
}

fn shuffle(b: &mut Builder, cx: &mut Ctx, a: Value, bv: Value, lanes: &[i32], ty: TypeId) -> Value {
    let i32t = cx.m.types.int(32);
    let elems: Vec<ConstId> = lanes
        .iter()
        .map(|&l| {
            cx.m.consts
                .intern(Constant { ty: i32t, kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(32, l as i64)) })
        })
        .collect();
    let mty = vec_ty(cx, lanes.len() as u32, i32t);
    let mask = cx.m.consts.intern(Constant { ty: mty, kind: ConstKind::Vector(elems) });
    b.op(Op::ShuffleVector { a, b: bv, mask }, Some(ty))
}

/// How mask `v` is split (its parts' count and type), as the comparison that
/// made it was, through logic, freezes, selects and phis; `None` if it is
/// not.
fn mask_split(cx: &mut Ctx, f: &Function, v: Value, seen: &mut Vec<LocalId>) -> Option<(usize, TypeId)> {
    let Value::Local(x) = v else { return None };
    let LocalDef::Inst(d) = f.locals[x.index()].def else { return None };
    if seen.contains(&x) {
        return None;
    }
    seen.push(x);
    let r = match &f.insts[d.index()].op {
        Op::ICmp { lhs, .. } | Op::FCmp { lhs, .. } => {
            let t = cx.value_ty(f, *lhs);
            let n = split_count(cx, t);
            match (n, vec_info(cx, t)) {
                (Some(n), Some((len, _, eb))) => {
                    let i1 = cx.m.types.int(1);
                    Some((n, part(cx, len, i1, eb)))
                }
                _ => None,
            }
        }
        Op::Binary { lhs, rhs, .. } => mask_split(cx, f, *lhs, seen).or_else(|| mask_split(cx, f, *rhs, seen)),
        Op::Freeze(a) => mask_split(cx, f, *a, seen),
        Op::Select { then_value, else_value, .. } => {
            mask_split(cx, f, *then_value, seen).or_else(|| mask_split(cx, f, *else_value, seen))
        }
        Op::Phi { incoming, .. } => incoming.clone().iter().find_map(|(v, _)| mask_split(cx, f, *v, seen)),
        _ => None,
    };
    seen.pop();
    r
}

/// The parts of mask `v` as the parts of another mask it meets are
/// (`n` of `part_ty`): its own if it is split, else cut into them lane by
/// lane (a mask whose type is legal, as a phi's, combined with one split
/// as the comparison of narrow lanes that made it was).
fn mask_parts(
    cx: &mut Ctx,
    parts: &HashMap<LocalId, Vec<Value>>,
    bld: &mut Builder,
    v: Value,
    n: usize,
    part_ty: TypeId,
) -> Result<Vec<Value>, String> {
    if !matches!(v, Value::Local(x) if !parts.contains_key(&x)) {
        return parts_of(cx, parts, bld.f, v, n, part_ty);
    }
    let i1 = cx.m.types.int(1);
    let i64t = cx.m.types.int(64);
    let lane = |cx: &mut Ctx, bld: &mut Builder, k: u32| {
        let at = cx.int(i64t, k as i64);
        bld.op(Op::ExtractElement { vector: v, index: at }, Some(i1))
    };
    let Some((m, _, _)) = vec_info(cx, part_ty) else {
        return Ok((0..n).map(|p| lane(cx, bld, p as u32)).collect());
    };
    Ok((0..n)
        .map(|p| {
            let mut acc = poison(cx, part_ty);
            for j in 0..m {
                let x = lane(cx, bld, p as u32 * m + j);
                let to = cx.int(i64t, j as i64);
                acc = bld.op(Op::InsertElement { vector: acc, element: x, index: to }, Some(part_ty));
            }
            acc
        })
        .collect())
}

fn poison(cx: &mut Ctx, ty: TypeId) -> Value {
    Value::Const(cx.m.consts.intern(Constant { ty, kind: ConstKind::Poison }))
}

/// The parts of `v`, whose type is split into `n` parts of `part_ty`.
fn parts_of(
    cx: &mut Ctx,
    parts: &HashMap<LocalId, Vec<Value>>,
    f: &Function,
    v: Value,
    n: usize,
    part_ty: TypeId,
) -> Result<Vec<Value>, String> {
    match v {
        Value::Local(x) => parts
            .get(&x)
            .cloned()
            .ok_or_else(|| format!("a split vector {:?} used before its parts", f.locals[x.index()].name)),
        Value::Const(c) => {
            let k = cx.m.constant(c).clone();
            if !is_vec(cx, part_ty) {
                return Ok((0..n)
                    .map(|p| match &k.kind {
                        ConstKind::Vector(es) => Value::Const(es[p]),
                        ConstKind::Splat(x) => Value::Const(*x),
                        other => Value::Const(cx.m.consts.intern(Constant { ty: part_ty, kind: other.clone() })),
                    })
                    .collect());
            }
            let (plen, _, _) = vec_info(cx, part_ty).unwrap();
            Ok((0..n)
                .map(|p| {
                    let kind = match &k.kind {
                        ConstKind::Vector(es) => {
                            ConstKind::Vector(es[p * plen as usize..(p + 1) * plen as usize].to_vec())
                        }
                        other => other.clone(),
                    };
                    Value::Const(cx.m.consts.intern(Constant { ty: part_ty, kind }))
                })
                .collect())
        }
        Value::Metadata(_) => Err("metadata as a vector".into()),
    }
}

/// Makes each extension or truncation change element widths by a factor
/// of two, inserting the steps between, unless an instruction does it in
/// one.
fn chain_casts(cx: &mut Ctx, f: &mut Function) {
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            if let Op::Cast { op: op @ (CastOp::SExt | CastOp::ZExt | CastOp::Trunc), value, flags, fmf } =
                f.insts[i.index()].op.clone()
                && let Some(r) = f.insts[i.index()].result
            {
                let from_ty = cx.value_ty(f, value);
                let to_ty = f.locals[r.index()].ty;
                // (Not where one instruction does the whole cast, as
                // AVX-512's vpmovdb and vpmovzxbd do.)
                let head = crate::target::Head::Cast(
                    op,
                    crate::target::head_bits(cx.m, from_ty),
                    crate::target::wide_bits(crate::target::head_bits(cx.m, to_ty)),
                );
                if let (Some((len, _, fe)), Some((_, _, te))) = (vec_info(cx, from_ty), vec_info(cx, to_ty))
                    && fe > 1
                    && (te > 2 * fe || fe > 2 * te)
                    && !cx.selects_head(|h| *h == head)
                {
                    let mid_bits = if te > fe { fe * 2 } else { fe / 2 };
                    let mid_elem = cx.m.types.int(mid_bits);
                    let mid_ty = vec_ty(cx, len, mid_elem);
                    let m = f.add_inst(Op::Cast { op, flags, fmf, value }, Some((None, mid_ty)));
                    f.blocks[b.index()].insts.insert(k, m);
                    let mv = f.result(m);
                    if let Op::Cast { value, .. } = &mut f.insts[i.index()].op {
                        *value = mv;
                    }
                    continue;
                }
            }
            k += 1;
        }
    }
}

/// An insert into a constant vector whose other lanes are zero or poison
/// (`insertelement <2 x i64> <i64 poison, i64 0>, i64 %x, i64 0`, as SROA
/// writes a struct's field into a vector): an insert into zero, which
/// descriptions have instructions for (x86's `movq` and `movd` clear the
/// rest), rather than lanes through memory.
fn inserts_into_zero(cx: &mut Ctx, f: &mut Function) {
    for i in f.insts_in_order().collect::<Vec<_>>() {
        let Op::InsertElement { vector: Value::Const(c), index, .. } = f.insts[i.index()].op else { continue };
        let Some(k) = cx.const_int(index) else { continue };
        let ConstKind::Vector(es) = &cx.m.constant(c).kind else { continue };
        let kind = |e: &ConstId| match &cx.m.constant(*e).kind {
            ConstKind::Zero | ConstKind::Null => Some(true),
            ConstKind::Int(a) => a.is_zero().then_some(true),
            ConstKind::Float(raw) => (*raw == 0).then_some(true),
            ConstKind::Poison | ConstKind::Undef => Some(false),
            _ => None,
        };
        let others: Option<Vec<bool>> =
            es.iter().enumerate().filter(|&(l, _)| l as i64 != k).map(|(_, e)| kind(e)).collect();
        if others.is_some_and(|o| o.contains(&true)) {
            let ty = cx.m.constant(c).ty;
            let zero = cx.m.consts.intern(Constant { ty, kind: ConstKind::Zero });
            if let Op::InsertElement { vector, .. } = &mut f.insts[i.index()].op {
                *vector = Value::Const(zero);
            }
        }
    }
}

/// The value a multiply-high's operand is, at the narrow lanes: what was
/// extended (and how), or a constant lane that fits them.
enum Narrow {
    Ext(CastOp, Value),
    Const(i64),
}

fn narrow_operand(cx: &Ctx, f: &Function, v: Value, ty: TypeId) -> Option<Narrow> {
    match v {
        Value::Local(x) => match f.locals[x.index()].def {
            LocalDef::Inst(d) => match f.insts[d.index()].op {
                Op::Cast { op: op @ (CastOp::ZExt | CastOp::SExt), value, .. } if cx.value_ty(f, value) == ty => {
                    Some(Narrow::Ext(op, value))
                }
                _ => None,
            },
            _ => None,
        },
        Value::Const(c) => match cx.m.constant(c).kind {
            ConstKind::Splat(e) => cx.const_int(Value::Const(e)).map(Narrow::Const),
            _ => None,
        },
        Value::Metadata(_) => None,
    }
}

/// How many times each local is used.
fn use_counts(f: &Function) -> Vec<u32> {
    let mut n = vec![0u32; f.locals.len()];
    for i in f.insts_in_order() {
        f.insts[i.index()].op.for_each_value(|v| {
            if let Value::Local(x) = v {
                n[x.index()] += 1;
            }
        });
    }
    n
}

/// The high halves of products of extended lanes, `trunc (lshr (mul (ext
/// a), (ext b)), C)` with `a` and `b` of `N`-bit lanes and `C` at least
/// `N` (a constant operand whose lane fits `N` bits will do for one of
/// them), where the description has an instruction for the high half
/// (x86's `pmulhuw` and `pmulhw`): made `trunc (lshr (mul ...), N)`, the
/// shape that instruction's pattern is, then shifted by `C - N` (as the
/// wide shift was, logically or arithmetically). The products' wide lanes
/// are never made: splitting and the lane-by-lane pass leave the shape
/// alone (`mul_high_insts`). A vector of more than a register's lanes is
/// done a part at a time, the parts joined.
fn mul_highs(cx: &mut Ctx, f: &mut Function) {
    let mut uses = use_counts(f);
    let local_op = |f: &Function, uses: &[u32], v: Value| match v {
        Value::Local(x) if uses.get(x.index()) == Some(&1) => match f.locals[x.index()].def {
            LocalDef::Inst(d) => Some((d, f.insts[d.index()].op.clone())),
            _ => None,
        },
        _ => None,
    };
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            k += 1;
            let Op::Cast { op: CastOp::Trunc, value, .. } = f.insts[i.index()].op else { continue };
            let r = f.insts[i.index()].result.unwrap();
            let ty = f.locals[r.index()].ty;
            let (Some((len, elem, n)), Some((wlen, _, wn))) = (vec_info(cx, ty), vec_info(cx, cx.value_ty(f, value)))
            else {
                continue;
            };
            if n < 8 || wlen != len || wn != 2 * n {
                continue;
            }
            let Some((sh, Op::Binary { op: sop @ (BinOp::LShr | BinOp::AShr), lhs: p, rhs: c, .. })) = local_op(f, &uses, value)
            else {
                continue;
            };
            let Some(Narrow::Const(c)) = narrow_operand(cx, f, c, ty) else { continue };
            if c < n as i64 || c >= wn as i64 {
                continue;
            }
            let Some((mul, Op::Binary { op: BinOp::Mul, lhs: x, rhs: y, .. })) = local_op(f, &uses, p) else { continue };
            let (Some(nx), Some(ny)) = (narrow_operand(cx, f, x, ty), narrow_operand(cx, f, y, ty)) else { continue };
            let ext = match (&nx, &ny) {
                (Narrow::Ext(a, _), Narrow::Ext(b, _)) if a == b => *a,
                (Narrow::Ext(a, _), Narrow::Const(_)) | (Narrow::Const(_), Narrow::Ext(a, _)) => *a,
                _ => continue,
            };
            let signed = ext == CastOp::SExt;
            // (Already the shape, but for a vector to be split.)
            if c == n as i64
                && sop == BinOp::LShr
                && matches!((&nx, &ny), (Narrow::Ext(..), Narrow::Ext(..)))
                && split_count(cx, ty).is_none()
            {
                continue;
            }
            // A constant's lane must be what extending a narrow lane gives.
            let fits = |k: i64| {
                if signed { (-(1i64 << (n - 1))..1i64 << (n - 1)).contains(&k) } else { (0..1i64 << n).contains(&k) }
            };
            if [&nx, &ny].iter().any(|o| matches!(o, Narrow::Const(k) if !fits(*k))) {
                continue;
            }
            let (count, pt) = match split_count(cx, ty) {
                None => (1, ty),
                Some(count) => {
                    let pt = part(cx, len, elem, n);
                    if !is_vec(cx, pt) {
                        continue;
                    }
                    (count, pt)
                }
            };
            if !cx.selects_mul_high(pt, signed) {
                continue;
            }
            let plen = len / count as u32;
            let wide_elem = cx.m.types.int(wn);
            let wpt = vec_ty(cx, plen, wide_elem);
            let half = cx.int(wide_elem, n as i64);
            let Value::Const(half) = half else { unreachable!() };
            let half = Value::Const(cx.m.consts.intern(Constant { ty: wpt, kind: ConstKind::Splat(half) }));
            let mut bld = Builder { f, new: Vec::new() };
            let operand = |bld: &mut Builder, cx: &mut Ctx, o: &Narrow, j: usize| match o {
                Narrow::Ext(_, a) if count == 1 => *a,
                Narrow::Ext(_, a) => {
                    let lanes: Vec<i32> = (j as i32 * plen as i32..(j as i32 + 1) * plen as i32).collect();
                    let p = poison(cx, ty);
                    shuffle(bld, cx, *a, p, &lanes, pt)
                }
                Narrow::Const(k) => {
                    let e = cx.int(elem, *k);
                    let Value::Const(e) = e else { unreachable!() };
                    Value::Const(cx.m.consts.intern(Constant { ty: pt, kind: ConstKind::Splat(e) }))
                }
            };
            let mut highs = Vec::new();
            for j in 0..count {
                let a = operand(&mut bld, cx, &nx, j);
                let bv = operand(&mut bld, cx, &ny, j);
                let cast = |bld: &mut Builder, op, value, to| {
                    bld.op(Op::Cast { op, flags: IntFlags::NONE, fmf: FastMath::default(), value }, Some(to))
                };
                let bin = |bld: &mut Builder, op, lhs, rhs, to| {
                    bld.op(Op::Binary { op, flags: IntFlags::NONE, fmf: FastMath::default(), lhs, rhs }, Some(to))
                };
                let wa = cast(&mut bld, ext, a, wpt);
                let wb = cast(&mut bld, ext, bv, wpt);
                let m = bin(&mut bld, BinOp::Mul, wa, wb, wpt);
                let h = bin(&mut bld, BinOp::LShr, m, half, wpt);
                highs.push(cast(&mut bld, CastOp::Trunc, h, pt));
            }
            // The parts joined, two at a time.
            while highs.len() > 1 {
                let mut next = Vec::new();
                for two in highs.chunks(2) {
                    let l = cx.value_ty(bld.f, two[0]);
                    let (pl, _, _) = vec_info(cx, l).unwrap();
                    let jt = vec_ty(cx, 2 * pl, elem);
                    let lanes: Vec<i32> = (0..2 * pl as i32).collect();
                    next.push(shuffle(&mut bld, cx, two[0], two[1], &lanes, jt));
                }
                highs = next;
            }
            let mut v = highs[0];
            if c > n as i64 {
                let e = cx.int(elem, c - n as i64);
                let Value::Const(e) = e else { unreachable!() };
                let amount = Value::Const(cx.m.consts.intern(Constant { ty, kind: ConstKind::Splat(e) }));
                v = bld.op(
                    Op::Binary { op: sop, flags: IntFlags::NONE, fmf: FastMath::default(), lhs: v, rhs: amount },
                    Some(ty),
                );
            }
            let new = bld.new;
            f.replace_uses(Value::Local(r), v);
            // The old shape goes (its extensions too, where only it used
            // them).
            let mut dead = vec![i, sh, mul];
            for o in [x, y] {
                if let Value::Local(l) = o
                    && uses[l.index()] == 1
                    && let LocalDef::Inst(d) = f.locals[l.index()].def
                {
                    dead.push(d);
                }
            }
            f.blocks[b.index()].insts.splice(k - 1..k, new);
            for blk in f.layout.clone() {
                f.blocks[blk.index()].insts.retain(|j| !dead.contains(j));
            }
            // (From the start of the block again: positions moved.)
            k = 0;
            uses = use_counts(f);
        }
    }
}

/// The instructions of the multiply-high shapes `mul_highs` made that the
/// description selects whole (the `trunc`, and the extensions, product and
/// shift under it): they are left as they are, their wide lanes never
/// made.
pub(crate) fn mul_high_insts(cx: &Ctx, f: &Function) -> std::collections::HashSet<InstId> {
    let mut out = std::collections::HashSet::new();
    let def = |v: Value| match v {
        Value::Local(x) => match f.locals[x.index()].def {
            LocalDef::Inst(d) => Some(d),
            _ => None,
        },
        _ => None,
    };
    for i in f.insts_in_order() {
        let Op::Cast { op: CastOp::Trunc, value, .. } = f.insts[i.index()].op else { continue };
        let ty = f.locals[f.insts[i.index()].result.unwrap().index()].ty;
        let Some((_, _, n)) = vec_info(cx, ty) else { continue };
        let Some(sh) = def(value) else { continue };
        let Op::Binary { op: BinOp::LShr, lhs: p, rhs: c, .. } = f.insts[sh.index()].op else { continue };
        if !matches!(narrow_operand(cx, f, c, ty), Some(Narrow::Const(k)) if k == n as i64) {
            continue;
        }
        let Some(mul) = def(p) else { continue };
        let Op::Binary { op: BinOp::Mul, lhs: x, rhs: y, .. } = f.insts[mul.index()].op else { continue };
        let (Some(Narrow::Ext(ea, _)), Some(Narrow::Ext(eb, _))) =
            (narrow_operand(cx, f, x, ty), narrow_operand(cx, f, y, ty))
        else {
            continue;
        };
        if ea != eb || !cx.selects_mul_high(ty, ea == CastOp::SExt) {
            continue;
        }
        out.extend([i, sh, mul, def(x).unwrap(), def(y).unwrap()]);
    }
    out
}

/// Extensions of masks to lanes of another width than the comparison that
/// made them: first to the comparison's own lanes (free: the lanes are
/// already all ones or zeros), then `and` with 1 for `zext`, then widened
/// or narrowed as integers.
fn widen_masks(cx: &mut Ctx, f: &mut Function) {
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            let Op::Cast { op: op @ (CastOp::SExt | CastOp::ZExt), value: Value::Local(m), flags, fmf } =
                f.insts[i.index()].op.clone()
            else {
                k += 1;
                continue;
            };
            let to_ty = f.locals[f.insts[i.index()].result.unwrap().index()].ty;
            let (Some((len, _, 1)), Some((_, _, te))) = (vec_info(cx, f.locals[m.index()].ty), vec_info(cx, to_ty))
            else {
                k += 1;
                continue;
            };
            // The lane width of the comparison that made the mask.
            let Some(cb) = mask_width(cx, f, Value::Local(m), &mut Vec::new()).filter(|&cb| cb != te) else {
                k += 1;
                continue;
            };
            let ce = cx.m.types.int(cb);
            let lane_ty = vec_ty(cx, len, ce);
            let mut new = Vec::new();
            let s = f.add_inst(
                Op::Cast { op: CastOp::SExt, flags: IntFlags::NONE, fmf, value: Value::Local(m) },
                Some((None, lane_ty)),
            );
            new.push(s);
            let mut v = f.result(s);
            if op == CastOp::ZExt {
                let one = cx.int(ce, 1);
                let Value::Const(one) = one else { unreachable!() };
                let ones = Value::Const(cx.m.consts.intern(Constant { ty: lane_ty, kind: ConstKind::Splat(one) }));
                let a = f.add_inst(
                    Op::Binary { op: BinOp::And, flags: IntFlags::NONE, fmf: FastMath::default(), lhs: v, rhs: ones },
                    Some((None, lane_ty)),
                );
                new.push(a);
                v = f.result(a);
            }
            // Then widened, or narrowed, as integers.
            let op = if cb < te { op } else { CastOp::Trunc };
            f.insts[i.index()].op = Op::Cast { op, flags, fmf, value: v };
            let n = new.len();
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
        }
    }
}

/// Vectors of pointers become vectors of i64: their values retyped, the
/// scalars going in and out of them converted, and vector `getelementptr`s
/// written as arithmetic.
fn pointer_vectors(cx: &mut Ctx, f: &mut Function) -> Result<(), String> {
    let i64t = cx.m.types.int(64);
    let ptr = cx.m.types.ptr(0);
    let as_int = |cx: &mut Ctx, ty: TypeId| match cx.m.types.get(ty).clone() {
        Type::Vector { scalable: false, len, elem } if elem == ptr => Some(vec_ty(cx, len, i64t)),
        _ => None,
    };
    let ptr_vec = |cx: &Ctx, ty: TypeId| matches!(cx.m.types.get(ty), Type::Vector { elem, .. } if *elem == ptr);
    // (Or constants of them: a store of `<ptr @a, ptr null>`.)
    let any_const = f.insts_in_order().any(|i| {
        let mut found = false;
        f.insts[i.index()].op.for_each_value(|v| {
            found |= matches!(*v, Value::Const(c) if ptr_vec(cx, cx.m.constant(c).ty));
        });
        found
    });
    if !any_const && !f.locals.iter().any(|l| ptr_vec(cx, l.ty)) {
        return Ok(());
    }
    for k in 0..f.locals.len() {
        if let Some(t) = as_int(cx, f.locals[k].ty) {
            f.locals[k].ty = t;
        }
    }
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            // Constants of pointer vectors: lane by lane, null as 0, poison
            // and undef as they are; a lane holding a global's address is
            // put in by instructions (not into a phi's operand, which has
            // nowhere before it for them).
            let mut op = f.insts[i.index()].op.clone();
            let is_phi = op.is_phi();
            let mut bad = false;
            let mut built: Vec<(usize, TypeId, Vec<Option<ConstId>>)> = Vec::new();
            let mut slot = 0usize;
            op.for_each_value_mut(|v| {
                slot += 1;
                if let Value::Const(c) = *v {
                    let k = cx.m.constant(c).clone();
                    if let Some(t) = as_int(cx, k.ty) {
                        let lane = |cx: &mut Ctx, e: ConstId| -> Option<ConstId> {
                            match cx.m.constant(e).kind {
                                ConstKind::Null | ConstKind::Zero => {
                                    Some(cx.m.consts.intern(Constant { ty: i64t, kind: ConstKind::Zero }))
                                }
                                ConstKind::Poison => {
                                    Some(cx.m.consts.intern(Constant { ty: i64t, kind: ConstKind::Poison }))
                                }
                                ConstKind::Undef => {
                                    Some(cx.m.consts.intern(Constant { ty: i64t, kind: ConstKind::Undef }))
                                }
                                _ => None,
                            }
                        };
                        // (A splat: of what a lane can be, a splat of it;
                        // of a global's address, as a vector of it.)
                        let kind = match k.kind {
                            ConstKind::Splat(e) if lane(cx, e).is_some() => ConstKind::Splat(lane(cx, e).unwrap()),
                            ConstKind::Splat(e) => {
                                let Type::Vector { len, .. } = *cx.m.types.get(k.ty) else { unreachable!() };
                                ConstKind::Vector(vec![e; len as usize])
                            }
                            other => other,
                        };
                        let kind = match kind {
                            ConstKind::Zero | ConstKind::Null => ConstKind::Zero,
                            ConstKind::Poison => ConstKind::Poison,
                            ConstKind::Undef => ConstKind::Undef,
                            ConstKind::Splat(e) => ConstKind::Splat(e),
                            ConstKind::Vector(es) => {
                                let lanes: Vec<Option<ConstId>> = es.iter().map(|&e| lane(cx, e)).collect();
                                if lanes.iter().all(Option::is_some) {
                                    ConstKind::Vector(lanes.into_iter().flatten().collect())
                                } else if is_phi {
                                    bad = true;
                                    return;
                                } else {
                                    // The known lanes now; the globals' below.
                                    built.push((slot, t, lanes.clone()));
                                    let zero = cx.m.consts.intern(Constant { ty: i64t, kind: ConstKind::Zero });
                                    ConstKind::Vector(lanes.into_iter().map(|l| l.unwrap_or(zero)).collect())
                                }
                            }
                            _ => {
                                bad = true;
                                return;
                            }
                        };
                        *v = Value::Const(cx.m.consts.intern(Constant { ty: t, kind }));
                    }
                }
            });
            if bad {
                return Err("a vector of pointers to globals".into());
            }
            // Each lane holding a global's address: put in, before.
            let mut lanes_new = Vec::new();
            for (at, t, lanes) in built {
                let Value::Const(orig) = ({
                    let mut n = 0;
                    let mut found = None;
                    f.insts[i.index()].op.for_each_value(|v| {
                        n += 1;
                        if n == at {
                            found = Some(*v);
                        }
                    });
                    found.unwrap()
                }) else {
                    unreachable!()
                };
                let es = match cx.m.constant(orig).kind.clone() {
                    ConstKind::Vector(es) => es,
                    ConstKind::Splat(e) => vec![e; lanes.len()],
                    _ => unreachable!(),
                };
                let mut n = 0;
                let mut cur = Value::Const(cx.m.consts.intern(Constant { ty: t, kind: ConstKind::Zero }));
                op.for_each_value(|v| {
                    n += 1;
                    if n == at {
                        cur = *v;
                    }
                });
                for (l, e) in es.iter().enumerate() {
                    if lanes[l].is_some() {
                        continue;
                    }
                    let addr = f.add_inst(
                        Op::Cast {
                            op: CastOp::PtrToInt,
                            flags: IntFlags::NONE,
                            fmf: FastMath::default(),
                            value: Value::Const(*e),
                        },
                        Some((None, i64t)),
                    );
                    lanes_new.push(addr);
                    let idx = cx.int(i64t, l as i64);
                    let ins = f.add_inst(
                        Op::InsertElement { vector: cur, element: f.result(addr), index: idx },
                        Some((None, t)),
                    );
                    lanes_new.push(ins);
                    cur = f.result(ins);
                }
                let mut n = 0;
                op.for_each_value_mut(|v| {
                    n += 1;
                    if n == at {
                        *v = cur;
                    }
                });
            }
            if !lanes_new.is_empty() {
                let m = lanes_new.len();
                f.blocks[b.index()].insts.splice(k..k, lanes_new);
                k += m;
            }
            let res = f.insts[i.index()].result;
            let res_ty = res.map(|r| f.locals[r.index()].ty);
            let mut new = Vec::new();
            match &mut op {
                // A pointer put into a vector: its address.
                Op::InsertElement { element, .. } if cx.value_ty(f, *element) == ptr => {
                    let c = f.add_inst(
                        Op::Cast {
                            op: CastOp::PtrToInt,
                            flags: IntFlags::NONE,
                            fmf: FastMath::default(),
                            value: *element,
                        },
                        Some((None, i64t)),
                    );
                    new.push(c);
                    *element = f.result(c);
                }
                // One taken out: made a pointer again.
                Op::ExtractElement { .. } if res_ty == Some(ptr) => {
                    let r = res.unwrap();
                    let old = Value::Local(r);
                    f.locals[r.index()].ty = i64t;
                    let c = f.add_inst(
                        Op::Cast { op: CastOp::IntToPtr, flags: IntFlags::NONE, fmf: FastMath::default(), value: old },
                        Some((None, ptr)),
                    );
                    let cv = f.result(c);
                    f.insts[i.index()].op = op.clone();
                    f.replace_uses(old, cv);
                    // replace_uses rewrote the cast's own operand too.
                    f.insts[c.index()].op =
                        Op::Cast { op: CastOp::IntToPtr, flags: IntFlags::NONE, fmf: FastMath::default(), value: old };
                    f.blocks[b.index()].insts.insert(k + 1, c);
                    k += 2;
                    continue;
                }
                Op::Cast { op: CastOp::PtrToInt | CastOp::IntToPtr, value, .. }
                    if res_ty.is_some_and(|t| matches!(cx.m.types.get(t), Type::Vector { .. }))
                        && cx.value_ty(f, *value) == res_ty.unwrap() =>
                {
                    let v = *value;
                    f.replace_uses(Value::Local(res.unwrap()), v);
                    f.blocks[b.index()].insts.remove(k);
                    continue;
                }
                Op::Gep { source_ty, ptr: base, indices, .. }
                    if res_ty.is_some_and(|t| matches!(cx.m.types.get(t), Type::Vector { .. })) =>
                {
                    let rt = res_ty.unwrap();
                    let (len, _, _) = vec_info(cx, rt).unwrap();
                    let [idx] = indices[..] else {
                        return Err("a vector getelementptr with more than one index".into());
                    };
                    let size = cx.size_of(*source_ty)?;
                    let i64z = cx.int(i64t, 0);
                    let splat = |f: &mut Function, cx: &mut Ctx, v: Value, new: &mut Vec<InstId>| -> Value {
                        let vt = cx.value_ty(f, v);
                        if matches!(cx.m.types.get(vt), Type::Vector { .. }) {
                            return v;
                        }
                        let v = if vt == ptr {
                            let c = f.add_inst(
                                Op::Cast {
                                    op: CastOp::PtrToInt,
                                    flags: IntFlags::NONE,
                                    fmf: FastMath::default(),
                                    value: v,
                                },
                                Some((None, i64t)),
                            );
                            new.push(c);
                            f.result(c)
                        } else {
                            v
                        };
                        let pz = poison(cx, rt);
                        let ins =
                            f.add_inst(Op::InsertElement { vector: pz, element: v, index: i64z }, Some((None, rt)));
                        new.push(ins);
                        let insv = f.result(ins);
                        let mut bb = Builder { f, new: Vec::new() };
                        let s = shuffle(&mut bb, cx, insv, pz, &vec![0; len as usize], rt);
                        new.extend(bb.new);
                        s
                    };
                    let bv = splat(f, cx, *base, &mut new);
                    let iv = splat(f, cx, idx, &mut new);
                    let off = if size == 1 {
                        iv
                    } else {
                        let sc = cx.int(i64t, size as i64);
                        let Value::Const(sc) = sc else { unreachable!() };
                        let sv = Value::Const(cx.m.consts.intern(Constant { ty: rt, kind: ConstKind::Splat(sc) }));
                        let m = f.add_inst(
                            Op::Binary {
                                op: BinOp::Mul,
                                flags: IntFlags::NONE,
                                fmf: FastMath::default(),
                                lhs: iv,
                                rhs: sv,
                            },
                            Some((None, rt)),
                        );
                        new.push(m);
                        f.result(m)
                    };
                    op = Op::Binary {
                        op: BinOp::Add,
                        flags: IntFlags::NONE,
                        fmf: FastMath::default(),
                        lhs: bv,
                        rhs: off,
                    };
                }
                _ => {}
            }
            f.insts[i.index()].op = op;
            let n = new.len();
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
        }
    }
    Ok(())
}

/// Is there an instruction for this shuffle of legal vectors: a pattern in
/// the description whose root is a shuffle by this mask? Others are done
/// lane by lane.
fn native_shuffle(cx: &Ctx, f: &Function, i: InstId) -> bool {
    let Op::ShuffleVector { a, mask, .. } = &f.insts[i.index()].op else { return false };
    let Some(r) = f.insts[i.index()].result else { return false };
    let rty = f.locals[r.index()].ty;
    let of_masks =
        matches!(cx.m.types.get(rty), Type::Vector { elem, .. } if matches!(cx.m.types.get(*elem), Type::Int(1)));
    let hb = (!of_masks).then(|| crate::target::head_bits(cx.m, rty));
    let of_insert = matches!(a, Value::Local(x) if matches!(f.locals[x.index()].def,
        LocalDef::Inst(d) if matches!(f.insts[d.index()].op, Op::InsertElement { .. })));
    let src_bits = crate::target::type_bits(cx.m, cx.value_ty(f, *a));
    crate::target::mask_lanes(cx.m, *mask).is_some_and(|lanes| cx.t.has_shuffle(&lanes, hb, src_bits, of_insert))
}

/// Shuffles of one vector filling a register (not of masks) that no
/// pattern has, as a permutation of its bytes within each 16 (lane by lane
/// otherwise): `llvm.epitome.permute16.vNi8(%table, %indices)`, byte k of
/// the result byte `indices[k]` of the table's 16 bytes that byte k is in,
/// where the description has it (x86's `pshufb`). The indices are
/// constants; a byte the mask leaves poison takes byte 0.
fn permuted_shuffles(cx: &mut Ctx, f: &mut Function) {
    let i8t = cx.m.types.int(8);
    for blk in f.layout.clone() {
        let mut k = 0;
        while k < f.blocks[blk.index()].insts.len() {
            let i = f.blocks[blk.index()].insts[k];
            k += 1;
            let Op::ShuffleVector { a, b, mask } = f.insts[i.index()].op else { continue };
            let is_poison = |v: Value| matches!(v, Value::Const(c) if matches!(cx.m.constant(c).kind, ConstKind::Poison | ConstKind::Undef));
            let Some(r) = f.insts[i.index()].result else { continue };
            let rty = f.locals[r.index()].ty;
            let aty = cx.value_ty(f, a);
            let Some(lanes) = crate::target::mask_lanes(cx.m, mask) else { continue };
            let Some((len, _, bits)) = vec_info(cx, rty) else { continue };
            let eb = bits / 8;
            let bytes = len * eb;
            if !is_poison(b) {
                if aty == rty && bits % 8 == 0 && bytes == 16 && !native_shuffle(cx, f, i)
                    && let Some(new) = byte_window(cx, f, a, b, &lanes, eb, rty, r)
                {
                    let n = new.len();
                    f.blocks[blk.index()].insts.splice(k - 1..k, new);
                    k += n - 1;
                }
                continue;
            }
            if aty != rty
                || bits % 8 != 0
                || !matches!(bytes, 16 | 32)
                || bytes * 8 > cx.vector_bits()
                || matches!(cx.m.types.get(rty), Type::Vector { elem, .. } if matches!(cx.m.types.get(*elem), Type::Int(1)))
                || native_shuffle(cx, f, i)
            {
                continue;
            }
            // Each result byte's source byte (a poison byte: its own).
            let src: Vec<u32> = (0..bytes)
                .map(|p| {
                    let l = lanes[(p / eb) as usize];
                    if l < 0 { p } else { l as u32 * eb + p % eb }
                })
                .collect();
            // As lanes of `w` bytes, if each moves whole: lane j's source.
            let units = |w: u32| -> Option<Vec<u32>> {
                (0..bytes / w)
                    .map(|j| {
                        let s0 = src[(j * w) as usize];
                        (s0 % w == 0 && (0..w).all(|b| src[(j * w + b) as usize] == s0 + b)).then_some(s0 / w)
                    })
                    .collect()
            };
            let mut bld = Builder { f, new: Vec::new() };
            fn cast(cx: &Ctx, bld: &mut Builder, v: Value, ty: TypeId) -> Value {
                if cx.value_ty(bld.f, v) == ty {
                    v
                } else {
                    bld.op(Op::Cast { op: CastOp::BitCast, flags: IntFlags::NONE, fmf: FastMath::default(), value: v }, Some(ty))
                }
            }
            let i64t = cx.m.types.int(64);
            // An immediate of four 2-bit lane numbers, each of four lanes
            // within its group of four.
            let imm4 = |u: &[u32], at: usize| -> i64 { (0..4).map(|j| i64::from(u[at + j] % 4) << (2 * j)).sum() };
            let mut out = None;
            // 32-bit lanes, the same permutation in each four (pshufd).
            let i32t = cx.m.types.int(32);
            if let Some(u) = units(4)
                && u.chunks(4).enumerate().all(|(g, c)| c.iter().all(|&x| x / 4 == g as u32))
                && u.chunks(4).all(|c| c.iter().zip(&u[..4]).all(|(a, b)| a % 4 == b % 4))
            {
                let name = format!("llvm.epitome.permute4.v{}i32", bytes / 4);
                if cx.selects_intrinsic(&name) {
                    let vt = vec_ty(cx, bytes / 4, i32t);
                    let v = cast(cx, &mut bld, a, vt);
                    let callee = declare(cx, &name, vt, &[vt, i64t]);
                    let k = cx.int(i64t, imm4(&u, 0));
                    out = Some(call_value(&mut bld, cx, callee, vec![v, k], vt, vt));
                }
            }
            // 16-bit lanes of 128 bits, the low four among themselves and
            // the high four (pshuflw, pshufhw).
            let i16t = cx.m.types.int(16);
            if out.is_none()
                && bytes == 16
                && let Some(u) = units(2)
                && u[..4].iter().all(|&x| x < 4)
                && u[4..].iter().all(|&x| x >= 4)
                && cx.selects_intrinsic("llvm.epitome.permute4lo.v8i16")
                && cx.selects_intrinsic("llvm.epitome.permute4hi.v8i16")
            {
                let vt = vec_ty(cx, 8, i16t);
                let mut v = cast(cx, &mut bld, a, vt);
                for (half, at) in [("lo", 0), ("hi", 4)] {
                    let k = imm4(&u, at);
                    // (0xe4: each lane its own.)
                    if k == 0xe4 {
                        continue;
                    }
                    let name = format!("llvm.epitome.permute4{half}.v8i16");
                    let callee = declare(cx, &name, vt, &[vt, i64t]);
                    let k = cx.int(i64t, k);
                    v = call_value(&mut bld, cx, callee, vec![v, k], vt, vt);
                }
                out = Some(v);
            }
            if let Some(v) = out {
                let v = cast(cx, &mut bld, v, rty);
                let new = bld.new;
                let n = new.len();
                f.replace_uses(Value::Local(r), v);
                f.blocks[blk.index()].insts.splice(k - 1..k, new);
                k += n - 1;
                continue;
            }
            drop(bld);
            // Each result byte's source byte, within its 16.
            let mut idx: Vec<i64> = Vec::with_capacity(bytes as usize);
            let mut ok = true;
            for p in 0..bytes {
                let l = lanes[(p / eb) as usize];
                let src = if l < 0 { (p / 16) * 16 } else { l as u32 * eb + p % eb };
                ok &= src / 16 == p / 16;
                idx.push(i64::from(src % 16));
            }
            let name = format!("llvm.epitome.permute16.v{bytes}i8");
            if !ok || !cx.selects_intrinsic(&name) {
                continue;
            }
            let bty = vec_ty(cx, bytes, i8t);
            let es: Vec<ConstId> = idx
                .iter()
                .map(|&x| {
                    cx.m.consts.intern(Constant { ty: i8t, kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(8, x)) })
                })
                .collect();
            let ix = Value::Const(cx.m.consts.intern(Constant { ty: bty, kind: ConstKind::Vector(es) }));
            let mut bld = Builder { f, new: Vec::new() };
            let cast = |bld: &mut Builder, v: Value, ty: TypeId| {
                bld.op(Op::Cast { op: CastOp::BitCast, flags: IntFlags::NONE, fmf: FastMath::default(), value: v }, Some(ty))
            };
            let t = if aty == bty { a } else { cast(&mut bld, a, bty) };
            let callee = declare(cx, &name, bty, &[bty, bty]);
            let p = call_value(&mut bld, cx, callee, vec![t, ix], bty, bty);
            let out = if rty == bty { p } else { cast(&mut bld, p, rty) };
            let new = bld.new;
            let n = new.len();
            f.replace_uses(Value::Local(r), out);
            f.blocks[blk.index()].insts.splice(k - 1..k, new);
            k += n - 1;
        }
    }
}

/// A shuffle of two 16-byte vectors that is a window of their bytes, `a`'s
/// then `b`'s, from byte `s` on: `b` shifted up 16 - s bytes where `a`'s
/// bytes taken are zeros, `a` shifted down s where `b`'s are, else both
/// (`llvm.epitome.window16`, x86's palignr), where the description has it.
/// The instructions in place of the shuffle, its uses replaced.
#[allow(clippy::too_many_arguments)]
fn byte_window(
    cx: &mut Ctx,
    f: &mut Function,
    a: Value,
    b: Value,
    lanes: &[i32],
    eb: u32,
    rty: TypeId,
    r: LocalId,
) -> Option<Vec<InstId>> {
    // Each byte's source in the two together, or None for poison.
    let src: Vec<Option<u32>> =
        (0..16u32).map(|p| lanes[(p / eb) as usize].ge(&0).then(|| lanes[(p / eb) as usize] as u32 * eb + p % eb)).collect();
    let first = src.iter().enumerate().find_map(|(p, s)| s.map(|s| s as i64 - p as i64))?;
    if !(1..16).contains(&first) || src.iter().enumerate().any(|(p, s)| s.is_some_and(|s| s as i64 != p as i64 + first)) {
        return None;
    }
    let s = first as u32;
    // Whether the bytes taken from constant `v` (those `taken`) are zeros.
    let zeros = |cx: &Ctx, v: Value, taken: &dyn Fn(u32) -> bool| -> bool {
        let Value::Const(c) = v else { return false };
        match &cx.m.constant(c).kind {
            ConstKind::Zero => true,
            ConstKind::Vector(es) => (0..16u32).filter(|&q| taken(q)).all(|q| {
                match &cx.m.constant(es[(q / eb) as usize]).kind {
                    ConstKind::Zero | ConstKind::Poison | ConstKind::Undef => true,
                    ConstKind::Int(x) => (x.low_u64() >> (8 * (q % eb))) & 0xff == 0,
                    _ => false,
                }
            }),
            _ => false,
        }
    };
    let used = |q: u32| src.iter().any(|x| *x == Some(q));
    let i8t = cx.m.types.int(8);
    let bty = vec_ty(cx, 16, i8t);
    let i64t = cx.m.types.int(64);
    let (name, args): (&str, Vec<Value>) = if zeros(cx, a, &|q| used(q)) {
        ("llvm.epitome.shlbytes.v16i8", vec![b, cx.int(i64t, 16 - s as i64)])
    } else if zeros(cx, b, &|q| used(q + 16)) {
        ("llvm.epitome.shrbytes.v16i8", vec![a, cx.int(i64t, s as i64)])
    } else {
        ("llvm.epitome.window16.v16i8", vec![a, b, cx.int(i64t, s as i64)])
    };
    if !cx.selects_intrinsic(name) {
        return None;
    }
    let mut bld = Builder { f, new: Vec::new() };
    let mut args = args;
    for k in 0..args.len() {
        if rty != bty && cx.value_ty(bld.f, args[k]) == rty {
            let value = args[k];
            args[k] = bld.op(Op::Cast { op: CastOp::BitCast, flags: IntFlags::NONE, fmf: FastMath::default(), value }, Some(bty));
        }
    }
    let tys: Vec<TypeId> = args.iter().map(|&v| cx.value_ty(bld.f, v)).collect();
    let callee = declare(cx, name, bty, &tys);
    let out = call_value(&mut bld, cx, callee, args, bty, bty);
    let out = if rty == bty {
        out
    } else {
        bld.op(Op::Cast { op: CastOp::BitCast, flags: IntFlags::NONE, fmf: FastMath::default(), value: out }, Some(rty))
    };
    let new = bld.new;
    f.replace_uses(Value::Local(r), out);
    Some(new)
}

/// A truncation of a vector to booleans (`trunc <16 x i8> to <16 x i1>`):
/// a comparison, of each lane's lowest bit with zero, so that the mask has
/// the lanes' width as one a comparison makes does.
fn truncs_to_masks(cx: &mut Ctx, f: &mut Function) {
    let i1 = cx.m.types.int(1);
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            let Op::Cast { op: CastOp::Trunc, value, .. } = f.insts[i.index()].op else {
                k += 1;
                continue;
            };
            let r = f.insts[i.index()].result.unwrap();
            let mt = f.locals[r.index()].ty;
            let vt = cx.value_ty(f, value);
            let (Type::Vector { elem, .. }, Type::Vector { elem: from, .. }) =
                (cx.m.types.get(mt).clone(), cx.m.types.get(vt).clone())
            else {
                k += 1;
                continue;
            };
            if elem != i1 {
                k += 1;
                continue;
            }
            let one = Value::Const({
                let fb = match cx.m.types.get(from) {
                    Type::Int(b) => *b,
                    _ => 64,
                };
                let c =
                    cx.m.consts
                        .intern(Constant { ty: from, kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(fb, 1)) });
                cx.m.consts.intern(Constant { ty: vt, kind: ConstKind::Splat(c) })
            });
            let zero = Value::Const(cx.m.consts.intern(Constant { ty: vt, kind: ConstKind::Zero }));
            let mut bld = Builder { f, new: Vec::new() };
            let low = bld.op(
                Op::Binary { op: BinOp::And, flags: IntFlags::NONE, fmf: FastMath::default(), lhs: value, rhs: one },
                Some(vt),
            );
            let new = bld.new;
            let n = new.len();
            f.insts[i.index()].op = Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: low, rhs: zero };
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
        }
    }
}

/// Shuffles in the form patterns have them: an operand the mask does not
/// use is `poison`, and a mask of the second operand's lanes only is one
/// of the first's (the operands swapped).
fn canonical_shuffles(cx: &mut Ctx, f: &mut Function) {
    for i in f.insts_in_order().collect::<Vec<_>>() {
        let Op::ShuffleVector { a, b, mask } = f.insts[i.index()].op else { continue };
        let Some(lanes) = crate::target::mask_lanes(cx.m, mask) else { continue };
        let aty = cx.value_ty(f, a);
        let Type::Vector { len, .. } = *cx.m.types.get(aty) else { continue };
        let n = len as i32;
        let uses_a = lanes.iter().any(|&l| l >= 0 && l < n);
        let uses_b = lanes.iter().any(|&l| l >= n);
        let poison = Value::Const(cx.m.consts.intern(Constant { ty: aty, kind: ConstKind::Poison }));
        let is_poison = |v: Value| matches!(v, Value::Const(c) if matches!(cx.m.constant(c).kind, ConstKind::Poison | ConstKind::Undef));
        if uses_a && !uses_b && !is_poison(b) {
            f.insts[i.index()].op = Op::ShuffleVector { a, b: poison, mask };
        } else if uses_b && !uses_a {
            let mty = cx.m.constant(mask).ty;
            let i32t = cx.m.types.int(32);
            let es: Vec<ConstId> = lanes
                .iter()
                .map(|&l| {
                    if l < 0 {
                        cx.m.consts.intern(Constant { ty: i32t, kind: ConstKind::Poison })
                    } else {
                        cx.m.consts.intern(Constant {
                            ty: i32t,
                            kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(32, i64::from(l - n))),
                        })
                    }
                })
                .collect();
            let m2 = cx.m.consts.intern(Constant { ty: mty, kind: ConstKind::Vector(es) });
            f.insts[i.index()].op = Op::ShuffleVector { a: b, b: poison, mask: m2 };
        }
    }
    // A shuffle of 64-bit vectors into a 128-bit one (a splat of a lane of
    // a <4 x i16> to <8 x i16>): of the two joined, the lanes numbered as
    // they were.
    for blk in f.layout.clone() {
        let mut k = 0;
        while k < f.blocks[blk.index()].insts.len() {
            let i = f.blocks[blk.index()].insts[k];
            k += 1;
            let Op::ShuffleVector { a, b, mask } = f.insts[i.index()].op else { continue };
            let Some(lanes) = crate::target::mask_lanes(cx.m, mask) else { continue };
            let aty = cx.value_ty(f, a);
            let Some((len, elem, eb)) = vec_info(cx, aty) else { continue };
            if len * eb != 64 || lanes.len() as u32 != 2 * len || eb == 1 {
                continue;
            }
            let all: Vec<i32> = (0..2 * len as i32).collect();
            if lanes == all {
                continue;
            }
            let wide = vec_ty(cx, 2 * len, elem);
            let mut bld = Builder { f, new: Vec::new() };
            let joined = shuffle(&mut bld, cx, a, b, &all, wide);
            let new = bld.new;
            let pw = poison(cx, wide);
            f.insts[i.index()].op = Op::ShuffleVector { a: joined, b: pw, mask };
            let n = new.len();
            f.blocks[blk.index()].insts.splice(k - 1..k - 1, new);
            k += n;
        }
    }
}

/// A select of whole vectors (that a register holds) by one boolean: by a
/// mask of it in every lane (a splat of one boolean, which `fix_masks`
/// makes right at any width), lane by lane.
fn scalar_selects(cx: &mut Ctx, f: &mut Function) {
    let i1 = cx.m.types.int(1);
    let i32t = cx.m.types.int(32);
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            let Op::Select { fmf, cond, then_value, else_value } = f.insts[i.index()].op else {
                k += 1;
                continue;
            };
            let ty = f.locals[f.insts[i.index()].result.unwrap().index()].ty;
            let Type::Vector { len, scalable: false, .. } = *cx.m.types.get(ty) else {
                k += 1;
                continue;
            };
            // (A vector split into parts is chosen part by part by the
            // boolean itself, when it is split.)
            if cx.value_ty(f, cond) != i1 || split_count(cx, ty).is_some() {
                k += 1;
                continue;
            }
            let mt = vec_ty(cx, len, i1);
            let poison = Value::Const(cx.m.consts.intern(Constant { ty: mt, kind: ConstKind::Poison }));
            // (Lane 0 as an i64, as splats' patterns have it.)
            let i64t = cx.m.types.int(64);
            let zero = cx.int(i64t, 0);
            let mut bld = Builder { f, new: Vec::new() };
            let one = bld.op(Op::InsertElement { vector: poison, element: cond, index: zero }, Some(mt));
            let lanes = vec_ty(cx, len, i32t);
            let mask = cx.m.consts.intern(Constant { ty: lanes, kind: ConstKind::Zero });
            let all = bld.op(Op::ShuffleVector { a: one, b: poison, mask }, Some(mt));
            let new = bld.new;
            let n = new.len();
            f.insts[i.index()].op = Op::Select { fmf, cond: all, then_value, else_value };
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
        }
    }
}

/// Vector floating-point comparisons as the ordered ones instructions make
/// (Advanced SIMD's fcmeq, fcmgt and fcmge, and their mirror images): an
/// unordered one is not the opposite ordered one (`une` is not `oeq`),
/// `ord` is each operand equal to itself, `one` less or greater, `ueq`
/// not `one`; `true` and `false` are constants.
fn vector_fcmps(cx: &mut Ctx, f: &mut Function) {
    use FCmpPred::*;
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            let Op::FCmp { pred, fmf, lhs, rhs } = f.insts[i.index()].op else {
                k += 1;
                continue;
            };
            let r = f.insts[i.index()].result.unwrap();
            let mt = f.locals[r.index()].ty;
            if !is_vec(cx, mt) || matches!(pred, Oeq | Ogt | Oge | Olt | Ole) {
                k += 1;
                continue;
            }
            // Masks negated as integers of the compared lanes' width:
            // extended, inverted, compared with zero.
            let (len, _, eb) = vec_info(cx, cx.value_ty(f, lhs)).unwrap();
            let it = {
                let e = cx.m.types.int(eb);
                vec_ty(cx, len, e)
            };
            let all = Value::Const({
                let e = cx.m.types.int(eb);
                let t =
                    cx.m.consts
                        .intern(Constant { ty: e, kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(eb, -1)) });
                cx.m.consts.intern(Constant { ty: it, kind: ConstKind::Splat(t) })
            });
            let izero = Value::Const(cx.m.consts.intern(Constant { ty: it, kind: ConstKind::Zero }));
            let mut bld = Builder { f, new: Vec::new() };
            let not = |bld: &mut Builder, m: Value| {
                let w = bld.op(
                    Op::Cast { op: CastOp::SExt, flags: IntFlags::NONE, fmf: FastMath::default(), value: m },
                    Some(it),
                );
                let x = bld.op(
                    Op::Binary { op: BinOp::Xor, flags: IntFlags::NONE, fmf: FastMath::default(), lhs: w, rhs: all },
                    Some(it),
                );
                bld.op(Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: x, rhs: izero }, Some(mt))
            };
            let cmp = |bld: &mut Builder, p: FCmpPred, l: Value, r: Value| {
                bld.op(Op::FCmp { pred: p, fmf, lhs: l, rhs: r }, Some(mt))
            };
            let bin = |bld: &mut Builder, op: BinOp, l: Value, r: Value| {
                bld.op(Op::Binary { op, flags: IntFlags::NONE, fmf: FastMath::default(), lhs: l, rhs: r }, Some(mt))
            };
            let v = match pred {
                True => {
                    let f = cmp(&mut bld, Oeq, lhs, lhs);
                    let g = not(&mut bld, f);
                    bin(&mut bld, BinOp::Or, f, g)
                }
                False => Value::Const(cx.m.consts.intern(Constant { ty: mt, kind: ConstKind::Zero })),
                Ord => {
                    let a = cmp(&mut bld, Oeq, lhs, lhs);
                    let c = cmp(&mut bld, Oeq, rhs, rhs);
                    bin(&mut bld, BinOp::And, a, c)
                }
                One | Ueq => {
                    let a = cmp(&mut bld, Olt, lhs, rhs);
                    let c = cmp(&mut bld, Ogt, lhs, rhs);
                    let o = bin(&mut bld, BinOp::Or, a, c);
                    if pred == One { o } else { not(&mut bld, o) }
                }
                Uno => {
                    let a = cmp(&mut bld, Oeq, lhs, lhs);
                    let c = cmp(&mut bld, Oeq, rhs, rhs);
                    let o = bin(&mut bld, BinOp::And, a, c);
                    not(&mut bld, o)
                }
                _ => {
                    let opposite = match pred {
                        Une => Oeq,
                        Ult => Oge,
                        Ule => Ogt,
                        Ugt => Ole,
                        _ => Olt, // Uge
                    };
                    let o = cmp(&mut bld, opposite, lhs, rhs);
                    not(&mut bld, o)
                }
            };
            let new = bld.new;
            f.replace_uses(Value::Local(r), v);
            let n = new.len();
            f.blocks[b.index()].insts.splice(k..=k, new);
            k += n;
        }
    }
}

/// Vector operations rewritten into a form instructions more often have:
/// `icmp ne` against other than zero, as `icmp ne (xor ..), 0` (which
/// AArch64's `cmtst` does); conversions between integers and floats of
/// another width, as a conversion at the float's width and an extension or
/// truncation (`uitofp <2 x i32> to <2 x double>` widens first). (Shifts by
/// a vector of amounts are the description's: AArch64's recipes shift with
/// `ushl` and `sshl`.)
fn rewrite_vector_ops(cx: &mut Ctx, f: &mut Function) {
    let blocks: Vec<BlockId> = f.layout.clone();
    for b in blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            if f.insts[i.index()].result.is_none() {
                k += 1;
                continue;
            }
            let mut new = Vec::new();
            match f.insts[i.index()].op.clone() {
                Op::ICmp { pred: ICmpPred::Ne, samesign, lhs, rhs }
                    if vec_info(cx, cx.value_ty(f, lhs)).is_some()
                        && !matches!(rhs, Value::Const(c) if matches!(cx.m.constant(c).kind, ConstKind::Zero))
                        // (AVX-512's comparisons into k registers have ne.)
                        && !cx.compares_into_mask_regs(cx.value_ty(f, lhs)) =>
                {
                    let t = cx.value_ty(f, lhs);
                    let x = f.add_inst(
                        Op::Binary { op: BinOp::Xor, flags: IntFlags::NONE, fmf: FastMath::default(), lhs, rhs },
                        Some((None, t)),
                    );
                    new.push(x);
                    let zero = Value::Const(cx.m.consts.intern(Constant { ty: t, kind: ConstKind::Zero }));
                    f.insts[i.index()].op = Op::ICmp { pred: ICmpPred::Ne, samesign, lhs: f.result(x), rhs: zero };
                }
                // Integers to narrower floats: lane by lane (narrowed
                // integers would lose high bits, and doubles in between
                // round twice).
                Op::Cast { op: op @ (CastOp::UIToFP | CastOp::SIToFP), value, flags, fmf }
                    if vec_info(cx, cx.value_ty(f, value))
                        .zip(vec_info(cx, f.locals[f.insts[i.index()].result.unwrap().index()].ty))
                        .is_some_and(|((_, _, a), (_, _, b))| a > b) =>
                {
                    let r = f.insts[i.index()].result.unwrap();
                    let rt = f.locals[r.index()].ty;
                    let from = cx.value_ty(f, value);
                    let (len, from_elem, fb) = vec_info(cx, from).unwrap();
                    let (_, elem, _) = vec_info(cx, rt).unwrap();
                    let i64t = cx.m.types.int(64);
                    let mut bld = Builder { f, new: Vec::new() };
                    let mut acc = poison(cx, rt);
                    // From a register's worth of lanes at a time (a wider
                    // vector is split later, its shuffles with it).
                    let per = (cx.vector_bits() / fb).clamp(1, len);
                    for c in 0..len / per {
                        let lanes: Vec<i32> = (c * per..(c + 1) * per).map(|l| l as i32).collect();
                        let piece = if per == len {
                            value
                        } else {
                            let pt = vec_ty(cx, per, from_elem);
                            let p = poison(cx, from);
                            shuffle(&mut bld, cx, value, p, &lanes, pt)
                        };
                        for (k2, &l) in lanes.iter().enumerate() {
                            let at = cx.int(i64t, k2 as i64);
                            let x = bld.op(Op::ExtractElement { vector: piece, index: at }, Some(from_elem));
                            let m = bld.op(Op::Cast { op, flags, fmf, value: x }, Some(elem));
                            let idx = cx.int(i64t, l as i64);
                            acc = bld.op(Op::InsertElement { vector: acc, element: m, index: idx }, Some(rt));
                        }
                    }
                    let lane_insts = std::mem::take(&mut bld.new);
                    f.replace_uses(Value::Local(r), acc);
                    let n = lane_insts.len();
                    f.blocks[b.index()].insts.splice(k..=k, lane_insts);
                    k += n;
                    continue;
                }
                // Integers to wider floats: extended first (exactly).
                Op::Cast { op: op @ (CastOp::UIToFP | CastOp::SIToFP), value, .. }
                    if vec_info(cx, cx.value_ty(f, value))
                        .zip(vec_info(cx, f.locals[f.insts[i.index()].result.unwrap().index()].ty))
                        .is_some_and(|((_, _, a), (_, _, b))| a < b) =>
                {
                    let from = cx.value_ty(f, value);
                    let to = f.locals[f.insts[i.index()].result.unwrap().index()].ty;
                    let ((len, _, _), (_, _, bits)) = (vec_info(cx, from).unwrap(), vec_info(cx, to).unwrap());
                    let et = cx.m.types.int(bits);
                    let wide = cx.m.types.intern(Type::Vector { scalable: false, len, elem: et });
                    let ext = if op == CastOp::UIToFP { CastOp::ZExt } else { CastOp::SExt };
                    let x = f.add_inst(
                        Op::Cast { op: ext, flags: IntFlags::NONE, fmf: FastMath::default(), value },
                        Some((None, wide)),
                    );
                    new.push(x);
                    f.insts[i.index()].op =
                        Op::Cast { op, flags: IntFlags::NONE, fmf: FastMath::default(), value: f.result(x) };
                }
                Op::Cast { op: op @ (CastOp::FPToUI | CastOp::FPToSI), value, .. }
                    if vec_info(cx, cx.value_ty(f, value))
                        .zip(vec_info(cx, f.locals[f.insts[i.index()].result.unwrap().index()].ty))
                        .is_some_and(|((_, _, a), (_, _, b))| a != b) =>
                {
                    let from = cx.value_ty(f, value);
                    let r = f.insts[i.index()].result.unwrap();
                    let to = f.locals[r.index()].ty;
                    let ((len, _, bits), (_, _, b)) = (vec_info(cx, from).unwrap(), vec_info(cx, to).unwrap());
                    // To wider integers: the floats extended first (exactly),
                    // then converted at the integers' width (a narrow
                    // conversion would lose the high bits).
                    if b > bits && b == 64 {
                        let double = cx.m.types.intern(Type::Double);
                        let wide = cx.m.types.intern(Type::Vector { scalable: false, len, elem: double });
                        let x = f.add_inst(
                            Op::Cast { op: CastOp::FPExt, flags: IntFlags::NONE, fmf: FastMath::default(), value },
                            Some((None, wide)),
                        );
                        new.push(x);
                        f.insts[i.index()].op =
                            Op::Cast { op, flags: IntFlags::NONE, fmf: FastMath::default(), value: f.result(x) };
                    } else {
                        let et = cx.m.types.int(bits);
                        let wide = cx.m.types.intern(Type::Vector { scalable: false, len, elem: et });
                        // Converted at the float's width, then narrowed or
                        // extended: the original's result, from a new one.
                        let conv = f.add_inst(
                            Op::Cast { op, flags: IntFlags::NONE, fmf: FastMath::default(), value },
                            Some((None, wide)),
                        );
                        new.push(conv);
                        let ext = if b < bits {
                            CastOp::Trunc
                        } else if op == CastOp::FPToUI {
                            CastOp::ZExt
                        } else {
                            CastOp::SExt
                        };
                        f.insts[i.index()].op = Op::Cast {
                            op: ext,
                            flags: IntFlags::NONE,
                            fmf: FastMath::default(),
                            value: f.result(conv),
                        };
                    }
                }
                _ => {}
            }
            let n = new.len();
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
        }
    }
}

/// After splitting: operations on legal vectors that no instruction does,
/// done lane by lane: divisions and remainders, multiplications of 64-bit
/// lanes, and reductions
/// with no across-lanes instruction (`and`, `or`, `xor`, `mul`; of 64-bit
/// lanes, all but `add`; of two 32-bit lanes, all but `add`).
fn expand_lanewise(cx: &mut Ctx, f: &mut Function) -> Result<(), String> {
    let i64t = cx.m.types.int(64);
    let blocks: Vec<BlockId> = f.layout.clone();
    for blk in blocks {
        let mut k = 0;
        while k < f.blocks[blk.index()].insts.len() {
            let i = f.blocks[blk.index()].insts[k];
            let Some(r) = f.insts[i.index()].result else {
                k += 1;
                continue;
            };
            let rt = f.locals[r.index()].ty;
            let mut bld = Builder { f, new: Vec::new() };
            let lanes = |bld: &mut Builder, cx: &mut Ctx, v: Value, len: u32, elem: TypeId| -> Vec<Value> {
                (0..len)
                    .map(|l| {
                        let idx = cx.int(i64t, l as i64);
                        bld.op(Op::ExtractElement { vector: v, index: idx }, Some(elem))
                    })
                    .collect()
            };
            let mut replace = None;
            match bld.f.insts[i.index()].op.clone() {
                Op::Binary {
                    op: op @ (BinOp::Mul | BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem),
                    flags,
                    fmf,
                    lhs,
                    rhs,
                } if vec_info(cx, rt).is_some_and(|(_, _, eb)| eb == 64 || op != BinOp::Mul)
                    // (Unless the description has it: x86's multiplication of
                    // 64-bit lanes is a recipe.)
                    && !(op == BinOp::Mul
                        && cx.selects_head_alone(&crate::target::Head::Bin(BinOp::Mul, crate::target::head_bits(cx.m, rt)))) =>
                {
                    let (len, elem, _) = vec_info(cx, rt).unwrap();
                    let a = lanes(&mut bld, cx, lhs, len, elem);
                    let b = lanes(&mut bld, cx, rhs, len, elem);
                    let mut acc = poison(cx, rt);
                    for l in 0..len as usize {
                        let m = bld.op(Op::Binary { op, flags, fmf, lhs: a[l], rhs: b[l] }, Some(elem));
                        let idx = cx.int(i64t, l as i64);
                        acc = bld.op(Op::InsertElement { vector: acc, element: m, index: idx }, Some(rt));
                    }
                    replace = Some(acc);
                }
                Op::Call(call) => {
                    let name = callee_name(cx.m, &call).unwrap_or_default();
                    if let Some(rest) = name.strip_prefix("llvm.vector.reduce.")
                        && let Some(&arg) = call.args.first().map(|a| &a.value)
                        && let Some((len, elem, eb)) = vec_info(cx, cx.value_ty(bld.f, arg))
                    {
                        let opname = rest.split('.').next().unwrap_or("");
                        // (And the description must have it: x86's SSE2 has no
                        // across-lanes instructions.)
                        let native = match opname {
                            "add" => true,
                            "smax" | "smin" | "umax" | "umin" => eb < 64 && len * eb == cx.vector_bits() || eb < 32,
                            _ => false,
                        } && cx.selects_intrinsic(&name);
                        if !native
                            && matches!(
                                opname,
                                "add" | "mul" | "and" | "or" | "xor" | "smax" | "smin" | "umax" | "umin"
                            )
                        {
                            let ls = lanes(&mut bld, cx, arg, len, elem);
                            let mut acc = ls[0];
                            for &l in &ls[1..] {
                                acc = combine(&mut bld, cx, opname, acc, l, elem)?;
                            }
                            replace = Some(acc);
                        }
                    }
                }
                _ => {}
            }
            let new = std::mem::take(&mut bld.new);
            match replace {
                Some(v) => {
                    f.replace_uses(Value::Local(r), v);
                    let n = new.len();
                    f.blocks[blk.index()].insts.splice(k..=k, new);
                    k += n;
                }
                None => k += 1,
            }
        }
    }
    Ok(())
}

/// The lane width of mask `v`: that of the comparison that made it, through
/// logic, freezes, selects and phis. A mask a lane is put into is built as
/// `prepare::mask_lanes` builds it: of the width of the mask it is put
/// into, or else a register's width over the lanes. An integer's bits as a
/// mask are made bytes (`prepare::bool_vector_casts`). `None` for splats of
/// one boolean, before `mask_widths` gives them lanes, and for constants.
/// (Once it has, every way a mask is made agrees on its width.)
pub(crate) fn mask_width(cx: &Ctx, f: &Function, v: Value, seen: &mut Vec<LocalId>) -> Option<u32> {
    let Value::Local(x) = v else { return None };
    let LocalDef::Inst(d) = f.locals[x.index()].def else { return None };
    if seen.contains(&x) {
        return None;
    }
    seen.push(x);
    let w = match &f.insts[d.index()].op {
        Op::ICmp { lhs, .. } | Op::FCmp { lhs, .. } => vec_info(cx, cx.value_ty(f, *lhs)).map(|(_, _, e)| e),
        Op::Cast { op: CastOp::BitCast, value, .. } => {
            matches!(cx.m.types.get(cx.value_ty(f, *value)), Type::Int(_)).then_some(8)
        }
        Op::Binary { lhs, rhs, .. } => mask_width(cx, f, *lhs, seen).or_else(|| mask_width(cx, f, *rhs, seen)),
        Op::Freeze(a) => mask_width(cx, f, *a, seen),
        Op::Select { then_value, else_value, .. } => {
            mask_width(cx, f, *then_value, seen).or_else(|| mask_width(cx, f, *else_value, seen))
        }
        Op::Phi { incoming, .. } => incoming.iter().find_map(|(v, _)| mask_width(cx, f, *v, seen)),
        Op::ShuffleVector { a, .. } if !is_bool_splat(cx, f, d) => mask_width(cx, f, *a, seen),
        Op::InsertElement { vector, .. } => mask_width(cx, f, *vector, seen).or_else(|| {
            let (len, _, _) = vec_info(cx, cx.value_ty(f, *vector))?;
            Some((128 / len).clamp(8, 64))
        }),
        _ => None,
    };
    seen.pop();
    w
}

/// The masks kept in mask registers, where the description has them for
/// the vectors in use (`Ctx::mask_reg_class`, AVX-512's k): masks are
/// joined into groups by what makes masks of masks (logic, selects, phis,
/// freezes), and a group is kept there if the vectors it compares, chooses
/// between or widens to are all of types whose comparisons write mask
/// registers (`Ctx::compares_into_mask_regs`: AVX-512's 512-bit vectors,
/// and 128- and 256-bit ones with avx512vl), at whatever widths. The rest
/// stay in vector registers as lanes.
pub(crate) fn mask_regs(cx: &Ctx, f: &Function) -> std::collections::HashSet<LocalId> {
    let mut out = std::collections::HashSet::new();
    if cx.mask_reg_class().is_none() {
        return out;
    }
    let mut able: HashMap<TypeId, bool> = HashMap::new();
    let mut k_able = |ty: TypeId| *able.entry(ty).or_insert_with(|| cx.compares_into_mask_regs(ty));
    let mask_local = |v: Value| match v {
        Value::Local(x) => matches!(cx.m.types.get(f.locals[x.index()].ty),
            Type::Vector { elem, scalable: false, .. } if matches!(cx.m.types.get(*elem), Type::Int(1)))
        .then_some(x),
        _ => None,
    };
    let mut parent: Vec<usize> = (0..f.locals.len()).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    // (wide, narrow) for each local, then each group.
    let mut seen = vec![(false, false); f.locals.len()];
    let mut mark = |seen: &mut Vec<(bool, bool)>, x: LocalId, ty: TypeId| {
        if vec_info(cx, ty).is_some() {
            if k_able(ty) {
                seen[x.index()].0 = true;
            } else {
                seen[x.index()].1 = true;
            }
        }
    };
    for i in f.insts_in_order() {
        let inst = &f.insts[i.index()];
        let r = inst.result.and_then(|r| mask_local(Value::Local(r)));
        let join = |p: &mut Vec<usize>, a: Value| {
            if let (Some(r), Some(a)) = (r, mask_local(a)) {
                let (x, y) = (find(p, r.index()), find(p, a.index()));
                p[x] = y;
            }
        };
        match &inst.op {
            Op::ICmp { lhs, .. } | Op::FCmp { lhs, .. } => {
                if let Some(r) = r {
                    mark(&mut seen, r, cx.value_ty(f, *lhs));
                }
            }
            Op::Binary { lhs, rhs, .. } => {
                join(&mut parent, *lhs);
                join(&mut parent, *rhs);
            }
            Op::Freeze(a) => join(&mut parent, *a),
            Op::Phi { incoming, .. } => {
                for (v, _) in incoming.iter() {
                    join(&mut parent, *v);
                }
            }
            Op::Select { cond, then_value, else_value, .. } => {
                if r.is_some() {
                    join(&mut parent, *cond);
                    join(&mut parent, *then_value);
                    join(&mut parent, *else_value);
                } else if let (Some(c), Some(res)) = (mask_local(*cond), inst.result) {
                    mark(&mut seen, c, f.locals[res.index()].ty);
                }
            }
            Op::Cast { op: CastOp::SExt | CastOp::ZExt, value, .. } => {
                if let (Some(c), Some(res)) = (mask_local(*value), inst.result) {
                    mark(&mut seen, c, f.locals[res.index()].ty);
                }
            }
            // Masks' bits as lanes, and lanes as masks.
            Op::Call(c) => {
                let name = callee_name(cx.m, c).unwrap_or_default();
                if name.starts_with("llvm.epitome.mask.bits.")
                    && let (Some(a), Some(res)) = (c.args.first().and_then(|a| mask_local(a.value)), inst.result)
                {
                    mark(&mut seen, a, f.locals[res.index()].ty);
                }
                if name.starts_with("llvm.epitome.bits.mask.")
                    && let (Some(r), Some(a)) = (r, c.args.first())
                {
                    mark(&mut seen, r, cx.value_ty(f, a.value));
                }
            }
            _ => {}
        }
    }
    let mut group = vec![(false, false); f.locals.len()];
    for x in 0..f.locals.len() {
        let g = find(&mut parent, x);
        group[g].0 |= seen[x].0;
        group[g].1 |= seen[x].1;
    }
    for x in 0..f.locals.len() {
        let g = find(&mut parent, x);
        if group[g] == (true, false) && mask_local(Value::Local(LocalId(x as u32))).is_some() {
            out.insert(LocalId(x as u32));
        }
    }
    out
}

/// The lanes of constant mask `c`, if it is one of which some lane is set
/// or may be (not a zero, undefined or poison one).
fn mask_const_lanes(cx: &Ctx, c: ConstId) -> Option<Vec<bool>> {
    let k = cx.m.constant(c);
    let (len, _, 1) = vec_info(cx, k.ty)? else { return None };
    let set = |x: ConstId| matches!(&cx.m.constant(x).kind, ConstKind::Int(a) if !a.is_zero());
    match &k.kind {
        ConstKind::Vector(es) => Some(es.iter().map(|&x| set(x)).collect()),
        ConstKind::Splat(x) => Some(vec![set(*x); len as usize]),
        _ => None,
    }
}

/// Mask `m` of `len` lanes, which are `from` bits wide, with lanes of `to`
/// bits: extended to its own lanes, those extended or truncated, and
/// compared with zero. The instructions go to `new`.
fn convert_mask(
    cx: &mut Ctx,
    f: &mut Function,
    new: &mut Vec<InstId>,
    m: Value,
    len: u32,
    from: u32,
    to: u32,
) -> Value {
    let (fe, te, i1) = (cx.m.types.int(from), cx.m.types.int(to), cx.m.types.int(1));
    let (ft, tt, mt) = (vec_ty(cx, len, fe), vec_ty(cx, len, te), vec_ty(cx, len, i1));
    let mut cast = |f: &mut Function, op: CastOp, value: Value, ty: TypeId| {
        let i = f.add_inst(Op::Cast { op, flags: IntFlags::NONE, fmf: FastMath::default(), value }, Some((None, ty)));
        new.push(i);
        f.result(i)
    };
    let s = cast(f, CastOp::SExt, m, ft);
    let c = cast(f, if to > from { CastOp::SExt } else { CastOp::Trunc }, s, tt);
    let zero = Value::Const(cx.m.consts.intern(Constant { ty: tt, kind: ConstKind::Zero }));
    let r = f.add_inst(Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: c, rhs: zero }, Some((None, mt)));
    new.push(r);
    f.result(r)
}

/// A mask is the lanes of the comparison that made it, all ones or zeros,
/// so masks that meet must have lanes of one width, and a constant mask, or
/// a splat of one boolean, has to be made with some. Each mask gets one:
/// its comparison's, or that of the first mask it is made of that has one,
/// or else what its first user wants. A splat is then the boolean extended,
/// splatted as an integer and compared with zero; and where masks are
/// combined, chosen between, merged by a phi or shuffled:
///
/// - a mask of another width is converted (`convert_mask`);
/// - a constant one whose lanes differ is a comparison of integer lanes of
///   the width wanted (`<i32 -1, i32 0, ...> != 0`), or, where it chooses
///   lanes or is extended, of those lanes' width. (One whose lanes are the
///   same is a register of ones or zeros, right at any width; but logic
///   takes it as a comparison too.)
///
/// Masks in mask registers are bits, of no width.
fn mask_widths(cx: &mut Ctx, f: &mut Function) {
    let len_of = |cx: &Ctx, ty: TypeId| vec_info(cx, ty).filter(|v| v.2 == 1).map(|v| v.0);
    let any = f.insts_in_order().any(|i| {
        let mut any = false;
        f.insts[i.index()].op.for_each_value(|v| {
            any |= !matches!(v, Value::Metadata(_)) && len_of(cx, cx.value_ty(f, *v)).is_some();
        });
        any
    });
    if !any {
        return;
    }
    let regs = mask_regs(cx, f);
    let uneven = |cx: &Ctx, v: Value| matches!(v, Value::Const(c) if mask_const_lanes(cx, c).is_some_and(|l| l.iter().any(|&x| x != l[0])));
    // The masks a mask is made of, which share its lanes' width.
    let sources = |cx: &Ctx, f: &Function, i: InstId| -> Vec<Value> {
        match &f.insts[i.index()].op {
            Op::Binary { lhs, rhs, .. } => vec![*lhs, *rhs],
            Op::Freeze(a) => vec![*a],
            Op::Select { then_value, else_value, .. } => vec![*then_value, *else_value],
            Op::Phi { incoming, .. } => incoming.iter().map(|x| x.0).collect(),
            Op::ShuffleVector { a, b, .. } if !is_bool_splat(cx, f, i) => vec![*a, *b],
            Op::InsertElement { vector, .. } => vec![*vector],
            _ => vec![],
        }
    };
    let masks: Vec<(InstId, LocalId, u32)> = f
        .insts_in_order()
        .filter_map(|i| {
            let r = f.insts[i.index()].result?;
            Some((i, r, len_of(cx, f.locals[r.index()].ty)?))
        })
        .collect();
    let mut width: HashMap<LocalId, u32> = HashMap::new();
    for &(i, r, _) in &masks {
        if sources(cx, f, i).is_empty()
            && let Some(w) = mask_width(cx, f, Value::Local(r), &mut Vec::new())
        {
            width.insert(r, w);
        }
    }
    let mut users: HashMap<LocalId, Vec<InstId>> = masks.iter().map(|m| (m.1, Vec::new())).collect();
    for i in f.insts_in_order() {
        f.insts[i.index()].op.for_each_value(|v| {
            if let Value::Local(x) = v
                && let Some(u) = users.get_mut(x)
            {
                u.push(i);
            }
        });
    }
    // A lane put into a constant: as `mask_width` has it. (But not a splat's.)
    for &(i, r, len) in &masks {
        if matches!(f.insts[i.index()].op, Op::InsertElement { vector: Value::Const(_), .. })
            && !users[&r].iter().all(|&j| is_bool_splat(cx, f, j))
        {
            width.insert(r, (128 / len).clamp(8, 64));
        }
    }
    // What mask `r` is used as: a mask of some width, or what chooses or
    // becomes lanes of it.
    let wanted = |cx: &Ctx, f: &Function, width: &HashMap<LocalId, u32>, r: LocalId| {
        users[&r].iter().find_map(|&j| {
            let inst = &f.insts[j.index()];
            let lanes = match &inst.op {
                Op::Select { cond, then_value, .. } if *cond == Value::Local(r) => cx.value_ty(f, *then_value),
                Op::Cast { op: CastOp::SExt | CastOp::ZExt, .. } => f.locals[inst.result?.index()].ty,
                _ if sources(cx, f, j).contains(&Value::Local(r)) => return width.get(&inst.result?).copied(),
                _ => return None,
            };
            vec_info(cx, lanes).map(|v| v.2).filter(|w| matches!(w, 8 | 16 | 32 | 64))
        })
    };
    loop {
        let mut changed = false;
        for &(i, r, _) in &masks {
            if !width.contains_key(&r)
                && let Some(w) = sources(cx, f, i)
                    .iter()
                    .find_map(|v| if let Value::Local(x) = v { width.get(x).copied() } else { None })
            {
                width.insert(r, w);
                changed = true;
            }
        }
        if !changed {
            let left: Vec<(LocalId, u32)> =
                masks.iter().filter(|m| !width.contains_key(&m.1)).map(|&(_, r, len)| (r, len)).collect();
            let found = left.iter().find_map(|&(r, _)| Some((r, wanted(cx, f, &width, r)?)));
            let any = || left.first().map(|&(r, len)| (r, (cx.vector_bits() / len).clamp(8, 64)));
            if let Some((r, w)) = found.or_else(any) {
                width.insert(r, w);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // A constant mask as a comparison of lanes of `w` bits.
    let constant = |cx: &mut Ctx, f: &mut Function, new: &mut Vec<InstId>, c: ConstId, w: u32| -> Value {
        let lanes = mask_const_lanes(cx, c).unwrap();
        let (mt, e) = (cx.m.constant(c).ty, cx.m.types.int(w));
        let it = vec_ty(cx, lanes.len() as u32, e);
        let es: Vec<ConstId> = lanes
            .iter()
            .map(|&t| {
                let kind = ConstKind::Int(epitome_ir::apint::ApInt::from_i64(w, if t { -1 } else { 0 }));
                cx.m.consts.intern(Constant { ty: e, kind })
            })
            .collect();
        let ints = Value::Const(cx.m.consts.intern(Constant { ty: it, kind: ConstKind::Vector(es) }));
        let zero = Value::Const(cx.m.consts.intern(Constant { ty: it, kind: ConstKind::Zero }));
        let i = f.add_inst(Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: ints, rhs: zero }, Some((None, mt)));
        new.push(i);
        f.result(i)
    };
    // What goes at the end of each block, for the phis after it. (Once for
    // each mask, width and block: a block may come to a phi twice.)
    let mut made: HashMap<(BlockId, Value, u32), Value> = HashMap::new();
    for b in f.layout.clone() {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            k += 1;
            let mut op = f.insts[i.index()].op.clone();
            let mut new = Vec::new();
            // What chooses lanes, or is extended to them, as wide as they are.
            let chosen = match &mut op {
                Op::Select { cond, then_value, .. } => {
                    let t = cx.value_ty(f, *then_value);
                    Some((cond, t))
                }
                Op::Cast { op: CastOp::SExt | CastOp::ZExt, value, .. } => {
                    Some((value, f.locals[f.insts[i.index()].result.unwrap().index()].ty))
                }
                _ => None,
            };
            let mut changed = false;
            if let Some((v, lanes)) = chosen
                && uneven(cx, *v)
                && let Value::Const(c) = *v
                && let Some((_, _, w @ 8..)) = vec_info(cx, lanes)
            {
                *v = constant(cx, f, &mut new, c, w);
                changed = true;
            }
            let result = f.insts[i.index()].result;
            if let Some(r) = result
                && let Some(len) = len_of(cx, f.locals[r.index()].ty)
                && !is_bool_splat(cx, f, i)
            {
                let logic = matches!(op, Op::Binary { .. });
                let want = width.get(&r).copied();
                let in_regs = regs.contains(&r);
                let fix = |cx: &mut Ctx, f: &mut Function, new: &mut Vec<InstId>, v: &mut Value| match *v {
                    Value::Local(x) => {
                        if let (Some(w), Some(&from)) = (want, width.get(&x))
                            && w != from
                            && !in_regs
                        {
                            *v = convert_mask(cx, f, new, *v, len, from, w);
                        }
                    }
                    Value::Const(c) if uneven(cx, *v) || logic && mask_const_lanes(cx, c).is_some() => {
                        *v = constant(cx, f, new, c, want.unwrap_or((128 / len).clamp(8, 64)));
                    }
                    _ => {}
                };
                match &mut op {
                    Op::Binary { lhs, rhs, .. } => {
                        fix(cx, f, &mut new, lhs);
                        fix(cx, f, &mut new, rhs);
                    }
                    Op::Select { then_value, else_value, .. } => {
                        fix(cx, f, &mut new, then_value);
                        fix(cx, f, &mut new, else_value);
                    }
                    Op::Freeze(a) => fix(cx, f, &mut new, a),
                    Op::InsertElement { vector, .. } => fix(cx, f, &mut new, vector),
                    Op::Phi { incoming, .. } => {
                        for (v, p) in incoming.iter_mut() {
                            let key = (*p, *v, want.unwrap_or(0));
                            if let Some(&m) = made.get(&key) {
                                *v = m;
                                continue;
                            }
                            let mut new = Vec::new();
                            fix(cx, f, &mut new, v);
                            if !new.is_empty() {
                                made.insert(key, *v);
                                let insts = &mut f.blocks[p.index()].insts;
                                let at = insts.len() - 1;
                                insts.splice(at..at, new.iter().copied());
                            }
                        }
                    }
                    _ => {}
                }
                changed = true;
                // (A shuffle's two may be of another length than its result.)
                if let Op::ShuffleVector { a, b, .. } = &mut op
                    && !in_regs
                    && let Some(w) = want
                {
                    let n = len_of(cx, cx.value_ty(f, *a)).unwrap();
                    for v in [a, b] {
                        match *v {
                            Value::Local(x) if width.get(&x).is_some_and(|&from| from != w) => {
                                *v = convert_mask(cx, f, &mut new, *v, n, width[&x], w);
                            }
                            Value::Const(c) if uneven(cx, *v) => {
                                *v = constant(cx, f, &mut new, c, w);
                            }
                            _ => {}
                        }
                    }
                }
            }
            if changed {
                f.insts[i.index()].op = op;
            }
            let n = new.len();
            f.blocks[b.index()].insts.splice(k - 1..k - 1, new);
            k += n;
        }
    }
    // Then the splats (until now told apart by what makes them).
    let i64t = cx.m.types.int(64);
    for b in f.layout.clone() {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            if !is_bool_splat(cx, f, i) {
                k += 1;
                continue;
            }
            let Op::ShuffleVector { a: Value::Local(x), .. } = f.insts[i.index()].op else { unreachable!() };
            let LocalDef::Inst(d) = f.locals[x.index()].def else { unreachable!() };
            let Op::InsertElement { element, .. } = f.insts[d.index()].op else { unreachable!() };
            let r = f.insts[i.index()].result.unwrap();
            let (len, _, _) = vec_info(cx, f.locals[r.index()].ty).unwrap();
            let w = width.get(&r).filter(|_| !regs.contains(&r)).copied();
            let w = w.unwrap_or((cx.vector_bits() / len).clamp(8, 64));
            let e = cx.m.types.int(w);
            let vt = vec_ty(cx, len, e);
            let mut new = Vec::new();
            let z = f.add_inst(
                Op::Cast { op: CastOp::SExt, flags: IntFlags::NONE, fmf: FastMath::default(), value: element },
                Some((None, e)),
            );
            new.push(z);
            let pz = poison(cx, vt);
            let zero_idx = cx.int(i64t, 0);
            let ins =
                f.add_inst(Op::InsertElement { vector: pz, element: f.result(z), index: zero_idx }, Some((None, vt)));
            new.push(ins);
            let mut bld = Builder { f, new: Vec::new() };
            let insv = bld.f.result(ins);
            let sp = shuffle(&mut bld, cx, insv, pz, &vec![0; len as usize], vt);
            new.extend(bld.new);
            let zero = Value::Const(cx.m.consts.intern(Constant { ty: vt, kind: ConstKind::Zero }));
            f.insts[i.index()].op = Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: sp, rhs: zero };
            let n = new.len();
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
            // (The lane put in a mask, now for nothing, would be made.)
            let used = |f: &Function| {
                let mut used = false;
                for j in f.insts_in_order() {
                    f.insts[j.index()].op.for_each_value(|v| used |= *v == Value::Local(x));
                }
                used
            };
            if let Some(at) = f.blocks[b.index()].insts.iter().position(|&j| j == d)
                && !used(f)
            {
                f.blocks[b.index()].insts.remove(at);
                k -= usize::from(at < k);
            }
        }
    }
}

/// Is `i` a splat of one boolean: `shufflevector (insertelement poison, i1
/// %c, 0), poison, zeroinitializer`?
fn is_bool_splat(cx: &Ctx, f: &Function, i: InstId) -> bool {
    let Op::ShuffleVector { a: Value::Local(x), mask, .. } = &f.insts[i.index()].op else { return false };
    let Some(lanes) = crate::target::mask_lanes(cx.m, *mask) else { return false };
    lanes.iter().all(|&l| l <= 0)
        && matches!(f.locals[x.index()].def, LocalDef::Inst(d) if matches!(&f.insts[d.index()].op,
            Op::InsertElement { element, .. } if matches!(cx.m.types.get(cx.value_ty(f, *element)), Type::Int(1))))
}

/// Masks made as wide as the lanes they choose, as LLVM promotes vectors
/// of i1:
///
/// - a mask used by a `select` of lanes of another width is converted
///   (`convert_mask`);
/// - `icmp eq|ne (bitcast mask to iN), 0`, whether any lane is set, is the
///   unsigned maximum of the mask's lanes compared with zero (but for a
///   mask in a mask register, whose bits are the integer: kortestw; or
///   one whose bits an instruction makes: pmovmskb).
fn fix_masks(cx: &mut Ctx, f: &mut Function) -> Result<(), String> {
    let is_mask = |cx: &Ctx, ty: TypeId| vec_info(cx, ty).is_some_and(|(_, _, e)| e == 1);
    // (Masks in mask registers are bits, of no lane width: as they are.)
    let regs = mask_regs(cx, f);
    let in_regs = |v: Value| matches!(v, Value::Local(x) if regs.contains(&x));
    let blocks: Vec<BlockId> = f.layout.clone();
    for &b in &blocks {
        let mut k = 0;
        while k < f.blocks[b.index()].insts.len() {
            let i = f.blocks[b.index()].insts[k];
            let mut new = Vec::new();
            match f.insts[i.index()].op.clone() {
                Op::Select { fmf, cond, then_value, else_value }
                    if is_mask(cx, cx.value_ty(f, cond)) && !in_regs(cond) =>
                {
                    let (len, _, te) = vec_info(cx, cx.value_ty(f, then_value)).ok_or("a select of masks")?;
                    if let Some(w) = mask_width(cx, f, cond, &mut Vec::new())
                        && w != te
                        && te != 1
                    {
                        let c = convert_mask(cx, f, &mut new, cond, len, w, te);
                        f.insts[i.index()].op = Op::Select { fmf, cond: c, then_value, else_value };
                    }
                }
                Op::ICmp { pred: pred @ (ICmpPred::Eq | ICmpPred::Ne), samesign, lhs: Value::Local(x), rhs }
                    if matches!(rhs, Value::Const(c) if matches!(cx.m.constant(c).kind, ConstKind::Zero | ConstKind::Int(_)) && cx.const_int(rhs) == Some(0))
                        && let LocalDef::Inst(d) = f.locals[x.index()].def
                        && let Op::Cast { op: CastOp::BitCast, value: m, .. } = f.insts[d.index()].op
                        && is_mask(cx, cx.value_ty(f, m))
                        && !in_regs(m)
                        // (Where one instruction makes the bits, they are
                        // tested.)
                        && !crate::prepare::mask_bits_selected(cx, f, m, f.locals[x.index()].ty) =>
                {
                    let (len, _, _) = vec_info(cx, cx.value_ty(f, m)).unwrap();
                    let w = mask_width(cx, f, m, &mut Vec::new()).unwrap_or((cx.vector_bits() / len).clamp(8, 64));
                    let e = cx.m.types.int(w);
                    let vt = vec_ty(cx, len, e);
                    let s = f.add_inst(
                        Op::Cast { op: CastOp::SExt, flags: IntFlags::NONE, fmf: FastMath::default(), value: m },
                        Some((None, vt)),
                    );
                    new.push(s);
                    let callee = declare(cx, &format!("llvm.vector.reduce.umax.{}", mangle(cx, vt)), e, &[vt]);
                    let mut bld = Builder { f, new: Vec::new() };
                    let sv = bld.f.result(s);
                    let r = call_value(&mut bld, cx, callee, vec![sv], e, vt);
                    new.extend(bld.new);
                    let zero = cx.int(e, 0);
                    f.insts[i.index()].op = Op::ICmp { pred, samesign, lhs: r, rhs: zero };
                }
                _ => {}
            }
            let n = new.len();
            f.blocks[b.index()].insts.splice(k..k, new);
            k += n + 1;
        }
    }
    Ok(())
}

pub fn legalize_vectors(cx: &mut Ctx, f: &mut Function) -> Result<(), String> {
    pointer_vectors(cx, f)?;
    canonical_shuffles(cx, f);
    permuted_shuffles(cx, f);
    scalar_selects(cx, f);
    truncs_to_masks(cx, f);
    vector_fcmps(cx, f);
    rewrite_vector_ops(cx, f);
    inserts_into_zero(cx, f);
    mul_highs(cx, f);
    mask_widths(cx, f);
    fix_masks(cx, f)?;
    crate::prepare::bool_vector_casts(cx, f);
    widen_masks(cx, f);
    chain_casts(cx, f);
    let keep = mul_high_insts(cx, f);
    let mut parts: HashMap<LocalId, Vec<Value>> = HashMap::new();
    let mut pending_phis: Vec<(Vec<InstId>, InstId)> = Vec::new();
    // In an order where values come before their uses (but phis'), as the
    // layout need not be: a block of uses placed before the loop making
    // what they use.
    let mut blocks = crate::wide::reverse_postorder(f);
    for &b in &f.layout {
        if !blocks.contains(&b) {
            blocks.push(b);
        }
    }
    for blk in blocks {
        let mut k = 0;
        while k < f.blocks[blk.index()].insts.len() {
            let i = f.blocks[blk.index()].insts[k];
            if keep.contains(&i) {
                k += 1;
                continue;
            }
            let res = f.insts[i.index()].result;
            let res_ty = res.map(|r| f.locals[r.index()].ty);
            let mut uses_split = false;
            f.insts[i.index()].op.for_each_value(|v| match v {
                Value::Local(x) => uses_split |= parts.contains_key(x),
                Value::Const(c) => uses_split |= split_count(cx, cx.m.constant(*c).ty).is_some(),
                Value::Metadata(_) => {}
            });
            // (A phi of masks is split as the masks it is of are: their
            // comparisons'.)
            let mask_phi = match &f.insts[i.index()].op {
                Op::Phi { .. } => res_ty.and_then(|t| {
                    vec_info(cx, t).filter(|v| v.2 == 1)?;
                    mask_split(cx, f, f.result(i), &mut Vec::new())
                }),
                _ => None,
            };
            let res_split = res_ty.and_then(|t| split_count(cx, t)).or(mask_phi.map(|m| m.0));
            let odd_shuffle = match &f.insts[i.index()].op {
                // (A scalable one is a splat, which selection has.)
                Op::ShuffleVector { .. } => {
                    !res_ty.is_some_and(|t| crate::target::is_scalable_type(cx.m, t)) && !native_shuffle(cx, f, i)
                }
                _ => false,
            };
            if !uses_split && res_split.is_none() && !odd_shuffle {
                k += 1;
                continue;
            }
            let op = f.insts[i.index()].op.clone();
            let mut bld = Builder { f, new: Vec::new() };
            // The parts of the result, or a replacement for it.
            let mut out_parts: Option<Vec<Value>> = None;
            let mut replace: Option<Value> = None;
            // The new instructions are themselves to be legalised.
            let mut again = false;
            match op {
                Op::Binary { op, flags, fmf, lhs, rhs } if res_split.is_none() => {
                    // Masks, split as the comparisons that made them were.
                    let ps = [lhs, rhs]
                        .iter()
                        .find_map(|v| if let Value::Local(x) = v { parts.get(x).cloned() } else { None })
                        .ok_or("a binary operation on a split vector with a legal result")?;
                    let n = ps.len();
                    let pt = cx.value_ty(bld.f, ps[0]);
                    let l = mask_parts(cx, &parts, &mut bld, lhs, n, pt)?;
                    let r = mask_parts(cx, &parts, &mut bld, rhs, n, pt)?;
                    out_parts = Some(
                        (0..n).map(|p| bld.op(Op::Binary { op, flags, fmf, lhs: l[p], rhs: r[p] }, Some(pt))).collect(),
                    );
                }
                // A select of masks, one of them split as the comparison
                // that made it was: part by part (the result split so too,
                // as a binary operation's is). By a scalar, a select of each
                // part; by a mask, logic.
                Op::Select { fmf, cond, then_value, else_value }
                    if res_split.is_none() && vec_info(cx, res_ty.unwrap()).is_some_and(|(_, _, eb)| eb == 1) =>
                {
                    let ps = [cond, then_value, else_value]
                        .iter()
                        .find_map(|v| if let Value::Local(x) = v { parts.get(x).cloned() } else { None })
                        .ok_or("a select of a split mask with a legal result")?;
                    let n = ps.len();
                    let pt = cx.value_ty(bld.f, ps[0]);
                    let t = mask_parts(cx, &parts, &mut bld, then_value, n, pt)?;
                    let e = mask_parts(cx, &parts, &mut bld, else_value, n, pt)?;
                    let i1 = cx.m.types.int(1);
                    if cx.value_ty(bld.f, cond) == i1 {
                        out_parts = Some(
                            (0..n)
                                .map(|p| bld.op(Op::Select { fmf, cond, then_value: t[p], else_value: e[p] }, Some(pt)))
                                .collect(),
                        );
                    } else {
                        let c = mask_parts(cx, &parts, &mut bld, cond, n, pt)?;
                        let one = cx.int(i1, 1);
                        let Value::Const(one) = one else { unreachable!() };
                        let ones = if pt == i1 {
                            Value::Const(one)
                        } else {
                            Value::Const(cx.m.consts.intern(Constant { ty: pt, kind: ConstKind::Splat(one) }))
                        };
                        let bin = |bld: &mut Builder, op, lhs, rhs| {
                            bld.op(
                                Op::Binary { op, flags: IntFlags::NONE, fmf: FastMath::default(), lhs, rhs },
                                Some(pt),
                            )
                        };
                        out_parts = Some(
                            (0..n)
                                .map(|p| {
                                    let a = bin(&mut bld, BinOp::And, c[p], t[p]);
                                    let nc = bin(&mut bld, BinOp::Xor, c[p], ones);
                                    let b = bin(&mut bld, BinOp::And, nc, e[p]);
                                    bin(&mut bld, BinOp::Or, a, b)
                                })
                                .collect(),
                        );
                    }
                }
                Op::Binary { op, flags, fmf, lhs, rhs } => {
                    let n = res_split.unwrap();
                    let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let l = parts_of(cx, &parts, bld.f, lhs, n, pt)?;
                    let r = parts_of(cx, &parts, bld.f, rhs, n, pt)?;
                    out_parts = Some(
                        (0..n).map(|p| bld.op(Op::Binary { op, flags, fmf, lhs: l[p], rhs: r[p] }, Some(pt))).collect(),
                    );
                }
                Op::FNeg { fmf, value } => {
                    let n = res_split.unwrap();
                    let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let v = parts_of(cx, &parts, bld.f, value, n, pt)?;
                    out_parts = Some((0..n).map(|p| bld.op(Op::FNeg { fmf, value: v[p] }, Some(pt))).collect());
                }
                Op::ICmp { pred, samesign, lhs, rhs } => {
                    let ot = cx.value_ty(bld.f, lhs);
                    let n = split_count(cx, ot).ok_or("a comparison of legal vectors with a split result")?;
                    let (vlen, elem, eb) = vec_info(cx, ot).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let i1 = cx.m.types.int(1);
                    let mt = part(cx, vlen, i1, eb);
                    let l = parts_of(cx, &parts, bld.f, lhs, n, pt)?;
                    let r = parts_of(cx, &parts, bld.f, rhs, n, pt)?;
                    out_parts = Some(
                        (0..n).map(|p| bld.op(Op::ICmp { pred, samesign, lhs: l[p], rhs: r[p] }, Some(mt))).collect(),
                    );
                }
                Op::FCmp { pred, fmf, lhs, rhs } => {
                    let ot = cx.value_ty(bld.f, lhs);
                    let n = split_count(cx, ot).ok_or("a comparison of legal vectors with a split result")?;
                    let (vlen, elem, eb) = vec_info(cx, ot).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let i1 = cx.m.types.int(1);
                    let mt = part(cx, vlen, i1, eb);
                    let l = parts_of(cx, &parts, bld.f, lhs, n, pt)?;
                    let r = parts_of(cx, &parts, bld.f, rhs, n, pt)?;
                    out_parts =
                        Some((0..n).map(|p| bld.op(Op::FCmp { pred, fmf, lhs: l[p], rhs: r[p] }, Some(mt))).collect());
                }
                Op::Select { fmf, cond, then_value, else_value } => {
                    let n = res_split.ok_or_else(|| {
                        let r = bld.f.insts[i.index()].result.unwrap();
                        format!(
                            "a select of split vectors with a legal result ({})",
                            epitome_ir::printer::local_name(bld.f, r)
                        )
                    })?;
                    let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let t = parts_of(cx, &parts, bld.f, then_value, n, pt)?;
                    let e = parts_of(cx, &parts, bld.f, else_value, n, pt)?;
                    // A splat of one boolean is that boolean.
                    let cond = match cond {
                        Value::Local(x)
                            if !parts.contains_key(&x)
                                && let LocalDef::Inst(d) = bld.f.locals[x.index()].def
                                && is_bool_splat(cx, bld.f, d)
                                && let Op::ShuffleVector { a: Value::Local(ins), .. } = bld.f.insts[d.index()].op
                                && let LocalDef::Inst(e) = bld.f.locals[ins.index()].def
                                && let Op::InsertElement { element, .. } = bld.f.insts[e.index()].op =>
                        {
                            element
                        }
                        c => c,
                    };
                    let c: Vec<Value> = match cond {
                        Value::Local(x) if parts.contains_key(&x) => parts[&x].clone(),
                        // A scalar condition chooses whole parts: scalars by
                        // it, vectors by it in every lane (its extension
                        // splatted and compared with zero, a mask of the
                        // parts' lane width).
                        v if !matches!(cx.m.types.get(cx.value_ty(bld.f, v)), Type::Vector { .. }) => {
                            match *cx.m.types.get(pt) {
                                Type::Vector { len: pl, .. } => {
                                    let it = cx.m.types.int(eb.max(8));
                                    let vt = vec_ty(cx, pl, it);
                                    let i1 = cx.m.types.int(1);
                                    let mt = vec_ty(cx, pl, i1);
                                    let x = bld.op(
                                        Op::Cast {
                                            op: CastOp::SExt,
                                            flags: IntFlags::NONE,
                                            fmf: FastMath::default(),
                                            value: v,
                                        },
                                        Some(it),
                                    );
                                    let pz = poison(cx, vt);
                                    let i32t = cx.m.types.int(32);
                                    let zero_idx = cx.int(i32t, 0);
                                    let one =
                                        bld.op(Op::InsertElement { vector: pz, element: x, index: zero_idx }, Some(vt));
                                    let all = shuffle(&mut bld, cx, one, pz, &vec![0; pl as usize], vt);
                                    let zero =
                                        Value::Const(cx.m.consts.intern(Constant { ty: vt, kind: ConstKind::Zero }));
                                    let m = bld.op(
                                        Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: all, rhs: zero },
                                        Some(mt),
                                    );
                                    vec![m; n]
                                }
                                _ => vec![v; n],
                            }
                        }
                        // Values split lane by lane, by a mask that is not:
                        // its lanes.
                        v if !matches!(cx.m.types.get(pt), Type::Vector { .. }) => {
                            let i1 = cx.m.types.int(1);
                            let i64t = cx.m.types.int(64);
                            (0..n)
                                .map(|l| {
                                    let idx = cx.int(i64t, l as i64);
                                    bld.op(Op::ExtractElement { vector: v, index: idx }, Some(i1))
                                })
                                .collect()
                        }
                        // A mask not split, of values that are (one made
                        // from bits: a load of `<16 x i1>`, a bitcast of an
                        // `i16`): cut into parts, a lane at a time.
                        v => match *cx.m.types.get(pt) {
                            Type::Vector { len: pl, .. } => {
                                let i1 = cx.m.types.int(1);
                                let mt = vec_ty(cx, pl, i1);
                                mask_parts(cx, &parts, &mut bld, v, n, mt)?
                            }
                            _ => return Err("a select whose mask is not split as its values are".into()),
                        },
                    };
                    if c.len() != n {
                        return Err("a select whose mask is not split as its values are".into());
                    }
                    out_parts = Some(
                        (0..n)
                            .map(|p| {
                                bld.op(Op::Select { fmf, cond: c[p], then_value: t[p], else_value: e[p] }, Some(pt))
                            })
                            .collect(),
                    );
                }
                Op::Freeze(v) => {
                    // (A mask is split as the value it was made from is: its
                    // parts', of their own types.)
                    let vs: Vec<Value> = match (res_split, v) {
                        (None, Value::Local(x)) if parts.contains_key(&x) => parts[&x].clone(),
                        _ => {
                            let n = res_split.ok_or("a freeze of a split value")?;
                            let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                            let pt = part(cx, vlen, elem, eb);
                            parts_of(cx, &parts, bld.f, v, n, pt)?
                        }
                    };
                    out_parts = Some(
                        vs.iter()
                            .map(|&p| {
                                let pt = cx.value_ty(bld.f, p);
                                bld.op(Op::Freeze(p), Some(pt))
                            })
                            .collect(),
                    );
                }
                Op::Phi { fmf, .. } => {
                    let n = res_split.ok_or("a phi of split masks")?;
                    let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                    let pt = match mask_phi {
                        Some((_, pt)) => pt,
                        None => part(cx, vlen, elem, eb),
                    };
                    let mut phis = Vec::new();
                    for _ in 0..n {
                        let p = bld.f.add_inst(Op::Phi { fmf, incoming: vec![] }, Some((None, pt)));
                        phis.push(p);
                    }
                    out_parts = Some(phis.iter().map(|&p| bld.f.result(p)).collect());
                    bld.new.extend(phis.iter().copied());
                    pending_phis.push((phis, i));
                }
                Op::Load { volatile, atomic: None, ptr, align } => {
                    let n = res_split.unwrap();
                    let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let step = if is_vec(cx, pt) { (cx.vector_bits() / 8) as i64 } else { (eb / 8) as i64 };
                    let i64t = cx.m.types.int(64);
                    let i8t = cx.m.types.int(8);
                    let ptr_ty = cx.m.types.ptr(0);
                    let mut ps = Vec::new();
                    for p in 0..n {
                        let at = if p == 0 {
                            ptr
                        } else {
                            let off = Value::Const(cx.m.consts.intern(Constant {
                                ty: i64t,
                                kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(64, step * p as i64)),
                            }));
                            bld.op(
                                Op::Gep { flags: GepFlags::default(), source_ty: i8t, ptr, indices: vec![off].into() },
                                Some(ptr_ty),
                            )
                        };
                        ps.push(bld.op(
                            Op::Load { volatile, atomic: None, ptr: at, align: align.map(|a| a.at_most(step as u64)) },
                            Some(pt),
                        ));
                    }
                    out_parts = Some(ps);
                }
                Op::Store { volatile, atomic: None, value, ptr, align } => {
                    let vt = cx.value_ty(bld.f, value);
                    let n = split_count(cx, vt).ok_or("a store of a split mask")?;
                    let (vlen, elem, eb) = vec_info(cx, vt).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let vs = parts_of(cx, &parts, bld.f, value, n, pt)?;
                    let step = if is_vec(cx, pt) { (cx.vector_bits() / 8) as i64 } else { (eb / 8) as i64 };
                    let i64t = cx.m.types.int(64);
                    let i8t = cx.m.types.int(8);
                    let ptr_ty = cx.m.types.ptr(0);
                    for (p, &v) in vs.iter().enumerate() {
                        let at = if p == 0 {
                            ptr
                        } else {
                            let off = Value::Const(cx.m.consts.intern(Constant {
                                ty: i64t,
                                kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(64, step * p as i64)),
                            }));
                            bld.op(
                                Op::Gep { flags: GepFlags::default(), source_ty: i8t, ptr, indices: vec![off].into() },
                                Some(ptr_ty),
                            )
                        };
                        bld.op(
                            Op::Store {
                                volatile,
                                atomic: None,
                                value: v,
                                ptr: at,
                                align: align.map(|a| a.at_most(step as u64)),
                            },
                            None,
                        );
                    }
                    out_parts = Some(vec![]);
                }
                // A split mask's bits as an integer (`bitcast <4 x i1> to
                // i4` of a `<4 x i64>` comparison): each part's, in its
                // place, low lanes in the low bits.
                Op::Cast { op: CastOp::BitCast, value: Value::Local(x), .. }
                    if parts.contains_key(&x) && res_ty.is_some_and(|t| matches!(cx.m.types.get(t), Type::Int(_))) =>
                {
                    let ty = res_ty.unwrap();
                    // Only compared with zero (whether any lane is set):
                    // the parts or-ed, then the unsigned maximum of the
                    // lanes, as integers, is the answer, 1 or 0.
                    let r = res.unwrap();
                    let mut only_zero_tests = true;
                    for j in bld.f.insts_in_order() {
                        let op = &bld.f.insts[j.index()].op;
                        let mut uses = false;
                        op.for_each_value(|v| uses |= *v == Value::Local(r));
                        if uses {
                            only_zero_tests &= matches!(op, Op::ICmp { pred: ICmpPred::Eq | ICmpPred::Ne, lhs: Value::Local(l), rhs: Value::Const(c), .. }
                                if *l == r && matches!(cx.m.constant(*c).kind, ConstKind::Zero)
                                    || matches!(&cx.m.constant(*c).kind, ConstKind::Int(a) if a.is_zero()));
                        }
                    }
                    let ps = parts[&x].clone();
                    let pt = cx.value_ty(bld.f, ps[0]);
                    if only_zero_tests && let Type::Vector { len, .. } = *cx.m.types.get(pt) {
                        let mut acc = ps[0];
                        for &p in &ps[1..] {
                            acc = bld.op(
                                Op::Binary {
                                    op: BinOp::Or,
                                    flags: IntFlags::NONE,
                                    fmf: FastMath::default(),
                                    lhs: acc,
                                    rhs: p,
                                },
                                Some(pt),
                            );
                        }
                        let w = (cx.vector_bits() / len).clamp(8, 64);
                        let e = cx.m.types.int(w);
                        let it = vec_ty(cx, len, e);
                        let wide = bld.op(
                            Op::Cast { op: CastOp::SExt, flags: IntFlags::NONE, fmf: FastMath::default(), value: acc },
                            Some(it),
                        );
                        let callee = declare(cx, &format!("llvm.vector.reduce.umax.{}", mangle(cx, it)), e, &[it]);
                        let m = call_value(&mut bld, cx, callee, vec![wide], e, it);
                        let zero = Value::Const(cx.m.consts.intern(Constant { ty: e, kind: ConstKind::Zero }));
                        let i1 = cx.m.types.int(1);
                        let any = bld.op(Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: m, rhs: zero }, Some(i1));
                        replace = Some(bld.op(
                            Op::Cast { op: CastOp::ZExt, flags: IntFlags::NONE, fmf: FastMath::default(), value: any },
                            Some(ty),
                        ));
                    } else {
                        let mut acc: Option<Value> = None;
                        let mut at = 0u32;
                        for p in parts[&x].clone() {
                            let pty = cx.value_ty(bld.f, p);
                            let k = match cx.m.types.get(pty) {
                                Type::Vector { len, .. } => *len,
                                _ => 1,
                            };
                            let bits = if k == 1 && !is_vec(cx, pty) {
                                p
                            } else {
                                let kt = cx.m.types.int(k);
                                bld.op(
                                    Op::Cast {
                                        op: CastOp::BitCast,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        value: p,
                                    },
                                    Some(kt),
                                )
                            };
                            let z = bld.op(
                                Op::Cast {
                                    op: CastOp::ZExt,
                                    flags: IntFlags::NONE,
                                    fmf: FastMath::default(),
                                    value: bits,
                                },
                                Some(ty),
                            );
                            let z = if at == 0 {
                                z
                            } else {
                                let sh = Value::Const(cx.m.consts.intern(Constant {
                                    ty,
                                    kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(
                                        match cx.m.types.get(ty) {
                                            Type::Int(b) => *b,
                                            _ => 64,
                                        },
                                        at as i64,
                                    )),
                                }));
                                bld.op(
                                    Op::Binary {
                                        op: BinOp::Shl,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        lhs: z,
                                        rhs: sh,
                                    },
                                    Some(ty),
                                )
                            };
                            acc = Some(match acc {
                                None => z,
                                Some(a) => bld.op(
                                    Op::Binary {
                                        op: BinOp::Or,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        lhs: a,
                                        rhs: z,
                                    },
                                    Some(ty),
                                ),
                            });
                            at += k;
                        }
                        replace = acc;
                    }
                }
                Op::Cast { op, flags, fmf, value } => {
                    let from_ty = cx.value_ty(bld.f, value);
                    let to_ty = res_ty.unwrap();
                    let (len, fe_ty, fe) = vec_info(cx, from_ty).ok_or("a cast of a split vector to a scalar")?;
                    let (_, te_ty, te) = vec_info(cx, to_ty).ok_or("a cast of a split vector to a scalar")?;
                    // The source as 128-bit parts (one, if it is legal).
                    let src: Vec<Value> = match value {
                        Value::Local(x) if parts.contains_key(&x) => parts[&x].clone(),
                        v if len * fe == cx.vector_bits() => vec![v],
                        // A constant of a split type: its parts.
                        v @ Value::Const(_) if fe > 1 && len * fe > cx.vector_bits() && (len * fe) % cx.vector_bits() == 0 => {
                            let pt = vec_ty(cx, cx.vector_bits() / fe, fe_ty);
                            parts_of(cx, &parts, bld.f, v, (len * fe / cx.vector_bits()) as usize, pt)?
                        }
                        // A legal vector cast to a scalarised one: its lanes.
                        v if res_split.is_some()
                            && fe > 1
                            && (!len.is_power_of_two() || len * te < cx.min_vector_bits()) =>
                        {
                            let i64t = cx.m.types.int(64);
                            (0..len)
                                .map(|l| {
                                    let idx = cx.int(i64t, l as i64);
                                    bld.op(Op::ExtractElement { vector: v, index: idx }, Some(fe_ty))
                                })
                                .collect()
                        }
                        _ => return Err("a cast from a vector narrower than a register to a split one".into()),
                    };
                    let src_len = vec_info(cx, cx.value_ty(bld.f, src[0])).map_or(0, |v| v.0);
                    if !is_vec(cx, cx.value_ty(bld.f, src[0])) {
                        // Scalarised: lane for lane.
                        out_parts = Some(
                            src.iter().map(|&s| bld.op(Op::Cast { op, flags, fmf, value: s }, Some(te_ty))).collect(),
                        );
                    } else if fe == 1 && src_len != cx.vector_bits() / te.max(8) {
                        // A mask whose parts have other than the lanes a
                        // register of the result has (`<4 x i1>` parts of a
                        // `<16 x i32>` comparison, extended to `<16 x i8>`):
                        // extended to the width its comparison had, where
                        // the parts line up, then narrowed or widened a step
                        // at a time; those casts are legalised in turn.
                        let w = cx.vector_bits() / src_len;
                        let wt = {
                            let e = cx.m.types.int(w);
                            vec_ty(cx, len, e)
                        };
                        let mut v = bld.op(Op::Cast { op, flags, fmf, value }, Some(wt));
                        let mut at = w;
                        while at != te {
                            let next = if te < at { at / 2 } else { at * 2 };
                            let nt = {
                                let e = cx.m.types.int(next);
                                vec_ty(cx, len, e)
                            };
                            let step = if te < at { CastOp::Trunc } else { op };
                            v = bld.op(Op::Cast { op: step, flags: IntFlags::NONE, fmf, value: v }, Some(nt));
                            at = next;
                        }
                        replace = Some(v);
                        again = true;
                    } else if fe == te || fe == 1 {
                        // Lane for lane: each part on its own.
                        let pt = vec_ty(cx, cx.vector_bits() / te.max(8), te_ty);
                        out_parts = Some(
                            src.iter().map(|&s| bld.op(Op::Cast { op, flags, fmf, value: s }, Some(pt))).collect(),
                        );
                    } else if te == 2 * fe {
                        // Widening: each part's halves.
                        let half = cx.vector_bits() / 2;
                        let half_ty = vec_ty(cx, half / fe, fe_ty);
                        let pt = vec_ty(cx, half / fe, te_ty);
                        let l = (half / fe) as i32;
                        let mut ps = Vec::new();
                        for &s in &src {
                            let pz = poison(cx, cx.value_ty(bld.f, s));
                            let lo = shuffle(&mut bld, cx, s, pz, &(0..l).collect::<Vec<_>>(), half_ty);
                            let hi = shuffle(&mut bld, cx, s, pz, &(l..2 * l).collect::<Vec<_>>(), half_ty);
                            ps.push(bld.op(Op::Cast { op, flags, fmf, value: lo }, Some(pt)));
                            ps.push(bld.op(Op::Cast { op, flags, fmf, value: hi }, Some(pt)));
                        }
                        out_parts = Some(ps);
                    } else if fe == 2 * te {
                        // Narrowing: pairs of parts into one.
                        if src.len() < 2 {
                            return Err("a narrowing of a legal vector to a split one".into());
                        }
                        let vb = cx.vector_bits();
                        let half_ty = vec_ty(cx, vb / fe, te_ty);
                        let pt = vec_ty(cx, vb / te, te_ty);
                        let l = (vb / fe) as i32;
                        let mut ps = Vec::new();
                        for pair in src.chunks(2) {
                            let a = bld.op(Op::Cast { op, flags, fmf, value: pair[0] }, Some(half_ty));
                            let b = bld.op(Op::Cast { op, flags, fmf, value: pair[1] }, Some(half_ty));
                            ps.push(shuffle(&mut bld, cx, a, b, &(0..2 * l).collect::<Vec<_>>(), pt));
                        }
                        if ps.len() == 1 && res_split.is_none() {
                            replace = Some(ps[0]);
                        } else {
                            out_parts = Some(ps);
                        }
                    } else {
                        return Err(format!("a cast of split vectors from {fe} to {te} bits"));
                    }
                }
                Op::ShuffleVector { a, b: bv, mask } => {
                    // Each lane of the result found in the operands' parts:
                    // whole parts reused, splats splatted, other lanes
                    // extracted and inserted one by one.
                    let lanes = crate::target::mask_lanes(cx.m, mask).ok_or("a shuffle mask that is not constant")?;
                    let at = cx.value_ty(bld.f, a);
                    let (alen, elem, _) = vec_info(cx, at).unwrap();
                    let src_of = |v: Value| match v {
                        Value::Local(x) if parts.contains_key(&x) => parts[&x].clone(),
                        v => vec![v],
                    };
                    let (sa, sb) = (src_of(a), src_of(bv));
                    let pla = alen as usize / sa.len();
                    let plb = alen as usize / sb.len();
                    // A lane of the operands: the part holding it, and where.
                    let find = |l: i32| -> Option<(Value, usize)> {
                        if l < 0 {
                            None
                        } else if (l as usize) < alen as usize {
                            Some((sa[l as usize / pla], l as usize % pla))
                        } else {
                            let l = l as usize - alen as usize;
                            Some((sb[l / plb], l % plb))
                        }
                    };
                    let rt = res_ty.unwrap();
                    let (rlen, _, reb) = vec_info(cx, rt).unwrap();
                    let (n, pt) = match res_split {
                        Some(n) => (n, part(cx, rlen, elem, reb)),
                        None => (1, rt),
                    };
                    let opl = rlen as usize / n;
                    let i64t = cx.m.types.int(64);
                    let mut ps = Vec::new();
                    for p in 0..n {
                        let ls = &lanes[p * opl..(p + 1) * opl];
                        let found: Vec<Option<(Value, usize)>> = ls.iter().map(|&l| find(l)).collect();
                        let scalar = |bld: &mut Builder, cx: &mut Ctx, (v, k): (Value, usize)| {
                            if is_vec(cx, cx.value_ty(bld.f, v)) {
                                let idx = cx.int(i64t, k as i64);
                                bld.op(Op::ExtractElement { vector: v, index: idx }, Some(elem))
                            } else {
                                v
                            }
                        };
                        if !is_vec(cx, pt) {
                            ps.push(match found[0] {
                                Some(x) => scalar(&mut bld, cx, x),
                                None => poison(cx, pt),
                            });
                            continue;
                        }
                        let first = found.iter().flatten().next().copied();
                        let Some((v0, k0)) = first else {
                            ps.push(poison(cx, pt));
                            continue;
                        };
                        let v0_ty = cx.value_ty(bld.f, v0);
                        if v0_ty == pt
                            && found.iter().enumerate().all(|(k, x)| x.is_none_or(|(v, j)| v == v0 && j == k))
                        {
                            ps.push(v0);
                        } else if found.iter().all(|x| x.is_none_or(|y| y == (v0, k0))) {
                            let e = scalar(&mut bld, cx, (v0, k0));
                            let pz = poison(cx, pt);
                            let zero = cx.int(i64t, 0);
                            let ins = bld.op(Op::InsertElement { vector: pz, element: e, index: zero }, Some(pt));
                            ps.push(shuffle(&mut bld, cx, ins, pz, &vec![0; opl], pt));
                        } else {
                            let mut acc = poison(cx, pt);
                            for (k, x) in found.iter().enumerate() {
                                if let Some(x) = *x {
                                    let e = scalar(&mut bld, cx, x);
                                    let idx = cx.int(i64t, k as i64);
                                    acc = bld.op(Op::InsertElement { vector: acc, element: e, index: idx }, Some(pt));
                                }
                            }
                            ps.push(acc);
                        }
                    }
                    if res_split.is_some() {
                        out_parts = Some(ps);
                    } else {
                        replace = Some(ps[0]);
                    }
                }
                Op::InsertElement { vector, element, index } => {
                    let n = res_split.unwrap();
                    let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                    let pt = part(cx, vlen, elem, eb);
                    let idx =
                        cx.const_int(index).ok_or("an insertelement into a split vector at a lane not constant")?;
                    let mut vs = parts_of(cx, &parts, bld.f, vector, n, pt)?;
                    let l = (vlen as usize / n) as i64;
                    let i64t = cx.m.types.int(64);
                    let lane = cx.int(i64t, idx % l);
                    let p = (idx / l) as usize;
                    vs[p] = if is_vec(cx, pt) {
                        bld.op(Op::InsertElement { vector: vs[p], element, index: lane }, Some(pt))
                    } else {
                        element
                    };
                    out_parts = Some(vs);
                }
                Op::ExtractElement { vector, index } => {
                    let vt = cx.value_ty(bld.f, vector);
                    let (vlen, elem, eb) = vec_info(cx, vt).ok_or("an extractelement from a split non-vector")?;
                    let idx =
                        cx.const_int(index).ok_or("an extractelement from a split vector at a lane not constant")?;
                    // A mask's parts say how it was split (its lanes have
                    // no width of their own); else its type does.
                    let made = match vector {
                        Value::Local(x) => parts.get(&x).cloned(),
                        _ => None,
                    };
                    let (vs, pt) = match made {
                        Some(vs) if !vs.is_empty() => {
                            let pt = cx.value_ty(bld.f, vs[0]);
                            (vs, pt)
                        }
                        _ => {
                            let n = split_count(cx, vt).ok_or("an extractelement from a mask split in no known way")?;
                            let pt = part(cx, vlen, elem, eb);
                            (parts_of(cx, &parts, bld.f, vector, n, pt)?, pt)
                        }
                    };
                    let n = vs.len();
                    let l = (vlen as usize / n) as i64;
                    let i64t = cx.m.types.int(64);
                    let lane = cx.int(i64t, idx % l);
                    let v = vs[(idx / l) as usize];
                    replace = Some(if is_vec(cx, pt) {
                        bld.op(Op::ExtractElement { vector: v, index: lane }, Some(elem))
                    } else {
                        v
                    });
                }
                Op::Call(call) => {
                    let name = callee_name(cx.m, &call).unwrap_or_default();
                    let args: Vec<Value> = call.args.iter().map(|a| a.value).collect();
                    if let Some(rest) = name.strip_prefix("llvm.vector.reduce.") {
                        // Combine the parts, then reduce one.
                        let opname = rest.split('.').next().unwrap_or("");
                        let vt = cx.value_ty(bld.f, args[0]);
                        // A mask is split as the comparison that made it was.
                        let (vs, pt) = match args[0] {
                            Value::Local(x) if split_count(cx, vt).is_none() && parts.contains_key(&x) => {
                                let vs = parts[&x].clone();
                                let pt = cx.value_ty(bld.f, vs[0]);
                                (vs, pt)
                            }
                            _ => {
                                let n = split_count(cx, vt).ok_or("a reduction of a legal vector")?;
                                let (vlen, elem, eb) = vec_info(cx, vt).unwrap();
                                let pt = part(cx, vlen, elem, eb);
                                (parts_of(cx, &parts, bld.f, args[0], n, pt)?, pt)
                            }
                        };
                        let mut acc = vs[0];
                        for &v in &vs[1..] {
                            acc = combine(&mut bld, cx, opname, acc, v, pt)?;
                        }
                        let r = res_ty.unwrap();
                        let mask_lanes = match cx.m.types.get(pt) {
                            Type::Vector { len, elem, .. } if matches!(cx.m.types.get(*elem), Type::Int(1)) => {
                                Some(*len)
                            }
                            _ => None,
                        };
                        replace = Some(match mask_lanes {
                            // A mask's: as integer lanes, all ones or zeros,
                            // the unsigned maximum (any set) or minimum (all).
                            Some(len) if matches!(opname, "or" | "and") => {
                                let w = (cx.vector_bits() / len).clamp(8, 64);
                                let e = cx.m.types.int(w);
                                let it = vec_ty(cx, len, e);
                                let wide = bld.op(
                                    Op::Cast {
                                        op: CastOp::SExt,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        value: acc,
                                    },
                                    Some(it),
                                );
                                let red = if opname == "or" { "umax" } else { "umin" };
                                let callee =
                                    declare(cx, &format!("llvm.vector.reduce.{red}.{}", mangle(cx, it)), e, &[it]);
                                let x = call_value(&mut bld, cx, callee, vec![wide], e, it);
                                let zero = Value::Const(cx.m.consts.intern(Constant { ty: e, kind: ConstKind::Zero }));
                                bld.op(Op::ICmp { pred: ICmpPred::Ne, samesign: false, lhs: x, rhs: zero }, Some(r))
                            }
                            _ if is_vec(cx, pt) => {
                                let callee =
                                    declare(cx, &format!("llvm.vector.reduce.{opname}.{}", mangle(cx, pt)), r, &[pt]);
                                call_value(&mut bld, cx, callee, vec![acc], r, pt)
                            }
                            _ => acc,
                        });
                    } else if name.starts_with("llvm.experimental.vector.partial.reduce.add.") {
                        let acc_ty = res_ty.unwrap();
                        if let Some(n) = split_count(cx, acc_ty) {
                            // The accumulator split too: each of the input's
                            // lanes is added to the accumulator's lane it
                            // falls on, counting round.
                            let (alen, elem, eb) = vec_info(cx, acc_ty).unwrap();
                            let pt = part(cx, alen, elem, eb);
                            let mut acc = parts_of(cx, &parts, bld.f, args[0], n, pt)?;
                            let vt = cx.value_ty(bld.f, args[1]);
                            let (vlen, _, veb) = vec_info(cx, vt).ok_or("a partial reduction of a scalar")?;
                            let lanes: Vec<Value> = match split_count(cx, vt) {
                                Some(m) => {
                                    let vpt = part(cx, vlen, elem, veb);
                                    let vs = parts_of(cx, &parts, bld.f, args[1], m, vpt)?;
                                    let i64t = cx.m.types.int(64);
                                    let per = vlen as usize / m;
                                    let mut out = Vec::new();
                                    for v in vs {
                                        if is_vec(cx, cx.value_ty(bld.f, v)) {
                                            for l in 0..per {
                                                let idx = cx.int(i64t, l as i64);
                                                out.push(
                                                    bld.op(Op::ExtractElement { vector: v, index: idx }, Some(elem)),
                                                );
                                            }
                                        } else {
                                            out.push(v);
                                        }
                                    }
                                    out
                                }
                                None => {
                                    return Err("a partial reduction of a legal vector into a split accumulator".into());
                                }
                            };
                            if is_vec(cx, pt) {
                                return Err("a partial reduction into an accumulator split in vectors".into());
                            }
                            for (j, v) in lanes.into_iter().enumerate() {
                                let k = j % n;
                                acc[k] = bld.op(
                                    Op::Binary {
                                        op: BinOp::Add,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        lhs: acc[k],
                                        rhs: v,
                                    },
                                    Some(elem),
                                );
                            }
                            out_parts = Some(acc);
                        } else {
                            let (alen, elem, eb) = vec_info(cx, acc_ty).unwrap();
                            let vt = cx.value_ty(bld.f, args[1]);
                            let vs: Vec<Value> = match split_count(cx, vt) {
                                Some(n) => {
                                    let pt = vec_ty(cx, cx.vector_bits() / eb, elem);
                                    parts_of(cx, &parts, bld.f, args[1], n, pt)?
                                }
                                None => vec![args[1]],
                            };
                            let pt = cx.value_ty(bld.f, vs[0]);
                            let mut s = vs[0];
                            for &v in &vs[1..] {
                                s = bld.op(
                                    Op::Binary {
                                        op: BinOp::Add,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        lhs: s,
                                        rhs: v,
                                    },
                                    Some(pt),
                                );
                            }
                            // Fold halves together down to the accumulator's lanes.
                            let (mut slen, _, _) = vec_info(cx, pt).unwrap();
                            while slen > alen {
                                let half = slen / 2;
                                let ht = vec_ty(cx, half, elem);
                                let pz = poison(cx, cx.value_ty(bld.f, s));
                                let lo = shuffle(&mut bld, cx, s, pz, &(0..half as i32).collect::<Vec<_>>(), ht);
                                let hi =
                                    shuffle(&mut bld, cx, s, pz, &(half as i32..slen as i32).collect::<Vec<_>>(), ht);
                                s = bld.op(
                                    Op::Binary {
                                        op: BinOp::Add,
                                        flags: IntFlags::NONE,
                                        fmf: FastMath::default(),
                                        lhs: lo,
                                        rhs: hi,
                                    },
                                    Some(ht),
                                );
                                slen = half;
                            }
                            replace = Some(bld.op(
                                Op::Binary {
                                    op: BinOp::Add,
                                    flags: IntFlags::NONE,
                                    fmf: FastMath::default(),
                                    lhs: args[0],
                                    rhs: s,
                                },
                                Some(acc_ty),
                            ));
                        }
                    } else if name.starts_with("llvm.") && res_split.is_some() {
                        // An element-wise intrinsic: called for each part,
                        // declared again for the part's type.
                        let n = res_split.unwrap();
                        let (vlen, elem, eb) = vec_info(cx, res_ty.unwrap()).unwrap();
                        let pt = part(cx, vlen, elem, eb);
                        let base = name.rsplit_once('.').map(|(b, _)| b).unwrap_or(&name).to_string();
                        let mut arg_parts = Vec::new();
                        let mut arg_tys = Vec::new();
                        for &a in &args {
                            let at = cx.value_ty(bld.f, a);
                            if split_count(cx, at).is_some() || at == res_ty.unwrap() {
                                arg_parts.push(parts_of(cx, &parts, bld.f, a, n, pt)?);
                                arg_tys.push(pt);
                            } else {
                                arg_parts.push(vec![a; n]);
                                arg_tys.push(at);
                            }
                        }
                        let callee = declare(cx, &format!("{base}.{}", mangle(cx, pt)), pt, &arg_tys);
                        out_parts = Some(
                            (0..n)
                                .map(|p| {
                                    let a: Vec<Value> = arg_parts.iter().map(|ap| ap[p]).collect();
                                    call_value(&mut bld, cx, callee, a, pt, pt)
                                })
                                .collect(),
                        );
                    } else {
                        return Err(format!("a call to {name} with split vectors"));
                    }
                }
                op => return Err(format!("split vectors in {op:?}")),
            }
            // A legal vector made from scalars: inserted lane by lane.
            if let (Some(ps), None, Some(rt)) = (&out_parts, res_split, res_ty)
                && let Some((len, elem, eb)) = vec_info(cx, rt)
                && eb != 1
                && ps.len() == len as usize
                && ps.first().is_some_and(|&p| !is_vec(cx, cx.value_ty(bld.f, p)))
            {
                let i64t = cx.m.types.int(64);
                let mut acc = poison(cx, rt);
                for (k, &p) in ps.iter().enumerate() {
                    let idx = cx.int(i64t, k as i64);
                    let p = if cx.value_ty(bld.f, p) == elem {
                        p
                    } else {
                        return Err("a scalarised lane of another type".into());
                    };
                    acc = bld.op(Op::InsertElement { vector: acc, element: p, index: idx }, Some(rt));
                }
                replace = Some(acc);
                out_parts = None;
            }
            let new = std::mem::take(&mut bld.new);
            if let (Some(ps), Some(r)) = (out_parts, res) {
                parts.insert(r, ps);
            }
            if let (Some(v), Some(r)) = (replace, res) {
                f.replace_uses(Value::Local(r), v);
            }
            let n = new.len();
            f.blocks[blk.index()].insts.splice(k..=k, new);
            if !again {
                k += n;
            }
        }
    }
    // Phis' incoming parts, now that every part is known.
    for (phis, orig) in pending_phis {
        let Op::Phi { incoming, .. } = f.insts[orig.index()].op.clone() else { unreachable!() };
        let pt = f.locals[f.insts[phis[0].index()].result.unwrap().index()].ty;
        for (v, from) in incoming {
            let vs = parts_of(cx, &parts, f, v, phis.len(), pt)?;
            for (p, &phi) in phis.iter().enumerate() {
                if let Op::Phi { incoming, .. } = &mut f.insts[phi.index()].op {
                    incoming.push((vs[p], from));
                }
            }
        }
    }
    // Phis go first in their blocks.
    for &b in &f.layout.clone() {
        let insts = std::mem::take(&mut f.blocks[b.index()].insts);
        let (phis, rest): (Vec<InstId>, Vec<InstId>) = insts.into_iter().partition(|&i| f.insts[i.index()].op.is_phi());
        f.blocks[b.index()].insts = phis.into_iter().chain(rest).collect();
    }
    expand_lanewise(cx, f)
}

fn call_value(b: &mut Builder, cx: &mut Ctx, callee: Value, args: Vec<Value>, ret: TypeId, _pt: TypeId) -> Value {
    let params: Vec<TypeId> = args.iter().map(|&a| cx.value_ty(b.f, a)).collect();
    let fn_ty = cx.m.types.intern(Type::Function { ret, params, varargs: false });
    let call = Call {
        tail: TailKind::None,
        fmf: FastMath::default(),
        cconv: CallConv::default(),
        ret_attrs: vec![],
        addrspace: None,
        fn_ty,
        callee,
        args: args.into_iter().map(|value| CallArg { value, attrs: vec![] }).collect(),
        fn_attrs: vec![],
        bundles: vec![],
    };
    b.op(Op::Call(Box::new(call)), Some(ret))
}

/// The element-wise operation a reduction applies, on two parts.
fn combine(b: &mut Builder, cx: &mut Ctx, op: &str, x: Value, y: Value, pt: TypeId) -> Result<Value, String> {
    let bin = |o: BinOp| Op::Binary { op: o, flags: IntFlags::NONE, fmf: FastMath::default(), lhs: x, rhs: y };
    Ok(match op {
        "add" => b.op(bin(BinOp::Add), Some(pt)),
        "mul" => b.op(bin(BinOp::Mul), Some(pt)),
        "and" => b.op(bin(BinOp::And), Some(pt)),
        "or" => b.op(bin(BinOp::Or), Some(pt)),
        "xor" => b.op(bin(BinOp::Xor), Some(pt)),
        "smax" | "smin" | "umax" | "umin" if !is_vec(cx, pt) => {
            let pred = match op {
                "smax" => ICmpPred::Sgt,
                "smin" => ICmpPred::Slt,
                "umax" => ICmpPred::Ugt,
                _ => ICmpPred::Ult,
            };
            let i1 = cx.m.types.int(1);
            let c = b.op(Op::ICmp { pred, samesign: false, lhs: x, rhs: y }, Some(i1));
            b.op(Op::Select { fmf: FastMath::default(), cond: c, then_value: x, else_value: y }, Some(pt))
        }
        "smax" | "smin" | "umax" | "umin" => {
            let callee = declare(cx, &format!("llvm.{op}.{}", mangle(cx, pt)), pt, &[pt, pt]);
            call_value(b, cx, callee, vec![x, y], pt, pt)
        }
        other => return Err(format!("reductions by {other} of split vectors are not supported yet")),
    })
}
