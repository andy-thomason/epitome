//! Lowering one function body: expressions to values and places,
//! statements, control flow and calls. Patterns are in `pat.rs`, and
//! intrinsics in `intrinsic.rs`.

use super::{Cx, Decl, Pass, Repr, is_prim};
use crate::ast::{Ast, Kind, NodeId};
use crate::hash::FastMap;
use crate::layout::{Fields, Layout};
use crate::mono::{Item, Resolved};
use crate::resolve::{DefId, DefKind, Res};
use crate::ty::{AdtKind, FloatTy, IntTy, List, Mutbl, ParamId, Ty, TyKind, UintTy};
use crate::typeck::{Adjust, Solver, Tables};
use epitome_ir::build::FunctionBuilder;
use epitome_ir::module::{Align, BinOp, BlockId, CastOp, ConstKind, FCmpPred, Function as IrFunction, GlobalId, ICmpPred, Linkage, Module, Op, Value};
use epitome_ir::types::{Type, TypeId};
use std::sync::Arc;

pub(crate) type R<T> = Result<T, String>;

/// A place in memory: its address, and for an unsized type the length or
/// vtable.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub addr: Value,
    pub meta: Option<Value>,
    pub ty: Ty,
}

/// A value, held as its type's `Repr` says.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Val {
    Imm(Value),
    /// In memory at this address. Whoever keeps the value copies it.
    Mem(Value),
    Zst,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Operand {
    pub ty: Ty,
    pub v: Val,
}

/// What an expression gives: a place (for place expressions) or a value.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Pv {
    Place(Place),
    Val(Operand),
}

/// The body being walked: its file, its tables, and the arguments of its
/// generic parameters.
#[derive(Clone)]
pub(crate) struct Body<'a, 's> {
    pub k: u32,
    pub f: u32,
    pub ast: &'a Ast<'s>,
    pub types: &'a [Option<Ty>],
    pub tables: &'a Tables,
    pub params: Vec<ParamId>,
    pub args: Vec<Ty>,
}

/// Where `return` puts the result.
#[derive(Clone)]
enum Ret {
    Void,
    Imm,
    /// Written at this address; given back too (System V's C convention)
    /// if `true`.
    Sret(Value, bool),
    /// The C convention's pieces, in registers.
    Pieces(Vec<(u64, TypeId)>),
}

/// A loop or labelled block that `break` can leave.
struct Breakable<'s> {
    label: Option<&'s str>,
    /// A labelled block, which only a labelled `break` leaves.
    block: bool,
    exit: BlockId,
    /// Where `continue` goes (none for a block).
    cont: Option<BlockId>,
    /// Where `break value` puts the value.
    result: Option<Place>,
    /// How many drop scopes were open outside it: leaving it drops the
    /// ones inside.
    depth: usize,
}

/// An `async` body being lowered as the `poll` function of its future: the
/// future's frame, which holds everything that must live across a
/// suspension (its stack slots too), and where each `.await` resumes.
pub(crate) struct AsyncFrame {
    /// The frame (a pointer to the future), and the `&mut Context`.
    pub frame: Value,
    pub cx: Value,
    /// Where the state is in the frame.
    pub state_off: u64,
    /// The block where the locals' address (`lp`, held in the frame) is
    /// loaded and each slot's address made; it ends in the dispatch.
    pub enter: BlockId,
    pub lp: Value,
    /// The bytes of the state tag.
    pub tag: u64,
    /// Where the first poll begins.
    pub start: BlockId,
    /// The slots the body made (stack slots, until `finish_async` finds which must be in the frame).
    pub slots: Vec<super::frame::Slot>,
    /// For each suspension: its state, the block that returns `Pending` (or yields), and the block that resumes.
    pub suspends: Vec<(i64, BlockId, BlockId)>,
    /// For each `.await`: the state that resumes at it, and its block.
    pub awaits: Vec<(i64, BlockId)>,
    /// The `async` block (or function body) being lowered: not itself a new future.
    pub root: NodeId,
    /// Its own future (what a recursive call makes: held in a stack slot for a moment, not across a suspension).
    pub own: crate::ty::ClosureId,
    pub own_args: crate::ty::List,
    /// A `gen` body: it yields `Some(value)` and finishes with `None`, not `Poll`.
    pub gen_body: bool,
    /// A coroutine body: it yields `Yielded(value)` and finishes with `Complete(value)`, and is resumed with an argument (kept in `rslot` for this call).
    pub co: bool,
    pub rslot: Option<Place>,
}

pub(crate) struct Fx<'c, 'a, 's, 'm> {
    pub cx: &'c Cx<'a, 's>,
    pub b: FunctionBuilder<'m>,
    pub solver: Solver<'a, 's>,
    pub body: Body<'a, 's>,
    entry: BlockId,
    /// Each binding's slot, by crate, file and pattern node.
    pub locals: FastMap<(u32, u32, NodeId), Place>,
    /// In a closure: each captured local's place among the captures, and
    /// whether it is held by value.
    upvars: FastMap<(u32, u32, NodeId), (usize, bool)>,
    /// In a closure: its captures.
    env: Option<Place>,
    ret: Ret,
    ret_ty: Ty,
    loops: Vec<Breakable<'s>>,
    /// Source comments: block, position in the block, text.
    notes: Vec<(BlockId, usize, String)>,
    /// The function's symbol, and how many string constants it has made.
    pub(super) fname: String,
    pub(super) strings: usize,
    blocks: usize,
    /// What the function traps on where it is reached (see `trap_here`).
    pub traps: Vec<String>,
    /// A place is being taken for a borrow (`&u.field`): nothing is read of it.
    pub borrowing: bool,
    /// The `try` blocks around: where each ends, its value's slot, and
    /// how many drop scopes were open outside it.
    tries: Vec<(BlockId, Place, usize)>,
    /// What the body owns, and the scopes that drop it (see `drop.rs`).
    pub drops: super::drop::Drops,
    /// In a closure that moves out of what it captured (an `FnOnce`): its
    /// captures, a root it drops what is left of at its end.
    pub env_root: Option<usize>,
    /// In a closure lowered not owning its captures: whether it moved out
    /// of one (so it must be lowered again, owning them).
    pub moved_capture: bool,
    /// Whether it called a closure by `call_once` whose kind was not
    /// known yet (so it must be lowered again, once all are).
    pub unknown_closure: bool,
    /// In a `#[track_caller]` function: its caller's `&Location`.
    pub caller: Option<Value>,
    /// The call (or check) being lowered, by crate, file and node: where a
    /// `#[track_caller]` callee is called from.
    pub site: Option<(u32, u32, NodeId)>,
    /// Where the value of the expression at this node is to go: an
    /// aggregate literal there is built in place rather than in a stack
    /// slot. A static's initialiser is (its value may not fit on the
    /// stack), and so in turn are the literals in it.
    pub dest: Option<(NodeId, Place)>,
    /// How many constants' initialisers are being inlined.
    const_depth: u32,
    /// Panics unwind: the cleanup each set of live roots has (see `unwind_edge`),
    /// and those still to be filled in.
    pub pads: FastMap<Vec<usize>, BlockId>,
    pub pad_queue: Vec<(BlockId, Vec<usize>)>,
    /// Lowering a cleanup: its calls have none of their own.
    pub in_pad: bool,
    /// The function cannot unwind (`extern "C"`): its calls go to a pad that
    /// aborts.
    pub nounwind: bool,
    /// The pads that abort: for a panic in a destructor during cleanup (0),
    /// and in a function that cannot unwind (1); whether each is filled in.
    pub terms: [Option<BlockId>; 2],
    pub terms_done: [bool; 2],
    /// Lowering one of those: its call has no pad.
    pub in_term: bool,
    /// Where calls unwind to instead: a `catch_unwind`'s handler.
    pub catch_pad: Option<BlockId>,
    /// Whether the function has a call that unwinds to a handler of its own
    /// (so it needs its personality routine).
    pub has_handler: bool,
    /// In the `poll` of an `async` body.
    pub asy: Option<AsyncFrame>,
    /// Making a coroutine's `Yielded` (not `Complete`) result.
    pub co_yielding: bool,
}

/// Source comments for `--dump-ir`: block, position in the block, text.
pub(crate) type Notes = Vec<(BlockId, usize, String)>;

/// Lowers the body of function (or closure) `it` into the function `decl`
/// declares. Gives the source comments for `--dump-ir`, and what the
/// function traps on where it is reached (see `Fx::trap_here`).
/// What lowering a function found: its notes, what it traps on, whether
/// (a closure not owning its captures) it moved out of one, and whether it
/// called a closure whose kind was not known yet.
pub(crate) type Lowered = (Notes, Vec<String>, bool, bool);

pub(crate) fn lower_fn(cx: &Cx, m: &mut Module, it: Item, decl: &Decl, owns_env: bool) -> R<Lowered> {
    let tcx = cx.tcx;
    let (owner, l, closure) = match it {
        Item::Fn(d, l) => (d, l, None),
        Item::Closure(c, d, l) => (d, l, Some(c)),
        _ => return Err("not a function".into()),
    };
    // An `async` block or function's body is the `poll` of its future.
    if let Some(c) = closure
        && cx.is_async_closure(c)
    {
        return lower_async(cx, m, it, decl);
    }
    let (k, f, ast, node) = match closure {
        Some(c) => {
            let (k, f, n) = tcx.closure_at(c);
            (k, f, &cx.crates[k as usize].files[f as usize].ast, n)
        }
        None => cx.def_ast(owner),
    };
    let body_node = match closure {
        Some(_) => *ast.children(node).last().ok_or("closure without a body")?,
        None => ast.child(node, Kind::Block).ok_or("no body")?,
    };
    let mut spec = Cx::fn_spec(m, &decl.name, &decl.abi);
    let linkage = m.global(decl.g).props.linkage;
    if linkage != Linkage::External {
        spec = spec.linkage(linkage);
    }
    let b = spec.begin(m);
    let body = Body {
        k,
        f,
        ast,
        types: &cx.typeck.types[k as usize][f as usize],
        tables: &cx.typeck.tables[k as usize][f as usize],
        params: tcx.all_params(owner),
        args: tcx.tys(l).to_vec(),
    };
    let mut fx = Fx::new(cx, b, body, decl.abi.output, &decl.name);
    fx.nounwind = closure.is_none()
        && tcx.fn_sig[owner.0 as usize].is_some_and(|s| matches!(tcx.sig_of(s).abi, crate::ty::Abi::C | crate::ty::Abi::System));
    if decl.abi.caller {
        let n = fx.b.function().params.len();
        fx.caller = Some(fx.b.param(n - 1));
    }
    let first = fx.b.current_block().expect("the body block");
    let mut ir_param = 0;
    fx.ret = match (&decl.abi.pass_ret, decl.abi.ret) {
        (Pass::Direct(pieces), _) => Ret::Pieces(pieces.clone()),
        (Pass::Indirect { byval, .. }, _) => {
            ir_param = 1;
            Ret::Sret(fx.b.param(0), *byval)
        }
        (_, Repr::Mem) => {
            ir_param = 1;
            Ret::Sret(fx.b.param(0), false)
        }
        (_, Repr::Imm(_)) => Ret::Imm,
        (_, Repr::Zst) => Ret::Void,
    };
    // The parameters: each is copied into a slot of its own, then its
    // pattern binds from there. A closure's first is its captures.
    let pnodes: Vec<NodeId> = match closure {
        Some(_) => {
            let ps = ast.child(node, Kind::ClosureParams);
            ps.map(|ps| ast.children(ps).iter().copied().filter(|&c| ast.kind(c) == Kind::ClosureParam).collect()).unwrap_or_default()
        }
        None => {
            let pnode = ast.child(node, Kind::Params).ok_or("no parameters")?;
            ast.children(pnode).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::SelfParam | Kind::Param)).collect()
        }
    };
    let skip = closure.is_some() as usize;
    if pnodes.len() + skip != decl.abi.inputs.len() {
        return Err("parameters and signature disagree".into());
    }
    if let Some(c) = closure {
        let env_ty = fx.pointee(decl.abi.inputs[0]).ok_or("closure without its captures")?;
        let p = match decl.abi.args[0] {
            Repr::Imm(_) => {
                let v = fx.b.param(ir_param);
                ir_param += 1;
                v
            }
            _ => return Err("closure captures not passed by address".into()),
        };
        fx.env = Some(Place { addr: p, meta: None, ty: env_ty });
        for (i, cap) in cx.typeck.captures.get(&c).into_iter().flatten().enumerate() {
            fx.upvars.insert((k, f, cap.local), (i, cap.by_value));
        }
        // An `FnOnce` body owns its captures: what it does not move out
        // is dropped at its end.
        if owns_env && fx.needs_drop(env_ty) {
            let env = Place { addr: p, meta: None, ty: env_ty };
            fx.env_root = Some(fx.owned(env, 0)?);
        }
    }
    // An `async fn` only makes its future, which holds the parameters.
    let asyncfn = closure.is_none()
        && ast.kind(node) == Kind::Fn
        && matches!(tcx.kind(decl.abi.output), TyKind::AsyncBlock(c, _, _) | TyKind::GenBlock(c, _, _, _) if tcx.closure_at(c).2 == node);
    let mut param_slots: Vec<Place> = Vec::new();
    for (i, &p) in pnodes.iter().enumerate() {
        let t = decl.abi.inputs[i + skip];
        let slot = fx.temp(t)?;
        param_slots.push(slot);
        // Each parameter is owned by the function, and dropped after its
        // body's locals.
        let root = if !asyncfn && fx.needs_drop(t) { Some(fx.owned(slot, 0)?) } else { None };
        match (&decl.abi.pass[i + skip], decl.abi.args[i + skip]) {
            // The C convention's pieces: stored, side by side, and copied
            // from there.
            (Pass::Direct(pieces), _) => {
                let buf = fx.pieces_slot(t, pieces)?;
                for (k, &(off, ty)) in pieces.iter().enumerate() {
                    let v = fx.b.param(ir_param + k);
                    let at = fx.offset(buf, off);
                    fx.store_piece(v, ty, at);
                }
                ir_param += pieces.len();
                fx.store(Operand { ty: t, v: Val::Mem(buf) }, slot)?;
            }
            (Pass::Indirect { .. }, _) => {
                let v = fx.b.param(ir_param);
                ir_param += 1;
                fx.store(Operand { ty: t, v: Val::Mem(v) }, slot)?;
            }
            (_, Repr::Imm(_)) => {
                let v = fx.b.param(ir_param);
                ir_param += 1;
                fx.store(Operand { ty: t, v: Val::Imm(v) }, slot)?;
            }
            (_, Repr::Mem) => {
                let v = fx.b.param(ir_param);
                ir_param += 1;
                fx.store(Operand { ty: t, v: Val::Mem(v) }, slot)?;
            }
            (_, Repr::Zst) => {}
        }
        if asyncfn {
            continue;
        }
        match ast.kind(p) {
            Kind::SelfParam => {
                fx.locals.insert((k, f, p), slot);
                if let Some(r) = root {
                    fx.drops.locals.insert((k, f, p), r);
                }
            }
            _ => {
                let pat = ast.children(p).iter().copied().find(|&c| super::pat::is_pattern(ast.kind(c))).ok_or("parameter without a pattern")?;
                fx.drops.pat_path = root.map(|r| super::drop::MovePath { root: r, path: Vec::new() });
                fx.bind_irrefutable(pat, slot)?;
                fx.drops.pat_path = None;
                if let Some(r) = root
                    && fx.locals.get(&(k, f, pat)).is_some_and(|s| s.addr == slot.addr)
                {
                    // The binding is the parameter's own slot.
                    fx.drops.locals.insert((k, f, pat), r);
                    fx.drops.pending.clear();
                }
                fx.commit_bindings(0)?;
            }
        }
    }
    if asyncfn {
        // The future: not started, holding the parameters.
        let t = decl.abi.output;
        let fut = fx.temp(t)?;
        let i32t = fx.b.module().types.int(32);
        let zero = fx.int_const(i32t, 0);
        let st = fx.field(fut, 0, 0)?;
        fx.store_imm(zero, st.addr, 4);
        let ups = fx.field(fut, 0, 2)?;
        for (i, slot) in param_slots.iter().enumerate() {
            let fp = fx.field(ups, 0, i)?;
            let o = fx.load(*slot)?;
            fx.store(Operand { ty: fp.ty, v: o.v }, fp)?;
        }
        let o = fx.load(fut)?;
        fx.ret_value(Pv::Val(o))?;
        let notes = std::mem::take(&mut fx.notes);
        let traps = std::mem::take(&mut fx.traps);
        fx.finish(first)?;
        return Ok((notes, traps, false, false));
    }
    // `mut args: ...`: a `VaList`, started with `va_start`.
    if closure.is_none()
        && let Some(pnode) = ast.child(node, Kind::Params)
        && let Some(variadic) = ast.children(pnode).iter().copied().find(|&c| ast.kind(c) == Kind::Variadic)
        && let Some(pat) = ast.children(variadic).iter().copied().find(|&c| super::pat::is_pattern(ast.kind(c)))
        && let Some(&va) = cx.tcx.lang.get("va_list")
    {
        let t = cx.tcx.mk(TyKind::Adt(va, cx.tcx.list(Vec::new())));
        let slot = fx.temp(t)?;
        let ptr = fx.ptr_t();
        let void = fx.b.module().types.void();
        let start = fx.b.module().declare("llvm.va_start", void, &[ptr], false);
        fx.b.call(start, &[slot.addr]);
        fx.drops.pat_path = None;
        fx.bind_irrefutable(pat, slot)?;
        fx.commit_bindings(0)?;
    }
    let v = fx.expr(body_node)?;
    // (A closure's body that is not a block, `|(_, v)| v`: a place it names
    // is moved out of, as a block's last expression would be.)
    if let Pv::Place(p) = v {
        fx.move_out(body_node, p)?;
    }
    fx.ret_value(v)?;
    let notes = std::mem::take(&mut fx.notes);
    let traps = std::mem::take(&mut fx.traps);
    let (moved, unknown) = (fx.moved_capture, fx.unknown_closure);
    // Every block needs a terminator: those left open are unreachable.
    fx.finish(first)?;
    Ok((notes, traps, moved, unknown))
}

/// Lowers the body of an `async` block or `async fn` (closure `c`) as the
/// `poll` of its future: `fn(&mut Future, &mut Context) -> Poll<Output>`.
/// The future's frame holds its state (0 not started, 1 finished, 2
/// running, 3 and up waiting at an `.await`), what it captured, and its
/// stack slots; `poll` begins by jumping to where the state says.
fn lower_async(cx: &Cx, m: &mut Module, it: Item, decl: &Decl) -> R<Lowered> {
    let tcx = cx.tcx;
    let Item::Closure(c, owner, l) = it else { return Err("not an async body".into()) };
    let (k, f, n) = tcx.closure_at(c);
    let ast = &cx.crates[k as usize].files[f as usize].ast;
    let is_fn = ast.kind(n) == Kind::Fn;
    let body_node = if is_fn {
        ast.child(n, Kind::Block).ok_or("no body")?
    } else if ast.kind(n) == Kind::Closure {
        // (A coroutine: its body is the closure's last child.)
        *ast.children(n).last().ok_or("coroutine without a body")?
    } else {
        n
    };
    let mut spec = Cx::fn_spec(m, &decl.name, &decl.abi);
    let linkage = m.global(decl.g).props.linkage;
    if linkage != Linkage::External {
        spec = spec.linkage(linkage);
    }
    let b = spec.begin(m);
    let body = Body {
        k,
        f,
        ast,
        types: &cx.typeck.types[k as usize][f as usize],
        tables: &cx.typeck.tables[k as usize][f as usize],
        params: tcx.all_params(owner),
        args: tcx.tys(l).to_vec(),
    };
    let mut fx = Fx::new(cx, b, body, decl.abi.output, &decl.name);
    let dispatch = fx.b.current_block().expect("the body block");
    let mut ir_param = 0;
    fx.ret = match (&decl.abi.pass_ret, decl.abi.ret) {
        (Pass::Direct(pieces), _) => Ret::Pieces(pieces.clone()),
        (Pass::Indirect { byval, .. }, _) => {
            ir_param = 1;
            Ret::Sret(fx.b.param(0), *byval)
        }
        (_, Repr::Mem) => {
            ir_param = 1;
            Ret::Sret(fx.b.param(0), false)
        }
        (_, Repr::Imm(_)) => Ret::Imm,
        (_, Repr::Zst) => Ret::Void,
    };
    let frame = fx.b.param(ir_param);
    let fty = fx.pointee(decl.abi.inputs[0]).ok_or("poll without its future")?;
    // (A `gen` body is given no `Context`.)
    let co = matches!(tcx.kind(fty), TyKind::Coroutine(..));
    let cxp = if matches!(tcx.kind(fty), TyKind::GenBlock(..) | TyKind::Coroutine(..)) { frame } else { fx.b.param(ir_param + 1) };
    // A coroutine's resume argument: copied from where it is passed to a slot of this call.
    let mut rslot = None;
    if co {
        let t = decl.abi.inputs[1];
        let slot = fx.temp(t)?;
        let ip = ir_param + 1;
        match (&decl.abi.pass[1], decl.abi.args[1]) {
            (Pass::Direct(pieces), _) => {
                let buf = fx.pieces_slot(t, pieces)?;
                for (k, &(off, ty)) in pieces.iter().enumerate() {
                    let v = fx.b.param(ip + k);
                    let at = fx.offset(buf, off);
                    fx.store_piece(v, ty, at);
                }
                fx.store(Operand { ty: t, v: Val::Mem(buf) }, slot)?;
            }
            (Pass::Indirect { .. }, _) | (_, Repr::Mem) => {
                let v = fx.b.param(ip);
                fx.store(Operand { ty: t, v: Val::Mem(v) }, slot)?;
            }
            (_, Repr::Imm(_)) => {
                let v = fx.b.param(ip);
                fx.store(Operand { ty: t, v: Val::Imm(v) }, slot)?;
            }
            (_, Repr::Zst) => {}
        }
        rslot = Some(slot);
    }
    let fl = fx.layout(fty)?;
    let (state_off, lp_off, ups_off) = (fl.offset(0), fl.offset(1), fl.offset(2));
    let gen_body = matches!(tcx.kind(fty), TyKind::GenBlock(..));
    let tag = fx.cx.lcx.async_tag(c, l);
    let i32t = fx.b.module().types.int(8 * tag as u32);
    // The dispatch: a first poll makes the room for the slots, then
    // everything enters through `enter`, which finds it and jumps to where
    // the state says.
    let init = fx.new_block("async.init");
    let enter = fx.new_block("async.enter");
    let start = fx.new_block("async.start");
    let at = fx.offset(frame, state_off);
    let st = fx.load_imm(i32t, at, tag);
    let zero = fx.b.const_int(i32t, 0);
    let fresh = fx.b.icmp(ICmpPred::Eq, st, zero);
    let ptr = fx.ptr_t();
    let lp_at = fx.offset(frame, lp_off);
    fx.b.cond_br(fresh, init, enter);
    fx.b.at(enter);
    // The frame is inside the future.
    let lp = lp_at;
    let running = fx.b.const_int(i32t, 2);
    fx.store_imm(running, at, tag);
    fx.asy = Some(AsyncFrame { frame, cx: cxp, state_off, tag, enter, start, lp, slots: Vec::new(), suspends: Vec::new(), awaits: Vec::new(), root: body_node, own: c, own_args: l, gen_body, co, rslot });
    let ups_ty = fx.field_ty(fty, 0, 2)?;
    let ups_addr = fx.offset(frame, ups_off);
    let ups = Place { addr: ups_addr, meta: None, ty: ups_ty };
    fx.b.at(start);
    if is_fn {
        // The parameters are the future's, bound as a function binds them.
        let pnode = ast.child(n, Kind::Params).ok_or("no parameters")?;
        let pnodes: Vec<NodeId> = ast.children(pnode).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::SelfParam | Kind::Param)).collect();
        for (i, &p) in pnodes.iter().enumerate() {
            let slot = fx.field(ups, 0, i)?;
            let root = if fx.needs_drop(slot.ty) { Some(fx.owned(slot, 0)?) } else { None };
            match ast.kind(p) {
                Kind::SelfParam => {
                    fx.locals.insert((k, f, p), slot);
                    if let Some(r) = root {
                        fx.drops.locals.insert((k, f, p), r);
                    }
                }
                _ => {
                    let pat = ast.children(p).iter().copied().find(|&c| super::pat::is_pattern(ast.kind(c))).ok_or("parameter without a pattern")?;
                    fx.drops.pat_path = root.map(|r| super::drop::MovePath { root: r, path: Vec::new() });
                    fx.bind_irrefutable(pat, slot)?;
                    fx.drops.pat_path = None;
                    if let Some(r) = root
                        && fx.locals.get(&(k, f, pat)).is_some_and(|s| s.addr == slot.addr)
                    {
                        fx.drops.locals.insert((k, f, pat), r);
                        fx.drops.pending.clear();
                    }
                    fx.commit_bindings(0)?;
                }
            }
        }
    } else {
        // A block: what it captured, owned by its body.
        fx.env = Some(ups);
        // A coroutine's parameter: the first resume argument, kept in the frame.
        if co && let Some(ps) = ast.child(n, Kind::ClosureParams)
            && let Some(&p) = ast.children(ps).iter().find(|&&c| ast.kind(c) == Kind::ClosureParam)
        {
            let t = decl.abi.inputs[1];
            let slot = fx.temp(t)?;
            let arg = fx.load(rslot.unwrap())?;
            fx.store(arg, slot)?;
            let root = if fx.needs_drop(t) { Some(fx.owned(slot, 0)?) } else { None };
            let pat = ast.children(p).iter().copied().find(|&c| super::pat::is_pattern(ast.kind(c))).ok_or("parameter without a pattern")?;
            fx.drops.pat_path = root.map(|r| super::drop::MovePath { root: r, path: Vec::new() });
            fx.bind_irrefutable(pat, slot)?;
            fx.drops.pat_path = None;
            if let Some(r) = root
                && fx.locals.get(&(k, f, pat)).is_some_and(|s| s.addr == slot.addr)
            {
                fx.drops.locals.insert((k, f, pat), r);
                fx.drops.pending.clear();
            }
            fx.commit_bindings(0)?;
        }
        for (i, cap) in cx.typeck.captures.get(&c).into_iter().flatten().enumerate() {
            fx.upvars.insert((k, f, cap.local), (i, cap.by_value));
        }
        if fx.needs_drop(ups_ty) {
            fx.env_root = Some(fx.owned(ups, 0)?);
        }
    }
    let v = fx.expr(body_node)?;
    if let Pv::Place(p) = v {
        fx.move_out(body_node, p)?;
    }
    fx.ret_value(v)?;
    // A `gen` body resumed after it finished gives `None` again; one
    // resumed while it was running (after a panic) panics.
    let mut gen_cases = Vec::new();
    if co {
        let done = fx.new_block("co.done");
        let poisoned = fx.new_block("co.poisoned");
        gen_cases.push((1i64, done));
        gen_cases.push((2i64, poisoned));
        fx.b.at(done);
        fx.panic_str("coroutine resumed after completion")?;
        fx.b.at(poisoned);
        fx.panic_str("coroutine resumed after panicking")?;
    }
    if gen_body {
        let done = fx.new_block("gen.done");
        let poisoned = fx.new_block("gen.poisoned");
        gen_cases.push((1i64, done));
        gen_cases.push((2i64, poisoned));
        fx.b.at(done);
        fx.set_state(1);
        let none = fx.poll_value(None)?;
        fx.ret_operand(none, false)?;
        fx.b.at(poisoned);
        fx.panic_str("`gen fn` should just keep returning `None` after panicking")?;
    }
    // The room for the slots (as many bytes as the body made), zeroed,
    // made by the first poll; and the dispatch.
    let (cursor, awaits) = {
        let a = fx.asy.as_ref().unwrap();
        (0u64, a.awaits.clone())
    };
    let _ = cursor;
    let bad = fx.new_block("async.bad");
    fx.b.at(enter);
    let mut cases = vec![(0i64, start)];
    cases.extend(awaits);
    cases.extend(gen_cases);
    fx.b.switch(st, bad, &cases);
    fx.b.at(bad);
    fx.trap();
    let notes = std::mem::take(&mut fx.notes);
    let traps = std::mem::take(&mut fx.traps);
    let (moved, unknown) = (fx.moved_capture, fx.unknown_closure);
    fx.finish_async(dispatch, init, lp_at, (c, l), fl.size)?;
    Ok((notes, traps, moved, unknown))
}

/// Replaces `decl`'s body (or declaration) with one that traps.
pub(crate) fn trap_body(m: &mut Module, decl: &Decl) {
    let mut spec = Cx::fn_spec(m, &decl.name, &decl.abi);
    let linkage = m.global(decl.g).props.linkage;
    if linkage != Linkage::External {
        spec = spec.linkage(linkage);
    }
    let mut b = spec.begin(m);
    b.block("start");
    let void = b.module().types.void();
    let trap = b.module().declare("llvm.trap", void, &[], false);
    b.call(trap, &[]);
    b.unreachable();
    let _ = b.finish();
}

/// The functions `overflow_check` calls, which only the evaluator knows.
pub(crate) const OVERFLOW: &str = "epitome.const.overflow.";

/// The functions the pointer intrinsics call (`offset`, `offset_from`) when
/// evaluating, for the evaluator to check what they do.
pub(crate) const PTRCHECK: &str = "epitome.const.ptr.";

/// Defines a `static`: a global holding its value. A value the evaluator
/// can work out (an integer, `bool` or `char`) is the global's
/// initialiser, as is one that is plainly all zeros (`zero_init`). Any
/// other is not known until its initialiser runs: the global starts as
/// zeros, and the second result is true, for the caller to lower the
/// initialiser (`lower_static_init`) to work out (`image.rs`) or run at
/// start-up.
pub(crate) fn define_static(cx: &Cx, m: &mut Module, d: DefId, name: &str) -> R<(GlobalId, bool)> {
    let t = cx.tcx.type_of(d).ok_or("static without a type")?;
    let l = cx.layout(t)?;
    let value = cx.lcx.eval_item(d).and_then(|v| v.int());
    let init = match value {
        Some(value) if value != 0 => {
            let bytes: Vec<u8> = (0..l.size).map(|i| if i < 16 { (value as u128 >> (8 * i)) as u8 } else { 0 }).collect();
            m.const_bytes(&bytes)
        }
        // Zeros: `zeroinitializer`, which takes no room in the file.
        _ => {
            let i8t = m.types.int(8);
            let ty = m.types.array(l.size, i8t);
            m.const_zero(ty)
        }
    };
    let (k, f, ast, node) = cx.def_ast(d);
    let zero = value.is_none() && ast.children(node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x))).is_some_and(|e| zero_init(cx, k, f, ast, e));
    let mutable = ast.children(node).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "mut");
    let mut g = epitome_ir::module::Global::builder(name).init(init).align(l.align.max(1));
    if !mutable && value.is_some() {
        g = g.constant();
    }
    if !crate::session::has_attribute(ast, node, "no_mangle") {
        g = g.linkage(Linkage::Internal);
    }
    let g = g.build(m);
    // `#[thread_local]`: each thread's own copy, starting as the
    // initialiser.
    if crate::session::has_attribute(ast, node, "thread_local") {
        m.globals[g.index()].props.thread_local = Some(epitome_ir::module::ThreadLocal::GeneralDynamic);
    }
    Ok((g, value.is_none() && !zero))
}

/// Whether expression `n` (in crate `k`'s file `f`) is plainly all zeros:
/// an integer, `bool` or `char` constant of zero, a zero float literal, a
/// null pointer (`ptr::null()`), `MaybeUninit::uninit()` or `zeroed()`, or
/// an array, repeat, tuple or struct literal of those. Worked out from the
/// syntax, however large the value, where the static evaluator
/// (`image.rs`) would have to build it.
fn zero_init(cx: &Cx, k: u32, f: u32, ast: &Ast, n: NodeId) -> bool {
    let kids = ast.children(n);
    let ty = cx.typeck.types[k as usize][f as usize].get(n.0 as usize).copied().flatten().map(|t| cx.tcx.kind(t));
    match ast.kind(n) {
        Kind::Paren | Kind::AttrExpr | Kind::ConstBlock => kids.last().is_some_and(|&e| zero_init(cx, k, f, ast, e)),
        Kind::Array | Kind::Tuple => kids.iter().all(|&e| zero_init(cx, k, f, ast, e)),
        Kind::ArrayRepeat => kids.first().is_some_and(|&e| zero_init(cx, k, f, ast, e)),
        Kind::StructExpr => {
            // A struct's, not an enum variant's (whose tag may not be 0).
            let Some(TyKind::Adt(d, _)) = ty else { return false };
            if cx.tcx.adts.get(&d).is_none_or(|a| a.kind == AdtKind::Enum) {
                return false;
            }
            kids[1..].iter().all(|&fi| {
                let fk = ast.children(fi);
                ast.kind(fi) == Kind::FieldInit && fk.get(1).is_some_and(|&e| zero_init(cx, k, f, ast, e))
            })
        }
        // A call of no arguments of a function giving zeros (or bytes
        // that may be anything).
        Kind::Call if kids.len() == 2 && ast.kind(kids[1]) == Kind::Args && ast.children(kids[1]).is_empty() => {
            let callee = cx.typeck.types[k as usize][f as usize].get(kids[0].0 as usize).copied().flatten().map(|t| cx.tcx.kind(t));
            let Some(TyKind::FnDef(d, _)) = callee else { return false };
            let path = cx.r.def_path(d);
            matches!(path.as_str(), "core::ptr::null" | "core::ptr::null_mut" | "core::mem::zeroed")
                || path.starts_with("core::mem::maybe_uninit::") && matches!(cx.r.defs[d.0 as usize].name, "uninit" | "zeroed" | "uninit_array")
        }
        Kind::Literal if matches!(ty, Some(TyKind::Float(_))) => {
            // Zero if every digit is (`0.0`, `0f32`, `0e5`).
            let tok = ast.token(n).0;
            let tok = ["f16", "f32", "f64", "f128"].iter().find_map(|s| tok.strip_suffix(s)).unwrap_or(tok);
            let digits = tok.split(['e', 'E']).next().unwrap_or("");
            !digits.is_empty() && digits.chars().all(|c| matches!(c, '0' | '.' | '_'))
        }
        _ => cx.lcx.eval(k, f, n, &Default::default()).and_then(|v| v.int()) == Some(0),
    }
}

/// The address of static `g` in this thread: through
/// `llvm.threadlocal.address` for a `#[thread_local]` one.
pub(crate) fn static_address(b: &mut FunctionBuilder, g: GlobalId) -> Value {
    let addr = b.module().global_value(g);
    if b.module().global(g).props.thread_local.is_none() {
        return addr;
    }
    let ptr = b.module().types.ptr(0);
    let f = b.module().declare("llvm.threadlocal.address.p0", ptr, &[ptr], false);
    b.call(f, &[addr]).expect("`llvm.threadlocal.address` gives an address")
}

/// The function `name` (`void()`, internal) that stores the value of
/// static `d`'s initialiser in its global `g`, for `llvm.global_ctors` to
/// run before `main`. A static's initialiser is a constant expression: it
/// has no effects to run in another order, and in a `no_std` program
/// nothing reads the static before `main`.
pub(crate) fn lower_static_init(cx: &Cx, m: &mut Module, d: DefId, g: GlobalId, name: &str) -> R<GlobalId> {
    let (k, f, ast, node) = cx.def_ast(d);
    let t = cx.tcx.type_of(d).ok_or("static without a type")?;
    let init = ast.children(node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x))).ok_or("static without a value")?;
    lower_value_init(cx, m, (k, f, init), (Vec::new(), Vec::new()), t, g, name)
}

/// The function `name` storing the value of the expression `init` (in
/// crate `k`'s file `f`), of type `t`, in global `g`.
pub(crate) fn lower_value_init(
    cx: &Cx,
    m: &mut Module,
    (k, f, init): (u32, u32, NodeId),
    (params, args): (Vec<ParamId>, Vec<Ty>),
    t: Ty,
    g: GlobalId,
    name: &str,
) -> R<GlobalId> {
    let ast = &cx.crates[k as usize].files[f as usize].ast;
    let b = IrFunction::builder(name).linkage(Linkage::Internal).begin(m);
    let body = Body {
        k,
        f,
        ast,
        types: &cx.typeck.types[k as usize][f as usize],
        tables: &cx.typeck.tables[k as usize][f as usize],
        params,
        args,
    };
    let unit = cx.tcx.unit();
    let mut fx = Fx::new(cx, b, body, unit, name);
    let first = fx.b.current_block().expect("the body block");
    // The value is built in the static itself, not on the stack, where a
    // large one would not fit.
    let addr = static_address(&mut fx.b, g);
    let dst = Place { addr, meta: None, ty: t };
    fx.dest = Some((init, dst));
    let o = fx.operand(init);
    fx.dest = None;
    let o = o?;
    if !fx.terminated() {
        fx.store(Operand { ty: t, v: o.v }, dst)?;
        fx.b.ret_void();
    }
    fx.close_open_blocks();
    let entry = fx.entry;
    fx.b.at(entry);
    fx.b.br(first);
    fx.b.finish()
}

impl<'c, 'a, 's, 'm> Fx<'c, 'a, 's, 'm> {
    /// A body to lower into the function `b` begins (called `name`,
    /// returning `ret_ty`): its entry block for stack slots, and the block
    /// its code starts in, which is current.
    fn new(cx: &'c Cx<'a, 's>, b: FunctionBuilder<'m>, body: Body<'a, 's>, ret_ty: Ty, name: &str) -> Self {
        let mut fx = Fx {
            cx,
            b,
            solver: cx.solver(),
            body,
            entry: BlockId(0),
            locals: FastMap::default(),
            upvars: FastMap::default(),
            env: None,
            ret: Ret::Void,
            ret_ty,
            loops: Vec::new(),
            notes: Vec::new(),
            fname: name.to_string(),
            strings: 0,
            blocks: 0,
            traps: Vec::new(),
            borrowing: false,
            tries: Vec::new(),
            drops: Default::default(),
            env_root: None,
            moved_capture: false,
            unknown_closure: false,
            caller: None,
            site: None,
            dest: None,
            const_depth: 0,
            pads: FastMap::default(),
            pad_queue: Vec::new(),
            in_pad: false,
            nounwind: false,
            terms: [None; 2],
            terms_done: [false; 2],
            in_term: false,
            catch_pad: None,
            has_handler: false,
            asy: None,
            co_yielding: false,
        };
        fx.entry = fx.b.block("start");
        let first = fx.b.new_block("body");
        fx.b.at(first);
        // The function's scope: its parameters.
        fx.push_scope(true);
        fx
    }

    /// A body for a function with no source (drop glue).
    pub fn for_glue(cx: &'c Cx<'a, 's>, b: FunctionBuilder<'m>, name: &str) -> Self {
        let body = Body {
            k: 0,
            f: 0,
            ast: &cx.crates[0].files[0].ast,
            types: &cx.typeck.types[0][0],
            tables: &cx.typeck.tables[0][0],
            params: Vec::new(),
            args: Vec::new(),
        };
        Fx::new(cx, b, body, cx.tcx.mk(TyKind::Tuple(cx.tcx.list(Vec::new()))), name)
    }

    /// The block stack slots go in.
    pub fn entry(&self) -> BlockId {
        self.entry
    }

    /// Where among its captures this closure holds local `key`, and
    /// whether by value.
    pub fn upvar(&self, key: (u32, u32, NodeId)) -> Option<(usize, bool)> {
        self.upvars.get(&key).copied()
    }

    /// Finishes the function: the drops left for the end, an end to every
    /// block, and the entry block (its stack slots) going on to `first`.
    pub fn finish(mut self, first: BlockId) -> R<()> {
        self.finish_cleanups()?;
        self.close_open_blocks();
        let entry = self.entry;
        self.b.at(entry);
        self.b.br(first);
        self.b.finish()?;
        Ok(())
    }

    /// As `finish`, for an `async` body: after what is left open is closed,
    /// the values that the way back in (to where an `.await` resumes) lets
    /// control skip the definition of are kept in the frame.
    pub fn finish_async(mut self, first: BlockId, init: BlockId, lp_at: Value, key: (crate::ty::ClosureId, crate::ty::List), _future_size: u64) -> R<()> {
        self.finish_cleanups()?;
        self.close_open_blocks();
        let entry = self.entry;
        self.b.at(entry);
        self.b.br(first);
        self.demote_live_values()?;
        let (enter, start, lp, tag_needed, slots, suspends) = {
            let a = self.asy.as_mut().ok_or("not an async body")?;
            let states = 3 + a.awaits.len() as u64;
            let tag = if states <= 255 { 1 } else if states <= 65535 { 2 } else { 4 };
            (a.enter, a.start, a.lp, tag, std::mem::take(&mut a.slots), a.suspends.clone())
        };
        // What is live across a suspension is kept in the frame; the rest stays in the stack.
        let ptr_bytes = self.cx.lcx.target.ptr_size;
        let plan = {
            let (m, f) = self.b.parts();
            super::frame::allocate(m, f, &slots, &suspends, enter, start, lp, ptr_bytes)?
        };
        // (Closed as unreachable, being empty, until now.)
        self.b.function_mut().blocks[init.index()].insts.pop();
        self.b.at(init);
        // (More than the future was laid out with: the next pass lays it out with this.)
        let (have, have_align, have_tag) = self.cx.lcx.frame_shape(key.0, key.1);
        if plan.size > have || plan.align > have_align || tag_needed > have_tag {
            let mut need = self.cx.lcx.frame_need.lock().unwrap();
            let e = need.entry(key).or_insert(0);
            *e = crate::layout::merge_shape(*e, crate::layout::pack_shape(plan.size, plan.align, tag_needed));
        }
        if have > 0 {
            self.memset(lp_at, 0, have);
        }
        let enter = self.asy.as_ref().unwrap().enter;
        self.b.br(enter);
        self.b.finish()?;
        Ok(())
    }

    /// Resuming at an `.await` enters the body in the middle, so a value
    /// defined before it does not dominate its uses after it. Each such
    /// value is stored in a slot of the frame where it is defined and
    /// loaded where it is used.
    fn demote_live_values(&mut self) -> R<()> {
        use epitome_ir::module::{InstId, LocalDef, LocalId};
        use std::collections::BTreeMap;
        // (a use: the instruction, and for a phi the block the value comes from)
        let mut bad: BTreeMap<u32, Vec<(InstId, Option<BlockId>)>> = BTreeMap::new();
        {
            let f = self.b.function();
            let dom = epitome_opt::cfg::DomTree::new(f);
            let at = f.inst_blocks();
            let check = |x: LocalId, user_block: BlockId| -> bool {
                let LocalDef::Inst(d) = f.locals[x.index()].def else { return false };
                let Some(Some(db)) = at.get(d.index()).copied() else { return false };
                db != user_block && !dom.dominates(db, user_block)
            };
            for &b in &f.layout {
                if !dom.is_reachable(b) {
                    continue;
                }
                for &u in &f.blocks[b.index()].insts {
                    match &f.insts[u.index()].op {
                        Op::Phi { incoming, .. } => {
                            for (v, p) in incoming {
                                if let Value::Local(x) = v
                                    && check(*x, *p)
                                {
                                    bad.entry(x.0).or_default().push((u, Some(*p)));
                                }
                            }
                        }
                        op => op.for_each_value(|v| {
                            if let Value::Local(x) = v
                                && check(*x, b)
                            {
                                bad.entry(x.0).or_default().push((u, None));
                            }
                        }),
                    }
                }
            }
        }
        if bad.is_empty() {
            return Ok(());
        }
        // A slot for each, made in the entry block (before its branch).
        let entry = self.entry;
        let entry_branch = self.b.function_mut().blocks[entry.index()].insts.pop().ok_or("entry without a branch")?;
        let mut slots: Vec<(LocalId, Value, TypeId)> = Vec::new();
        for &x in bad.keys() {
            let x = LocalId(x);
            let ty = self.b.function().locals[x.index()].ty;
            let size = match self.b.module().types.get(ty) {
                epitome_ir::types::Type::Int(bits) => (*bits as u64).div_ceil(8).max(1),
                epitome_ir::types::Type::Ptr(_) | epitome_ir::types::Type::Double => 8,
                epitome_ir::types::Type::Float => 4,
                epitome_ir::types::Type::Half => 2,
                other => return Err(format!("a value of type {other:?} lives across an `.await`")),
            };
            let addr = self.frame_slot(size, size.next_power_of_two().min(16), false)?;
            slots.push((x, addr, ty));
        }
        self.b.function_mut().blocks[entry.index()].insts.push(entry_branch);
        let f = self.b.function_mut();
        for (x, slot, ty) in slots {
            let LocalDef::Inst(d) = f.locals[x.index()].def else { continue };
            let blocks = f.inst_blocks();
            let Some(Some(db)) = blocks.get(d.index()).copied() else { continue };
            // After its definition (after the phis, for one).
            let store = f.add_inst(Op::Store { volatile: false, atomic: None, value: Value::Local(x), ptr: slot, align: None }, None);
            let list = &f.blocks[db.index()].insts;
            let mut at = list.iter().position(|&i| i == d).unwrap() + 1;
            if f.insts[d.index()].op.is_phi() {
                at = list.iter().position(|&i| !f.insts[i.index()].op.is_phi()).unwrap_or(list.len());
            }
            f.blocks[db.index()].insts.insert(at, store);
            for &(u, phi_from) in &bad[&x.0] {
                let load = f.add_inst(Op::Load { volatile: false, atomic: None, ptr: slot, align: None }, Some((None, ty)));
                let nv = f.result(load);
                let (blk, before) = match phi_from {
                    // (A phi's value is wanted at the end of the block it comes from.)
                    Some(p) => (p, f.terminator(p)),
                    None => (blocks[u.index()].unwrap(), Some(u)),
                };
                let list = &mut f.blocks[blk.index()].insts;
                let at = before.and_then(|b| list.iter().position(|&i| i == b)).unwrap_or(list.len());
                list.insert(at, load);
                match (&mut f.insts[u.index()].op, phi_from) {
                    (Op::Phi { incoming, .. }, Some(p)) => {
                        for (v, from) in incoming.iter_mut() {
                            if *from == p && *v == Value::Local(x) {
                                *v = nv;
                            }
                        }
                    }
                    (op, _) => op.for_each_value_mut(|v| {
                        if *v == Value::Local(x) {
                            *v = nv;
                        }
                    }),
                }
            }
        }
        Ok(())
    }

    // ---- types and layouts ----

    /// `t` at this instance's arguments.
    pub fn sub(&mut self, t: Ty) -> Ty {
        crate::mono::sub(self.cx.tcx, &self.cx.typeck.hidden, &mut self.solver, t, &self.body.params, &self.body.args)
    }

    pub fn sub_list(&mut self, l: List) -> Vec<Ty> {
        self.cx.tcx.tys(l).into_iter().map(|t| self.sub(t)).collect()
    }

    /// The type of node `n`, at this instance.
    pub fn ty(&mut self, n: NodeId) -> R<Ty> {
        let t = self.body.types.get(n.0 as usize).copied().flatten().ok_or_else(|| format!("no type for `{}`", self.text(n)))?;
        let t = self.sub(t);
        if crate::mono::has_param_or_infer(self.cx.tcx, t) || self.cx.tcx.has_error(t) {
            return Err(format!("type not concrete: `{}`: {}", self.text(n), self.cx.tcx.display(self.cx.r, t)));
        }
        Ok(t)
    }

    pub fn layout(&self, t: Ty) -> R<Arc<Layout>> {
        self.cx.layout(t)
    }

    pub fn repr(&mut self, t: Ty) -> R<Repr> {
        self.cx.repr(self.b.module(), t)
    }

    pub fn text(&self, n: NodeId) -> String {
        let mut t = self.body.ast.text(n).replace('\n', " ");
        if t.len() > 70 {
            let cut = (0..=70).rev().find(|&i| t.is_char_boundary(i)).unwrap_or(0);
            t.truncate(cut);
            t.push_str("...");
        }
        t
    }

    pub fn kids(&self, n: NodeId) -> Vec<NodeId> {
        self.body.ast.children(n).iter().copied().filter(|&c| !matches!(self.body.ast.kind(c), Kind::Attribute | Kind::DocComment)).collect()
    }

    pub fn res(&self, n: NodeId) -> Option<&'a Res> {
        self.cx.r.res_of(self.body.k as usize, self.body.f as usize, n)
    }

    pub fn unit(&self) -> Operand {
        Operand { ty: self.cx.tcx.unit(), v: Val::Zst }
    }

    fn note(&mut self, n: NodeId) {
        let Some(bb) = self.b.current_block() else { return };
        let at = self.b.function().blocks[bb.index()].insts.len();
        let t = self.body.ast.token(n);
        let line = self.cx.crates[self.body.k as usize]
            .files
            .get(self.body.f as usize)
            .filter(|file| self.body.ast.is_original(n) && (file.source.contains(t.0) || file.source.text.contains(t.0)))
            .map(|file| {
                let off = t.0.as_ptr() as usize - file.source.text.as_ptr() as usize;
                file.source.lines_before(off.min(file.source.text.len())).max(1)
            });
        let text = self.text(n);
        let note = match line {
            Some(l) => format!("{l}: {text}"),
            None => text,
        };
        self.notes.push((bb, at, note));
    }

    // ---- IR helpers ----

    pub fn i8t(&mut self) -> TypeId {
        self.b.module().types.int(8)
    }

    pub fn isize_t(&mut self) -> TypeId {
        let bits = self.cx.lcx.ptr_bits();
        self.b.module().types.int(bits)
    }

    pub fn ptr_t(&mut self) -> TypeId {
        self.b.module().types.ptr(0)
    }

    pub fn usize_const(&mut self, v: u64) -> Value {
        let t = self.isize_t();
        self.b.const_int(t, v as i64)
    }

    /// An integer constant of type `t` (any width).
    pub fn int_const(&mut self, t: TypeId, v: u128) -> Value {
        let bits = match self.b.module().types.get(t) {
            epitome_ir::types::Type::Int(b) => *b,
            _ => 64,
        };
        if bits <= 64 {
            return self.b.const_int(t, v as u64 as i64);
        }
        let ap = epitome_ir::apint::ApInt::parse_decimal(bits, &v.to_string()).expect("a decimal integer");
        let c = epitome_ir::module::Constant { ty: t, kind: epitome_ir::module::ConstKind::Int(ap) };
        epitome_ir::module::Value::Const(self.b.module().consts.intern(c))
    }

    /// A float literal of type `f`: through `f64` for the narrower types,
    /// and rounded exactly for `f128`, which holds more digits.
    pub fn float_const(&mut self, tok: &str, f: FloatTy) -> R<Value> {
        let ft = match f {
            FloatTy::F16 => self.b.module().types.half(),
            FloatTy::F32 => self.b.module().types.float(),
            FloatTy::F64 => self.b.module().types.double(),
            FloatTy::F128 => {
                let body = ["f16", "f32", "f64", "f128"].iter().fold(tok, |t, s| t.strip_suffix(s).unwrap_or(t));
                let bits = super::quad::decimal_to_quad(body).ok_or_else(|| format!("bad float literal {tok}"))?;
                let ty = self.b.module().types.intern(epitome_ir::types::Type::Fp128);
                let c = epitome_ir::module::Constant { ty, kind: epitome_ir::module::ConstKind::Float(bits) };
                return Ok(Value::Const(self.b.module().consts.intern(c)));
            }
        };
        let x = parse_float(tok).ok_or_else(|| format!("bad float literal {tok}"))?;
        Ok(self.b.const_float(ft, x))
    }

    /// A stack slot for a value of type `t`, in the entry block.
    pub fn temp(&mut self, t: Ty) -> R<Place> {
        let l = self.layout(t)?;
        if !l.is_sized() {
            return Err(format!("a local of unsized type {}", self.cx.tcx.display(self.cx.r, t)));
        }
        let here = self.b.current_block();
        let i8t = self.i8t();
        // In an `async` body: a slot of the frame, which lasts while it waits.
        if self.asy.as_ref().is_some_and(|a| !matches!(self.cx.tcx.kind(t), TyKind::AsyncBlock(c2, _, l2) | TyKind::GenBlock(c2, _, l2, _) | TyKind::Coroutine(c2, _, l2) if c2 == a.own && l2 == a.own_args)) {
            let addr = self.frame_slot(l.size.max(1), l.align.max(1), false)?;
            return Ok(Place { addr, meta: None, ty: t });
        }
        let arr = self.b.module().types.array(l.size.max(1), i8t);
        self.b.at(self.entry);
        let ptr = self.ptr_t();
        let addr = self
            .b
            .push(Op::Alloca { inalloca: false, ty: arr, count: None, align: Align::new(l.align.max(1)), addrspace: None }, Some(ptr))
            .unwrap();
        if let Some(h) = here {
            self.b.at(h);
        }
        Ok(Place { addr, meta: None, ty: t })
    }

    /// A slot for `size` bytes aligned to `align` in an `async` body: made
    /// as a stack slot in the entry block, and put in the frame by
    /// `finish_async` if it must live across a suspension. `flag`: a drop
    /// flag (a byte).
    pub fn frame_slot(&mut self, size: u64, align: u64, flag: bool) -> R<Value> {
        let here = self.b.current_block();
        let i8t = self.i8t();
        if self.asy.is_none() {
            return Err("a frame slot outside an `async` body".into());
        }
        let arr = self.b.module().types.array(size.max(1), i8t);
        self.b.at(self.entry);
        let ptr = self.ptr_t();
        let addr = self
            .b
            .push(Op::Alloca { inalloca: false, ty: arr, count: None, align: Align::new(align.max(1)), addrspace: None }, Some(ptr))
            .unwrap();
        if let Some(h) = here {
            self.b.at(h);
        }
        self.asy.as_mut().unwrap().slots.push(super::frame::Slot { addr, size: size.max(1), align: align.max(1), flag });
        Ok(addr)
    }

    /// `addr + off` bytes.
    pub fn offset(&mut self, addr: Value, off: u64) -> Value {
        if off == 0 {
            return addr;
        }
        let i8t = self.i8t();
        let o = self.usize_const(off);
        self.b.gep(i8t, addr, &[o])
    }

    pub fn load_imm(&mut self, t: TypeId, addr: Value, align: u64) -> Value {
        self.b.build_load(t, addr).align(align.max(1)).build()
    }

    pub fn store_imm(&mut self, v: Value, addr: Value, align: u64) {
        self.b.build_store(v, addr).align(align.max(1)).build()
    }

    pub fn memset(&mut self, dst: Value, byte: u8, size: u64) {
        if size == 0 {
            return;
        }
        let ptr = self.ptr_t();
        let i8t = self.i8t();
        let i64t = self.b.module().types.int(64);
        let i1 = self.b.module().types.int(1);
        let void = self.b.module().types.void();
        let f = self.b.module().declare("llvm.memset.p0.i64", void, &[ptr, i8t, i64t, i1], false);
        let v = self.b.const_int(i8t, byte as i64);
        let n = self.b.const_int(i64t, size as i64);
        let no = self.b.const_int(i1, 0);
        self.b.call(f, &[dst, v, n, no]);
    }

    pub fn memcpy(&mut self, dst: Value, src: Value, size: u64) {
        if size == 0 || dst == src {
            return;
        }
        let ptr = self.ptr_t();
        let i64t = self.b.module().types.int(64);
        let i1 = self.b.module().types.int(1);
        let void = self.b.module().types.void();
        let f = self.b.module().declare("llvm.memcpy.p0.p0.i64", void, &[ptr, ptr, i64t, i1], false);
        let n = self.b.const_int(i64t, size as i64);
        let no = self.b.const_int(i1, 0);
        self.b.call(f, &[dst, src, n, no]);
    }

    /// Whether the current block already ends in a terminator.
    pub fn terminated(&self) -> bool {
        let Some(bb) = self.b.current_block() else { return true };
        let f = self.b.function();
        f.blocks[bb.index()].insts.last().is_some_and(|i| f.insts[i.index()].op.is_terminator())
    }

    pub fn goto(&mut self, bb: BlockId) {
        if !self.terminated() {
            self.b.br(bb);
        }
    }

    /// A new block, named `name` and a number.
    pub fn new_block(&mut self, name: &str) -> BlockId {
        self.blocks += 1;
        let n = format!("{name}.{}", self.blocks);
        self.b.new_block(&n)
    }

    /// After a jump away: later code goes in a block nothing reaches.
    pub fn dead(&mut self) {
        let bb = self.new_block("dead");
        self.b.at(bb);
    }

    fn close_open_blocks(&mut self) {
        let layout = self.b.function().layout.clone();
        for bb in layout {
            if bb == self.entry {
                continue;
            }
            self.b.at(bb);
            if !self.terminated() {
                self.b.unreachable();
            }
        }
    }

    /// Panics with the `&'static str` `msg` (`core::panicking::panic`); traps if there is none.
    pub fn panic_str(&mut self, msg: &str) -> R<()> {
        let tcx = self.cx.tcx;
        let r = self.cx.r;
        let f = (0..r.defs.len() as u32).map(DefId).find(|&d| r.defs[d.0 as usize].kind == DefKind::Fn && r.def_path(d) == "core::panicking::panic");
        match f {
            Some(d) if !self.cx.immediate_abort => {
                let t = tcx.mk(TyKind::Ref(Mutbl::Not, tcx.mk(TyKind::Str)));
                let init = self.b.module().const_bytes(msg.as_bytes());
                let name = format!("{}.panic.{}", self.fname, self.strings);
                self.strings += 1;
                let g = epitome_ir::module::Global::builder(&name).init(init).constant().linkage(Linkage::Private).align(1).build(self.b.module());
                let addr = self.b.module().global_value(g);
                let l = self.usize_const(msg.len() as u64);
                let s = self.fat(t, addr, l)?;
                self.call_def(d, Vec::new(), vec![s], None)?;
                if !self.terminated() {
                    self.b.unreachable();
                    self.dead();
                }
            }
            _ => self.trap(),
        }
        Ok(())
    }

    /// `llvm.trap`, then nothing more in this block.
    pub fn trap(&mut self) {
        let void = self.b.module().types.void();
        let trap = self.b.module().declare("llvm.trap", void, &[], false);
        self.b.call(trap, &[]);
        self.b.unreachable();
        self.dead();
    }

    /// Something not supported yet, used where only a panic would reach
    /// it (formatting a message, `dyn Debug`): it traps when reached, and
    /// the rest of the function is lowered. `--lower-stats` lists these.
    pub fn trap_here(&mut self, t: Ty, what: &str) -> Operand {
        if !self.traps.iter().any(|x| x == what) {
            self.traps.push(what.to_string());
        }
        self.trap();
        Operand { ty: t, v: Val::Zst }
    }

    /// Panics unless `ok` (an `i1`) holds, through `core`'s lang item
    /// `lang` (`panic_bounds_check`, `panic_const_div_by_zero`, ...) called
    /// with `args`; traps if there is none.
    pub fn check(&mut self, ok: Value, lang: &str, args: Vec<Operand>) -> R<()> {
        let good = self.new_block("ok");
        let bad = self.new_block("panic");
        self.b.cond_br(ok, good, bad);
        self.b.at(bad);
        match self.lang_fn(lang).filter(|_| !self.cx.immediate_abort) {
            Some(d) => {
                self.call_def(d, Vec::new(), args, None)?;
                if !self.terminated() {
                    self.b.unreachable();
                    self.dead();
                }
            }
            None => self.trap(),
        }
        self.b.at(good);
        Ok(())
    }

    /// While evaluating constants: has the evaluator (`image.rs`) check
    /// that the arithmetic about to be done does not overflow.
    pub(super) fn overflow_check(&mut self, kind: &str, signed: bool, x: Value, y: Value) {
        if !self.cx.const_eval || !self.cx.checked.contains(&self.body.k) {
            return;
        }
        let (tx, ty) = (self.b.type_of(x), self.b.type_of(y));
        let void = self.b.module().types.void();
        let width = |b: &mut FunctionBuilder, t: TypeId| match b.module().types.get(t) {
            epitome_ir::types::Type::Int(n) => *n,
            _ => 64,
        };
        let (wx, wy) = (width(&mut self.b, tx), width(&mut self.b, ty));
        let name = format!("{OVERFLOW}{}{kind}.i{wx}.i{wy}", if signed { 's' } else { 'u' });
        let f = self.b.module().declare(&name, void, &[tx, ty], false);
        self.b.call(f, &[x, y]);
    }

    /// `core`'s lang item function `lang`. The `panic_const_*` ones are
    /// named by `#[lang = stringify!(..)]`, which is not a literal, so
    /// they are found by name in `core::panicking::panic_const`.
    fn lang_fn(&self, lang: &str) -> Option<DefId> {
        let tcx = self.cx.tcx;
        if let Some(&d) = tcx.lang.get(lang) {
            return Some(d);
        }
        let r = self.cx.r;
        (0..r.defs.len() as u32)
            .map(DefId)
            .find(|&d| r.defs[d.0 as usize].name == lang && r.defs[d.0 as usize].kind == DefKind::Fn && r.def_path(d).starts_with("core::panicking::panic_const::"))
    }

    /// An `i8` `bool` as an `i1`.
    pub fn truthy(&mut self, v: Value) -> Value {
        let t = self.b.type_of(v);
        let zero = self.b.const_int(t, 0);
        self.b.icmp(ICmpPred::Ne, v, zero)
    }

    /// An `i1` as an `i8` `bool`.
    pub fn bool_of(&mut self, c: Value) -> Value {
        let i8t = self.i8t();
        self.b.zext(c, i8t)
    }

    // ---- values and places ----

    pub fn load(&mut self, p: Place) -> R<Operand> {
        let v = match self.repr(p.ty)? {
            Repr::Zst => Val::Zst,
            Repr::Imm(t) => {
                let a = self.layout(p.ty)?.align;
                Val::Imm(self.load_imm(t, p.addr, a))
            }
            Repr::Mem => Val::Mem(p.addr),
        };
        Ok(Operand { ty: p.ty, v })
    }

    pub fn store(&mut self, o: Operand, dst: Place) -> R<()> {
        match o.v {
            Val::Zst => {}
            Val::Imm(v) => {
                let a = self.layout(dst.ty)?.align;
                self.store_imm(v, dst.addr, a);
            }
            Val::Mem(src) => {
                let size = self.layout(o.ty)?.size;
                self.memcpy(dst.addr, src, size);
            }
        }
        Ok(())
    }

    pub fn operand_of(&mut self, pv: Pv) -> R<Operand> {
        match pv {
            Pv::Val(o) => Ok(o),
            Pv::Place(p) => self.load(p),
        }
    }

    pub fn place_of(&mut self, pv: Pv) -> R<Place> {
        match pv {
            Pv::Place(p) => Ok(p),
            Pv::Val(o) => {
                if let Val::Mem(a) = o.v {
                    // A value in memory already has a place, which nothing
                    // else uses.
                    return Ok(Place { addr: a, meta: None, ty: o.ty });
                }
                let p = self.temp(o.ty)?;
                self.store(o, p)?;
                Ok(p)
            }
        }
    }

    /// An operand's value as an SSA value (it must be a scalar).
    pub fn imm(&mut self, o: Operand) -> R<Value> {
        match o.v {
            Val::Imm(v) => Ok(v),
            Val::Mem(a) => match self.repr(o.ty)? {
                Repr::Imm(t) => {
                    let al = self.layout(o.ty)?.align;
                    Ok(self.load_imm(t, a, al))
                }
                _ => {
                    if std::env::var_os("EPITOME_LOWER_BT").is_some() {
                        eprintln!("{}", std::backtrace::Backtrace::force_capture());
                    }
                    Err(format!("a scalar was wanted, not {}", self.cx.tcx.display(self.cx.r, o.ty)))
                }
            },
            // After a trap or a call that does not return: the code is
            // dead, and any value will do.
            Val::Zst => match self.repr(o.ty)? {
                Repr::Imm(t) => Ok(self.b.module().undef(t)),
                _ => Err("a scalar was wanted, not a zero-sized value".into()),
            },
        }
    }

    /// The address an operand of a type held in memory is at (spilling a
    /// scalar).
    pub fn mem(&mut self, o: Operand) -> R<Value> {
        match o.v {
            Val::Mem(a) => Ok(a),
            _ => Ok(self.place_of(Pv::Val(o))?.addr),
        }
    }

    /// The pointee of a reference, raw pointer or `Box` type.
    pub fn pointee(&self, t: Ty) -> Option<Ty> {
        let tcx = self.cx.tcx;
        match tcx.kind(t) {
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) => Some(x),
            TyKind::Adt(d, l) if tcx.lang.get("owned_box") == Some(&d) => tcx.tys(l).first().copied(),
            _ => None,
        }
    }

    /// What a pointer-like type that unsizes (`CoerceUnsized`) points at:
    /// `pointee`, and the first argument of `Rc`, `Arc`, `NonNull`, `Weak`.
    pub fn unsize_pointee(&self, t: Ty) -> Option<Ty> {
        if let Some(p) = self.pointee(t) {
            return Some(p);
        }
        let tcx = self.cx.tcx;
        let TyKind::Adt(d, l) = tcx.kind(t) else { return None };
        let tr = *tcx.lang.get("coerce_unsized")?;
        let ti = self.cx.lcx.index.trait_impls.get(&tr)?;
        ti.all.iter().any(|&i| matches!(tcx.kind(tcx.impls[i].self_ty), TyKind::Adt(e, _) if e == d)).then(|| tcx.tys(l).first().copied()).flatten()
    }

    /// Whether `d` unsizes the pointer it holds: an impl of it asks its
    /// argument to be `CoerceUnsized` (`Cell<T>`).
    fn wraps_pointer(&self, d: DefId) -> bool {
        let tcx = self.cx.tcx;
        let Some(&tr) = tcx.lang.get("coerce_unsized") else { return false };
        let Some(ti) = self.cx.lcx.index.trait_impls.get(&tr) else { return false };
        ti.all.iter().any(|&i| {
            let imp = &tcx.impls[i];
            matches!(tcx.kind(imp.self_ty), TyKind::Adt(e, _) if e == d)
                && tcx.predicates[imp.def.0 as usize].iter().any(|p| matches!(p, crate::ty::Pred::Trait(_, b) if b.def == tr))
        })
    }

    /// Whether a pointer to `t` carries metadata (a length or vtable).
    pub fn is_unsized(&self, t: Ty) -> R<bool> {
        let tcx = self.cx.tcx;
        Ok(match tcx.kind(t) {
            TyKind::Slice(_) | TyKind::Str | TyKind::Dyn(_) => true,
            TyKind::Adt(..) | TyKind::Tuple(_) => !self.layout(t)?.is_sized(),
            _ => false,
        })
    }

    /// `*o`: the place a pointer points at.
    pub fn deref(&mut self, o: Operand) -> R<Place> {
        let target = self.pointee(o.ty).ok_or_else(|| format!("dereference of {}", self.cx.tcx.display(self.cx.r, o.ty)))?;
        if self.cx.tcx.kind(o.ty) != TyKind::Ref(Mutbl::Not, target)
            && self.cx.tcx.kind(o.ty) != TyKind::Ref(Mutbl::Mut, target)
            && !matches!(self.cx.tcx.kind(o.ty), TyKind::Ptr(..))
        {
            // `Box<T>`: the pointer in its first field, a `Unique<T>`, in
            // its `NonNull<T>`, in its pattern type over `*const T`.
            let mut p = self.place_of(Pv::Val(o))?;
            for _ in 0..4 {
                match self.cx.tcx.kind(p.ty) {
                    TyKind::Ptr(..) => break,
                    TyKind::Pat(x, ..) => p = Place { ty: x, ..p },
                    _ => p = self.field(p, 0, 0)?,
                }
            }
            if !matches!(self.cx.tcx.kind(p.ty), TyKind::Ptr(..)) {
                return Err("a `Box` without its pointer".into());
            }
            let ptr = self.load(p)?;
            return self.deref(ptr);
        }
        if self.is_unsized(target)? {
            let a = self.mem(o)?;
            let ptr = self.ptr_t();
            let isz = self.isize_t();
            let ps = self.cx.lcx.target.ptr_size;
            let addr = self.load_imm(ptr, a, ps);
            let ma = self.offset(a, ps);
            let tail = self.struct_tail(target);
            let meta = if matches!(self.cx.tcx.kind(tail), TyKind::Dyn(_)) { self.load_imm(ptr, ma, ps) } else { self.load_imm(isz, ma, ps) };
            return Ok(Place { addr, meta: Some(meta), ty: target });
        }
        let addr = self.imm(o)?;
        // A `bool` behind a raw pointer, at compile time, must be 0 or 1.
        if self.cx.const_eval && matches!(self.cx.tcx.kind(o.ty), TyKind::Ptr(..)) && matches!(self.cx.tcx.kind(target), TyKind::Bool) && let Ok(loc) = self.caller_location() {
            let ptr = self.ptr_t();
            let lt = self.b.type_of(loc);
            let void = self.b.module().types.void();
            let f = self.b.module().declare(&format!("{PTRCHECK}bool"), void, &[ptr, lt], false);
            self.b.call(f, &[addr, loc]);
        }
        Ok(Place { addr, meta: None, ty: target })
    }

    /// The type at the end of `t`: the last field of a struct or tuple, as far as there is one.
    pub fn struct_tail(&mut self, t: Ty) -> Ty {
        let tcx = self.cx.tcx;
        let mut t = t;
        for _ in 0..16 {
            let n = match tcx.kind(t) {
                TyKind::Adt(d, _) if tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Struct) => tcx.adts[&d].variants.first().map_or(0, |v| v.fields.len()),
                TyKind::Tuple(l) => tcx.tys(l).len(),
                _ => return t,
            };
            let Some(last) = n.checked_sub(1) else { return t };
            match self.field_ty(t, 0, last) {
                Ok(f) => t = f,
                Err(_) => return t,
            }
        }
        t
    }

    /// `&p` (or `&raw p`) as a value of pointer type `pt`.
    pub fn addr_of(&mut self, p: Place, pt: Ty) -> R<Operand> {
        match p.meta {
            None => Ok(Operand { ty: pt, v: Val::Imm(p.addr) }),
            Some(meta) => {
                let pair = self.temp(pt)?;
                let ps = self.cx.lcx.target.ptr_size;
                self.store_imm(p.addr, pair.addr, ps);
                let ma = self.offset(pair.addr, ps);
                self.store_imm(meta, ma, ps);
                Ok(Operand { ty: pt, v: Val::Mem(pair.addr) })
            }
        }
    }

    /// A fat pointer of type `pt` made from an address and metadata.
    pub fn fat(&mut self, pt: Ty, addr: Value, meta: Value) -> R<Operand> {
        let target = self.unsize_pointee(pt).ok_or("not a pointer")?;
        self.addr_of(Place { addr, meta: Some(meta), ty: target }, pt)
    }

    /// The type of field `i` of variant `v` of `t`.
    pub fn field_ty(&mut self, t: Ty, v: u32, i: usize) -> R<Ty> {
        let tcx = self.cx.tcx;
        match tcx.kind(t) {
            TyKind::Adt(d, l) => {
                let adt = tcx.adts.get(&d).ok_or("not an ADT")?;
                let f = adt.variants.get(v as usize).and_then(|x| x.fields.get(i)).ok_or("no such field")?;
                let ft = crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
                let ft = crate::mono::reveal(tcx, &self.cx.typeck.hidden, ft);
                Ok(self.solver.normalize(ft))
            }
            TyKind::Tuple(l) => tcx.tys(l).get(i).copied().ok_or_else(|| "no such tuple field".into()),
            TyKind::Array(e, _) | TyKind::Slice(e) => Ok(e),
            TyKind::Pat(x, ..) if i == 0 => Ok(x),
            TyKind::Closure(c, _, l) => {
                let tys = self.cx.lcx.upvar_tys(c, l).ok_or("closure captures not known")?;
                tys.get(i).copied().ok_or_else(|| "no such capture".into())
            }
            TyKind::AsyncBlock(c, _, l) | TyKind::GenBlock(c, _, l, _) | TyKind::Coroutine(c, _, l) => {
                let (upvars, _) = self.cx.lcx.async_parts(c, l).ok_or("async captures not known")?;
                Ok(match i {
                    0 => tcx.mk(TyKind::Uint(crate::ty::UintTy::U32)),
                    1 => tcx.mk(TyKind::Ptr(crate::ty::Mutbl::Mut, tcx.mk(TyKind::Uint(crate::ty::UintTy::U8)))),
                    _ => tcx.mk(TyKind::Tuple(tcx.list(upvars))),
                })
            }
            _ => Err(format!("field of {}", tcx.display(self.cx.r, t))),
        }
    }

    /// Field `i` of variant `v` (0 for a struct) of the value at `p`.
    pub fn field(&mut self, p: Place, v: u32, i: usize) -> R<Place> {
        let l = self.layout(p.ty)?;
        let ft = self.field_ty(p.ty, v, i)?;
        let off = match &l.variants {
            crate::layout::Variants::Multiple { variants, .. } => variants.get(v as usize).map(|x| x.offset(i)).unwrap_or(0),
            _ => l.offset(i),
        };
        let meta = if self.is_unsized(ft)? { p.meta } else { None };
        // A tail that is a `dyn` (or ends in one) starts at the alignment of what it is, known from its vtable.
        if let Some(m) = meta
            && matches!(self.cx.tcx.kind(self.struct_tail(ft)), TyKind::Dyn(_))
        {
            let (_, ta) = self.unsized_size_align(ft, m)?;
            let isz = self.isize_t();
            let one = self.b.const_int(isz, 1);
            let mask = self.b.sub(ta, one);
            let ones = self.b.const_int(isz, -1);
            let nmask = self.b.xor(mask, ones);
            let start = self.b.const_int(isz, off as i64);
            let o = self.b.add(start, mask);
            let o = self.b.and(o, nmask);
            let i8t = self.i8t();
            let addr = self.b.gep(i8t, p.addr, &[o]);
            return Ok(Place { addr, meta, ty: ft });
        }
        let addr = self.offset(p.addr, off);
        Ok(Place { addr, meta, ty: ft })
    }

    /// The variant index of `name` in ADT `d`.
    pub fn variant_named(&self, d: DefId, name: &str) -> Option<u32> {
        self.cx.tcx.adts.get(&d)?.variants.iter().position(|v| v.name == name).map(|i| i as u32)
    }

    /// The index of the variant that is lang item `lang` (`Some`, `Break`).
    pub fn lang_variant(&self, t: Ty, lang: &str) -> R<u32> {
        let tcx = self.cx.tcx;
        let TyKind::Adt(d, _) = tcx.kind(t) else { return Err(format!("`{lang}` of a type that is not an enum")) };
        let vd = tcx.lang.get(lang).ok_or_else(|| format!("no lang item `{lang}`"))?;
        tcx.adts
            .get(&d)
            .and_then(|a| a.variants.iter().position(|v| v.def == Some(*vd)))
            .map(|i| i as u32)
            .ok_or_else(|| format!("no `{lang}` variant"))
    }

    // ---- expressions ----

    /// Expression `n` with its adjustments.
    pub fn expr(&mut self, n: NodeId) -> R<Pv> {
        // A destination is for this node's value as it is, not adjusted.
        if self.dest.is_some_and(|d| d.0 != n) || self.body.tables.adjustments.get(&n).is_some_and(|a| !a.is_empty()) {
            self.dest = None;
        }
        // A call, an index, an operator: where a panic in it is reported.
        let saved = self.site;
        if matches!(self.body.ast.kind(n), Kind::Call | Kind::MethodCall | Kind::Index | Kind::Binary | Kind::Unary | Kind::MacroCall) {
            self.site = Some((self.body.k, self.body.f, n));
        }
        // When evaluating, tell the evaluator where in this body a call is,
        // to say where an error in what it calls is.
        if self.cx.const_eval && self.cx.checked.contains(&self.body.k) && matches!(self.body.ast.kind(n), Kind::Call | Kind::MethodCall) {
            if let Ok(loc) = self.caller_location() {
                let void = self.b.module().types.void();
                let lt = self.b.type_of(loc);
                let f = self.b.module().declare(&format!("{PTRCHECK}site"), void, &[lt], false);
                self.b.call(f, &[loc]);
            }
        }
        let pv = self.expr_raw(n);
        self.site = saved;
        let pv = pv?;
        match self.body.tables.adjustments.get(&n) {
            Some(adj) if !adj.is_empty() => {
                let adj = adj.clone();
                self.adjust(n, pv, &adj)
            }
            _ => Ok(pv),
        }
    }

    /// The value of `n`, moved out of its place if it is a place
    /// expression of a type that needs dropping.
    pub fn operand(&mut self, n: NodeId) -> R<Operand> {
        let pv = self.expr(n)?;
        if let Pv::Place(p) = pv {
            self.move_out(n, p)?;
        }
        self.operand_of(pv)
    }

    /// The place of `n`: a value expression's value in a temporary.
    pub fn place(&mut self, n: NodeId) -> R<Place> {
        let pv = self.expr(n)?;
        self.temporary(n, pv)
    }

    fn pv_ty(pv: &Pv) -> Ty {
        match pv {
            Pv::Place(p) => p.ty,
            Pv::Val(o) => o.ty,
        }
    }

    fn adjust(&mut self, n: NodeId, mut pv: Pv, adj: &[Adjust]) -> R<Pv> {
        let tcx = self.cx.tcx;
        for (i, a) in adj.iter().enumerate() {
            match a {
                Adjust::Deref => {
                    let o = self.operand_of(pv)?;
                    pv = Pv::Place(self.deref(o)?);
                }
                Adjust::OverloadedDeref => {
                    let cur = Self::pv_ty(&pv);
                    let mutable = matches!(adj.get(i + 1), Some(Adjust::Borrow(Mutbl::Mut)));
                    let (lang, name, m) = if mutable { ("deref_mut", "deref_mut", Mutbl::Mut) } else { ("deref", "deref", Mutbl::Not) };
                    let tr = *tcx.lang.get(lang).ok_or("no `Deref`")?;
                    let method = self.trait_method(tr, name).ok_or("no `deref` method")?;
                    let p = if i == 0 { self.temporary(n, pv)? } else { self.place_of(pv)? };
                    let rt = tcx.mk(TyKind::Ref(m, cur));
                    let recv = self.addr_of(p, rt)?;
                    let r = self.call_def(method, vec![cur], vec![recv], None)?;
                    let o = self.operand_of(r)?;
                    pv = Pv::Place(self.deref(o)?);
                }
                Adjust::Borrow(m) => {
                    let p = if i == 0 { self.temporary(n, pv)? } else { self.place_of(pv)? };
                    let rt = tcx.mk(TyKind::Ref(*m, p.ty));
                    pv = Pv::Val(self.addr_of(p, rt)?);
                }
                Adjust::Unsize => {
                    let to = match self.body.tables.adjusted.get(&n) {
                        Some(&t) if i + 1 == adj.len() => self.sub(t),
                        _ => return Err("unsizing that is not the last adjustment".into()),
                    };
                    let o = self.operand_of(pv)?;
                    pv = Pv::Val(self.unsize(o, to)?);
                }
                Adjust::NeverToAny => {
                    let to = match self.body.tables.adjusted.get(&n) {
                        Some(&t) => self.sub(t),
                        None => tcx.mk(TyKind::Never),
                    };
                    pv = Pv::Val(Operand { ty: to, v: Val::Zst });
                }
                Adjust::ReifyFnPointer => {
                    let o = self.operand_of(pv)?;
                    let TyKind::FnDef(d, l) = tcx.kind(o.ty) else { return Err("reify of something not a function".into()) };
                    let to = match self.body.tables.adjusted.get(&n) {
                        Some(&t) => self.sub(t),
                        None => return Err("function pointer without a type".into()),
                    };
                    let f = self.fn_address(d, tcx.tys(l).to_vec())?;
                    pv = Pv::Val(Operand { ty: to, v: Val::Imm(f) });
                }
                Adjust::ClosureFnPointer => {
                    // A closure that captures nothing, as its function.
                    let o = self.operand_of(pv)?;
                    let TyKind::Closure(c, _, l) = tcx.kind(o.ty) else { return Err("a closure pointer of no closure".into()) };
                    let owner = *self.cx.typeck.closure_owners.get(&c).ok_or("closure without an owner")?;
                    let thunk = self.cx.fnptr.get(&Item::Closure(c, owner, l)).ok_or("a closure that captures as a function pointer")?.g;
                    let to = match self.body.tables.adjusted.get(&n) {
                        Some(&t) => self.sub(t),
                        None => return Err("function pointer without a type".into()),
                    };
                    let f = self.b.module().global_value(thunk);
                    pv = Pv::Val(Operand { ty: to, v: Val::Imm(f) });
                }
            }
        }
        Ok(pv)
    }

    /// `o` (a pointer to a sized type) made a pointer to the unsized `to`.
    fn unsize(&mut self, o: Operand, to: Ty) -> R<Operand> {
        let tcx = self.cx.tcx;
        // `Pin<P>` to `Pin<Q>`, `Cell<&T>` to `Cell<&dyn Tr>`: the pointer
        // it holds unsized. (A wrapper of more than that, `RefCell`, is
        // done field by field below.)
        if let (TyKind::Adt(a, la), TyKind::Adt(b, lb)) = (tcx.kind(o.ty), tcx.kind(to))
            && a == b
            && (tcx.lang.get("pin") == Some(&a) || self.wraps_pointer(a) && matches!(self.repr(o.ty)?, Repr::Imm(_)))
        {
            let inner = Operand { ty: tcx.tys(la)[0], v: o.v };
            let r = self.unsize(inner, tcx.tys(lb)[0])?;
            return Ok(Operand { ty: to, v: r.v });
        }
        // A struct of more than the pointer (`RefMut<[T; 3]>` to `RefMut<[T]>`): field by field, the one that holds the pointer unsized.
        if let (TyKind::Adt(d, _), TyKind::Adt(e, _)) = (tcx.kind(o.ty), tcx.kind(to))
            && d == e
            && tcx.adts[&d].kind == AdtKind::Struct
            && !matches!(self.repr(o.ty)?, Repr::Imm(_))
        {
            let nf = tcx.adts[&d].variants[0].fields.len();
            let sp = self.place_of(Pv::Val(o))?;
            let dp = self.temp(to)?;
            for i in 0..nf {
                let sf = self.field(sp, 0, i)?;
                let df = self.field(dp, 0, i)?;
                let v = self.load(sf)?;
                let v = if sf.ty == df.ty { v } else { self.unsize(v, df.ty)? };
                self.store(v, df)?;
            }
            return Ok(Operand { ty: to, v: Val::Mem(dp.addr) });
        }
        let (Some(src), Some(dst)) = (self.unsize_pointee(o.ty), self.unsize_pointee(to)) else { return Err("unsizing of something not a pointer".into()) };
        // `S<T>` to `S<dyn Tr>`: the vtable is that of the last field's type.
        let (src, dst) = self.unsize_tail(src, dst);
        if let TyKind::Dyn(dd) = tcx.kind(dst) {
            let want = tcx.dyn_of(dd).traits.first().cloned();
            if let TyKind::Dyn(sd) = tcx.kind(src) {
                // `dyn A + Send` to `dyn A`: the same vtable. To a
                // supertrait's (upcasting), not yet.
                if want.map(|t| t.def) != tcx.dyn_of(sd).traits.first().map(|t| t.def) {
                    return Ok(self.trap_here(to, "`dyn` (upcasting)"));
                }
                let p = self.deref(o)?;
                let meta = p.meta.ok_or("a `dyn` pointer without a vtable")?;
                return self.fat(to, p.addr, meta);
            }
            let tr = want.ok_or("`dyn` of no trait")?;
            let vt = self.vtable(src, tr.def, tr.args)?;
            let addr = self.imm(o)?;
            return self.fat(to, addr, vt);
        }
        let n = self.unsized_len(src, dst).ok_or_else(|| format!("unsizing {} to {}", tcx.display(self.cx.r, o.ty), tcx.display(self.cx.r, to)))?;
        let addr = self.imm(o)?;
        let len = self.usize_const(n);
        self.fat(to, addr, len)
    }

    /// The address of the vtable of `t` for trait `tr` at `args` (after
    /// `Self`), made the first time it is needed: its drop glue (null if it
    /// has none), size and alignment, then the address of
    /// each method `vtable_methods` lists for `tr` (null for one with no
    /// function).
    pub fn vtable(&mut self, t: Ty, tr: DefId, args: List) -> R<Value> {
        let cx = self.cx;
        let tcx = cx.tcx;
        let mut key = String::new();
        cx.type_key(t, &mut key);
        key.push_str(&format!("|{}", cx.r.def_path(tr)));
        for a in tcx.tys(args) {
            key.push('|');
            cx.type_key(a, &mut key);
        }
        let name = format!("vtable.{:016x}", crate::hash::fnv(key.as_bytes()));
        if let Some(g) = self.b.module().find_global(&name) {
            return Ok(self.b.module().global_value(g));
        }
        let l = self.layout(t)?;
        let entries = crate::mono::vtable_entries(cx.r, tcx, &cx.typeck.hidden, &mut self.solver, t, tr, &tcx.tys(args));
        let mut fns = Vec::new();
        for (method, a) in entries {
            let g = match crate::mono::instance(cx.r, cx.crates, tcx, &mut self.solver, method, a) {
                Resolved::Item(it) => cx.fns.get(&it).map(|d| d.g),
                // A closure's `call` and `call_mut`: its own function,
                // which `dyn_call` calls with the tuple's elements.
                Resolved::Builtin => match tcx.kind(t) {
                    TyKind::Closure(c, _, l) => {
                        let owner = cx.typeck.closure_owners.get(&c).copied();
                        let it = owner.map(|o| Item::Closure(c, o, l));
                        // `call_once`: the closure's shim, which drops its
                        // captures after it.
                        let once = (cx.r.defs[method.0 as usize].name == "call_once").then(|| it.and_then(|i| cx.once.get(&i))).flatten();
                        once.or_else(|| it.and_then(|i| cx.fns.get(&i))).map(|d| d.g)
                    }
                    // An `async` body's `poll`.
                    TyKind::AsyncBlock(c, _, l) | TyKind::GenBlock(c, _, l, _) | TyKind::Coroutine(c, _, l) => cx.async_owner(c).and_then(|o| cx.fns.get(&Item::Closure(c, o, l))).map(|d| d.g),
                    // A function item's: its shim.
                    TyKind::FnDef(..) => cx.fnshim.get(&t).map(|d| d.g),
                    _ => None,
                },
                _ => None,
            };
            fns.push(g);
        }
        let ptr = self.ptr_t();
        let isz = self.isize_t();
        let ps = cx.lcx.target.ptr_size;
        let m = self.b.module();
        use epitome_ir::module::{ConstKind, Constant};
        let null = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Null });
        let word = |m: &mut Module, v: u64| {
            let c = Constant::int(&m.types, isz, v as i64);
            m.consts.intern(c)
        };
        let drop = match cx.fns.get(&Item::DropGlue(t)).map(|d| m.global_value(d.g)) {
            Some(Value::Const(c)) => c,
            _ => null,
        };
        let mut fields = vec![drop, word(m, l.size), word(m, l.align)];
        for g in fns {
            fields.push(match g.map(|g| m.global_value(g)) {
                Some(Value::Const(c)) => c,
                _ => null,
            });
        }
        let mut tys = vec![ptr, isz, isz];
        tys.resize(fields.len(), ptr);
        let ty = m.types.struct_of(&tys);
        let init = Value::Const(m.consts.intern(Constant { ty, kind: ConstKind::Struct(fields) }));
        let g = epitome_ir::module::Global::builder(&name).init(init).constant().linkage(Linkage::Private).align(ps).build(m);
        Ok(m.global_value(g))
    }

    /// A call of method `d` of a `dyn` (`targs[0]`) through its vtable:
    /// the receiver's address (a reference or pointer to the `dyn`) for
    /// `self`.
    fn dyn_call(&mut self, d: DefId, targs: Vec<Ty>, mut args: Vec<Operand>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let r = self.cx.r;
        let TyKind::Dyn(dy) = tcx.kind(targs[0]) else { return Err("not a `dyn`".into()) };
        let principal = tcx.dyn_of(dy).traits.first().map(|t| t.def).ok_or("`dyn` of no trait")?;
        let slot = crate::mono::vtable_methods(r, tcx, principal)
            .iter()
            .position(|&m| m == d)
            .ok_or_else(|| format!("`{}` is not in the vtable of `dyn {}`", r.def_path(d), r.def_path(principal)))?;
        let mut recv = *args.first().ok_or("a `dyn` method without a receiver")?;
        // `self: Pin<&mut Self>`: the pointer it wraps.
        if let TyKind::Adt(pin, pl) = tcx.kind(recv.ty)
            && tcx.lang.get("pin") == Some(&pin)
        {
            recv = Operand { ty: tcx.tys(pl)[0], v: recv.v };
        }
        if !matches!(tcx.kind(recv.ty), TyKind::Ref(..) | TyKind::Ptr(..)) {
            return Err(format!("a `dyn` method whose receiver is {}", tcx.display(r, recv.ty)));
        }
        let p = self.deref(recv)?;
        let vt = p.meta.ok_or("a `dyn` receiver without a vtable")?;
        let ps = self.cx.lcx.target.ptr_size;
        let ptr = self.ptr_t();
        let at = self.offset(vt, (3 + slot as u64) * ps);
        let f = self.load_imm(ptr, at, ps);
        // The method's own `self` is a thin pointer to the value.
        let (mut inputs, output, c, variadic) = self.cx.signature(&mut self.solver, d, &targs)?;
        let thin = tcx.mk(TyKind::Ptr(Mutbl::Not, tcx.mk(TyKind::Uint(UintTy::U8))));
        inputs[0] = thin;
        args[0] = Operand { ty: thin, v: Val::Imm(p.addr) };
        // `Fn::call` and `FnMut::call_mut` (a closure's function, in the
        // vtable): the arguments one by one, not as a tuple.
        let fn_trait = crate::mono::trait_of(r, d).is_some_and(|tr| ["fn", "fn_mut", "fn_once"].iter().any(|l| tcx.lang.get(l) == Some(&tr)));
        if fn_trait && args.len() == 2 {
            let tuple = self.place_of(Pv::Val(args[1]))?;
            let TyKind::Tuple(l) = tcx.kind(tuple.ty) else { return Err("`Fn` arguments not a tuple".into()) };
            inputs.truncate(1);
            args.truncate(1);
            for (i, t) in tcx.tys(l).into_iter().enumerate() {
                let fp = self.field(tuple, 0, i)?;
                args.push(self.load(fp)?);
                inputs.push(t);
            }
        }
        let abi = self.cx.abi(self.b.module(), inputs, output, variadic, c)?;
        let (ret, params) = Cx::ir_fn_type(self.b.module(), &abi);
        let fty = self.b.module().types.function(ret, &params, abi.variadic);
        self.emit_call(&abi, |b, a| b.call_indirect(fty, f, a), args)
    }

    /// The types at the ends of `src` and `dst` (last fields, as far as both are the same struct or tuple) when `dst` ends in a `dyn`; else as given.
    fn unsize_tail(&mut self, src: Ty, dst: Ty) -> (Ty, Ty) {
        let tcx = self.cx.tcx;
        match (tcx.kind(src), tcx.kind(dst)) {
            (TyKind::Adt(d, _), TyKind::Adt(e, _)) if d == e && tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Struct) => {
                let Some(n) = tcx.adts.get(&d).and_then(|a| a.variants.first()).map(|v| v.fields.len()).and_then(|n| n.checked_sub(1)) else { return (src, dst) };
                match (self.field_ty(src, 0, n), self.field_ty(dst, 0, n)) {
                    (Ok(a), Ok(b)) => {
                        let (x, y) = self.unsize_tail(a, b);
                        if matches!(tcx.kind(y), TyKind::Dyn(_)) { (x, y) } else { (src, dst) }
                    }
                    _ => (src, dst),
                }
            }
            (TyKind::Tuple(l), TyKind::Tuple(m)) => match (tcx.tys(l).last().copied(), tcx.tys(m).last().copied()) {
                (Some(a), Some(b)) => {
                    let (x, y) = self.unsize_tail(a, b);
                    if matches!(tcx.kind(y), TyKind::Dyn(_)) { (x, y) } else { (src, dst) }
                }
                _ => (src, dst),
            },
            _ => (src, dst),
        }
    }

    /// The length a pointer gets when `src` is unsized to `dst`: an
    /// array's, at the end of structs and tuples (`S<[T; 4]>` to `S<[T]>`).
    fn unsized_len(&mut self, src: Ty, dst: Ty) -> Option<u64> {
        let tcx = self.cx.tcx;
        match (tcx.kind(src), tcx.kind(dst)) {
            (TyKind::Array(_, c), TyKind::Slice(_)) => self.cx.lcx.eval_const(c, &Default::default()).map(|n| n as u64),
            (TyKind::Adt(d, _), TyKind::Adt(e, _)) if d == e => {
                let n = tcx.adts.get(&d)?.variants.first()?.fields.len();
                let a = self.field_ty(src, 0, n.checked_sub(1)?).ok()?;
                let b = self.field_ty(dst, 0, n - 1).ok()?;
                self.unsized_len(a, b)
            }
            (TyKind::Tuple(l), TyKind::Tuple(m)) => {
                let (a, b) = (*tcx.tys(l).last()?, *tcx.tys(m).last()?);
                self.unsized_len(a, b)
            }
            _ => None,
        }
    }

    /// Where an aggregate literal is built: its destination if it has one,
    /// else a new stack slot.
    fn slot(&mut self, dest: Option<Place>, t: Ty) -> R<Place> {
        match dest {
            Some(p) => Ok(Place { ty: t, ..p }),
            None => self.temp(t),
        }
    }

    /// Stores the value of `e` in `p`, building it there if `in_place`
    /// (`dest`).
    fn operand_into(&mut self, e: NodeId, p: Place, in_place: bool) -> R<()> {
        if in_place {
            self.dest = Some((e, p));
        }
        let o = self.operand(e);
        self.dest = None;
        self.store(Operand { ty: p.ty, v: o?.v }, p)
    }

    /// The byte every byte of `o` is, if `o` is a constant scalar of that
    /// kind (zero, or a `u8`).
    fn splat_byte(&mut self, o: Operand) -> R<Option<u8>> {
        let Val::Imm(Value::Const(c)) = o.v else { return Ok(None) };
        let size = self.layout(o.ty)?.size;
        let k = self.b.module().consts.get(c).clone();
        let v: u128 = match &k.kind {
            ConstKind::Zero | ConstKind::Null => 0,
            ConstKind::Int(a) => {
                let mut v: u128 = 0;
                for (i, w) in a.words().iter().take(2).enumerate() {
                    v |= (*w as u128) << (64 * i);
                }
                v
            }
            _ => return Ok(None),
        };
        // The value's own bits (`bool` is an `i8` here, so whole bytes).
        let bits = match self.b.module().types.get(k.ty) {
            Type::Int(b) => *b,
            Type::Ptr(_) => self.cx.lcx.ptr_bits(),
            _ => return Ok(None),
        };
        if bits as u64 != size * 8 || size == 0 || size > 16 {
            return Ok(None);
        }
        let b = v as u8;
        Ok((0..size).all(|i| (v >> (8 * i)) as u8 == b).then_some(b))
    }

    /// The method `name` of trait `tr`.
    pub fn trait_method(&self, tr: DefId, name: &str) -> Option<DefId> {
        let r = self.cx.r;
        let m = r.defs[tr.0 as usize].module?;
        match r.modules[m.0 as usize].names.get(&(name, crate::resolve::Ns::Value)).map(|b| &b.res) {
            Some(Res::Def(d)) => Some(*d),
            _ => None,
        }
    }

    fn expr_raw(&mut self, n: NodeId) -> R<Pv> {
        let ast = self.body.ast;
        let tcx = self.cx.tcx;
        let kids = self.kids(n);
        let dest = self.dest.take().map(|d| d.1);
        match ast.kind(n) {
            Kind::Literal => Ok(Pv::Val(self.literal(n)?)),
            Kind::PathExpr => self.path_expr(n, kids[0]),
            Kind::Paren | Kind::AttrExpr | Kind::ConstBlock => {
                let e = *kids.last().unwrap();
                self.dest = dest.map(|p| (e, p));
                self.expr(e)
            }
            Kind::Tuple | Kind::Array => {
                let t = self.ty(n)?;
                let p = self.slot(dest, t)?;
                for (i, &e) in kids.iter().enumerate() {
                    let fp = self.field(p, 0, i)?;
                    self.operand_into(e, fp, dest.is_some())?;
                }
                Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
            }
            Kind::ArrayRepeat => {
                let t = self.ty(n)?;
                let TyKind::Array(_, c) = tcx.kind(t) else { return Err("repeat of something not an array".into()) };
                let count = self.cx.lcx.eval_const(c, &Default::default()).ok_or("array length not known")? as u64;
                let p = self.slot(dest, t)?;
                let o = self.operand(kids[0])?;
                let stride = match self.layout(t)?.fields {
                    Fields::Array { stride, .. } => stride,
                    _ => 0,
                };
                if count > 0 && stride > 0 {
                    if let Some(b) = self.splat_byte(o)? {
                        // Every byte the same (zeros, most often): a fill.
                        self.memset(p.addr, b, count * stride);
                    } else {
                        // The first element, then copies of what is there,
                        // doubling: a few steps however long the array, for
                        // the static evaluator as well.
                        let et = self.field_ty(t, 0, 0)?;
                        self.store(o, Place { addr: p.addr, meta: None, ty: et })?;
                        let mut have = 1;
                        while have < count {
                            let k = have.min(count - have);
                            let to = self.offset(p.addr, have * stride);
                            self.memcpy(to, p.addr, k * stride);
                            have += k;
                        }
                    }
                }
                Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
            }
            Kind::Block => self.block(n),
            Kind::Unary => self.unary(n, &kids),
            Kind::Borrow => {
                let t = self.ty(n)?;
                let e = *kids.last().unwrap();
                let was = std::mem::replace(&mut self.borrowing, true);
                let p = self.place(e);
                self.borrowing = was;
                let p = p?;
                // A shared borrow of what has no interior mutability is not to be written through.
                if self.cx.const_eval && p.meta.is_none() && matches!(tcx.kind(t), TyKind::Ref(Mutbl::Not, _)) && self.frozen(p.ty, 3) {
                    let ptr = self.ptr_t();
                    let f = self.b.module().declare(super::image::FREEZE, ptr, &[ptr], false);
                    if let Some(v) = self.b.call(f, &[p.addr]) {
                        return Ok(Pv::Val(Operand { ty: t, v: Val::Imm(v) }));
                    }
                }
                Ok(Pv::Val(self.addr_of(p, t)?))
            }
            Kind::Cast => {
                let t = self.ty(n)?;
                let o = self.operand(kids[0])?;
                Ok(Pv::Val(self.cast(o, t)?))
            }
            Kind::Binary => self.binary(n, &kids),
            Kind::Range => {
                let t = self.ty(n)?;
                let p = self.temp(t)?;
                let TyKind::Adt(d, _) = tcx.kind(t) else { return Err("range of no range type".into()) };
                let op_at = kids.iter().position(|&c| ast.kind(c) == Kind::Op).unwrap_or(0);
                let start = kids[..op_at].first().copied();
                let end = kids.get(op_at + 1).copied();
                let adt = tcx.adts.get(&d).ok_or("range type not found")?;
                let names: Vec<&str> = adt.variants[0].fields.iter().map(|f| f.name).collect();
                for (name, e) in [("start", start), ("end", end)] {
                    if let Some(e) = e {
                        let i = names.iter().position(|&x| x == name).ok_or("range field not found")?;
                        let o = self.operand(e)?;
                        let fp = self.field(p, 0, i)?;
                        self.store(o, fp)?;
                    }
                }
                if let Some(i) = names.iter().position(|&x| x == "exhausted") {
                    let fp = self.field(p, 0, i)?;
                    let i8t = self.i8t();
                    let z = self.b.const_int(i8t, 0);
                    self.store_imm(z, fp.addr, 1);
                }
                Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
            }
            Kind::Call => self.call_expr(n, &kids),
            Kind::MethodCall => {
                let (m, margs) = *self.body.tables.methods.get(&n).ok_or_else(|| format!("method call without a method: `{}`", self.body.ast.text(n).chars().take(80).collect::<String>()))?;
                let margs = self.sub_list(margs);
                let mut args = vec![self.operand(kids[0])?];
                for a in self.kids(kids[2]) {
                    args.push(self.operand(a)?);
                }
                self.call_def(m, margs, args, Some(n))
            }
            Kind::Field => {
                let base = self.place(kids[0])?;
                let name = ast.token(kids[1]).0;
                let i = match tcx.kind(base.ty) {
                    TyKind::Adt(d, _) => {
                        let adt = tcx.adts.get(&d).ok_or("not an ADT")?;
                        adt.variants[0].fields.iter().position(|f| f.name == name).ok_or("no such field")?
                    }
                    TyKind::Tuple(_) => name.parse::<usize>().map_err(|_| "bad tuple field")?,
                    _ => return Err(format!("field of {}", tcx.display(self.cx.r, base.ty))),
                };
                let fp = self.field(base, 0, i)?;
                // A union's field of an uninhabited type cannot be read: the
                // bytes there are not a value of it.
                if self.cx.const_eval
                    && !self.borrowing
                    && let TyKind::Adt(d, _) = tcx.kind(base.ty)
                    && tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Union)
                    && self.layout(fp.ty).is_ok_and(|l| l.is_uninhabited())
                {
                    let t = fp.ty;
                    // (A call the evaluator takes as a panic: an error of the constant.)
                    let void = self.b.module().types.void();
                    let f = self.b.module().declare(super::image::UNREACHABLE, void, &[], false);
                    self.b.call(f, &[]);
                    self.b.unreachable();
                    self.dead();
                    return Ok(Pv::Val(Operand { ty: t, v: Val::Zst }));
                }
                Ok(Pv::Place(fp))
            }
            Kind::Index => self.index(n, &kids),
            Kind::StructExpr => self.struct_expr(n, &kids, dest),
            Kind::If => self.if_expr(n, &kids),
            Kind::Match => self.match_expr(n, &kids),
            Kind::Loop => {
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let t = self.ty(n)?;
                let result = if self.repr(t)? == Repr::Zst { None } else { Some(self.temp(t)?) };
                let head = self.new_block("loop");
                let exit = self.new_block("loop.end");
                self.goto(head);
                self.b.at(head);
                let depth = self.drops.scopes.len();
                self.loops.push(Breakable { label, block: false, exit, cont: Some(head), result, depth });
                let body = *kids.last().unwrap();
                let v = self.expr(body)?;
                self.discard(v)?;
                self.loops.pop();
                self.goto(head);
                self.b.at(exit);
                match result {
                    Some(p) => Ok(Pv::Val(self.load(p)?)),
                    None => Ok(Pv::Val(Operand { ty: t, v: Val::Zst })),
                }
            }
            Kind::While => {
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let rest: Vec<NodeId> = kids.iter().copied().filter(|&c| ast.kind(c) != Kind::Lifetime).collect();
                let head = self.new_block("while");
                let exit = self.new_block("while.end");
                let fail = self.new_block("while.fail");
                self.goto(head);
                self.b.at(head);
                self.note(rest[0]);
                // The condition's scope: its temporaries and what a
                // `while let` binds, for one iteration.
                let depth = self.drops.scopes.len();
                self.push_scope(false);
                self.cond(rest[0], fail)?;
                self.loops.push(Breakable { label, block: false, exit, cont: Some(head), result: None, depth });
                let v = self.expr(rest[1])?;
                self.discard(v)?;
                self.loops.pop();
                self.drop_scope(depth)?;
                self.goto(head);
                self.b.at(fail);
                self.drop_scope(depth)?;
                self.forget_scope();
                self.goto(exit);
                self.b.at(exit);
                Ok(Pv::Val(self.unit()))
            }
            Kind::For => self.for_expr(n, &kids),
            Kind::Break => {
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let value = kids.iter().copied().find(|&c| ast.kind(c) != Kind::Lifetime);
                let target = match label {
                    Some(l) => self.loops.iter().rposition(|x| x.label == Some(l)),
                    None => self.loops.iter().rposition(|x| !x.block),
                }
                .ok_or("`break` outside a loop")?;
                if let Some(v) = value {
                    let o = self.operand(v)?;
                    if let Some(p) = self.loops[target].result {
                        self.store(o, p)?;
                    }
                }
                let exit = self.loops[target].exit;
                let depth = self.loops[target].depth;
                self.drop_scopes_to(depth)?;
                self.goto(exit);
                self.dead();
                Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }))
            }
            Kind::Continue => {
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let target = match label {
                    Some(l) => self.loops.iter().rposition(|x| x.label == Some(l)),
                    None => self.loops.iter().rposition(|x| !x.block),
                }
                .ok_or("`continue` outside a loop")?;
                let cont = self.loops[target].cont.ok_or("`continue` to a block")?;
                let depth = self.loops[target].depth;
                self.drop_scopes_to(depth)?;
                self.goto(cont);
                self.dead();
                Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }))
            }
            Kind::Return | Kind::Become => {
                let v = match kids.first() {
                    Some(&e) => Pv::Val(self.operand(e)?),
                    None => Pv::Val(self.unit()),
                };
                self.ret_value(v)?;
                self.dead();
                Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }))
            }
            Kind::Try => self.try_expr(n, &kids),
            Kind::MacroCall => {
                let name = ast.children(kids[0]).iter().rev().find(|&&s| ast.kind(s) == Kind::Segment).map_or("", |&s| ast.token(s).0);
                match name {
                    "panic" | "core_panic" | "std_panic" | "unreachable_2015" | "unreachable_2021" | "const_panic" | "unreachable"
                    | "todo" | "unimplemented" => {
                        self.trap();
                        Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }))
                    }
                    "asm" => self.inline_asm(n, &kids),
                    // Expansion makes `format_args!` code; one it leaves
                    // (its string not a literal it can see) traps.
                    "format_args" | "const_format_args" | "format_args_nl" => {
                        let t = self.ty(n)?;
                        Ok(Pv::Val(self.trap_here(t, "`format_args!`")))
                    }
                    _ => Err(format!("macro `{name}!` is not supported")),
                }
            }
            Kind::Closure => self.closure_expr(n),
            Kind::Await => self.await_expr(n),
            Kind::Yield => self.yield_expr(n),
            Kind::Builtin => match ast.token(kids[0]).0 {
                "offset_of" => {
                    // The offsets of the fields along the path, added.
                    let mut cur = self.ty(kids[1])?;
                    let mut path = crate::ty::lower::field_path(&ast.text(kids[2]));
                    let mut off = 0;
                    while !path.is_empty() {
                        let (v, i, _, used) = tcx.field_step(cur, &path).ok_or("`offset_of` of a field not found")?;
                        let l = self.layout(cur)?;
                        off += match &l.variants {
                            crate::layout::Variants::Multiple { variants, .. } => variants.get(v as usize).map(|x| x.offset(i)).unwrap_or(0),
                            _ => l.offset(i),
                        };
                        cur = self.field_ty(cur, v, i)?;
                        path.drain(..used);
                    }
                    let t = self.ty(n)?;
                    let v = self.usize_const(off);
                    Ok(Pv::Val(Operand { ty: t, v: Val::Imm(v) }))
                }
                // The value itself, of the type written.
                "type_ascribe" | "wrap_binder" | "unwrap_binder" => self.expr(kids[1]),
                b => Err(format!("`builtin # {b}` is not supported")),
            },
            Kind::Let => Err("`let` outside a condition".into()),
            // What a macro that makes statements (`panic!("p")`) is where an
            // expression is wanted (an array length): its expression.
            Kind::ExprStmt if let Some(&e) = kids.last() => self.expr(e),
            k => Err(format!("{k:?} is not supported yet")),
        }
    }

    /// Puts `v` where `return` puts the result, and returns.
    /// Returns `v`: puts it where the result goes, drops everything the
    /// function owns, and returns.
    fn ret_value(&mut self, v: Pv) -> R<()> {
        if self.terminated() {
            return Ok(());
        }
        let mut o = self.operand_of(v)?;
        // An `async` body returns `Poll::Ready(value)` and is finished.
        if let Some(a) = &self.asy {
            let gen_body = a.gen_body;
            self.set_state(1);
            // (A `gen` body returns `()`: `None`.)
            o = self.poll_value(if gen_body { None } else { Some(o) })?;
        }
        self.ret_operand(o, true)
    }

    /// The state of the future being polled (`async` bodies).
    pub fn set_state(&mut self, state: i64) {
        let Some(a) = &self.asy else { return };
        let (frame, off, tag) = (a.frame, a.state_off, a.tag);
        let it = self.b.module().types.int(8 * tag as u32);
        let v = self.b.const_int(it, state);
        let at = self.offset(frame, off);
        self.store_imm(v, at, tag);
    }

    /// `Poll::Ready(o)`, or `Poll::Pending` without one, as the result of `poll`.
    pub fn poll_value(&mut self, ready: Option<Operand>) -> R<Operand> {
        let t = self.ret_ty;
        let p = self.temp(t)?;
        let gen_body = self.asy.as_ref().is_some_and(|a| a.gen_body);
        let v = if self.asy.as_ref().is_some_and(|a| a.co) {
            // (A coroutine's value is a return: `Complete`; `yield_value` makes the other.)
            let TyKind::Adt(d, _) = self.cx.tcx.kind(t) else { return Err("coroutine state is not an enum".into()) };
            self.variant_named(d, if self.co_yielding { "Yielded" } else { "Complete" }).ok_or("no `CoroutineState` variant")?
        } else {
            self.lang_variant(t, match (gen_body, ready.is_some()) {
                (true, true) => "Some",
                (true, false) => "None",
                (false, true) => "Ready",
                (false, false) => "Pending",
            })?
        };
        if let Some(o) = ready {
            let f = self.field(p, v, 0)?;
            self.store(Operand { ty: f.ty, v: o.v }, f)?;
        }
        self.set_variant(p, v)?;
        let r = self.load(p)?;
        Ok(Operand { ty: t, v: r.v })
    }

    /// Returns `o`, dropping what the function owns first if `drops`.
    fn ret_operand(&mut self, o: Operand, drops: bool) -> R<()> {
        match self.ret.clone() {
            Ret::Void => {
                if drops {
                    self.drop_scopes_to(0)?;
                }
                if !self.terminated() {
                    self.b.ret_void();
                }
            }
            Ret::Imm => {
                if matches!(o.v, Val::Zst) {
                    // A value that never exists (after a diverging call).
                    self.b.unreachable();
                } else {
                    let v = self.imm(o)?;
                    if drops {
                    self.drop_scopes_to(0)?;
                }
                    if !self.terminated() {
                        self.b.ret(v);
                    }
                }
            }
            Ret::Sret(p, give) => {
                let rt = self.ret_ty;
                self.store(Operand { ty: rt, v: o.v }, Place { addr: p, meta: None, ty: rt })?;
                if drops {
                    self.drop_scopes_to(0)?;
                }
                if !self.terminated() {
                    if give { self.b.ret(p) } else { self.b.ret_void() }
                }
            }
            Ret::Pieces(pieces) => {
                if matches!(o.v, Val::Zst) {
                    self.b.unreachable();
                    return Ok(());
                }
                // Copied out of the way of what is dropped, then loaded
                // as the pieces.
                let rt = self.ret_ty;
                let buf = self.pieces_slot(rt, &pieces)?;
                self.store(o, Place { addr: buf, meta: None, ty: rt })?;
                if drops {
                    self.drop_scopes_to(0)?;
                }
                if !self.terminated() {
                    let v = self.load_pieces(buf, &pieces);
                    self.b.ret(v);
                }
            }
        }
        Ok(())
    }

    /// A stack slot for a value of type `t` passed as C's `pieces`: room
    /// for both, aligned for both.
    pub fn pieces_slot(&mut self, t: Ty, pieces: &[(u64, TypeId)]) -> R<Value> {
        let l = self.layout(t)?;
        let mut size = l.size;
        let mut align = l.align.max(1);
        for &(off, ty) in pieces {
            let (n, a) = self.piece_size(ty);
            size = size.max(off + n);
            align = align.max(a);
        }
        let i8t = self.i8t();
        let arr = self.b.module().types.array(size.max(1), i8t);
        let here = self.b.current_block();
        self.b.at(self.entry);
        let ptr = self.ptr_t();
        let addr = self.b.push(Op::Alloca { inalloca: false, ty: arr, count: None, align: Align::new(align), addrspace: None }, Some(ptr)).unwrap();
        if let Some(h) = here {
            self.b.at(h);
        }
        Ok(addr)
    }

    /// The size and alignment of a piece (`i64`, `double`, `[2 x i64]`,
    /// `[3 x float]`).
    fn piece_size(&mut self, ty: TypeId) -> (u64, u64) {
        use epitome_ir::types::Type;
        match self.b.module().types.get(ty).clone() {
            Type::Array { len, elem } => {
                let (n, a) = self.piece_size(elem);
                (n * len, a)
            }
            Type::Int(b) => ((b as u64 / 8).max(1), (b as u64 / 8).max(1)),
            Type::Half => (2, 2),
            Type::Float => (4, 4),
            Type::Vector { len, elem, .. } => {
                let n = self.piece_size(elem).0 * len as u64;
                (n, n.next_power_of_two())
            }
            _ => (8, 8),
        }
    }

    /// Stores piece `v` (of type `ty`) at `at`: an array's elements one by
    /// one.
    pub fn store_piece(&mut self, v: Value, ty: TypeId, at: Value) {
        use epitome_ir::types::Type;
        if let Type::Array { len, elem } = self.b.module().types.get(ty).clone() {
            let (n, _) = self.piece_size(elem);
            for k in 0..len {
                let e = self.b.extract_value(v, &[k as u32]);
                let a = self.offset(at, k * n);
                self.store_piece(e, elem, a);
            }
            return;
        }
        let (_, a) = self.piece_size(ty);
        self.store_imm(v, at, a);
    }

    /// Loads a piece of type `ty` from `at`: an array's elements one by
    /// one.
    pub fn load_piece(&mut self, ty: TypeId, at: Value) -> Value {
        use epitome_ir::types::Type;
        if let Type::Array { len, elem } = self.b.module().types.get(ty).clone() {
            let (n, _) = self.piece_size(elem);
            let mut v = self.b.module().poison(ty);
            for k in 0..len {
                let a = self.offset(at, k * n);
                let e = self.load_piece(elem, a);
                v = self.b.insert_value(v, e, &[k as u32]);
            }
            return v;
        }
        let (_, a) = self.piece_size(ty);
        self.load_imm(ty, at, a)
    }

    /// The pieces at `buf` as one value: the piece, or a struct of them.
    fn load_pieces(&mut self, buf: Value, pieces: &[(u64, TypeId)]) -> Value {
        let vals: Vec<Value> = pieces
            .iter()
            .map(|&(off, ty)| {
                let at = self.offset(buf, off);
                self.load_piece(ty, at)
            })
            .collect();
        if let [v] = vals[..] {
            return v;
        }
        let tys: Vec<TypeId> = pieces.iter().map(|p| p.1).collect();
        let st = self.b.module().types.struct_of(&tys);
        let mut v = self.b.module().poison(st);
        for (k, e) in vals.into_iter().enumerate() {
            v = self.b.insert_value(v, e, &[k as u32]);
        }
        v
    }

    fn block(&mut self, n: NodeId) -> R<Pv> {
        let ast = self.body.ast;
        let kids = self.kids(n);
        let is_gen = kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "gen");
        if is_gen && kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "async") {
            return Err("`async gen` blocks are not supported yet".into());
        }
        if kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && matches!(ast.token(c).0, "async" | "gen")) && !self.asy.as_ref().is_some_and(|a| a.root == n) {
            return self.async_block_expr(n);
        }
        if kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "try") {
            return self.try_block(n, &kids);
        }
        let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
        let stmts: Vec<NodeId> = kids.iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword | Kind::InnerAttribute)).collect();
        let labelled = match label {
            Some(l) => {
                let t = self.ty(n)?;
                let result = if self.repr(t)? == Repr::Zst { None } else { Some(self.temp(t)?) };
                let exit = self.new_block("block.end");
                let depth = self.drops.scopes.len();
                self.loops.push(Breakable { label: Some(l), block: true, exit, cont: None, result, depth });
                Some((t, exit, result))
            }
            None => None,
        };
        let value = self.stmts(&stmts)?;
        if let Some((t, exit, result)) = labelled {
            if let Some(p) = result {
                let o = self.operand_of(value)?;
                if !self.terminated() {
                    self.store(o, p)?;
                }
            }
            self.loops.pop();
            self.goto(exit);
            self.b.at(exit);
            return Ok(match result {
                Some(p) => Pv::Place(p),
                None => Pv::Val(Operand { ty: t, v: Val::Zst }),
            });
        }
        // A block whose statements diverge has type `!`: its "value" is
        // never used.
        Ok(value)
    }

    /// The statements of a block, in a scope of their own (for their
    /// locals), each statement in a scope of its own (for its
    /// temporaries). Gives the value of the last, if it is an expression.
    fn stmts(&mut self, stmts: &[NodeId]) -> R<Pv> {
        let ast = self.body.ast;
        self.push_scope(true);
        let mut value = Pv::Val(self.unit());
        let last = stmts.len().checked_sub(1);
        for (i, &s) in stmts.iter().enumerate() {
            match ast.kind(s) {
                Kind::LetStmt => {
                    self.note(s);
                    self.push_scope(false);
                    self.let_stmt(s)?;
                    self.pop_scope()?;
                }
                Kind::ExprStmt => {
                    let Some(&e) = self.kids(s).last() else { continue };
                    self.note(s);
                    self.push_scope(false);
                    let v = self.expr(e)?;
                    self.discard(v)?;
                    self.pop_scope()?;
                }
                Kind::EmptyStmt => {}
                k if super::pat::is_expr(k) => {
                    self.note(s);
                    self.push_scope(false);
                    if Some(i) == last {
                        // The block's value, moved out of where it is. Its
                        // temporaries are dropped before the block's
                        // locals (as of edition 2024).
                        let mut o = self.operand(s)?;
                        let depth = self.drops.scopes.len() - 2;
                        if let Val::Mem(_) = o.v
                            && !self.terminated()
                            && self.owns_any(depth)
                        {
                            // A copy, out of what is about to be dropped.
                            let t = self.temp(o.ty)?;
                            self.store(o, t)?;
                            o = self.load(t)?;
                        }
                        value = Pv::Val(o);
                    } else {
                        let v = self.expr(s)?;
                        self.discard(v)?;
                    }
                    self.pop_scope()?;
                }
                // Items in a block are lowered as items of their own.
                _ => {}
            }
        }
        self.pop_scope()?;
        Ok(value)
    }

    /// `try { stmts; e }`: `Try::from_output(e)`, and each `?` in it that
    /// fails gives `FromResidual::from_residual` of its residual as the
    /// block's value instead of returning.
    fn try_block(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let ast = self.body.ast;
        let tcx = self.cx.tcx;
        let t = self.ty(n)?;
        let result = self.temp(t)?;
        let exit = self.new_block("try.end");
        let depth = self.drops.scopes.len();
        self.tries.push((exit, result, depth));
        let stmts: Vec<NodeId> = kids
            .iter()
            .copied()
            .filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword | Kind::InnerAttribute))
            .collect();
        let value = self.stmts(&stmts)?;
        self.tries.pop();
        if !self.terminated() {
            let tr = *tcx.lang.get("Try").ok_or("no `Try`")?;
            let from_output = self.trait_method(tr, "from_output").ok_or("no `from_output`")?;
            let v = self.operand_of(value)?;
            let r = self.call_def(from_output, vec![t], vec![v], None)?;
            let o = self.operand_of(r)?;
            self.store(Operand { ty: t, v: o.v }, result)?;
        }
        self.goto(exit);
        self.b.at(exit);
        Ok(Pv::Val(self.load(result)?))
    }

    fn let_stmt(&mut self, s: NodeId) -> R<()> {
        let ast = self.body.ast;
        let sk: Vec<NodeId> = self.kids(s).into_iter().filter(|&c| ast.kind(c) != Kind::Keyword).collect();
        let pat = sk[0];
        let mut rest = &sk[1..];
        if rest.first().is_some_and(|&t| super::pat::is_type(ast.kind(t))) {
            rest = &rest[1..];
        }
        let Some(&init) = rest.first() else {
            // Declared, assigned later.
            return self.declare_bindings(pat);
        };
        let scope = self.block_scope();
        self.extend_temporaries(init, scope);
        if let Some(&els) = rest.get(1) {
            let p = self.scrutinee(init)?;
            let fail = self.new_block("let.else");
            let ok = self.new_block("let.ok");
            self.pat_match(pat, p, Some(fail))?;
            self.drops.pat_path = None;
            self.goto(ok);
            self.b.at(fail);
            let pending = std::mem::take(&mut self.drops.pending);
            self.expr(els)?;
            if !self.terminated() {
                self.b.unreachable();
            }
            self.b.at(ok);
            self.drops.pending = pending;
            return self.commit_bindings(scope);
        }
        if self.simple_binding(pat) {
            let o = self.operand(init)?;
            let t = self.ty(pat)?;
            let slot = self.temp(t)?;
            self.store(Operand { ty: t, v: o.v }, slot)?;
            let key = (self.body.k, self.body.f, pat);
            self.locals.insert(key, slot);
            if self.needs_drop(t) {
                let r = self.owned(slot, scope)?;
                self.drops.locals.insert(key, r);
            }
            return Ok(());
        }
        let p = self.scrutinee(init)?;
        self.bind_irrefutable(pat, p)?;
        self.drops.pat_path = None;
        self.commit_bindings(scope)
    }

    /// The place a pattern is matched against (`init` of a `let`, a
    /// `match`'s scrutinee): the part of a root it is, for moves out of it
    /// (`pat_path`).
    pub fn scrutinee(&mut self, init: NodeId) -> R<Place> {
        let p = self.place(init)?;
        self.drops.pat_path = self.move_path(init).unwrap_or(None);
        Ok(p)
    }

    /// Whether `pat` is `x` or `mut x`, binding by value.
    fn simple_binding(&self, pat: NodeId) -> bool {
        let ast = self.body.ast;
        ast.kind(pat) == Kind::IdentPat
            && self.res(pat).is_none()
            && self.body.tables.bindings.get(&pat) == Some(&crate::typeck::BindingMode::Value)
            && !self.body.tables.pat_derefs.contains_key(&pat)
            && ast.children(pat).iter().all(|&c| matches!(ast.kind(c), Kind::Keyword | Kind::Name))
    }

    /// Slots for the bindings of a pattern with no value yet.
    fn declare_bindings(&mut self, pat: NodeId) -> R<()> {
        let ast = self.body.ast;
        if ast.kind(pat) == Kind::IdentPat && self.res(pat).is_none() {
            let t = self.ty(pat)?;
            let slot = self.temp(t)?;
            let key = (self.body.k, self.body.f, pat);
            self.locals.insert(key, slot);
            if self.needs_drop(t) {
                let scope = self.block_scope();
                let r = self.new_root(slot, scope)?;
                self.drops.locals.insert(key, r);
            }
            return Ok(());
        }
        for c in self.kids(pat) {
            if super::pat::is_pattern(ast.kind(c)) {
                self.declare_bindings(c)?;
            }
        }
        Ok(())
    }

    pub fn bind_irrefutable(&mut self, pat: NodeId, p: Place) -> R<()> {
        if self.simple_binding(pat) {
            let t = self.ty(pat)?;
            if t == p.ty && p.meta.is_none() {
                // A slot of its own already (a parameter's).
                self.locals.insert((self.body.k, self.body.f, pat), p);
                return Ok(());
            }
        }
        self.pat_match(pat, p, None)
    }

    // ---- literals and paths ----

    fn literal(&mut self, n: NodeId) -> R<Operand> {
        let t = self.ty(n)?;
        self.literal_of(n, t)
    }

    /// The literal token of `n` as a value of type `t` (a pattern's
    /// literal has no type of its own recorded).
    pub(super) fn literal_of(&mut self, n: NodeId, t: Ty) -> R<Operand> {
        let tok = self.body.ast.token(n).0;
        let tcx = self.cx.tcx;
        match tcx.kind(t) {
            TyKind::Bool => {
                let i8t = self.i8t();
                let v = self.b.const_int(i8t, (tok == "true") as i64);
                Ok(Operand { ty: t, v: Val::Imm(v) })
            }
            TyKind::Char => {
                let c = parse_char(tok).ok_or_else(|| format!("bad character literal {tok}"))?;
                let i32t = self.b.module().types.int(32);
                let v = self.b.const_int(i32t, c as i64);
                Ok(Operand { ty: t, v: Val::Imm(v) })
            }
            TyKind::Int(_) | TyKind::Uint(_) => {
                let v = if tok.starts_with("b'") {
                    parse_char(&tok[1..]).ok_or_else(|| format!("bad byte literal {tok}"))? as u128
                } else {
                    parse_int(tok).ok_or_else(|| format!("bad integer literal {tok}"))?
                };
                let Repr::Imm(it) = self.repr(t)? else { return Err("integer not a scalar".into()) };
                let v = self.int_const(it, v);
                Ok(Operand { ty: t, v: Val::Imm(v) })
            }
            TyKind::Float(f) => {
                let v = self.float_const(tok, f)?;
                Ok(Operand { ty: t, v: Val::Imm(v) })
            }
            TyKind::Ref(_, inner) => {
                let bytes = parse_str(tok).ok_or_else(|| format!("bad string literal {tok}"))?;
                let len = bytes.len() as u64;
                let init = self.b.module().const_bytes(&bytes);
                let name = format!("{}.str.{}{}", self.fname, self.strings, if self.env_root.is_some() { ".once" } else { "" });
                self.strings += 1;
                let g = epitome_ir::module::Global::builder(&name).init(init).constant().linkage(Linkage::Private).align(1).build(self.b.module());
                let addr = self.b.module().global_value(g);
                match tcx.kind(inner) {
                    TyKind::Str => {
                        let l = self.usize_const(len);
                        Ok(self.fat(t, addr, l)?)
                    }
                    TyKind::Array(..) => Ok(Operand { ty: t, v: Val::Imm(addr) }),
                    // A byte string as a slice.
                    TyKind::Slice(_) => {
                        let l = self.usize_const(len);
                        Ok(self.fat(t, addr, l)?)
                    }
                    // `&CStr`: its bytes, with the NUL, as its slice.
                    TyKind::Adt(..) if tok.starts_with('c') => {
                        let l = self.usize_const(len);
                        Ok(self.fat(t, addr, l)?)
                    }
                    _ => Err("string literal of an unexpected type".into()),
                }
            }
            _ => Err(format!("literal {tok} of type {}", tcx.display(self.cx.r, t))),
        }
    }

    fn path_expr(&mut self, n: NodeId, path: NodeId) -> R<Pv> {
        let tcx = self.cx.tcx;
        if let Some(&(c, cargs)) = self.body.tables.consts.get(&n) {
            let cargs = self.sub_list(cargs);
            return self.constant(n, c, cargs);
        }
        match self.res(path) {
            Some(Res::Local(p)) => {
                let key = (self.body.k, self.body.f, *p);
                return self.local_place(key).map(Pv::Place);
            }
            Some(Res::Generic(gp)) => {
                // A const parameter: its argument's value.
                let pid = *tcx.param_at.get(&(self.body.k, self.body.f, *gp)).ok_or("generic parameter not found")?;
                let i = self.body.params.iter().position(|&x| x == pid).ok_or("const parameter not in scope")?;
                let TyKind::ConstArg(c) = tcx.kind(self.body.args[i]) else { return Err("const parameter without a value".into()) };
                let v = self.cx.lcx.eval_const(c, &Default::default()).ok_or_else(|| match tcx.const_of(c) {
                    crate::ty::Const::Expr(k, f, e) => format!("const argument the evaluator cannot work out: {}", self.cx.crates[k as usize].files[f as usize].ast.text(e)),
                    c => format!("const argument the evaluator cannot work out: {c:?}"),
                })?;
                let t = self.ty(n)?;
                let Repr::Imm(it) = self.repr(t)? else { return Err("const parameter of a type in memory".into()) };
                let v = self.int_const(it, v as u128);
                return Ok(Pv::Val(Operand { ty: t, v: Val::Imm(v) }));
            }
            Some(Res::Def(d)) if matches!(self.cx.r.defs[d.0 as usize].kind, DefKind::Static) => {
                let g = *self.cx.statics.get(d).ok_or("static not defined")?;
                let addr = static_address(&mut self.b, g);
                let t = self.ty(n)?;
                return Ok(Pv::Place(Place { addr, meta: None, ty: t }));
            }
            Some(Res::Def(d)) if matches!(self.cx.r.defs[d.0 as usize].kind, DefKind::ForeignStatic) => {
                let name = self.cx.symbol(*d, tcx.list(Vec::new()));
                let ptr = self.ptr_t();
                let _ = ptr;
                let t = self.ty(n)?;
                // `#[linkage = "extern_weak"] static f: Option<fn ...>`: its
                // value is the address of the symbol, null if nothing defines
                // it (as `std`'s `weak!` uses it).
                let (_, _, ast, node) = self.cx.def_ast(*d);
                if crate::session::attribute_value(ast, node, "linkage").as_deref() == Some("extern_weak") {
                    let g = match self.b.module().find_global(&name) {
                        Some(g) => g,
                        None => {
                            let i8t = self.i8t();
                            let mut g = epitome_ir::module::Global::variable(&name, i8t, None, false);
                            g.props.linkage = Linkage::ExternWeak;
                            self.b.module().add_global(g)
                        }
                    };
                    let addr = self.b.module().global_value(g);
                    return Ok(Pv::Val(Operand { ty: t, v: Val::Imm(addr) }));
                }
                let g = match self.b.module().find_global(&name) {
                    Some(g) => g,
                    None => {
                        let i8t = self.i8t();
                        let mut g = epitome_ir::module::Global::variable(&name, i8t, None, false);
                        g.props.linkage = Linkage::External;
                        self.b.module().add_global(g)
                    }
                };
                let addr = self.b.module().global_value(g);
                return Ok(Pv::Place(Place { addr, meta: None, ty: t }));
            }
            _ => {}
        }
        let t = self.ty(n)?;
        match tcx.kind(t) {
            // A function item, or a tuple constructor: no value.
            TyKind::FnDef(..) => Ok(Pv::Val(Operand { ty: t, v: Val::Zst })),
            TyKind::Adt(d, _) => {
                // A unit struct or variant.
                let v = self.variant_of_path(path, d).unwrap_or(0);
                let p = self.temp(t)?;
                self.set_variant(p, v)?;
                Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
            }
            _ if self.repr(t)? == Repr::Zst => Ok(Pv::Val(Operand { ty: t, v: Val::Zst })),
            _ => Err(format!("path `{}` is not supported", self.text(n))),
        }
    }

    /// The place of a local: its slot, or in a closure, what was captured.
    pub fn local_place(&mut self, key: (u32, u32, NodeId)) -> R<Place> {
        if let Some(&p) = self.locals.get(&key) {
            return Ok(p);
        }
        let (i, by_value) = *self.upvars.get(&key).ok_or("local has no slot")?;
        let env = self.env.ok_or("captured local outside a closure")?;
        let fp = self.field(env, 0, i)?;
        if by_value {
            return Ok(fp);
        }
        let o = self.load(fp)?;
        self.deref(o)
    }

    /// An `async` block's value: a future that has not started, holding what it captures.
    fn async_block_expr(&mut self, n: NodeId) -> R<Pv> {
        let tcx = self.cx.tcx;
        let t = self.ty(n)?;
        let (TyKind::AsyncBlock(c, _, _) | TyKind::GenBlock(c, _, _, _) | TyKind::Coroutine(c, _, _)) = tcx.kind(t) else { return Err("`async` block of no future type".into()) };
        let caps = self.cx.typeck.captures.get(&c).cloned().unwrap_or_default();
        let p = self.temp(t)?;
        let state = self.field(p, 0, 0)?;
        let i32t = self.b.module().types.int(32);
        let zero = self.int_const(i32t, 0);
        self.store_imm(zero, state.addr, 4);
        let ups = self.field(p, 0, 2)?;
        for (i, cap) in caps.iter().enumerate() {
            let key = (self.body.k, self.body.f, cap.local);
            let src = self.local_place(key)?;
            let fp = self.field(ups, 0, i)?;
            let o = if cap.by_value {
                self.move_local(key, src.ty)?;
                self.load(src)?
            } else {
                self.addr_of(src, fp.ty)?
            };
            self.store(Operand { ty: fp.ty, v: o.v }, fp)?;
        }
        Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
    }

    /// `yield e` in a `gen` body: the body returns `Some(e)`, to be resumed
    /// from here by the next call of `next`.
    fn yield_expr(&mut self, n: NodeId) -> R<Pv> {
        if !self.asy.as_ref().is_some_and(|a| a.gen_body || a.co) {
            return Err("`yield` outside a `gen` body".into());
        }
        let co = self.asy.as_ref().unwrap().co;
        let kids = self.kids(n);
        let ast = self.body.ast;
        let v = match kids.iter().copied().find(|&c| super::pat::is_expr(ast.kind(c))) {
            Some(e) => {
                let o = self.expr(e)?;
                self.operand_of(o)?
            }
            None => self.unit(),
        };
        let state = 3 + self.asy.as_ref().unwrap().awaits.len() as i64;
        self.set_state(state);
        self.co_yielding = co;
        let some = self.poll_value(Some(v));
        self.co_yielding = false;
        let some = some?;
        let suspend = self.b.current_block().ok_or("yield outside a block")?;
        self.ret_operand(some, false)?;
        let resume = self.new_block("yield.resume");
        self.b.at(resume);
        self.asy.as_mut().unwrap().awaits.push((state, resume));
        self.asy.as_mut().unwrap().suspends.push((state, suspend, resume));
        if co {
            // The value of `yield` is what the coroutine was resumed with.
            let rs = self.asy.as_ref().unwrap().rslot.ok_or("coroutine without a resume slot")?;
            let arg = self.load(rs)?;
            let keep = self.temp(rs.ty)?;
            self.store(arg, keep)?;
            return Ok(Pv::Val(self.load(keep)?));
        }
        Ok(Pv::Val(self.unit()))
    }

    /// `e.await` in an `async` body: the future is kept in a slot of the
    /// frame and polled until it is ready; if it is not, the body returns
    /// `Pending`, to be polled again from here.
    fn await_expr(&mut self, n: NodeId) -> R<Pv> {
        let tcx = self.cx.tcx;
        if self.asy.is_none() {
            return Err("`.await` outside an `async` body".into());
        }
        let kids = self.kids(n);
        let calls = self.body.tables.implicit.get(&n).cloned().ok_or("`.await` without its `poll`")?;
        let (poll, l) = *calls.first().ok_or("`.await` without its `poll`")?;
        let l = self.sub_list(l);
        let fut = self.expr(kids[0])?;
        // (A place awaited is moved out of: its own drop must not run again.)
        if let Pv::Place(p) = fut {
            self.move_out(kids[0], p)?;
        }
        let fut = self.operand_of(fut)?;
        let slot = self.temp(fut.ty)?;
        self.store(fut, slot)?;
        let (cxp, state) = {
            let a = self.asy.as_ref().unwrap();
            (a.cx, 3 + a.awaits.len() as i64)
        };
        let head = self.new_block("await.poll");
        self.goto(head);
        self.b.at(head);
        self.asy.as_mut().unwrap().awaits.push((state, head));
        let rm = tcx.mk(TyKind::Ref(Mutbl::Mut, fut.ty));
        let pin = Operand { ty: tcx.pin(rm), v: Val::Imm(slot.addr) };
        let ctx = *tcx.lang.get("Context").ok_or("no `Context`")?;
        let ctx_ref = tcx.mk(TyKind::Ref(Mutbl::Mut, tcx.mk(TyKind::Adt(ctx, tcx.list(Vec::new())))));
        let cxo = Operand { ty: ctx_ref, v: Val::Imm(cxp) };
        let r = self.call_def(poll, l, vec![pin, cxo], None)?;
        let rp = self.place_of(r)?;
        let ready = self.lang_variant(rp.ty, "Ready")?;
        let is_ready = self.test_variant(rp, ready)?;
        let done = self.new_block("await.ready");
        let wait = self.new_block("await.pending");
        self.b.cond_br(is_ready, done, wait);
        self.b.at(wait);
        self.set_state(state);
        let pending = self.poll_value(None)?;
        let suspend = self.b.current_block().ok_or("await outside a block")?;
        self.ret_operand(pending, false)?;
        self.asy.as_mut().unwrap().suspends.push((state, suspend, head));
        self.b.at(done);
        let vp = self.field(rp, ready, 0)?;
        let v = self.load(vp)?;
        // The future is finished: dropped now.
        self.drop_place(slot)?;
        Ok(Pv::Val(v))
    }

    /// A closure's value: its captures.
    fn closure_expr(&mut self, n: NodeId) -> R<Pv> {
        let t = self.ty(n)?;
        if let TyKind::Coroutine(..) = self.cx.tcx.kind(t) {
            return self.async_block_expr(n);
        }
        let TyKind::Closure(c, _, _) = self.cx.tcx.kind(t) else { return Err("closure of no closure type".into()) };
        let caps = self.cx.typeck.captures.get(&c).cloned().unwrap_or_default();
        let p = self.temp(t)?;
        for (i, cap) in caps.iter().enumerate() {
            let key = (self.body.k, self.body.f, cap.local);
            let src = self.local_place(key)?;
            let fp = self.field(p, 0, i)?;
            let o = if cap.by_value {
                self.move_local(key, src.ty)?;
                self.load(src)?
            } else {
                self.addr_of(src, fp.ty)?
            };
            self.store(Operand { ty: fp.ty, v: o.v }, fp)?;
        }
        Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
    }

    /// The variant a path names, in enum `d`.
    pub fn variant_of_path(&self, path: NodeId, d: DefId) -> Option<u32> {
        let tcx = self.cx.tcx;
        let adt = tcx.adts.get(&d)?;
        if adt.kind != AdtKind::Enum {
            return Some(0);
        }
        match self.res(path) {
            Some(Res::Def(v)) if self.cx.r.defs[v.0 as usize].kind == DefKind::Variant => {
                adt.variants.iter().position(|x| x.def == Some(*v)).map(|i| i as u32)
            }
            _ => {
                let ast = self.body.ast;
                let name = if ast.kind(path) == Kind::Path {
                    ast.children(path).iter().rev().find(|&&s| ast.kind(s) == Kind::Segment).map(|&s| ast.token(s).0)
                } else {
                    Some(ast.token(path).0)
                }?;
                self.variant_named(d, name)
            }
        }
    }

    /// The value of constant `c` at `cargs`: an integer the evaluator
    /// works out, or its initialiser lowered here.
    pub fn constant(&mut self, n: NodeId, c: DefId, cargs: Vec<Ty>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let item = match crate::mono::instance(self.cx.r, self.cx.crates, tcx, &mut self.solver, c, cargs) {
            Resolved::Item(Item::Const(d, l)) => (d, l),
            _ => return Err(format!("constant `{}` not resolved", self.text(n))),
        };
        let t = self.ty(n)?;
        if let Repr::Imm(it) = self.repr(t)?
            && tcx.tys(item.1).is_empty()
            && matches!(tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Bool | TyKind::Char)
            && let Some(v) = self.cx.lcx.eval_item(item.0).and_then(|v| v.int())
        {
            let v = self.int_const(it, v as u128);
            return Ok(Pv::Val(Operand { ty: t, v: Val::Imm(v) }));
        }
        // The value evaluated at compile time: a copy of it.
        let image = tcx.evaluated_const(item.0, item.1);
        if let Some(img) = image
            && !self.cx.const_eval
            && self.layout(t)?.size > 0
            && let Some(g) = self.image_global(&format!("epitome.value.{}.{:?}", item.0.0, item.1).replace(['(', ')'], "_"), &img, t)?
        {
            let addr = self.b.module().global_value(g);
            let p = self.temp(t)?;
            let from = self.load(Place { addr, meta: None, ty: t })?;
            self.store(from, p)?;
            return Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }));
        }
        // (One defined in terms of itself would be inlined for ever.)
        if self.const_depth >= 64 {
            return Err(format!("constant `{}` is defined in terms of itself", self.text(n)));
        }
        // Its initialiser, lowered in its own body.
        let (k, f, ast, node) = self.cx.def_ast(item.0);
        let init = ast.children(node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x))).ok_or("constant without a value")?;
        let saved = self.body.clone();
        self.body = Body {
            k,
            f,
            ast,
            types: &self.cx.typeck.types[k as usize][f as usize],
            tables: &self.cx.typeck.tables[k as usize][f as usize],
            params: tcx.all_params(item.0),
            args: tcx.tys(item.1).to_vec(),
        };
        self.const_depth += 1;
        let got = self.operand(init);
        self.const_depth -= 1;
        self.body = saved;
        let o = got?;
        Ok(Pv::Val(Operand { ty: t, v: o.v }))
    }

    /// The global holding the value `img` of type `t`, named `name`: made
    /// the first time.
    fn image_global(&mut self, name: &str, img: &super::image::Image, t: Ty) -> R<Option<GlobalId>> {
        let align = self.layout(t)?.align.max(1);
        let m = self.b.module();
        if let Some(g) = m.find_global(name) {
            return Ok(Some(g));
        }
        let Some(c) = super::image::constant(m, img, name) else { return Ok(None) };
        Ok(Some(epitome_ir::module::Global::builder(name).init(epitome_ir::module::Value::Const(c)).align(align).linkage(Linkage::Internal).constant().build(m)))
    }

    // ---- operators ----

    fn unary(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let tcx = self.cx.tcx;
        let ast = self.body.ast;
        if ast.kind(kids[0]) == Kind::Keyword {
            return Err("`box` is not supported".into());
        }
        let op = ast.token(kids[0]).0;
        if op == "*" {
            if let Some(&(m, margs)) = self.body.tables.methods.get(&n) {
                // `*x` through `Deref::deref(&x)`.
                let margs = self.sub_list(margs);
                let p = self.place(kids[1])?;
                let rt = tcx.mk(TyKind::Ref(Mutbl::Not, p.ty));
                let recv = self.addr_of(p, rt)?;
                let r = self.call_def(m, margs, vec![recv], None)?;
                let o = self.operand_of(r)?;
                return Ok(Pv::Place(self.deref(o)?));
            }
            // A box is dereferenced in place (a temporary if need be), so
            // that it is dropped (and freed) when its contents move out.
            let bt = self.ty(kids[1])?;
            if matches!(tcx.kind(bt), TyKind::Adt(d, _) if tcx.lang.get("owned_box") == Some(&d)) {
                let p = self.place(kids[1])?;
                let o = self.load(p)?;
                return Ok(Pv::Place(self.deref(o)?));
            }
            let o = self.operand(kids[1])?;
            return Ok(Pv::Place(self.deref(o)?));
        }
        let o = self.operand(kids[1])?;
        if !is_prim(tcx, o.ty)
            && let Some(&(m, margs)) = self.body.tables.methods.get(&n)
        {
            let margs = self.sub_list(margs);
            return self.call_def(m, margs, vec![o], None);
        }
        let v = self.imm(o)?;
        let r = match (op, tcx.kind(o.ty)) {
            ("-", TyKind::Float(_)) => self.b.fneg(v),
            ("-", _) => {
                let t = self.b.type_of(v);
                let z = self.b.const_int(t, 0);
                // (`-128i8` is one literal.)
                if ast.kind(kids[1]) != Kind::Literal {
                    self.overflow_check("sub", true, z, v);
                }
                self.b.sub(z, v)
            }
            ("!", TyKind::Bool) => {
                let t = self.b.type_of(v);
                let one = self.b.const_int(t, 1);
                self.b.xor(v, one)
            }
            ("!", _) => {
                let t = self.b.type_of(v);
                let ones = self.b.const_int(t, -1);
                self.b.xor(v, ones)
            }
            _ => return Err(format!("unary `{op}`")),
        };
        Ok(Pv::Val(Operand { ty: o.ty, v: Val::Imm(r) }))
    }

    fn binary(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let tcx = self.cx.tcx;
        let op = self.body.ast.text(kids[1]);
        let bool_t = tcx.mk(TyKind::Bool);
        match op.as_str() {
            "&&" | "||" => {
                let result = self.temp(bool_t)?;
                let a = self.operand(kids[0])?;
                let av = self.imm(a)?;
                self.store_imm(av, result.addr, 1);
                let rhs = self.new_block("rhs");
                let done = self.new_block("logic.end");
                let c = self.truthy(av);
                if op == "&&" {
                    self.b.cond_br(c, rhs, done);
                } else {
                    self.b.cond_br(c, done, rhs);
                }
                self.b.at(rhs);
                let bo = self.operand(kids[2])?;
                if !self.terminated() {
                    let bv = self.imm(bo)?;
                    self.store_imm(bv, result.addr, 1);
                }
                self.goto(done);
                self.b.at(done);
                return Ok(Pv::Place(result));
            }
            "=" => {
                // The right first, then the place.
                let o = self.operand(kids[2])?;
                let o = if let Val::Mem(_) = o.v {
                    // A copy, in case the place overlaps what it reads.
                    let t = self.temp(o.ty)?;
                    self.store(o, t)?;
                    self.load(t)?
                } else {
                    o
                };
                self.assign(kids[0], o)?;
                return Ok(Pv::Val(self.unit()));
            }
            _ => {}
        }
        let assign = op.ends_with('=') && !matches!(op.as_str(), "==" | "!=" | "<=" | ">=");
        let base = if assign { op.trim_end_matches('=') } else { op.as_str() };
        if assign {
            let rhs = self.operand(kids[2])?;
            let p = self.place(kids[0])?;
            if let Some(&(m, margs)) = self.body.tables.methods.get(&n)
                && !(is_prim(tcx, p.ty) && is_prim(tcx, rhs.ty))
            {
                let margs = self.sub_list(margs);
                let rt = tcx.mk(TyKind::Ref(Mutbl::Mut, p.ty));
                let recv = self.addr_of(p, rt)?;
                self.call_def(m, margs, vec![recv, rhs], None)?;
                return Ok(Pv::Val(self.unit()));
            }
            let a = self.load(p)?;
            self.check_arith(base, a, rhs)?;
            let r = self.arith(base, a, rhs)?;
            self.store(r, p)?;
            return Ok(Pv::Val(self.unit()));
        }
        let compare = matches!(base, "==" | "!=" | "<" | ">" | "<=" | ">=");
        if compare
            && let Some(&(m, margs)) = self.body.tables.methods.get(&n)
            && let (ta, tb) = (self.ty(kids[0])?, self.ty(kids[2])?)
            && !(is_prim(tcx, ta) && is_prim(tcx, tb))
        {
            // `PartialEq::eq(&a, &b)` and its relatives: the operands are
            // borrowed, not moved.
            let margs = self.sub_list(margs);
            let pa = self.place(kids[0])?;
            let pb = self.place(kids[2])?;
            let ra = tcx.mk(TyKind::Ref(Mutbl::Not, pa.ty));
            let rb = tcx.mk(TyKind::Ref(Mutbl::Not, pb.ty));
            let ra = self.addr_of(pa, ra)?;
            let rb = self.addr_of(pb, rb)?;
            return self.call_def(m, margs, vec![ra, rb], None);
        }
        let a = self.operand(kids[0])?;
        let b = self.operand(kids[2])?;
        if let Some(&(m, margs)) = self.body.tables.methods.get(&n)
            && !(is_prim(tcx, a.ty) && is_prim(tcx, b.ty))
        {
            let margs = self.sub_list(margs);
            if compare {
                // `PartialEq::eq(&a, &b)` and its relatives.
                let pa = self.place_of(Pv::Val(a))?;
                let pb = self.place_of(Pv::Val(b))?;
                let ra = tcx.mk(TyKind::Ref(Mutbl::Not, a.ty));
                let rb = tcx.mk(TyKind::Ref(Mutbl::Not, b.ty));
                let ra = self.addr_of(pa, ra)?;
                let rb = self.addr_of(pb, rb)?;
                return self.call_def(m, margs, vec![ra, rb], None);
            }
            return self.call_def(m, margs, vec![a, b], None);
        }
        if compare {
            let c = self.compare(base, a, b)?;
            let v = self.bool_of(c);
            return Ok(Pv::Val(Operand { ty: bool_t, v: Val::Imm(v) }));
        }
        self.check_arith(base, a, b)?;
        Ok(Pv::Val(self.arith(base, a, b)?))
    }

    /// `lhs = o`, where `lhs` may destructure: `(a, b) = ...`, `[x, _] =
    /// ...`, `_ = ...`.
    fn assign(&mut self, lhs: NodeId, o: Operand) -> R<()> {
        let ast = self.body.ast;
        match ast.kind(lhs) {
            Kind::Underscore => Ok(()),
            Kind::Paren => {
                let k = self.kids(lhs);
                self.assign(k[0], o)
            }
            Kind::Tuple | Kind::Array => {
                let src = self.place_of(Pv::Val(o))?;
                let elems = self.kids(lhs);
                let n = match self.cx.tcx.kind(src.ty) {
                    TyKind::Tuple(l) => self.cx.tcx.tys(l).len(),
                    TyKind::Array(_, c) => self.cx.lcx.eval_const(c, &Default::default()).ok_or("array length not known")? as usize,
                    _ => return Err("destructuring something not a tuple or array".into()),
                };
                let rest = elems.iter().position(|&e| ast.kind(e) == Kind::Range && self.kids(e).len() == 1);
                for (i, &e) in elems.iter().enumerate() {
                    if Some(i) == rest {
                        continue;
                    }
                    let fi = match rest {
                        Some(r) if i > r => n - (elems.len() - i),
                        _ => i,
                    };
                    let fp = self.field(src, 0, fi)?;
                    let v = self.load(fp)?;
                    self.assign(e, v)?;
                }
                Ok(())
            }
            Kind::StructExpr | Kind::Call => Err("destructuring assignment of a struct is not supported yet".into()),
            _ => {
                let p = self.place(lhs)?;
                // The value it held is dropped first.
                let mp = self.drop_before_assign(lhs, p)?;
                self.store(Operand { ty: p.ty, v: o.v }, p)?;
                if let Some(mp) = mp {
                    self.init(&mp)?;
                }
                Ok(())
            }
        }
    }

    pub fn signed(&self, t: Ty) -> bool {
        matches!(self.cx.tcx.kind(t), TyKind::Int(_))
    }

    /// The overflow check of an operator written as such (not of a
    /// wrapping intrinsic), while evaluating constants.
    pub(super) fn check_arith(&mut self, op: &str, a: Operand, b: Operand) -> R<()> {
        let kind = match op {
            "+" => "add",
            "-" => "sub",
            "*" => "mul",
            "<<" | ">>" => "shift",
            _ => return Ok(()),
        };
        if self.cx.const_eval && matches!(self.cx.tcx.kind(a.ty), TyKind::Int(_) | TyKind::Uint(_)) {
            let signed = self.signed(a.ty);
            let (x, y) = (self.imm(a)?, self.imm(b)?);
            self.overflow_check(kind, signed, x, y);
        }
        Ok(())
    }

    /// `a op b` on numbers (or `bool`s), wrapping.
    pub fn arith(&mut self, op: &str, a: Operand, b: Operand) -> R<Operand> {
        let tcx = self.cx.tcx;
        let x = self.imm(a)?;
        let mut y = self.imm(b)?;
        let float = matches!(tcx.kind(a.ty), TyKind::Float(_));
        let signed = self.signed(a.ty);
        if matches!(op, "<<" | ">>") {
            // The shift amount, at the left's width, masked as a release
            // build does.
            let (tx, ty) = (self.b.type_of(x), self.b.type_of(y));
            let bits = |b: &mut FunctionBuilder, t: TypeId| match b.module().types.get(t) {
                epitome_ir::types::Type::Int(n) => *n,
                _ => 64,
            };
            let (bx, by) = (bits(&mut self.b, tx), bits(&mut self.b, ty));
            if by > bx {
                y = self.b.trunc(y, tx);
            } else if by < bx {
                y = self.b.zext(y, tx);
            }
            let mask = self.b.const_int(tx, bx as i64 - 1);
            y = self.b.and(y, mask);
        }
        let v = match op {
            "+" if float => self.b.fadd(x, y),
            "-" if float => self.b.fsub(x, y),
            "*" if float => self.b.fmul(x, y),
            "/" if float => self.b.fdiv(x, y),
            "%" if float => self.b.binary(BinOp::FRem, x, y),
            "+" => self.b.add(x, y),
            "-" => self.b.sub(x, y),
            "*" => self.b.mul(x, y),
            "/" | "%" => {
                let t = self.b.type_of(y);
                let z = self.b.const_int(t, 0);
                let ok = self.b.icmp(ICmpPred::Ne, y, z);
                let div = op == "/";
                self.check(ok, if div { "panic_const_div_by_zero" } else { "panic_const_rem_by_zero" }, Vec::new())?;
                // `MIN / -1` overflows.
                if signed {
                    let bits = match self.b.module().types.get(t) {
                        epitome_ir::types::Type::Int(n) => *n,
                        _ => 64,
                    };
                    let min = self.int_const(t, 1u128 << (bits - 1));
                    let minus_one = self.b.const_int(t, -1);
                    let is_min = self.b.icmp(ICmpPred::Eq, x, min);
                    let is_minus_one = self.b.icmp(ICmpPred::Eq, y, minus_one);
                    let both = self.b.and(is_min, is_minus_one);
                    let i1 = self.b.module().types.int(1);
                    let t1 = self.b.const_int(i1, 1);
                    let ok = self.b.xor(both, t1);
                    self.check(ok, if div { "panic_const_div_overflow" } else { "panic_const_rem_overflow" }, Vec::new())?;
                }
                match (op, signed) {
                    ("/", true) => self.b.sdiv(x, y),
                    ("/", false) => self.b.udiv(x, y),
                    (_, true) => self.b.srem(x, y),
                    _ => self.b.urem(x, y),
                }
            }
            "&" => self.b.and(x, y),
            "|" => self.b.or(x, y),
            "^" => self.b.xor(x, y),
            "<<" => self.b.shl(x, y),
            ">>" if signed => self.b.ashr(x, y),
            ">>" => self.b.lshr(x, y),
            _ => return Err(format!("operator `{op}`")),
        };
        Ok(Operand { ty: a.ty, v: Val::Imm(v) })
    }

    /// `a op b` for a comparison, as an `i1`.
    pub fn compare(&mut self, op: &str, a: Operand, b: Operand) -> R<Value> {
        let tcx = self.cx.tcx;
        // Fat pointers: the address, then the metadata.
        if let TyKind::Ptr(_, pointee) | TyKind::Ref(_, pointee) = tcx.kind(a.ty)
            && self.is_unsized(pointee)?
        {
            let ps = self.cx.lcx.target.ptr_size;
            let ptr = self.ptr_t();
            let isz = self.isize_t();
            let pa = self.place_of(Pv::Val(a))?;
            let pb = self.place_of(Pv::Val(b))?;
            let (da, db) = (self.load_imm(ptr, pa.addr, ps), self.load_imm(ptr, pb.addr, ps));
            let (ma_at, mb_at) = (self.offset(pa.addr, ps), self.offset(pb.addr, ps));
            let (ma, mb) = (self.load_imm(isz, ma_at, ps), self.load_imm(isz, mb_at, ps));
            return Ok(match op {
                "==" => {
                    let (d, m) = (self.b.icmp(ICmpPred::Eq, da, db), self.b.icmp(ICmpPred::Eq, ma, mb));
                    self.b.and(d, m)
                }
                "!=" => {
                    let (d, m) = (self.b.icmp(ICmpPred::Ne, da, db), self.b.icmp(ICmpPred::Ne, ma, mb));
                    self.b.or(d, m)
                }
                _ => {
                    let ai = self.b.cast(epitome_ir::module::CastOp::PtrToInt, da, isz);
                    let bi = self.b.cast(epitome_ir::module::CastOp::PtrToInt, db, isz);
                    let p = match op {
                        "<" => ICmpPred::Ult,
                        ">" => ICmpPred::Ugt,
                        "<=" => ICmpPred::Ule,
                        _ => ICmpPred::Uge,
                    };
                    self.b.icmp(p, ai, bi)
                }
            });
        }
        let x = self.imm(a)?;
        let y = self.imm(b)?;
        if matches!(tcx.kind(a.ty), TyKind::Float(_)) {
            let p = match op {
                "==" => FCmpPred::Oeq,
                "!=" => FCmpPred::Une,
                "<" => FCmpPred::Olt,
                ">" => FCmpPred::Ogt,
                "<=" => FCmpPred::Ole,
                _ => FCmpPred::Oge,
            };
            return Ok(self.b.fcmp(p, x, y));
        }
        let signed = self.signed(a.ty);
        let p = match (op, signed) {
            ("==", _) => ICmpPred::Eq,
            ("!=", _) => ICmpPred::Ne,
            ("<", true) => ICmpPred::Slt,
            ("<", false) => ICmpPred::Ult,
            (">", true) => ICmpPred::Sgt,
            (">", false) => ICmpPred::Ugt,
            ("<=", true) => ICmpPred::Sle,
            ("<=", false) => ICmpPred::Ule,
            (_, true) => ICmpPred::Sge,
            _ => ICmpPred::Uge,
        };
        Ok(self.b.icmp(p, x, y))
    }

    /// `o as to`.
    pub fn cast(&mut self, o: Operand, to: Ty) -> R<Operand> {
        let tcx = self.cx.tcx;
        if o.ty == to {
            return Ok(o);
        }
        let from_k = tcx.kind(o.ty);
        let to_k = tcx.kind(to);
        // A field-less enum: its discriminant.
        if let TyKind::Adt(d, _) = from_k
            && tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Enum)
        {
            let p = self.place_of(Pv::Val(o))?;
            let dv = self.discriminant(p)?;
            let i64t = self.b.module().types.int(64);
            let dop = Operand { ty: tcx.mk(TyKind::Int(IntTy::I64)), v: Val::Imm(self.int_to(dv, i64t, true)) };
            return self.cast(dop, to);
        }
        if let TyKind::FnDef(d, l) = from_k {
            let f = self.fn_address(d, tcx.tys(l).to_vec())?;
            let fo = Operand { ty: tcx.mk(TyKind::Ptr(Mutbl::Not, tcx.unit())), v: Val::Imm(f) };
            return self.cast(fo, to);
        }
        let from_r = self.repr(o.ty)?;
        let to_r = self.repr(to)?;
        match (from_r, to_r) {
            (Repr::Imm(ft), Repr::Imm(tt)) => {
                let v = self.imm(o)?;
                let ptr = self.ptr_t();
                let is_float = |k: TyKind| matches!(k, TyKind::Float(_));
                let r = if ft == tt && !is_float(from_k) && !is_float(to_k) || ft == ptr && tt == ptr {
                    v
                } else if ft == ptr {
                    self.b.cast(CastOp::PtrToInt, v, tt)
                } else if tt == ptr {
                    self.b.cast(CastOp::IntToPtr, v, tt)
                } else if is_float(from_k) && is_float(to_k) {
                    let (fs, ts) = (self.layout(o.ty)?.size, self.layout(to)?.size);
                    if fs < ts {
                        self.b.cast(CastOp::FPExt, v, tt)
                    } else if fs > ts {
                        self.b.cast(CastOp::FPTrunc, v, tt)
                    } else {
                        v
                    }
                } else if is_float(from_k) && from_k == TyKind::Float(FloatTy::F128) {
                    self.f128_to_int(v, tt, self.signed(to))
                } else if is_float(to_k) && to_k == TyKind::Float(FloatTy::F128) {
                    // Through 128 bits, which the runtime converts.
                    let i128t = self.b.module().types.int(128);
                    let signed = self.signed(o.ty) || from_k == TyKind::Bool;
                    let w = self.int_to(v, i128t, self.signed(o.ty));
                    let op = if signed { CastOp::SIToFP } else { CastOp::UIToFP };
                    self.b.cast(op, w, tt)
                } else if is_float(from_k) {
                    // Saturating, as Rust's `as` is: out-of-range values
                    // give the nearest the integer holds, NaN gives 0.
                    let fbits = self.layout(o.ty)?.size * 8;
                    let ibits = self.layout(to)?.size * 8;
                    let name = format!("llvm.{}.sat.i{ibits}.f{fbits}", if self.signed(to) { "fptosi" } else { "fptoui" });
                    let g = self.b.module().declare(&name, tt, &[ft], false);
                    self.b.call(g, &[v]).unwrap()
                } else if is_float(to_k) {
                    let op = if self.signed(o.ty) { CastOp::SIToFP } else { CastOp::UIToFP };
                    self.b.cast(op, v, tt)
                } else {
                    let signed = self.signed(o.ty);
                    self.int_to(v, tt, signed)
                };
                Ok(Operand { ty: to, v: Val::Imm(r) })
            }
            (Repr::Mem, Repr::Imm(tt)) => {
                // A fat pointer made thin (or an address): its first word.
                let a = self.mem(o)?;
                let ptr = self.ptr_t();
                let v = self.load_imm(ptr, a, 8);
                let v = if tt == ptr { v } else { self.b.cast(CastOp::PtrToInt, v, tt) };
                Ok(Operand { ty: to, v: Val::Imm(v) })
            }
            (Repr::Mem, Repr::Mem) => Ok(Operand { ty: to, v: o.v }),
            (Repr::Imm(_), Repr::Mem) if self.pointee(o.ty).is_some() && self.pointee(to).is_some() => self.unsize(o, to),
            _ => Err(format!("cast from {} to {}", tcx.display(self.cx.r, o.ty), tcx.display(self.cx.r, to))),
        }
    }

    /// An `f128` cast to integer type `to`, saturating as Rust's `as` does
    /// (NaN gives 0), built from comparisons: the runtime converts through
    /// 128 bits, and the value is in range wherever that result is used.
    fn f128_to_int(&mut self, v: Value, to: TypeId, signed: bool) -> Value {
        let bits = match self.b.module().types.get(to) {
            epitome_ir::types::Type::Int(n) => *n,
            _ => 64,
        };
        let qt = self.b.type_of(v);
        let quad = |fx: &mut Self, b: u128| {
            let c = epitome_ir::module::Constant { ty: qt, kind: epitome_ir::module::ConstKind::Float(b) };
            Value::Const(fx.b.module().consts.intern(c))
        };
        // 2^k as a binary128, and -2^k.
        let pow2 = |k: u32| (k as u128 + 16383) << 112;
        let (lo, hi) = if signed { (pow2(bits - 1) | 1 << 127, pow2(bits - 1)) } else { (0, pow2(bits)) };
        let (lo, hi) = (quad(self, lo), quad(self, hi));
        let i128t = self.b.module().types.int(128);
        let op = if signed { CastOp::FPToSI } else { CastOp::FPToUI };
        let r = self.b.cast(op, v, i128t);
        let r = self.int_to(r, to, signed);
        let min = if signed { 1u128 << (bits - 1) } else { 0 };
        let max = if signed { (1u128 << (bits - 1)) - 1 } else if bits == 128 { u128::MAX } else { (1u128 << bits) - 1 };
        let (min, max) = (self.int_const(to, min), self.int_const(to, max));
        let zero = self.int_const(to, 0);
        let below = self.b.fcmp(FCmpPred::Olt, v, lo);
        let above = self.b.fcmp(FCmpPred::Oge, v, hi);
        let nan = self.b.fcmp(FCmpPred::Uno, v, v);
        let r = self.b.select(below, min, r);
        let r = self.b.select(above, max, r);
        self.b.select(nan, zero, r)
    }

    /// An integer made `to` wide (truncated, or extended by `signed`).
    pub fn int_to(&mut self, v: Value, to: TypeId, signed: bool) -> Value {
        let from = self.b.type_of(v);
        let bits = |b: &mut FunctionBuilder, t: TypeId| match b.module().types.get(t) {
            epitome_ir::types::Type::Int(n) => *n,
            _ => 64,
        };
        let (fb, tb) = (bits(&mut self.b, from), bits(&mut self.b, to));
        if fb == tb {
            v
        } else if fb > tb {
            self.b.trunc(v, to)
        } else if signed {
            self.b.sext(v, to)
        } else {
            self.b.zext(v, to)
        }
    }

    // ---- indexing, structs ----

    fn index(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let tcx = self.cx.tcx;
        if let Some(&(m, margs)) = self.body.tables.methods.get(&n) {
            // `*Index::index(&base, i)`.
            let margs = self.sub_list(margs);
            let p = self.place(kids[0])?;
            let rt = tcx.mk(TyKind::Ref(Mutbl::Not, p.ty));
            let recv = self.addr_of(p, rt)?;
            let i = self.operand(kids[1])?;
            let r = self.call_def(m, margs, vec![recv, i], None)?;
            let o = self.operand_of(r)?;
            return Ok(Pv::Place(self.deref(o)?));
        }
        let base = self.place(kids[0])?;
        let i = self.operand(kids[1])?;
        let iv = self.imm(i)?;
        Ok(Pv::Place(self.element(base, iv)?))
    }

    /// Element `i` of the array or slice at `base`, checked against its
    /// length.
    pub fn element(&mut self, base: Place, iv: Value) -> R<Place> {
        let tcx = self.cx.tcx;
        let (elem, len) = match tcx.kind(base.ty) {
            TyKind::Array(e, c) => {
                let n = self.cx.lcx.eval_const(c, &Default::default()).ok_or("array length not known")?;
                (e, self.usize_const(n as u64))
            }
            TyKind::Slice(e) => (e, base.meta.ok_or("slice without a length")?),
            TyKind::Str => (tcx.mk(TyKind::Uint(UintTy::U8)), base.meta.ok_or("str without a length")?),
            _ => return Err(format!("index of {}", tcx.display(self.cx.r, base.ty))),
        };
        let ok = self.b.icmp(ICmpPred::Ult, iv, len);
        let usize_t = tcx.mk(TyKind::Uint(UintTy::Usize));
        self.check(ok, "panic_bounds_check", vec![Operand { ty: usize_t, v: Val::Imm(iv) }, Operand { ty: usize_t, v: Val::Imm(len) }])?;
        let stride = self.layout(elem)?.size;
        let s = self.usize_const(stride);
        // An index is unsigned: its byte offset must not wrap (a pointer past the end of memory).
        self.overflow_check("mul", false, iv, s);
        let off = self.b.mul(iv, s);
        let i8t = self.i8t();
        let addr = self.b.gep(i8t, base.addr, &[off]);
        Ok(Place { addr, meta: None, ty: elem })
    }

    fn struct_expr(&mut self, n: NodeId, kids: &[NodeId], dest: Option<Place>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let ast = self.body.ast;
        let t = self.ty(n)?;
        let TyKind::Adt(d, _) = tcx.kind(t) else { return Err("struct literal of something not a struct".into()) };
        let adt = tcx.adts.get(&d).ok_or("not an ADT")?;
        let v = self.variant_of_path(kids[0], d).unwrap_or(0);
        let fields: Vec<&str> = adt.variants[v as usize].fields.iter().map(|f| f.name).collect();
        let union = adt.kind == AdtKind::Union;
        let p = self.slot(dest, t)?;
        let mut given = vec![false; fields.len()];
        for &f in &kids[1..] {
            let fk = self.kids(f);
            match ast.kind(f) {
                Kind::FieldInit => {
                    let name = ast.token(fk[0]).0;
                    let i = fields.iter().position(|&x| x == name).ok_or_else(|| format!("no field `{name}`"))?;
                    let o = match fk.get(1) {
                        Some(&e) if dest.is_some() && !union => {
                            let fp = self.field(p, v, i)?;
                            self.operand_into(e, fp, true)?;
                            given[i] = true;
                            continue;
                        }
                        Some(&e) => self.operand(e)?,
                        None => {
                            // `S { a }`: the local `a`.
                            match self.res(fk[0]) {
                                Some(Res::Local(lp)) => {
                                    let key = (self.body.k, self.body.f, *lp);
                                    let lp = self.local_place(key)?;
                                    self.move_local(key, lp.ty)?;
                                    self.load(lp)?
                                }
                                // A function or constant by that name.
                                _ => {
                                    let pv = self.path_expr(fk[0], fk[0])?;
                                    self.operand_of(pv)?
                                }
                            }
                        }
                    };
                    let fp = if union { Place { addr: p.addr, meta: None, ty: self.field_ty(t, 0, i)? } } else { self.field(p, v, i)? };
                    self.store(Operand { ty: fp.ty, v: o.v }, fp)?;
                    given[i] = true;
                }
                Kind::StructBase => {
                    let Some(&b) = fk.first() else { return Err("`..` without a base".into()) };
                    let bp = self.place(b)?;
                    let base = self.move_path(b)?;
                    for (i, g) in given.iter().enumerate() {
                        if !g {
                            let src = self.field(bp, v, i)?;
                            if self.needs_drop(src.ty)
                                && let Some(mp) = &base
                            {
                                let mut mp = mp.clone();
                                mp.path.push((v, i));
                                self.moved(&mp)?;
                            }
                            let o = self.load(src)?;
                            let dst = self.field(p, v, i)?;
                            self.store(o, dst)?;
                        }
                    }
                }
                _ => {}
            }
        }
        if !union {
            self.set_variant(p, v)?;
        }
        Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
    }

    /// A tuple struct or variant built from its fields.
    fn construct(&mut self, t: Ty, d: DefId, v: u32, args: Vec<Operand>) -> R<Pv> {
        let _ = d;
        let p = self.temp(t)?;
        for (i, o) in args.into_iter().enumerate() {
            let fp = self.field(p, v, i)?;
            self.store(Operand { ty: fp.ty, v: o.v }, fp)?;
        }
        self.set_variant(p, v)?;
        Ok(Pv::Val(Operand { ty: t, v: self.load(p)?.v }))
    }

    // ---- control flow ----

    /// Lowers condition `n`, falling through when it holds and jumping to
    /// `els` when not; `let` patterns in it bind as they match.
    pub fn cond(&mut self, n: NodeId, els: BlockId) -> R<()> {
        let ast = self.body.ast;
        let kids = self.kids(n);
        match ast.kind(n) {
            Kind::Binary if ast.text(kids[1]) == "&&" => {
                self.cond(kids[0], els)?;
                self.cond(kids[2], els)
            }
            Kind::Paren => self.cond(kids[0], els),
            Kind::Let => {
                // The scrutinee's temporaries and the bindings belong to
                // the scope around the condition (the `if`'s or `while`'s).
                let p = self.scrutinee(kids[1])?;
                self.pat_match(kids[0], p, Some(els))?;
                self.drops.pat_path = None;
                let scope = self.drops.scopes.len() - 1;
                self.commit_bindings(scope)
            }
            _ => {
                // A condition's temporaries are dropped once it is known.
                self.push_scope(false);
                let o = self.operand(n)?;
                if self.terminated() {
                    self.forget_scope();
                    return Ok(());
                }
                let v = self.imm(o)?;
                self.pop_scope()?;
                let c = self.truthy(v);
                let then = self.new_block("then");
                self.b.cond_br(c, then, els);
                self.b.at(then);
                Ok(())
            }
        }
    }

    fn if_expr(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let t = self.ty(n)?;
        let result = if self.repr(t)? == Repr::Zst { None } else { Some(self.temp(t)?) };
        let els = self.new_block("else");
        let join = self.new_block("if.end");
        // The condition's scope: what an `if let` binds, and its
        // scrutinee's temporaries, dropped after the `then` branch, or
        // before the `else` (as of edition 2024).
        let depth = self.drops.scopes.len();
        self.push_scope(false);
        self.cond(kids[0], els)?;
        let v = self.operand(kids[1])?;
        if let Some(p) = result
            && !self.terminated()
        {
            self.store(Operand { ty: t, v: v.v }, p)?;
        }
        self.drop_scope(depth)?;
        self.goto(join);
        self.b.at(els);
        self.drop_scope(depth)?;
        self.forget_scope();
        if let Some(&e) = kids.get(2) {
            let v = self.operand(e)?;
            if let Some(p) = result
                && !self.terminated()
            {
                self.store(Operand { ty: t, v: v.v }, p)?;
            }
        }
        self.goto(join);
        self.b.at(join);
        Ok(match result {
            Some(p) => Pv::Val(self.load(p)?),
            None => Pv::Val(Operand { ty: t, v: Val::Zst }),
        })
    }

    fn match_expr(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let ast = self.body.ast;
        let t = self.ty(n)?;
        let scrut = self.place(kids[0])?;
        let scrut_path = self.move_path(kids[0]).unwrap_or(None);
        let result = if self.repr(t)? == Repr::Zst { None } else { Some(self.temp(t)?) };
        let join = self.new_block("match.end");
        for &arm in &kids[1..] {
            if ast.kind(arm) != Kind::MatchArm {
                continue;
            }
            let ak = self.kids(arm);
            let next = self.new_block("arm.next");
            self.note(ak[0]);
            self.drops.pat_path = scrut_path.clone();
            self.pat_match(ak[0], scrut, Some(next))?;
            self.drops.pat_path = None;
            let mut i = 1;
            if let Some(&g) = ak.get(1)
                && ast.kind(g) == Kind::Guard
            {
                let ge = self.body.ast.children(g)[0];
                let pending = std::mem::take(&mut self.drops.pending);
                self.cond(ge, next)?;
                self.drops.pending = pending;
                i = 2;
            }
            // The arm's scope: its bindings, and its temporaries. Its
            // bindings move out of the scrutinee only now it has matched.
            self.push_scope(false);
            let scope = self.drops.scopes.len() - 1;
            self.commit_bindings(scope)?;
            if let Some(&body) = ak.get(i) {
                let v = self.operand(body)?;
                if let Some(p) = result
                    && !self.terminated()
                {
                    self.store(Operand { ty: t, v: v.v }, p)?;
                }
            }
            self.pop_scope()?;
            self.goto(join);
            self.b.at(next);
            self.drops.pending.clear();
        }
        // No arm matched: cannot happen.
        if !self.terminated() {
            self.b.unreachable();
        }
        self.b.at(join);
        Ok(match result {
            Some(p) => Pv::Val(self.load(p)?),
            None => Pv::Val(Operand { ty: t, v: Val::Zst }),
        })
    }

    fn for_expr(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let ast = self.body.ast;
        let tcx = self.cx.tcx;
        let rest: Vec<NodeId> = kids.iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword)).collect();
        let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
        let calls = self.body.tables.implicit.get(&n).cloned().ok_or("`for` without its calls")?;
        let [(into_iter, l1), (next, l2)] = calls[..] else { return Err("`for` without its calls".into()) };
        let l1 = self.sub_list(l1);
        let l2 = self.sub_list(l2);
        let src = self.operand(rest[1])?;
        let it = self.call_def(into_iter, l1, vec![src], None)?;
        let it = self.operand_of(it)?;
        let slot = self.temp(it.ty)?;
        self.store(it, slot)?;
        // The iterator, dropped after the loop.
        let outer = self.drops.scopes.len();
        self.push_scope(false);
        if self.needs_drop(it.ty) {
            self.owned(slot, outer)?;
        }
        let head = self.new_block("for");
        let exit = self.new_block("for.end");
        let done = self.new_block("for.done");
        self.goto(head);
        self.b.at(head);
        // Each item, and what the pattern binds of it, for one iteration.
        let depth = self.drops.scopes.len();
        self.push_scope(false);
        let rt = tcx.mk(TyKind::Ref(Mutbl::Mut, it.ty));
        let recv = self.addr_of(slot, rt)?;
        let item = self.call_def(next, l2, vec![recv], None)?;
        let item = self.place_of(item)?;
        let item_root = if self.needs_drop(item.ty) { Some(self.owned(item, depth)?) } else { None };
        let some = self.lang_variant(item.ty, "Some")?;
        let ok = self.test_variant(item, some)?;
        let body = self.new_block("for.body");
        self.b.cond_br(ok, body, done);
        self.b.at(body);
        let x = self.field(item, some, 0)?;
        match item_root {
            // What it binds moves out of the item.
            Some(r) => {
                self.drops.pat_path = Some(super::drop::MovePath { root: r, path: vec![(some, 0)] });
                self.pat_match(rest[0], x, None)?;
                self.drops.pat_path = None;
                self.commit_bindings(depth)?;
            }
            None => self.bind_irrefutable(rest[0], x)?,
        }
        self.loops.push(Breakable { label, block: false, exit, cont: Some(head), result: None, depth });
        let v = self.expr(rest[2])?;
        self.discard(v)?;
        self.loops.pop();
        self.drop_scope(depth)?;
        self.goto(head);
        self.b.at(done);
        self.drop_scope(depth)?;
        self.forget_scope();
        self.goto(exit);
        self.b.at(exit);
        self.pop_scope()?;
        Ok(Pv::Val(self.unit()))
    }

    fn try_expr(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let calls = self.body.tables.implicit.get(&n).cloned().ok_or("`?` without its calls")?;
        let [(branch, l1), (from_residual, l2)] = calls[..] else { return Err("`?` without its calls".into()) };
        let l1 = self.sub_list(l1);
        let l2 = self.sub_list(l2);
        let v = self.operand(kids[0])?;
        let cf = self.call_def(branch, l1, vec![v], None)?;
        let cf = self.place_of(cf)?;
        let cont = self.lang_variant(cf.ty, "Continue")?;
        let brk = self.lang_variant(cf.ty, "Break")?;
        let ok = self.test_variant(cf, cont)?;
        let go_on = self.new_block("try.ok");
        let bail = self.new_block("try.err");
        self.b.cond_br(ok, go_on, bail);
        self.b.at(bail);
        let residual = self.field(cf, brk, 0)?;
        let r = self.load(residual)?;
        let out = self.call_def(from_residual, l2, vec![r], None)?;
        match self.tries.last().copied() {
            // In a `try` block: its value.
            Some((exit, result, depth)) => {
                if !self.terminated() {
                    let o = self.operand_of(out)?;
                    self.store(Operand { ty: result.ty, v: o.v }, result)?;
                }
                self.drop_scopes_to(depth)?;
                self.goto(exit);
            }
            None => self.ret_value(out)?,
        }
        self.b.at(go_on);
        let f = self.field(cf, cont, 0)?;
        Ok(Pv::Val(self.load(f)?))
    }

    // ---- calls ----

    fn call_expr(&mut self, n: NodeId, kids: &[NodeId]) -> R<Pv> {
        let tcx = self.cx.tcx;
        let arg_nodes = self.kids(kids[1]);
        if let Some(&(m, margs)) = self.body.tables.methods.get(&n) {
            // A call through the `Fn` traits: `f(a, b)` is `Fn::call(&f,
            // (a, b))`.
            let margs = self.sub_list(margs);
            // `FnOnce::call_once` takes the callee by value: it is
            // dropped after the call.
            let once = self.cx.r.defs[m.0 as usize].name == "call_once";
            let callee = if once { Pv::Val(self.operand(kids[0])?) } else { self.expr(kids[0])? };
            let mut args = Vec::new();
            for &a in &arg_nodes {
                args.push(self.operand(a)?);
            }
            let callee = if once { Pv::Place(self.place_of(callee)?) } else { callee };
            let r = self.call_value(callee, margs, args, Some(m))?;
            // A closure that does not drop its own captures is dropped by
            // its caller; anything else taken by value is consumed by its
            // own `call_once`.
            if once
                && let Pv::Place(p) = callee
                && matches!(tcx.kind(p.ty), TyKind::Closure(..))
                && !self.closure_owns_env(p.ty)
            {
                let r = self.keep(r)?;
                self.drop_place(p)?;
                return Ok(r);
            }
            return Ok(r);
        }
        let ct = self.ty(kids[0])?;
        let mut args = Vec::new();
        for (i, &a) in arg_nodes.iter().enumerate() {
            // A `dyn` taken by value (`call_once(*self, args)` in `Box<dyn
            // FnOnce>`'s): moved out of where it is, and passed by address,
            // as its vtable's method takes it.
            if i == 0
                && let TyKind::FnDef(_, l) = tcx.kind(ct)
                && tcx.tys(l).first().is_some_and(|&t| matches!(tcx.kind(t), TyKind::Dyn(_)))
                && let at = self.ty(a)?
                && matches!(tcx.kind(at), TyKind::Dyn(_))
            {
                let p = self.place(a)?;
                self.move_out(a, p)?;
                args.push(self.addr_of(p, tcx.mk(TyKind::Ref(Mutbl::Mut, at)))?);
                continue;
            }
            args.push(self.operand(a)?);
        }
        match tcx.kind(ct) {
            TyKind::FnDef(d, l) => {
                let l = tcx.tys(l);
                match self.cx.r.defs[d.0 as usize].kind {
                    DefKind::Struct => {
                        let t = self.ty(n)?;
                        self.construct(t, d, 0, args)
                    }
                    DefKind::Variant => {
                        let t = self.ty(n)?;
                        let TyKind::Adt(e, _) = tcx.kind(t) else { return Err("variant of no enum".into()) };
                        let v = tcx.adts.get(&e).and_then(|a| a.variants.iter().position(|x| x.def == Some(d))).ok_or("no such variant")? as u32;
                        self.construct(t, d, v, args)
                    }
                    _ => self.call_def(d, l.to_vec(), args, Some(n)),
                }
            }
            TyKind::FnPtr(_) => {
                let callee = self.operand(kids[0])?;
                self.call_fn_ptr(callee, args)
            }
            // A closure called directly: through its place, so that what
            // an `FnMut` changes stays changed.
            TyKind::Closure(..) | TyKind::Ref(..) => {
                let callee = self.expr(kids[0])?;
                let r = self.call_value(callee, Vec::new(), args, None)?;
                // A closure that owns its captures when it is called (one
                // that moves one out) is consumed by the call: it is not
                // dropped again by the one that called it.
                if let Pv::Place(p) = callee
                    && matches!(tcx.kind(p.ty), TyKind::Closure(..))
                    && self.closure_owns_env(p.ty)
                {
                    let r = self.keep(r)?;
                    self.move_out(kids[0], p)?;
                    return Ok(r);
                }
                Ok(r)
            }
            _ => Err(format!("call of {}", tcx.display(self.cx.r, ct))),
        }
    }

    /// A call through the `Fn` traits of a value of type `callee.ty`.
    /// `method` is the `Fn` trait's method the call is (if known), for a
    /// callee with an impl of its own (`AssertUnwindSafe<F>`, `Box<F>`).
    fn call_value(&mut self, callee: Pv, margs: Vec<Ty>, args: Vec<Operand>, method: Option<DefId>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let mut place = self.place_of(callee)?;
        let outer = place;
        while let TyKind::Ref(..) = tcx.kind(place.ty) {
            let o = self.load(place)?;
            place = self.deref(o)?;
        }
        // A reference to a type with its own `Fn` impls (`&mut LinesMap`):
        // the blanket impl for references is the method the program
        // reached (and was collected), not the type's own method.
        if let Some(m) = method
            && margs.len() == 2
            && outer.ty != place.ty
            && !matches!(tcx.kind(place.ty), TyKind::FnDef(..) | TyKind::FnPtr(_) | TyKind::Closure(..) | TyKind::Dyn(_))
            && matches!(
                crate::mono::instance(self.cx.r, self.cx.crates, tcx, &mut self.solver, m, vec![outer.ty, margs[1]]),
                Resolved::Item(Item::Fn(..))
            )
        {
            place = outer;
        }
        match tcx.kind(place.ty) {
            // A tuple struct's or variant's constructor (`map_break(ControlFlow::Break)`):
            // the value built.
            TyKind::FnDef(d, l) if matches!(self.cx.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Variant) => {
                // The struct, or the enum the variant is in, at the same
                // arguments.
                let r = self.cx.r;
                let adt = match r.defs[d.0 as usize].kind {
                    DefKind::Struct => d,
                    _ => r.defs[d.0 as usize].parent.and_then(|m| r.modules[m.0 as usize].def).ok_or("a variant outside an enum")?,
                };
                let t = tcx.mk(TyKind::Adt(adt, l));
                let v = match tcx.kind(t) {
                    TyKind::Adt(e, _) if self.cx.r.defs[d.0 as usize].kind == DefKind::Variant => {
                        tcx.adts.get(&e).and_then(|a| a.variants.iter().position(|x| x.def == Some(d))).ok_or("no such variant")? as u32
                    }
                    _ => 0,
                };
                self.construct(t, d, v, args)
            }
            TyKind::FnDef(d, l) => self.call_def(d, tcx.tys(l).to_vec(), args, None),
            TyKind::FnPtr(_) => {
                let c = self.load(place)?;
                self.call_fn_ptr(c, args)
            }
            TyKind::Closure(c, _, l) => {
                let owner = *self.cx.typeck.closure_owners.get(&c).ok_or("closure without an owner")?;
                let decl = self.cx.fns.get(&Item::Closure(c, owner, l)).cloned().ok_or("closure was not declared")?;
                let rt = tcx.mk(TyKind::Ref(Mutbl::Mut, place.ty));
                let mut all = vec![Operand { ty: rt, v: Val::Imm(place.addr) }];
                all.extend(args);
                let g = decl.g;
                self.emit_call(&decl.abi, |b, a| b.call(g, a), all)
            }
            // `dyn Fn(A) -> B`: its method (`call`, `call_mut` or
            // `call_once`) through the vtable, the arguments as a tuple.
            TyKind::Dyn(dy) => {
                let tr = tcx.dyn_of(dy).traits.first().cloned().ok_or("`dyn` of no trait")?;
                let is = |l: &str| tcx.lang.get(l) == Some(&tr.def);
                let name = if is("fn") {
                    "call"
                } else if is("fn_mut") {
                    "call_mut"
                } else if is("fn_once") {
                    "call_once"
                } else {
                    return Err(format!("call of {}", tcx.display(self.cx.r, place.ty)));
                };
                let d = self.trait_method(tr.def, name).ok_or("`Fn` method not found")?;
                let tuple_t = *tcx.tys(tr.args).first().ok_or("`Fn` without its arguments")?;
                let tuple = self.temp(tuple_t)?;
                for (i, o) in args.into_iter().enumerate() {
                    let fp = self.field(tuple, 0, i)?;
                    self.store(Operand { ty: fp.ty, v: o.v }, fp)?;
                }
                let rt = tcx.mk(TyKind::Ref(Mutbl::Mut, place.ty));
                let recv = self.addr_of(place, rt)?;
                let t = self.load(tuple)?;
                self.dyn_call(d, vec![place.ty, tuple_t], vec![recv, t])
            }
            // Anything else with an impl of the trait (`AssertUnwindSafe<F>`,
            // `Box<F>`): its method, the arguments as a tuple.
            _ if let Some(m) = method
                && margs.len() == 2
                && matches!(
                    crate::mono::instance(self.cx.r, self.cx.crates, tcx, &mut self.solver, m, vec![place.ty, margs[1]]),
                    Resolved::Item(Item::Fn(..))
                ) =>
            {
                let name = self.cx.r.defs[m.0 as usize].name;
                let tuple_t = margs[1];
                let tuple = self.temp(tuple_t)?;
                for (i, o) in args.into_iter().enumerate() {
                    let fp = self.field(tuple, 0, i)?;
                    self.store(Operand { ty: fp.ty, v: o.v }, fp)?;
                }
                let recv = match name {
                    "call" => self.addr_of(place, tcx.mk(TyKind::Ref(Mutbl::Not, place.ty)))?,
                    "call_mut" => self.addr_of(place, tcx.mk(TyKind::Ref(Mutbl::Mut, place.ty)))?,
                    _ => self.load(place)?,
                };
                let t = self.load(tuple)?;
                self.call_def(m, vec![place.ty, tuple_t], vec![recv, t], None)
            }
            _ => Err(format!("call of {}", tcx.display(self.cx.r, place.ty))),
        }
    }

    pub fn call_fn_ptr(&mut self, callee: Operand, args: Vec<Operand>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let TyKind::FnPtr(s) = tcx.kind(callee.ty) else { return Err("not a function pointer".into()) };
        let sig = tcx.sig_of(s);
        let inputs: Vec<Ty> = tcx.tys(sig.inputs).to_vec();
        let abi = self.cx.abi(self.b.module(), inputs, sig.output, sig.variadic, matches!(sig.abi, crate::ty::Abi::C | crate::ty::Abi::CUnwind | crate::ty::Abi::System | crate::ty::Abi::SystemUnwind))?;
        let (ret, params) = Cx::ir_fn_type(self.b.module(), &abi);
        let fty = self.b.module().types.function(ret, &params, abi.variadic);
        let target = self.imm(callee)?;
        self.emit_call(&abi, |b, a| b.call_indirect(fty, target, a), args)
    }

    /// A call of kernel `f` (for the machine its `#[epitome::target]`
    /// names): its arguments as `u64`s, each with its kind (0 an integer,
    /// 1 an `f32`, 2 an `f64`; 3 a `&[T]` and 4 a `&mut [T]` of plain
    /// numbers, as three: the address, the length and the size of an
    /// element, copied into the machine's memory and, for 4, back), and
    /// `__epitome_launch` given the machine's image (the global
    /// `epitome.image.<machine>`, which the driver fills in) and the
    /// kernel's symbol; its result, converted back.
    fn launch(&mut self, f: DefId, args: Vec<Operand>) -> R<Pv> {
        let cx = self.cx;
        let tcx = cx.tcx;
        let (_, _, ast, node) = cx.def_ast(f);
        let machine = crate::device::kernel_target(ast, node).ok_or("not a kernel")?;
        let symbol = crate::device::kernel_symbol(&crate::mono::item_path(cx.r, tcx, f));
        let (_, output, _, _) = cx.signature(&mut self.solver, f, &[])?;
        let kind = |t: Ty| -> Option<u8> {
            match tcx.kind(t) {
                TyKind::Int(_) | TyKind::Uint(_) | TyKind::Bool | TyKind::Char => Some(0),
                TyKind::Float(crate::ty::FloatTy::F32) => Some(1),
                TyKind::Float(crate::ty::FloatTy::F64) => Some(2),
                _ => None,
            }
        };
        let i64t = self.b.module().types.int(64);
        let i32t = self.b.module().types.int(32);
        let i8t = self.i8t();
        // Plain data: numbers, and arrays of them, laid out alike on both
        // machines.
        fn plain(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
            match tcx.kind(t) {
                TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char => true,
                TyKind::Array(e, _) => plain(tcx, e),
                _ => false,
            }
        }
        let slice_of = |t: Ty| -> Option<(Mutbl, Ty)> {
            match tcx.kind(t) {
                TyKind::Ref(m, s) => match tcx.kind(s) {
                    TyKind::Slice(e) if plain(tcx, e) => Some((m, e)),
                    TyKind::Str => Some((m, tcx.mk(TyKind::Uint(UintTy::U8)))),
                    _ => None,
                },
                _ => None,
            }
        };
        let n = args.len();
        let words: usize = args.iter().map(|a| if slice_of(a.ty).is_some() { 3 } else { 1 }).sum();
        let slots = self.temp(tcx.mk(TyKind::Tuple(tcx.list(vec![tcx.mk(TyKind::Uint(UintTy::U64)); words.max(1)]))))?;
        let mut kinds = Vec::new();
        let mut word = 0;
        for a in args.iter() {
            if let Some((m, e)) = slice_of(a.ty) {
                let p = self.deref(*a)?;
                let len = p.meta.ok_or("a slice without its length")?;
                let size = self.layout(e)?.size;
                let addr = self.b.cast(CastOp::PtrToInt, p.addr, i64t);
                let size = self.usize_const(size);
                for (k, v) in [addr, len, size].into_iter().enumerate() {
                    let at = self.offset(slots.addr, 8 * (word + k) as u64);
                    self.store_imm(v, at, 8);
                }
                word += 3;
                kinds.push(if m == Mutbl::Mut { 4 } else { 3 });
                continue;
            }
            let k = kind(a.ty).ok_or_else(|| format!("a kernel argument of type {} (numbers and slices of them, so far)", tcx.display(cx.r, a.ty)))?;
            let i = word;
            word += 1;
            let v = self.imm(*a)?;
            let w = match k {
                1 => {
                    let b = self.b.bitcast(v, i32t);
                    self.b.zext(b, i64t)
                }
                2 => self.b.bitcast(v, i64t),
                _ if self.signed(a.ty) => self.b.sext(v, i64t),
                _ => {
                    let vt = self.b.type_of(v);
                    if vt == i64t { v } else { self.b.zext(v, i64t) }
                }
            };
            let p = self.offset(slots.addr, 8 * i as u64);
            self.store_imm(w, p, 8);
            kinds.push(k);
        }
        let ret = match tcx.kind(output) {
            TyKind::Tuple(l) if tcx.tys(l).is_empty() => 3,
            _ => kind(output).ok_or_else(|| format!("a kernel result of type {} (only numbers, so far)", tcx.display(cx.r, output)))?,
        };
        let ptr = self.ptr_t();
        let usize_t = self.isize_t();
        let image_name = format!("epitome.image.{machine}");
        let m = self.b.module();
        let image = match m.find_global(&image_name) {
            Some(g) => g,
            None => {
                let init = m.const_bytes(&[0]);
                epitome_ir::module::Global::builder(&image_name).init(init).constant().linkage(Linkage::Private).align(8).build(m)
            }
        };
        let image = m.global_value(image);
        let name = m.const_bytes(symbol.as_bytes());
        let name = epitome_ir::module::Global::builder(&format!("{}.kernel.{}", self.fname, self.strings)).init(name).constant().linkage(Linkage::Private).align(1).build(m);
        let name = m.global_value(name);
        let kinds_init = m.const_bytes(&kinds);
        let kinds = epitome_ir::module::Global::builder(&format!("{}.kinds.{}", self.fname, self.strings)).init(kinds_init).constant().linkage(Linkage::Private).align(1).build(m);
        let kinds = m.global_value(kinds);
        self.strings += 1;
        let hook = m.declare("__epitome_launch", i64t, &[ptr, ptr, usize_t, ptr, ptr, usize_t, i8t], false);
        let len = self.usize_const(symbol.len() as u64);
        let nargs = self.usize_const(n as u64);
        let rk = self.b.const_int(i8t, ret as i64);
        let got = self.b.call(hook, &[image, name, len, slots.addr, kinds, nargs, rk]).ok_or("`__epitome_launch` gave no value")?;
        if ret == 3 {
            return Ok(Pv::Val(self.unit()));
        }
        let Repr::Imm(rt) = self.repr(output)? else { return Err("a kernel result not a scalar".into()) };
        let v = match ret {
            1 => {
                let t = self.b.trunc(got, i32t);
                self.b.bitcast(t, rt)
            }
            2 => self.b.bitcast(got, rt),
            _ if rt == i64t => got,
            _ => self.b.trunc(got, rt),
        };
        Ok(Pv::Val(Operand { ty: output, v: Val::Imm(v) }))
    }

    /// The address of function `d` at `args`, as a value.
    pub fn fn_address(&mut self, d: DefId, args: Vec<Ty>) -> R<Value> {
        match crate::mono::instance(self.cx.r, self.cx.crates, self.cx.tcx, &mut self.solver, d, args) {
            Resolved::Item(it) => {
                let decl = self.cx.fns.get(&it).ok_or_else(|| format!("`{}` was not declared", self.cx.r.def_path(d)))?;
                let g = decl.g;
                Ok(self.b.module().global_value(g))
            }
            _ => Err(format!("address of `{}`", self.cx.r.def_path(d))),
        }
    }

    /// A call of `d` at `targs` with arguments `args` (each already of its
    /// parameter's type).
    pub fn call_def(&mut self, d: DefId, targs: Vec<Ty>, args: Vec<Operand>, _at: Option<NodeId>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let r = self.cx.r;
        if crate::mono::has_param_or_infer_list(tcx, &targs) {
            let a: Vec<String> = targs.iter().map(|&t| tcx.display(r, t)).collect();
            return Err(format!("call of `{}` with arguments not concrete: <{}>", r.def_path(d), a.join(", ")));
        }
        if crate::mono::is_drop_glue(tcx, d) {
            // What `drop_in_place` calls: the type's drop glue.
            let p = self.deref(*args.first().ok_or("drop glue without its pointer")?)?;
            self.drop_place(p)?;
            return Ok(Pv::Val(self.unit()));
        }
        let resolved = crate::mono::instance(r, self.cx.crates, tcx, &mut self.solver, d, targs.clone());
        // A target's vector intrinsic (`core::arch`'s `llvm.x86.*`), which
        // takes vectors as values: lowered here, lane by lane.
        if let Resolved::Item(Item::Foreign(f)) = resolved {
            let name = self.cx.symbol(f, tcx.list(Vec::new()));
            if name.starts_with("llvm.x86.") || name.starts_with("llvm.aarch64.") || name.starts_with("llvm.arm.") || name.split('.').any(|t| t.len() > 1 && t.starts_with('v') && t[1..].starts_with(|c: char| c.is_ascii_digit())) {
                let (_, output, _, _) = self.cx.signature(&mut self.solver, f, &[])?;
                if let Some(pv) = self.target_intrinsic(&name, &args, output)? {
                    return Ok(pv);
                }
            }
        }
        match resolved {
            // With `panic = "immediate-abort"`, a panic function aborts
            // first: the call is the abort, and the message it would have
            // made (and the code that formats it) is left out.
            // A kernel for another machine: launched, not called.
            Resolved::Item(Item::Fn(f, _)) if crate::device::kernel_target(self.cx.def_ast(f).2, self.cx.def_ast(f).3).is_some() => {
                self.launch(f, args)
            }
            Resolved::Item(Item::Fn(f, _)) if self.cx.immediate_abort && is_panic_fn(r, f) => {
                self.trap();
                Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }))
            }
            Resolved::Item(it @ (Item::Fn(f, _) | Item::Foreign(f))) => {
                let decl = self.cx.fns.get(&it).cloned().ok_or_else(|| {
                    if let Item::Foreign(_) = it
                        && let name = self.cx.symbol(f, tcx.list(Vec::new()))
                        && name.starts_with("llvm.")
                    {
                        return format!("`{name}` takes or gives vectors or aggregates (SIMD is not lowered yet)");
                    }
                    let a: Vec<String> = match it {
                        Item::Fn(_, l) => tcx.tys(l).into_iter().map(|t| tcx.display(r, t)).collect(),
                        _ => Vec::new(),
                    };
                    format!("`{}` was not declared at {}", r.def_path(f), a.join(", "))
                })?;
                let g = decl.g;
                self.emit_call(&decl.abi, |b, a| b.call(g, a), args)
            }
            Resolved::Item(Item::Intrinsic(f, l)) => {
                let l = tcx.tys(l);
                self.intrinsic(f, l.to_vec(), args)
            }
            Resolved::Builtin => self.builtin(d, targs, args),
            _ => Err(format!("call of `{}` not resolved", r.def_path(d))),
        }
    }

    /// A trait method with a built-in impl: `Clone` of a `Copy` type, the
    /// `Fn` traits of function items and pointers.
    fn builtin(&mut self, d: DefId, targs: Vec<Ty>, args: Vec<Operand>) -> R<Pv> {
        let tcx = self.cx.tcx;
        let name = self.cx.r.defs[d.0 as usize].name;
        let tr = crate::mono::trait_of(self.cx.r, d);
        if targs.first().is_some_and(|&t| matches!(tcx.kind(t), TyKind::Dyn(_))) {
            return self.dyn_call(d, targs, args);
        }
        // `FnPtr::addr`: the pointer, as an address.
        if name == "addr" && args.len() == 1 && matches!(tcx.kind(args[0].ty), TyKind::FnPtr(_)) {
            let unit = tcx.mk(TyKind::Tuple(tcx.list(Vec::new())));
            return Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Ptr(crate::ty::Mutbl::Not, unit)), v: args[0].v }));
        }
        // `Default` of a raw pointer: null.
        if name == "default" && args.is_empty() && targs.first().is_some_and(|&t| matches!(tcx.kind(t), TyKind::Ptr(..))) {
            let t = targs[0];
            let ptr = self.ptr_t();
            let z = self.b.module().const_zero(ptr);
            return Ok(Pv::Val(Operand { ty: t, v: Val::Imm(z) }));
        }
        // `From<!> for T`: its argument cannot exist.
        if name == "from" && args.len() == 1 && matches!(tcx.kind(args[0].ty), TyKind::Never) {
            self.b.unreachable();
            self.dead();
            return Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }));
        }
        if tr.is_some() && tr == tcx.lang.get("clone").copied() && name == "clone" {
            let p = self.deref(args[0])?;
            // A tuple's or closure's: each value's own `clone`
            // (`(Box<u8>, u8)`).
            let parts: Vec<Ty> = match tcx.kind(p.ty) {
                TyKind::Tuple(l) => tcx.tys(l).to_vec(),
                TyKind::Closure(c, _, l) => self.cx.lcx.upvar_tys(c, l).ok_or("closure captures not known")?,
                _ => Vec::new(),
            };
            if !parts.is_empty() {
                let tmp = self.temp(p.ty)?;
                for (i, t) in parts.into_iter().enumerate() {
                    let from = self.field(p, 0, i)?;
                    let into = self.field(tmp, 0, i)?;
                    // (What is borrowed is copied.)
                    let value = if matches!(tcx.kind(t), TyKind::Ref(..) | TyKind::Ptr(..)) {
                        self.load(from)?
                    } else {
                        let shared = tcx.mk(TyKind::Ref(Mutbl::Not, t));
                        let from = self.addr_of(from, shared)?;
                        let cloned = self.call_def(d, vec![t], vec![from], None)?;
                        let cloned = self.place_of(cloned)?;
                        self.load(cloned)?
                    };
                    self.store(value, into)?;
                }
                return Ok(Pv::Val(self.load(tmp)?));
            }
            // `*self`, copied.
            let o = self.load(p)?;
            let tmp = self.temp(o.ty)?;
            self.store(o, tmp)?;
            return Ok(Pv::Val(self.load(tmp)?));
        }
        // `Future::poll` of an `async` body: its function.
        if name == "poll"
            && args.len() == 2
            && let Some(&t0) = targs.first()
            && let TyKind::AsyncBlock(c, _, l) = tcx.kind(t0)
        {
            let owner = self.cx.async_owner(c).ok_or("async body without an owner")?;
            let decl = self.cx.fns.get(&Item::Closure(c, owner, l)).cloned().ok_or("async body was not declared")?;
            let recv = Operand { ty: tcx.mk(TyKind::Ref(Mutbl::Mut, t0)), v: args[0].v };
            let g = decl.g;
            return self.emit_call(&decl.abi, |b, a| b.call(g, a), vec![recv, args[1]]);
        }
        // `Coroutine::resume` of a coroutine: its function.
        if name == "resume"
            && args.len() == 2
            && let Some(&t0) = targs.first()
            && let TyKind::Coroutine(c, _, l) = tcx.kind(t0)
        {
            let owner = self.cx.async_owner(c).ok_or("coroutine without an owner")?;
            let decl = self.cx.fns.get(&Item::Closure(c, owner, l)).cloned().ok_or("coroutine body was not declared")?;
            // (`self: Pin<&mut Self>`: the pointer.)
            let recv = Operand { ty: tcx.mk(TyKind::Ref(Mutbl::Mut, t0)), v: args[0].v };
            let g = decl.g;
            return self.emit_call(&decl.abi, |b, a| b.call(g, a), vec![recv, args[1]]);
        }
        // `Iterator::next` of a `gen` body: its function.
        if name == "next"
            && args.len() == 1
            && let Some(&t0) = targs.first()
            && let TyKind::GenBlock(c, _, l, false) = tcx.kind(t0)
        {
            let owner = self.cx.async_owner(c).ok_or("async body without an owner")?;
            let decl = self.cx.fns.get(&Item::Closure(c, owner, l)).cloned().ok_or("async body was not declared")?;
            let recv = Operand { ty: tcx.mk(TyKind::Ref(Mutbl::Mut, t0)), v: args[0].v };
            let g = decl.g;
            return self.emit_call(&decl.abi, |b, a| b.call(g, a), vec![recv]);
        }
        if matches!(name, "call" | "call_mut" | "call_once") && args.len() == 2 {
            // The arguments come as a tuple.
            let tuple = self.place_of(Pv::Val(args[1]))?;
            let TyKind::Tuple(l) = tcx.kind(tuple.ty) else { return Err("`Fn` arguments not a tuple".into()) };
            let mut inner = Vec::new();
            for i in 0..tcx.tys(l).len() {
                let fp = self.field(tuple, 0, i)?;
                inner.push(self.load(fp)?);
            }
            if name == "call_once"
                && matches!(tcx.kind(args[0].ty), TyKind::Closure(..))
                && self.needs_drop(args[0].ty)
                && !self.closure_owns_env(args[0].ty)
            {
                // The callee, taken by value, is dropped after the call.
                let p = self.place_of(Pv::Val(args[0]))?;
                let r = self.call_value(Pv::Place(p), targs, inner, Some(d))?;
                let r = self.keep(r)?;
                self.drop_place(p)?;
                return Ok(r);
            }
            return self.call_value(Pv::Val(args[0]), targs, inner, Some(d));
        }
        Err(format!("built-in `{}` on {}", self.cx.r.def_path(d), targs.first().map(|&t| tcx.display(self.cx.r, t)).unwrap_or_default()))
    }

    /// Whether a value of `t` is a closure that drops its own captures (an
    /// `FnOnce` that moves out of them): its caller does not drop it after
    /// calling it.
    pub fn closure_owns_env(&mut self, t: Ty) -> bool {
        let tcx = self.cx.tcx;
        let TyKind::Closure(c, _, l) = tcx.kind(t) else { return false };
        let Some(&owner) = self.cx.typeck.closure_owners.get(&c) else { return false };
        match self.cx.owning.borrow().get(&Item::Closure(c, owner, l)) {
            Some(&b) => b,
            None => {
                self.unknown_closure = true;
                false
            }
        }
    }

    /// A call's result, copied if it is in memory (out of the way of what
    /// is dropped after the call).
    fn keep(&mut self, r: Pv) -> R<Pv> {
        let o = self.operand_of(r)?;
        if let Val::Mem(_) = o.v {
            let t = self.temp(o.ty)?;
            self.store(o, t)?;
            return Ok(Pv::Val(self.load(t)?));
        }
        Ok(Pv::Val(o))
    }

    /// The `&'static Location` a `#[track_caller]` callee is given: this
    /// function's own caller's, if it is `#[track_caller]` too, else where
    /// the call is (a method call's method name, an overloaded index's
    /// `[`, or the expression's start; for code a macro made, the macro's
    /// call).
    pub fn caller_location(&mut self) -> R<Value> {
        if let Some(v) = self.caller {
            return Ok(v);
        }
        let cx = self.cx;
        let (k, f, n) = self.site.unwrap_or((self.body.k, self.body.f, NodeId(0)));
        let file = &cx.crates[k as usize].files[f as usize];
        let ast = &file.ast;
        let mut i = match ast.kind(n) {
            Kind::MethodCall => ast.node(ast.children(n).get(1).copied().unwrap_or(n)).first as usize,
            // An overloaded index (`Index::index`): its `[`, as rustc has it.
            Kind::Index if cx.typeck.tables[k as usize][f as usize].methods.contains_key(&n) && ast.children(n).len() > 1 => {
                ast.node(ast.children(n)[1]).first as usize - 1
            }
            _ => ast.node(n).first as usize,
        };
        if !ast.tokens.get(i).is_some_and(|t| file.source.contains(t.0)) {
            i = ast.origin_of(i) as usize;
        }
        let (line, col) = match ast.tokens.get(i) {
            Some(t) if file.source.contains(t.0) => crate::source::line_col(&file.source.text, file.source.offset_of(t.0)),
            _ => (0, 0),
        };
        self.location_const(&crate::sysroot::remap(&file.source.name), line as u32, col as u32)
    }

    /// A `Location` of `file:line:col`, as a constant global (one for
    /// each place in the module).
    fn location_const(&mut self, file: &str, line: u32, col: u32) -> R<Value> {
        let tcx = self.cx.tcx;
        let name = format!("location.{:016x}.{line}.{col}", crate::hash::fnv(file.as_bytes()));
        if let Some(g) = self.b.module().find_global(&name) {
            return Ok(self.b.module().global_value(g));
        }
        let ld = *tcx.lang.get("panic_location").ok_or("no `Location`")?;
        let lt = tcx.mk(TyKind::Adt(ld, tcx.list(Vec::new())));
        let l = self.layout(lt)?;
        let (ptr, isz) = (self.ptr_t(), self.isize_t());
        let i32t = self.b.module().types.int(32);
        // The file's name, with a NUL after it (`Location::file_as_c_str`),
        // one for each file.
        let fname_name = format!("location.{:016x}.file", crate::hash::fnv(file.as_bytes()));
        let m = self.b.module();
        let fname = match m.find_global(&fname_name) {
            Some(g) => g,
            None => {
                let mut bytes = file.as_bytes().to_vec();
                bytes.push(0);
                let init = m.const_bytes(&bytes);
                epitome_ir::module::Global::builder(&fname_name).init(init).constant().linkage(Linkage::Private).align(1).build(m)
            }
        };
        use epitome_ir::module::{ConstKind, Constant};
        let Value::Const(addr) = m.global_value(fname) else { return Err("a global that is not a constant".into()) };
        let len = m.consts.intern(Constant::int(&m.types, isz, file.len() as i64));
        let line = m.consts.intern(Constant::int(&m.types, i32t, line as i64));
        let col = m.consts.intern(Constant::int(&m.types, i32t, col as i64));
        // `filename` (a `NonNull<str>`: address, length), `line`, `col`,
        // in the order the layout puts them.
        let ps = self.cx.lcx.target.ptr_size;
        let mut parts = vec![(l.offset(0), ptr, addr), (l.offset(0) + ps, isz, len), (l.offset(1), i32t, line), (l.offset(2), i32t, col)];
        parts.sort_by_key(|p| p.0);
        let mut at = 0u64;
        for &(off, t, _) in &parts {
            let size = if t == i32t { 4 } else { ps };
            if off != at.div_ceil(size) * size {
                return Err("`Location` laid out with padding".into());
            }
            at = off + size;
        }
        let m = self.b.module();
        let ty = m.types.struct_of(&parts.iter().map(|p| p.1).collect::<Vec<_>>());
        let init = Value::Const(m.consts.intern(Constant { ty, kind: ConstKind::Struct(parts.iter().map(|p| p.2).collect()) }));
        let g = epitome_ir::module::Global::builder(&name).init(init).constant().linkage(Linkage::Private).align(l.align).build(m);
        Ok(m.global_value(g))
    }

    /// Whether a callee given a value of type `t` cannot write through it:
    /// a scalar, or a shared reference to what has no interior mutability.
    fn readonly_arg(&mut self, t: Ty) -> bool {
        match self.cx.tcx.kind(t) {
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Never => true,
            TyKind::Ref(Mutbl::Not, p) => self.frozen(p, 3),
            _ => false,
        }
    }

    /// Whether a value of type `t` has no interior mutability (`depth`: how far to look).
    fn frozen(&mut self, t: Ty, depth: u32) -> bool {
        let tcx = self.cx.tcx;
        match tcx.kind(t) {
            TyKind::Bool | TyKind::Char | TyKind::Str | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Never | TyKind::Ref(..) | TyKind::Ptr(..) | TyKind::FnPtr(_) | TyKind::FnDef(..) => true,
            TyKind::Slice(e) | TyKind::Array(e, _) => self.frozen(e, depth),
            TyKind::Tuple(l) => tcx.tys(l).into_iter().all(|e| self.frozen(e, depth)),
            TyKind::Adt(d, _) if depth > 0 => {
                if tcx.lang.get("unsafe_cell") == Some(&d) || tcx.lang.get("unsafe_pinned") == Some(&d) {
                    return false;
                }
                let Some(adt) = tcx.adts.get(&d) else { return false };
                let counts: Vec<usize> = adt.variants.iter().map(|v| v.fields.len()).collect();
                for (v, n) in counts.into_iter().enumerate() {
                    for i in 0..n {
                        match self.field_ty(t, v as u32, i) {
                            Ok(ft) if self.frozen(ft, depth - 1) => {}
                            _ => return false,
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Emits a call with `abi`, passing `args`.
    pub fn emit_call(&mut self, abi: &super::FnAbi, call: impl FnOnce(&mut FunctionBuilder<'m>, &[Value]) -> Option<Value>, args: Vec<Operand>) -> R<Pv> {
        if self.terminated() {
            return Ok(Pv::Val(Operand { ty: abi.output, v: Val::Zst }));
        }
        let mut ir_args = Vec::new();
        // The `sret` and `byval` arguments, by index, with their types.
        let mut attrs = Vec::new();
        let mut ro_args = Vec::new();
        let dst = if abi.sret() {
            let p = self.temp(abi.output)?;
            if let Pass::Indirect { ty, .. } = abi.pass_ret {
                attrs.push((ir_args.len(), epitome_ir::module::Attr::Type { name: "sret".into(), ty }));
            }
            ir_args.push(p.addr);
            Some(p)
        } else {
            None
        };
        if args.len() < abi.args.len() || (!abi.variadic && args.len() != abi.args.len()) {
            return Err("wrong number of arguments".into());
        }
        for (i, o) in args.iter().enumerate() {
            match abi.pass.get(i) {
                // The C convention's pieces: the value copied to a slot
                // with room for them, and loaded from there.
                Some(Pass::Direct(pieces)) => {
                    let buf = self.pieces_slot(o.ty, pieces)?;
                    self.store(*o, Place { addr: buf, meta: None, ty: o.ty })?;
                    for &(off, ty) in pieces {
                        let at = self.offset(buf, off);
                        let v = self.load_piece(ty, at);
                        ir_args.push(v);
                    }
                    continue;
                }
                // System V's copy is the code generator's to make; any
                // other is the caller's.
                Some(Pass::Indirect { ty, byval: true }) => {
                    attrs.push((ir_args.len(), epitome_ir::module::Attr::Type { name: "byval".into(), ty: *ty }));
                    ir_args.push(self.mem(*o)?);
                    continue;
                }
                Some(Pass::Indirect { .. }) => {
                    let p = self.temp(o.ty)?;
                    self.store(*o, p)?;
                    ir_args.push(p.addr);
                    continue;
                }
                _ => {}
            }
            match abi.args.get(i) {
                Some(Repr::Zst) => {}
                Some(Repr::Imm(_)) => {
                    if self.asy.is_some() && self.readonly_arg(o.ty) {
                        ro_args.push(ir_args.len());
                    }
                    ir_args.push(self.imm(*o)?)
                }
                Some(Repr::Mem) => ir_args.push(self.mem(*o)?),
                // A variadic argument: as itself.
                None => match self.repr(o.ty)? {
                    Repr::Imm(_) => ir_args.push(self.imm(*o)?),
                    _ => return Err("variadic argument that is not a scalar".into()),
                },
            }
        }
        if abi.caller {
            ir_args.push(self.caller_location()?);
        }
        let got = call(&mut self.b, &ir_args);
        // (What the call cannot write through, for `frame.rs`.)
        for k in ro_args {
            attrs.push((k, epitome_ir::module::Attr::Str { key: super::frame::READONLY.to_vec(), value: None }));
        }
        if !attrs.is_empty()
            && let Some(bb) = self.b.current_block()
        {
            let f = self.b.function_mut();
            let last = *f.blocks[bb.index()].insts.last().expect("the call");
            if let Op::Call(c) = &mut f.insts[last.index()].op {
                for (k, a) in attrs {
                    c.args[k].attrs.push(a);
                }
            }
        }
        let tcx = self.cx.tcx;
        self.unwind_edge();
        if self.layout(abi.output)?.is_uninhabited() {
            self.b.unreachable();
            self.dead();
            return Ok(Pv::Val(Operand { ty: tcx.mk(TyKind::Never), v: Val::Zst }));
        }
        if let Pass::Direct(pieces) = &abi.pass_ret {
            let v = got.ok_or("call without a value")?;
            let buf = self.pieces_slot(abi.output, pieces)?;
            for (k, &(off, ty)) in pieces.iter().enumerate() {
                let e = if pieces.len() == 1 { v } else { self.b.extract_value(v, &[k as u32]) };
                let at = self.offset(buf, off);
                self.store_piece(e, ty, at);
            }
            return Ok(Pv::Val(Operand { ty: abi.output, v: Val::Mem(buf) }));
        }
        Ok(match (abi.ret, dst) {
            (Repr::Imm(_), _) => Pv::Val(Operand { ty: abi.output, v: Val::Imm(got.ok_or("call without a value")?) }),
            (Repr::Mem, Some(p)) => Pv::Val(Operand { ty: abi.output, v: Val::Mem(p.addr) }),
            _ => Pv::Val(Operand { ty: abi.output, v: Val::Zst }),
        })
    }
}

/// Whether `f` is one of `core`'s or `std`'s functions that start a panic
/// (each aborts first with `panic = "immediate-abort"`).
fn is_panic_fn(r: &crate::resolve::Resolver, f: DefId) -> bool {
    let p = r.def_path(f);
    p.starts_with("core::panicking::") || p == "std::panicking::begin_panic" || p == "std::panicking::begin_panic_handler"
}

/// The value of a float literal, without its suffix (`2.5f16`, `1e3`).
pub(crate) fn parse_float(tok: &str) -> Option<f64> {
    let t = ["f16", "f32", "f64", "f128"].iter().fold(tok, |t, s| t.strip_suffix(s).unwrap_or(t));
    let digits: String = t.chars().filter(|&c| c != '_').collect();
    digits.parse().ok()
}

/// The value of an integer literal, without its suffix.
pub(crate) fn parse_int(tok: &str) -> Option<u128> {
    let t: String = tok.chars().filter(|&c| c != '_').collect();
    let (radix, body) = if let Some(r) = t.strip_prefix("0x") {
        (16, r)
    } else if let Some(r) = t.strip_prefix("0o") {
        (8, r)
    } else if let Some(r) = t.strip_prefix("0b") {
        (2, r)
    } else {
        (10, t.as_str())
    };
    let end = body.find(|c: char| !c.is_digit(radix)).unwrap_or(body.len());
    u128::from_str_radix(&body[..end], radix).ok()
}

/// One escape or character at the start of `s`: the character and the
/// rest.
fn unescape_one(s: &str) -> Option<(u32, &str)> {
    let mut it = s.chars();
    let c = it.next()?;
    if c != '\\' {
        return Some((c as u32, it.as_str()));
    }
    let e = it.next()?;
    let rest = it.as_str();
    Some(match e {
        'n' => (10, rest),
        'r' => (13, rest),
        't' => (9, rest),
        '\\' => (92, rest),
        '0' => (0, rest),
        '\'' => (39, rest),
        '"' => (34, rest),
        'x' => (u32::from_str_radix(rest.get(..2)?, 16).ok()?, &rest[2..]),
        'u' => {
            let close = rest.find('}')?;
            let hex: String = rest[1..close].chars().filter(|&c| c != '_').collect();
            (u32::from_str_radix(&hex, 16).ok()?, &rest[close + 1..])
        }
        _ => return None,
    })
}

/// A character literal `'c'` (or byte literal without its `b`).
pub(crate) fn parse_char(tok: &str) -> Option<u32> {
    let body = tok.strip_prefix('\'')?;
    let end = body.rfind('\'')?;
    unescape_one(&body[..end]).map(|x| x.0)
}

/// The bytes of a string or byte string literal (raw or not).
pub(crate) fn parse_str(tok: &str) -> Option<Vec<u8>> {
    // `c"..."`: the bytes, `\x` escapes as bytes and other characters in
    // UTF-8, then a NUL.
    if let Some(t) = tok.strip_prefix('c') {
        let mut out = Vec::new();
        let raw = t.starts_with('r');
        let inner = parse_str(t)?;
        if raw {
            out = inner;
        } else {
            let body = t.strip_prefix('"')?;
            let body = &body[..body.rfind('"')?];
            let mut s = body;
            while !s.is_empty() {
                if let Some(rest) = s.strip_prefix("\\\n").or_else(|| s.strip_prefix("\\\r\n")) {
                    // Only these, not a form feed, as rustc skips.
                    s = rest.trim_start_matches([' ', '\t', '\n', '\r']);
                    continue;
                }
                let hex = s.starts_with("\\x");
                let (c, rest) = unescape_one(s)?;
                if hex {
                    out.push(c as u8);
                } else {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(char::from_u32(c)?.encode_utf8(&mut buf).as_bytes());
                }
                s = rest;
            }
        }
        out.push(0);
        return Some(out);
    }
    let byte = tok.starts_with('b');
    let t = tok.strip_prefix('b').unwrap_or(tok);
    if let Some(r) = t.strip_prefix('r') {
        let hashes = r.len() - r.trim_start_matches('#').len();
        let inner = &r[hashes..];
        let inner = inner.strip_prefix('"')?;
        let end = inner.rfind('"')?;
        return Some(inner.as_bytes()[..end].to_vec());
    }
    let inner = t.strip_prefix('"')?;
    let end = inner.rfind('"')?;
    let mut s = &inner[..end];
    let mut out = Vec::new();
    while !s.is_empty() {
        if let Some(rest) = s.strip_prefix("\\\n").or_else(|| s.strip_prefix("\\\r\n")) {
            // A line continuation: the newline and the next line's
            // leading whitespace go.
            s = rest.trim_start_matches([' ', '\t', '\n', '\r']);
            continue;
        }
        let (c, rest) = unescape_one(s)?;
        if byte {
            out.push(c as u8);
        } else {
            let ch = char::from_u32(c)?;
            let mut buf = [0u8; 4];
            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
        }
        s = rest;
    }
    Some(out)
}
