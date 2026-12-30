//! Loans: what a borrow keeps from being used (NLL, milestone 5).
//!
//! `Ty` has no regions, so a value's regions are kept as *slots*: one for
//! each place a lifetime can be in its type, in order (`&'a Vec<&'b T>` has
//! two: `'a`, `'b`; a struct has one for each lifetime parameter, then those
//! of its type arguments). Each local has, for each slot, the set of loans
//! its region may hold: a flow-sensitive stand-in for rustc's region
//! inference.
//!
//! - A borrow `r = &place` is a *loan*. `r`'s outer slot holds it; the rest
//!   hold what `place` holds. A reborrow `&*q` also holds what `q`'s outer
//!   slot holds.
//! - Copies and aggregates move sets between slots. A call's result gets what
//!   the signature (`regions::sig`) ties to it: an input slot and an output
//!   slot with the same lifetime or type parameter. `&mut` arguments get what
//!   other arguments tie to what they point to (`v.push(&x)`).
//! - A loan is *live* where a local that holds it is live (used later). An
//!   assignment to a variable ends the loans of what it pointed to.
//! - An access to a place (read, write, move, borrow, end of the variable's
//!   scope) conflicts with a live loan of an overlapping place: E0499, E0502,
//!   E0503, E0505, E0506, E0597, E0716; and what the return value holds that
//!   is local to the function is E0515.
//!
//! Where it is unsure it holds less (never more), so that what rustc
//! accepts is accepted.

use crate::error::{Code, ErrorKind};
use super::cfg::*;
use super::moves::Raw;
use crate::ast::NodeId;
use crate::hash::{FastMap, FastSet};
use crate::regions::sig::{self, FnRegions, RArg, RTy, Region};
use crate::regions::variance::{ParamKind, Variances};
use crate::resolve::{DefId, Resolver};
use crate::session::ParsedCrate;
use crate::ty::{ClosureId, Mutbl, ParamId, Ty, TyCtxt, TyKind};
use crate::typeck::Solver;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// What `check` needs besides the body: caches of what is read from the
/// source (signatures, fields) and of how many slots a type has.
pub struct Cx<'a, 's> {
    pub tcx: &'a TyCtxt<'s>,
    pub r: &'a Resolver<'s>,
    pub crates: &'a [ParsedCrate<'s>],
    pub var: &'a Variances,
    /// How each closure uses what it captured.
    pub closures: &'a FastMap<ClosureId, Vec<UpvarUse>>,
    /// For each closure parameter, whether its region is one the caller
    /// does not name (`F: FnOnce(&T)`): it stands for any lifetime.
    pub hr: &'a FastMap<ClosureId, Vec<bool>>,
    /// The declared parameter types of closures whose signature is known.
    pub hr_tys: &'a FastMap<ClosureId, Vec<RTy>>,
    /// For each crate, whether it is checked with polonius (`-Zpolonius`),
    /// which does not keep a loan live on paths where it is not used.
    pub polonius: Vec<bool>,
    /// Whether it is `-Zpolonius=next` (the alpha), which the region solver checks location-sensitively.
    pub polonius_alpha: Vec<bool>,
    /// Closures whose result may come from one of their arguments.
    pub ties: FastSet<ClosureId>,
    /// The requirements each closure body derived (docs/borrowck-closure-requirements.md).
    reqs: RefCell<FastMap<ClosureId, Vec<Req>>>,
    sigs: RefCell<FastMap<DefId, Option<Rc<FnRegions>>>>,
    fields: RefCell<FastMap<DefId, Option<Rc<Vec<Vec<RTy>>>>>>,
    adt_bnds: RefCell<FastMap<DefId, Option<Rc<sig::FnRegions>>>>,
    counts: RefCell<FastMap<Ty, u32>>,
    /// What the region solver found each closure body requires (`solver::shadow::Summary`).
    pub(crate) exports: RefCell<FastMap<ClosureId, Rc<crate::borrowck::solver::shadow::Summary>>>,
}

/// For each slot of `t`, whether it is a type parameter (or a projection of
/// one): a value that cannot hold a loan made in the body.
fn cx_param_slots(cx: &Cx<'_, '_>, t: Ty, out: &mut Vec<bool>) {
    let tcx = cx.tcx;
    let start = out.len();
    let want = cx.slots(t) as usize;
    match tcx.kind(t) {
        TyKind::Ref(_, i) => {
            out.push(false);
            cx_param_slots(cx, i, out);
        }
        TyKind::Adt(d, args) => {
            out.extend(std::iter::repeat_n(false, cx.lifetimes(d) as usize));
            for a in tcx.tys(args) {
                cx_param_slots(cx, a, out);
            }
        }
        TyKind::Tuple(l) => {
            for a in tcx.tys(l) {
                cx_param_slots(cx, a, out);
            }
        }
        TyKind::Array(e, _) | TyKind::Slice(e) | TyKind::Pat(e, _, _) => cx_param_slots(cx, e, out),
        TyKind::Param(_) => out.push(true),
        // (A generic associated type with a lifetime may hold what is lent.)
        TyKind::Projection(d, _) => out.push(!cx.has_lifetime_param(d)),
        _ => {}
    }
    out.resize(start + want, false);
}

impl<'a, 's> Cx<'a, 's> {
    pub fn new(tcx: &'a TyCtxt<'s>, r: &'a Resolver<'s>, crates: &'a [ParsedCrate<'s>], var: &'a Variances, closures: &'a FastMap<ClosureId, Vec<UpvarUse>>, hr: &'a FastMap<ClosureId, Vec<bool>>, hr_tys: &'a FastMap<ClosureId, Vec<RTy>>) -> Self {
        Cx { tcx, r, crates, var, closures, hr, hr_tys, polonius: Vec::new(), polonius_alpha: Vec::new(), ties: FastSet::default(), reqs: Default::default(), sigs: Default::default(), fields: Default::default(), adt_bnds: Default::default(), counts: Default::default(), exports: Default::default() }
    }

    pub(crate) fn sig(&self, d: DefId) -> Option<Rc<FnRegions>> {
        self.sigs.borrow_mut().entry(d).or_insert_with(|| sig::fn_regions(self.crates, self.r, self.tcx, d).map(Rc::new)).clone()
    }

    pub(crate) fn adt_fields(&self, d: DefId) -> Option<Rc<Vec<Vec<RTy>>>> {
        self.fields.borrow_mut().entry(d).or_insert_with(|| sig::adt_fields(self.crates, self.r, self.tcx, d).map(Rc::new)).clone()
    }

    /// What the ADT `d` declares about its parameters (`struct S<T: 'static>`).
    pub(crate) fn adt_bounds(&self, d: DefId) -> Option<Rc<sig::FnRegions>> {
        self.adt_bnds.borrow_mut().entry(d).or_insert_with(|| sig::adt_bounds(self.crates, self.r, self.tcx, d).map(Rc::new)).clone()
    }

    /// Whether the item `d` (an associated type) declares a lifetime parameter.
    fn has_lifetime_param(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        ast.child(def.node, crate::ast::Kind::Generics).is_some_and(|g| ast.children(g).iter().any(|&p| ast.kind(p) == crate::ast::Kind::LifetimeParam))
    }

    /// Whether the associated type `d` has a lifetime parameter with bounds (`'b: 'a`).
    fn has_bounded_lifetime_param(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        ast.child(def.node, crate::ast::Kind::Generics).is_some_and(|g| ast.children(g).iter().any(|&p| ast.kind(p) == crate::ast::Kind::LifetimeParam && ast.child(p, crate::ast::Kind::Bounds).is_some()))
    }

    pub(crate) fn lifetimes(&self, d: DefId) -> u32 {
        self.var.of(d).map_or(0, |ps| ps.iter().filter(|p| p.kind == ParamKind::Lifetime).count() as u32)
    }

    /// How many regions a value of type `t` has.
    pub(crate) fn slots(&self, t: Ty) -> u32 {
        if let Some(&n) = self.counts.borrow().get(&t) {
            return n;
        }
        let tcx = self.tcx;
        let n = match tcx.kind(t) {
            TyKind::Ref(_, i) => 1 + self.slots(i),
            TyKind::Adt(d, args) => self.lifetimes(d) + tcx.tys(args).into_iter().map(|a| self.slots(a)).sum::<u32>(),
            TyKind::Tuple(l) => tcx.tys(l).into_iter().map(|a| self.slots(a)).sum(),
            TyKind::Array(e, _) | TyKind::Slice(e) | TyKind::Pat(e, _, _) => self.slots(e),
            TyKind::Dyn(_)
            | TyKind::Param(_)
            | TyKind::Projection(..)
            | TyKind::Opaque(..)
            | TyKind::Closure(..)
            | TyKind::AsyncBlock(..)
            | TyKind::Coroutine(..)
            | TyKind::GenBlock(..) => 1,
            _ => 0,
        };
        self.counts.borrow_mut().insert(t, n);
        n
    }

    /// For each slot of `t`, whether `t` is invariant in it: a value of it
    /// cannot be given a region other than the one it has there.
    pub(crate) fn invariant_slots(&self, t: Ty, inv: bool, out: &mut Vec<bool>) {
        use crate::regions::variance::Variance;
        let tcx = self.tcx;
        let start = out.len();
        let want = self.slots(t) as usize;
        match tcx.kind(t) {
            TyKind::Ref(m, i) => {
                out.push(inv);
                self.invariant_slots(i, inv || m == Mutbl::Mut, out);
            }
            TyKind::Adt(d, args) => {
                if let Some(ps) = self.var.of(d) {
                    let lts: Vec<Variance> = ps.iter().filter(|p| p.kind == ParamKind::Lifetime).map(|p| p.variance).collect();
                    let tys: Vec<Variance> = ps.iter().filter(|p| p.kind == ParamKind::Type).map(|p| p.variance).collect();
                    for v in lts {
                        out.push(inv || v == Variance::Inv);
                    }
                    for (j, a) in tcx.tys(args).into_iter().enumerate() {
                        match tys.get(j) {
                            Some(Variance::Co) => self.invariant_slots(a, inv, out),
                            Some(Variance::Inv) => self.invariant_slots(a, true, out),
                            // (Contravariant or unused: not a slot it is tied by.)
                            _ => out.extend(std::iter::repeat_n(false, self.slots(a) as usize)),
                        }
                    }
                }
            }
            TyKind::Tuple(l) => {
                for a in tcx.tys(l) {
                    self.invariant_slots(a, inv, out);
                }
            }
            TyKind::Array(e, _) | TyKind::Slice(e) => self.invariant_slots(e, inv, out),
            _ => {}
        }
        out.resize(start + want, false);
    }

    /// Which of `d`'s lifetime and type parameters its `Drop` says
    /// `#[may_dangle]` of, in the order of its type's arguments.
    pub(crate) fn may_dangle(&self, d: DefId) -> (Vec<bool>, Vec<bool>) {
        use crate::ast::Kind;
        let cx = self;
        for i in &cx.tcx.impls {
            let is_drop = i.trait_ref.as_ref().is_some_and(|tr| cx.tcx.lang.get("drop") == Some(&tr.def));
            if !is_drop || !matches!(cx.tcx.kind(i.self_ty), TyKind::Adt(a, _) if a == d) {
                continue;
            }
            let def = &cx.r.defs[i.def.0 as usize];
            let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
            let Some(g) = ast.child(def.node, Kind::Generics) else { break };
            // The names of the parameters marked.
            let mut marked: Vec<&str> = Vec::new();
            for &p in ast.children(g) {
                let kids = ast.children(p);
                if !kids.iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains("may_dangle")) {
                    continue;
                }
                if let Some(&n) = kids.iter().find(|&&c| matches!(ast.kind(c), Kind::Lifetime | Kind::Name)) {
                    marked.push(ast.token(n).0);
                }
            }
            if marked.is_empty() {
                break;
            }
            let self_ty = ast.children(def.node).iter().rev().copied().find(|&c| ast.kind(c) == Kind::PathType);
            let args: Vec<NodeId> = self_ty
                .and_then(|t| ast.child(t, Kind::Path))
                .and_then(|p| last_segment(ast, p))
                .and_then(|s| ast.child(s, Kind::GenericArgs))
                .map(|g| ast.children(g).to_vec())
                .unwrap_or_default();
            let (mut lts, mut tys) = (Vec::new(), Vec::new());
            for a in args {
                match ast.kind(a) {
                    Kind::Lifetime => lts.push(marked.contains(&ast.token(a).0)),
                    Kind::AssocConstraint => {}
                    Kind::PathType => {
                        let simple = ast.child(a, Kind::Path).filter(|&p| ast.children(p).len() == 1).and_then(|p| last_segment(ast, p)).filter(|&s| ast.children(s).len() == 1);
                        tys.push(simple.is_some_and(|s| marked.contains(&ast.token(ast.children(s)[0]).0)));
                    }
                    _ => tys.push(false),
                }
            }
            return (lts, tys);
        }
        (Vec::new(), Vec::new())
    }

    pub(crate) fn is_box(&self, t: Ty) -> bool {
        matches!(self.tcx.kind(t), TyKind::Adt(d, _) if self.tcx.lang.get("owned_box") == Some(&d))
    }

    /// The type a projection goes to, from the type before it.
    pub(crate) fn after(&self, t: Ty, p: &Proj) -> Ty {
        match p {
            Proj::Deref => match self.tcx.kind(t) {
                TyKind::Ref(_, i) | TyKind::Ptr(_, i) => i,
                TyKind::Adt(..) if self.is_box(t) => self.tcx.tys(match self.tcx.kind(t) {
                    TyKind::Adt(_, l) => l,
                    _ => unreachable!(),
                })
                .first()
                .copied()
                .unwrap_or(t),
                _ => t,
            },
            Proj::Downcast(_) => t,
            Proj::Field(_, f) => *f,
            Proj::Index(_, e) | Proj::ConstIndex(_, _, e, _) | Proj::Subslice(_, _, _, e) => *e,
        }
    }
}

/// A symbol of a signature: what ties one slot to another.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Sym {
    Reg(Region),
    /// Slot `k` of the type given for a parameter.
    Par(ParamId, u32),
    /// Every slot of it.
    ParAny(ParamId),
}

impl Sym {
    fn ties(&self, o: &Sym) -> bool {
        match (self, o) {
            (Sym::Reg(a), Sym::Reg(b)) => a == b && !matches!(a, Region::Static | Region::Unknown | Region::Bound(_)),
            (Sym::Par(a, i), Sym::Par(b, j)) => a == b && i == j,
            (Sym::Par(a, _), Sym::ParAny(b)) | (Sym::ParAny(a), Sym::Par(b, _)) | (Sym::ParAny(a), Sym::ParAny(b)) => a == b,
            _ => false,
        }
    }
}

/// The symbols of each slot of a value of type `ty`, which the signature
/// type `t` describes: the two are walked together, so that what a
/// signature cannot say (an associated type, an opaque type) takes the
/// slots the type has.
pub(crate) fn desc(cx: &Cx, t: &RTy, ty: Ty, out: &mut Vec<Vec<Sym>>) {
    let start = out.len();
    let want = cx.slots(ty) as usize;
    let mentioned = |a: &[RArg]| -> Vec<Sym> {
        let mut v = Vec::new();
        let mut regs = Vec::new();
        for x in a {
            match x {
                RArg::Region(r) => v.push(Sym::Reg(*r)),
                RArg::Ty(t) => {
                    t.regions(&mut regs);
                    params(t, &mut v);
                }
                RArg::Const | RArg::Assoc(_) => {}
            }
        }
        v.extend(regs.into_iter().map(Sym::Reg));
        v
    };
    // Every slot of the type tied to what the signature type mentions.
    let broadcast = |syms: Vec<Sym>, out: &mut Vec<Vec<Sym>>| {
        for _ in 0..want {
            out.push(syms.clone());
        }
    };
    let tcx = cx.tcx;
    match (t, tcx.kind(ty)) {
        (RTy::Plain, _) | (RTy::Ptr(..), _) | (RTy::FnPtr(..), _) => {
            for _ in 0..want {
                out.push(Vec::new());
            }
        }
        (RTy::Ref(r, _, i), TyKind::Ref(_, ti)) => {
            out.push(vec![Sym::Reg(*r)]);
            desc(cx, i, ti, out);
        }
        (RTy::Slice(i), TyKind::Slice(ti)) | (RTy::Array(i), TyKind::Array(ti, _)) | (RTy::Slice(i), TyKind::Array(ti, _)) | (RTy::Array(i), TyKind::Slice(ti)) => desc(cx, i, ti, out),
        (RTy::Tuple(ts), TyKind::Tuple(l)) if ts.len() == tcx.tys(l).len() => {
            for (x, ti) in ts.iter().zip(tcx.tys(l)) {
                desc(cx, x, ti, out);
            }
        }
        (RTy::Adt(d, a), TyKind::Adt(d2, targs)) if *d == d2 => {
            // Lifetime arguments come first.
            let nl = cx.lifetimes(*d) as usize;
            let regions: Vec<Region> = a.iter().filter_map(|x| if let RArg::Region(r) = x { Some(*r) } else { None }).collect();
            if regions.len() != nl {
                return broadcast(mentioned(a), out);
            }
            out.extend(regions.into_iter().map(|r| vec![Sym::Reg(r)]));
            let rest: Vec<&RArg> = a.iter().filter(|x| !matches!(x, RArg::Region(_))).collect();
            for (x, ti) in rest.into_iter().zip(tcx.tys(targs)) {
                match x {
                    RArg::Ty(t) => desc(cx, t, ti, out),
                    _ => {
                        for _ in 0..cx.slots(ti) {
                            out.push(Vec::new());
                        }
                    }
                }
            }
        }
        (RTy::Param(p), _) => {
            for k in 0..want {
                out.push(vec![Sym::Par(*p, k as u32)]);
            }
        }
        (RTy::Dyn(r, bs), TyKind::Dyn(_)) => {
            // The object may run any destructor using what its lifetime and the
            // lifetimes of its trait arguments stand for.
            let mut v = vec![Sym::Reg(*r)];
            for b in bs {
                for x in &b.args {
                    if let RArg::Region(g) = x {
                        v.push(Sym::Reg(*g));
                    }
                }
            }
            out.push(v)
        }
        (RTy::Proj(a), _) => broadcast(mentioned(a), out),
        (RTy::Opaque(a, bs), _) => {
            let mut v = mentioned(a);
            for b in bs {
                // `Fn(A) -> B`: what it is given is not what it holds.
                let sugar = b.args.len() == 1 && matches!(&b.args[0], RArg::Ty(RTy::Tuple(_))) && b.assoc.iter().any(|(n, _)| n == "Output");
                if sugar {
                    continue;
                }
                v.extend(mentioned(&b.args));
                for (_, t) in &b.assoc {
                    v.extend(mentioned(&[RArg::Ty(t.clone())]));
                }
            }
            broadcast(v, out)
        }
        // A shape the signature and the type do not agree on.
        (other, _) => {
            let mut v = Vec::new();
            let mut regs = Vec::new();
            other.regions(&mut regs);
            params(other, &mut v);
            v.extend(regs.into_iter().map(Sym::Reg));
            broadcast(v, out)
        }
    }
    out.resize(start + want, Vec::new());
}

pub(crate) fn params(t: &RTy, out: &mut Vec<Sym>) {
    let args = |a: &[RArg], out: &mut Vec<Sym>| {
        for x in a {
            if let RArg::Ty(t) = x {
                params(t, out);
            }
        }
    };
    match t {
        RTy::Param(p) => out.push(Sym::ParAny(*p)),
        RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => params(i, out),
        RTy::Tuple(ts) => ts.iter().for_each(|x| params(x, out)),
        RTy::Adt(_, a) | RTy::Proj(a) => args(a, out),
        RTy::Dyn(_, bs) => bs.iter().for_each(|b| args(&b.args, out)),
        RTy::Opaque(a, bs) => {
            args(a, out);
            bs.iter().for_each(|b| args(&b.args, out));
        }
        RTy::FnPtr(_, i, o) => {
            i.iter().for_each(|x| params(x, out));
            params(o, out);
        }
        RTy::Plain => {}
    }
}

fn has_opaque(t: &RTy) -> bool {
    match t {
        RTy::Opaque(..) => true,
        RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => has_opaque(i),
        RTy::Tuple(ts) => ts.iter().any(has_opaque),
        RTy::Adt(_, a) | RTy::Proj(a) => a.iter().any(|x| matches!(x, RArg::Ty(t) if has_opaque(t))),
        _ => false,
    }
}

/// An `impl Trait` in `t` that names no lifetime (`+ 'a`, `Trait<'a>`).
fn hidden_opaque(t: &RTy) -> bool {
    match t {
        RTy::Opaque(..) => {
            let mut v = Vec::new();
            t.regions(&mut v);
            v.is_empty()
        }
        RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => hidden_opaque(i),
        RTy::Tuple(ts) => ts.iter().any(hidden_opaque),
        RTy::Adt(_, a) => a.iter().any(|x| matches!(x, RArg::Ty(t) if hidden_opaque(t))),
        _ => false,
    }
}

/// A set of loans, sorted.
type Set = Vec<u32>;

fn union_into(a: &mut Set, b: &[u32]) -> bool {
    if b.iter().all(|x| a.binary_search(x).is_ok()) {
        return false;
    }
    a.extend_from_slice(b);
    a.sort_unstable();
    a.dedup();
    true
}

/// What each local's regions hold.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
struct State {
    held: BTreeMap<u32, Vec<Set>>,
}

impl State {
    fn join(&mut self, o: &State) -> bool {
        let mut changed = false;
        for (l, slots) in &o.held {
            match self.held.get_mut(l) {
                Some(mine) => {
                    for (a, b) in mine.iter_mut().zip(slots) {
                        changed |= union_into(a, b);
                    }
                }
                None => {
                    self.held.insert(*l, slots.clone());
                    changed = true;
                }
            }
        }
        changed
    }

    fn kill(&mut self, ids: &[u32]) {
        if ids.is_empty() {
            return;
        }
        self.held.retain(|_, slots| {
            for s in slots.iter_mut() {
                s.retain(|x| !ids.contains(x));
            }
            slots.iter().any(|s| !s.is_empty())
        });
    }
}

struct Loan {
    place: Place,
    mutbl: Mutbl,
    node: NodeId,
    block: u32,
    idx: u32,
    /// For a borrow that is two-phase: the call that activates it (block,
    /// terminator), and the points between where it only reserves.
    act: Option<(u32, u32)>,
    reserved: std::collections::HashSet<(u32, u32)>,
    /// Behind a shared reference or a raw pointer: nothing can conflict.
    ignored: bool,
    /// Made by a closure capturing a variable.
    capture: bool,
    /// Not a borrow: what a parameter's region stands for (the caller's).
    universal: bool,
    /// For a capture: where the closure first uses the variable.
    use_node: Option<NodeId>,
    /// For a capture: the closure only goes through the variable's reference (`*x = 0`), never changes `x`.
    deref_only: bool,
    /// For a closure's parameter: the region of its declared type that this
    /// loan stands for (a `for<'x>` one, or one the closure's callee names).
    region: Option<Region>,
}

/// What a closure body needs of the regions it does not control, in the
/// creator's terms: one of `alts` must outlive `'static` (any one proves it).
#[derive(Clone, Debug)]
pub struct Req {
    alts: Vec<Region>,
    node: NodeId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Read,
    SharedBorrow,
    /// The reservation of a two-phase mutable borrow: as a shared one, but
    /// it is a mutable borrow that it conflicts with.
    Reserve,
    MutBorrow,
    Write,
    Move,
    Dead,
    /// The destructor of a value runs: it may use what its fields borrow.
    DropAt,
}

struct Access {
    place: Place,
    kind: Kind,
    node: NodeId,
    /// Of the place itself, not what it points through.
    shallow: bool,
}

/// Locals as a bit set.
#[derive(Clone, PartialEq, Eq)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(n: usize) -> Bits {
        Bits(vec![0; n.div_ceil(64)])
    }
    fn get(&self, i: u32) -> bool {
        self.0[(i / 64) as usize] >> (i % 64) & 1 == 1
    }
    fn set(&mut self, i: u32, v: bool) {
        if v {
            self.0[(i / 64) as usize] |= 1 << (i % 64);
        } else {
            self.0[(i / 64) as usize] &= !(1 << (i % 64));
        }
    }
    fn or(&mut self, o: &Bits) -> bool {
        let mut ch = false;
        for (a, b) in self.0.iter_mut().zip(&o.0) {
            let n = *a | *b;
            ch |= n != *a;
            *a = n;
        }
        ch
    }
}

const MAX_LOANS: usize = 1500;

pub fn check<'b, 's>(cx: &Cx<'_, 's>, cfg: &Cfg, solver: &mut Solver<'b, 's>, original: &dyn Fn(NodeId) -> bool) -> Vec<Raw> {
    // What a constant or static borrows is promoted to `'static`: only a
    // variable of its own body, borrowed in its value, is an error.
    let const_mode = matches!(
        cx.r.defs[cfg.owner.0 as usize].kind,
        crate::resolve::DefKind::Const | crate::resolve::DefKind::Static | crate::resolve::DefKind::AssocConst
    );
    // (What has a `Drop` impl is not promoted: its borrow ends it.)
    let mut droppy: FastSet<u32> = FastSet::default();
    {
        let mut seen: FastMap<Ty, bool> = FastMap::default();
        for b in cfg.reachable() {
            for st in &cfg.blocks[b.0 as usize].stmts {
                if let StmtKind::Assign(d, Rvalue::Aggregate(k, ops)) = &st.kind
                    && d.proj.is_empty()
                {
                    let mut tys = vec![d.ty];
                    if matches!(k, AggKind::Array | AggKind::Tuple) {
                        tys = ops.iter().map(|o| match o { Operand::Use(p) => p.ty, Operand::Const(_, t) => *t }).collect();
                    }
                    let mut has = false;
                    for t in tys {
                        has |= *seen.entry(t).or_insert_with(|| {
                            let mut stack = vec![t];
                            let mut any = false;
                            while let Some(t) = stack.pop() {
                                match cx.tcx.kind(t) {
                                    TyKind::Tuple(l) => stack.extend(cx.tcx.tys(l)),
                                    TyKind::Array(e, _) => stack.push(e),
                                    _ => any |= solver.has_drop_impl(t),
                                }
                            }
                            any
                        });
                    }
                    // (In a constant, an array of such is promoted: `Foo(&[Bar])`.)
                    if has && !(const_mode && matches!(k, AggKind::Array)) {
                        droppy.insert(d.local.0);
                    }
                }
            }
        }
    }
    // (In a constant, a borrow of what has a `Drop` impl is promoted too.)
    if const_mode {
        // (An element of an array in a constant is promoted with it.)
        for b in cfg.reachable() {
            for st in &cfg.blocks[b.0 as usize].stmts {
                if let StmtKind::Assign(_, Rvalue::Aggregate(AggKind::Array, ops)) = &st.kind {
                    for o in ops {
                        if let Operand::Use(q) = o {
                            droppy.remove(&q.local.0);
                        }
                    }
                }
            }
        }
    }
    if std::env::var_os("EPITOME_LOANS_TRACE").is_some() { eprintln!("check {}", cfg.name); }
    let mut an = An::new(cx, cfg, &droppy);
    an.const_mode = const_mode;
    an.original = Some(original);
    if an.loans.is_empty() || an.loans.len() > MAX_LOANS || cfg.blocks.len() * cfg.locals.len() > 40_000_000 {
        return Vec::new();
    }
    an.find_drop_loans(solver);
    an.drops(solver);
    an.liveness();
    an.flow();
    let stored = std::mem::take(&mut *an.stored.borrow_mut());
    an.flag_static(&stored, cfg.node);
    an.report(solver)
}

struct An<'a, 'c, 's> {
    /// What the parameters hold on entry.
    init: State,
    /// The body of a constant or static.
    const_mode: bool,
    /// Types the function says outlive `'static`: they hold no loans.
    static_proj: bool,
    static_params: Vec<ParamId>,
    /// The function returns an `impl Trait` with no lifetime bound.
    hidden_return: bool,
    /// Loans of a field (reached through a `Deref`, or returned) of a value with a `Drop` impl.
    drop_loans: FastMap<u32, bool>,
    /// Loans that are the fake borrow of a scrutinee, live through its guards.
    fake_loans: FastSet<u32>,
    /// Whether a node is written in the file (not made by a macro).
    original: Option<&'a dyn Fn(NodeId) -> bool>,
    trace: bool,
    /// What the calls of a closure the call site gave no signature (`|y| y`)
    /// were given: one region, so it comes out of every call of it.
    tied: std::cell::RefCell<FastMap<ClosureId, Set>>,
    /// Loans stored through a parameter's reference: what the caller sees, so
    /// they must outlive the function.
    stored: std::cell::RefCell<Vec<u32>>,
    /// Loans made by the captures of an `async` closure: what a call of it
    /// returns (its future) holds them, not the closure.
    async_loans: FastSet<u32>,
    /// Loans a conflict check leaves out (the later ones activated by the same call).
    skip: Vec<u32>,
    cx: &'a Cx<'c, 's>,
    cfg: &'a Cfg,
    loans: Vec<Loan>,
    /// The loan a statement makes: (block, statement) to loan.
    loan_at: FastMap<(u32, u32), u32>,
    /// The loans a closure capture makes.
    capture_loans: FastMap<(u32, u32), Vec<u32>>,
    /// Loans of each local's places.
    rooted: Vec<Vec<u32>>,
    /// Locals live on entry to each block.
    live_in: Vec<Bits>,
    /// What each block starts with.
    entry: Vec<Option<State>>,
    copy: FastMap<Ty, bool>,
    out: Vec<Raw>,
    /// Types whose drop reads the borrows they hold.
    drop_use: FastMap<Ty, Rc<Vec<bool>>>,
    /// For each local dropped where its drop reads what it borrows, the
    /// slots it reads.
    drop_slots: FastMap<u32, Rc<Vec<bool>>>,
    /// The drops (block, statement) of what may be set, that read them.
    drop_live: std::collections::HashSet<(u32, u32)>,
    /// The node of the first assignment to each local (for a temporary).
    def_node: FastMap<u32, NodeId>,
    /// Loans that flow into the return value on some path: NLL keeps them
    /// live on every path after the borrow (problem case 3).
    sticky: FastSet<u32>,
    /// Loans whose region, widened over where their holders were ever copied
    /// to, includes a local that is live later: kept while one is live.
    wide: FastMap<u32, Vec<u32>>,
    /// The sticky loans in scope at the point being checked.
    scope: Vec<u32>,
}

impl<'a, 'c, 's> An<'a, 'c, 's> {
    fn new(cx: &'a Cx<'c, 's>, cfg: &'a Cfg, droppy: &FastSet<u32>) -> Self {
        let owner_sig = cx.sig(cfg.owner);
        let static_proj = owner_sig.as_ref().is_some_and(|s| s.ty_outlives.iter().any(|(t, r)| *r == Region::Static && matches!(t, RTy::Proj(_))));
        let static_params = owner_sig
            .as_ref()
            .map(|s| s.ty_outlives.iter().filter_map(|(t, r)| if let (RTy::Param(p), Region::Static) = (t, r) { Some(*p) } else { None }).collect())
            .unwrap_or_default();
        let mut an = An {
            init: State::default(),
            const_mode: false,
            static_proj,
            static_params,
            drop_loans: FastMap::default(),
            fake_loans: FastSet::default(),
            sticky: FastSet::default(),
            wide: FastMap::default(),
            scope: Vec::new(),
            hidden_return: cfg.closure.is_none() && owner_sig.as_ref().is_some_and(|s| hidden_opaque(&s.output)),

            original: None,
            skip: Vec::new(),
            trace: std::env::var_os("EPITOME_LOANS_TRACE").is_some_and(|f| cfg.name.contains(f.to_str().unwrap_or(""))),
            tied: Default::default(),
            stored: Default::default(),
            async_loans: Default::default(),
            cx,
            cfg,
            loans: Vec::new(),
            loan_at: FastMap::default(),
            capture_loans: FastMap::default(),
            rooted: vec![Vec::new(); cfg.locals.len()],
            live_in: Vec::new(),
            entry: Vec::new(),
            copy: FastMap::default(),
            out: Vec::new(),
            def_node: FastMap::default(),
            drop_use: FastMap::default(),
            drop_slots: FastMap::default(),
            drop_live: Default::default(),
        };
        let promoted = promotable(cfg, cx, droppy);
        let mut call_args: FastSet<u32> = FastSet::default();
        for bd in &cfg.blocks {
            if let Some((Term::Call { args, .. }, _)) = &bd.term {
                for o in args {
                    if let Operand::Use(q) = o {
                        call_args.insert(q.local.0);
                    }
                }
            }
        }
        for b in cfg.reachable() {
            let data = &cfg.blocks[b.0 as usize];
            for (i, s) in data.stmts.iter().enumerate() {
                // A temporary is where it is made (`&{ .. }`: at the block, not
                // at what the block ends with).
                if let StmtKind::StorageLive(l) = &s.kind
                    && cfg.locals[l.0 as usize].kind == LocalKind::Temp
                {
                    an.def_node.entry(l.0).or_insert(s.node);
                }
                if let StmtKind::Assign(d, rv) = &s.kind {
                    an.def_node.entry(d.local.0).or_insert(s.node);
                    if let Rvalue::Ref(m, p) = rv {
                        let (act, reserved) = match s.two_phase && *m == Mutbl::Mut {
                            true => match an.reservation(b.0, i as u32, d.local) {
                                Some((pts, at)) => (Some(at), pts),
                                None => (None, Default::default()),
                            },
                            false => (None, Default::default()),
                        };
                        let fake = cfg.fakes.contains(&d.local);
                        let ignored = (an.behind_shared(p) && !fake)
                            || (cfg.locals[p.local.0 as usize].kind == LocalKind::Static && !cfg.thread_locals.contains(&p.local))
                            || cfg.promoted_temps.contains(&p.local)
                            // (A `Cell` constant borrowed for a call, `A.borrow()`, is not kept.)
                            || (cfg.cell_temps.contains(&p.local) && cfg.locals[d.local.0 as usize].kind == LocalKind::Temp && call_args.contains(&d.local.0))
                            || promoted.get(&p.local.0).is_some_and(|&empty_array| *m == Mutbl::Not || empty_array);
                        let id = an.loans.len() as u32;
                        an.rooted[p.local.0 as usize].push(id);
                        an.loans.push(Loan { place: p.clone(), mutbl: *m, node: p.at.unwrap_or(s.node), block: b.0, idx: i as u32, act, reserved, ignored, capture: false, universal: false, use_node: None, deref_only: false, region: None });
                        if cfg.fakes.contains(&d.local) {
                            an.fake_loans.insert(id);
                        }
                        an.loan_at.insert((b.0, i as u32), id);
                    }
                }
            }
            if let Some((Term::Call { dest, .. }, node)) = &data.term {
                an.def_node.entry(dest.local.0).or_insert(*node);
            }
            an.captures(b.0, &promoted);
        }
        an.universals();
        an.closure_regions();
        an
    }

    /// Each region of a parameter (that the signature does not make
    /// `'static`) is held, on entry, by a loan of the caller's.
    fn universals(&mut self) {
        let (cx, cfg) = (self.cx, self.cfg);
        if self.const_mode {
            return;
        }
        if let Some(c) = cfg.closure {
            // A closure's parameters the caller does not name: any lifetime.
            let Some(hr) = cx.hr.get(&c) else {
                // (A closure no function bounds: its `&dyn Trait` parameters, written,
                // have the object bound of the reference.)
                let ast = &cx.crates[cfg.krate as usize].files[cfg.file as usize].ast;
                let Some(ps) = ast.child(cfg.node, crate::ast::Kind::ClosureParams) else { return };
                for (i, &p) in ast.children(ps).iter().enumerate() {
                    let a = 2 + i;
                    let Some(&tn) = ast.children(p).iter().skip(1).find(|&&c| ast.kind(c) == crate::ast::Kind::RefType) else { continue };
                    if a > cfg.arg_count || cx.slots(cfg.locals[a].ty) < 2 || !sig::elided_object_ref(cx.crates, cx.r, cx.tcx, cfg.krate as usize, cfg.file as usize, tn) {
                        continue;
                    }
                    let ty = cfg.locals[a].ty;
                    let id = self.loans.len() as u32;
                    self.loans.push(Loan {
                        place: Place::local(Local(a as u32), ty),
                        mutbl: Mutbl::Not,
                        node: cfg.locals[a].node.unwrap_or(cfg.node),
                        block: 0,
                        idx: 0,
                        act: None,
                        reserved: Default::default(),
                        ignored: true,
                        capture: false,
                        universal: true,
                        use_node: None,
                        deref_only: false,
                        region: None,
                    });
                    let mut slots: Vec<Set> = vec![Vec::new(); cx.slots(ty) as usize];
                    slots[1] = vec![id];
                    self.init.held.insert(a as u32, slots);
                }
                return;
            };
            for (i, &is_hr) in hr.iter().enumerate() {
                let a = 2 + i;
                if !is_hr || a > cfg.arg_count || cx.slots(cfg.locals[a].ty) == 0 || !matches!(cx.tcx.kind(cfg.locals[a].ty), TyKind::Ref(..)) {
                    continue;
                }
                let ty = cfg.locals[a].ty;
                let id = self.loans.len() as u32;
                self.loans.push(Loan {
                    place: Place::local(Local(a as u32), ty),
                    mutbl: Mutbl::Not,
                    node: cfg.locals[a].node.unwrap_or(cfg.node),
                    block: 0,
                    idx: 0,
                    act: None,
                    reserved: Default::default(),
                    ignored: true,
                    capture: false,
                    universal: true,
                    use_node: None,
                    deref_only: false,
                    region: None,
                });
                let mut slots: Vec<Set> = vec![Vec::new(); cx.slots(ty) as usize];
                slots[0] = vec![id];
                self.init.held.insert(a as u32, slots);
            }
            return;
        }
        let Some(sig) = cx.sig(cfg.owner) else { return };
        for a in 1..=cfg.arg_count {
            let Some(rty) = sig.inputs.get(a - 1) else { continue };
            let ty = cfg.locals[a].ty;
            let mut ds = Vec::new();
            desc(cx, rty, ty, &mut ds);
            if ds.len() != cx.slots(ty) as usize {
                continue;
            }
            let mut slots: Vec<Set> = vec![Vec::new(); ds.len()];
            for (k, syms) in ds.iter().enumerate() {
                let [Sym::Reg(r @ (Region::Param(_) | Region::Elided(_) | Region::ImplAnon(_)))] = syms.as_slice() else { continue };
                if sig.outlives.iter().any(|(x, y)| x == r && *y == Region::Static) {
                    continue;
                }
                let id = self.loans.len() as u32;
                self.loans.push(Loan {
                    place: Place::local(Local(a as u32), ty),
                    mutbl: Mutbl::Not,
                    node: cfg.locals[a].node.unwrap_or(cfg.node),
                    block: 0,
                    idx: 0,
                    act: None,
                    reserved: Default::default(),
                    ignored: true,
                    capture: false,
                    universal: true,
                    use_node: None,
                    deref_only: false,
                    region: None,
                });
                slots[k] = vec![id];
            }
            if slots.iter().any(|x| !x.is_empty()) {
                self.init.held.insert(a as u32, slots);
            }
        }
    }

    /// The loans of the closure captures made in block `b`: a borrow of
    /// each part of a variable the closure uses, mutable if it changes it.
    fn captures(&mut self, b: u32, promoted: &FastMap<u32, bool>) {
        let cfg = self.cfg;
        // Before 2021 a closure takes the whole variable, not the parts of it it uses.
        let whole_var = matches!(self.cx.crates[cfg.krate as usize].edition, crate::lexer::Edition::E2015 | crate::lexer::Edition::E2018);
        let whole: Vec<Proj> = Vec::new();
        let data = &cfg.blocks[b as usize];
        let mut defs: FastMap<u32, u32> = FastMap::default();
        for (i, s) in data.stmts.iter().enumerate() {
            let StmtKind::Assign(d, rv) = &s.kind else { continue };
            if matches!(rv, Rvalue::CaptureRef(_)) && d.proj.is_empty() && !s.moved {
                defs.insert(d.local.0, i as u32);
            }
            let Rvalue::Aggregate(AggKind::Closure(c), ops) = rv else { continue };
            for (k, o) in ops.iter().enumerate() {
                let Operand::Use(t) = o else { continue };
                let (Some(&at), true) = (defs.get(&t.local.0), t.proj.is_empty()) else { continue };
                let StmtKind::Assign(_, Rvalue::CaptureRef(src)) = &data.stmts[at as usize].kind else { continue };
                let Some(u) = self.cx.closures.get(c).and_then(|v| v.get(k)) else { continue };
                if !u.used && !whole_var {
                    continue;
                }
                // An `async` block that only copies a shared reference takes a
                // reborrow of what it points to (rustc reborrows at the call), which
                // does not borrow the variable.
                if !whole_var && cfg.async_blocks.contains(c) && matches!(self.cx.tcx.kind(src.ty), TyKind::Ref(Mutbl::Not, _)) && !u.mutated {
                    continue;
                }
                // The parts used, and not those inside another.
                let mut paths: Vec<&Vec<Proj>> = u.paths.iter().collect();
                paths.sort_by_key(|p| p.len());
                let mut kept: Vec<&Vec<Proj>> = Vec::new();
                for p in paths {
                    if !kept.iter().any(|q| p.starts_with(q)) {
                        kept.push(p);
                    }
                }
                // (Not where it goes through a shared reference: what that holds is not
                // the variable's to conflict with.)
                let via_shared = kept.iter().any(|path| {
                    let mut t = src.ty;
                    for pr in path.iter() {
                        if *pr == Proj::Deref && matches!(self.cx.tcx.kind(t), TyKind::Ref(Mutbl::Not, _)) {
                            return true;
                        }
                        t = self.cx.after(t, pr);
                    }
                    false
                });
                if whole_var && !via_shared {
                    kept = vec![&whole];
                }
                let mut ids = Vec::new();
                for path in kept {
                    let mut place = src.clone();
                    for pr in path {
                        let ty = self.cx.after(place.ty, pr);
                        place = place.project(*pr, ty);
                    }
                    let ignored = self.behind_shared(&place) || (cfg.locals[place.local.0 as usize].kind == LocalKind::Static && !cfg.thread_locals.contains(&place.local)) || promoted.contains_key(&place.local.0);
                    let id = self.loans.len() as u32;
                    self.rooted[place.local.0 as usize].push(id);
                    let mutbl = if u.mutated { Mutbl::Mut } else { Mutbl::Not };
                    let use_node = self.capture_use(data.stmts[at as usize].node, src).or(u.first);
                    self.loans.push(Loan {
                        place: place.clone(),
                        mutbl,
                        node: data.stmts[at as usize].node,
                        block: b,
                        idx: at,
                        act: None,
                        reserved: Default::default(),
                        ignored,
                        capture: true,
                        universal: false,
                        use_node,
                        deref_only: !u.paths.is_empty() && u.paths.iter().all(|p| p.first() == Some(&Proj::Deref)),
                        region: None,
                    });
                    ids.push(id);
                    if cfg.async_closures.contains(c) {
                        self.async_loans.insert(id);
                    }
                }
                self.capture_loans.insert((b, at), ids);
            }
        }
    }

    /// The call that takes `holder` (a two-phase borrow's temporary) as an
    /// argument, following the code from the borrow while it is not
    /// branching, and the points on the way (where the borrow only
    /// reserves). `None` if the temporary is used any other way first.
    fn reservation(&self, mut b: u32, from: u32, holder: Local) -> Option<(std::collections::HashSet<(u32, u32)>, (u32, u32))> {
        let mut pts = std::collections::HashSet::new();
        let mut start = from as usize + 1;
        for _ in 0..64 {
            let data = &self.cfg.blocks[b as usize];
            for (i, s) in data.stmts.iter().enumerate().skip(start) {
                if let StmtKind::Assign(_, rv) = &s.kind
                    && rvalue_places(rv).iter().any(|p| p.local == holder)
                {
                    return None;
                }
                pts.insert((b, i as u32));
            }
            let n = data.stmts.len() as u32;
            pts.insert((b, n));
            match &data.term {
                Some((Term::Call { func, args, target, .. }, _)) => {
                    let direct = args.iter().any(|a| matches!(a, Operand::Use(p) if p.local == holder && p.proj.is_empty()));
                    if direct {
                        return Some((pts, (b, n)));
                    }
                    if matches!(func, Callee::Value(Operand::Use(p)) if p.local == holder) || args.iter().any(|a| matches!(a, Operand::Use(p) if p.local == holder)) {
                        return None;
                    }
                    b = (*target)?.0;
                }
                Some((Term::Goto(t), _)) => b = t.0,
                _ => return None,
            }
            start = 0;
        }
        None
    }

    /// Whether the two-phase borrow made by `s` has a call to activate it.
    fn has_activation(&self, s: &Stmt) -> bool {
        self.loans.iter().any(|l| std::ptr::eq(self.cfg.blocks[l.block as usize].stmts.get(l.idx as usize).map_or(std::ptr::null(), |x| x as *const Stmt), s) && l.act.is_some())
    }

    /// Whether `p` goes through a shared reference or a raw pointer.
    fn behind_shared(&self, p: &Place) -> bool {
        let mut t = self.cfg.locals[p.local.0 as usize].ty;
        for (k, pr) in p.proj.iter().enumerate() {
            if matches!(pr, Proj::Deref) && matches!(self.cx.tcx.kind(t), TyKind::Ref(Mutbl::Not, _) | TyKind::Ptr(..)) {
                // (What a closure captured by reference and changes is borrowed
                // mutably: its body's borrows of it conflict.)
                if k == 1
                    && p.local == Local(1)
                    && let (Some(c), Some(Proj::Field(i, _))) = (self.cfg.closure, p.proj.first())
                    && self.cx.closures.get(&c).and_then(|u| u.get(*i as usize)).is_some_and(|u| u.mutated)
                {
                    t = self.cx.after(t, pr);
                    continue;
                }
                return true;
            }
            t = self.cx.after(t, pr);
        }
        false
    }

    // ---- slots of places ----

    /// For each slot of `p`'s type, the slot of its local it is (`u32::MAX`
    /// if it is not one).
    fn place_slots(&self, p: &Place) -> Vec<u32> {
        let cx = self.cx;
        let mut ty = self.cfg.locals[p.local.0 as usize].ty;
        let mut idx: Vec<u32> = (0..cx.slots(ty)).collect();
        let mut variant = 0u32;
        let none = |n: u32| vec![u32::MAX; n as usize];
        for pr in &p.proj {
            let next = cx.after(ty, pr);
            let n = cx.slots(next);
            match pr {
                Proj::Deref => match cx.tcx.kind(ty) {
                    TyKind::Ref(..) => idx = idx.get(1..).map_or(none(n), |s| s.to_vec()),
                    TyKind::Ptr(..) => idx = none(n),
                    TyKind::Adt(d, _) if cx.is_box(ty) => {
                        let off = cx.lifetimes(d) as usize;
                        idx = idx.get(off..off + n as usize).map_or(none(n), |s| s.to_vec());
                    }
                    _ => idx = none(n),
                },
                Proj::Downcast(v) => variant = *v,
                Proj::Field(i, _) => {
                    idx = match cx.tcx.kind(ty) {
                        TyKind::Tuple(l) => {
                            let before: u32 = cx.tcx.tys(l).iter().take(*i as usize).map(|&t| cx.slots(t)).sum();
                            idx.get(before as usize..(before + n) as usize).map_or(none(n), |s| s.to_vec())
                        }
                        TyKind::Adt(d, args) => self.field_slots(d, args, variant, *i, next, &idx, n),
                        // (A closure's captures are one region.)
                        TyKind::Closure(..) => idx.first().map_or(none(n), |&f| vec![f; n as usize]),
                        _ => none(n),
                    };
                    variant = 0;
                }
                Proj::Index(..) | Proj::ConstIndex(..) | Proj::Subslice(..) => {
                    if idx.len() != n as usize {
                        idx = idx.get(..n as usize).map_or(none(n), |s| s.to_vec());
                    }
                }
            }
            ty = next;
        }
        idx
    }

    /// The slots of field `i` of variant `v` of an ADT value whose slots are
    /// `idx` (of its local).
    fn field_slots(&self, d: DefId, args: crate::ty::List, v: u32, i: u32, fty: Ty, idx: &[u32], n: u32) -> Vec<u32> {
        let cx = self.cx;
        let none = vec![u32::MAX; n as usize];
        let Some(fields) = cx.adt_fields(d) else { return none };
        let Some(rty) = fields.get(v as usize).and_then(|f| f.get(i as usize)) else { return none };
        let targs = cx.tcx.tys(args);
        let mut ds = Vec::new();
        desc(cx, rty, fty, &mut ds);
        let nl = cx.lifetimes(d);
        // Where each type argument's slots start.
        let mut starts = Vec::new();
        let mut at = nl;
        for &a in &targs {
            starts.push(at);
            at += cx.slots(a);
        }
        if ds.len() != n as usize {
            return none;
        }
        ds.into_iter()
            .enumerate()
            .map(|(k, syms)| match syms.first() {
                Some(Sym::Reg(Region::Param(k))) if *k < nl => idx.get(*k as usize).copied().unwrap_or(u32::MAX),
                Some(Sym::Par(p, k)) => {
                    let ai = cx.tcx.params[p.0 as usize].index as usize;
                    starts.get(ai).and_then(|s| idx.get((s + k) as usize)).copied().unwrap_or(u32::MAX)
                }
                // (A projection of a type parameter, `<A as Tr>::As`: taken to
                // be made of its slots, in order.)
                Some(Sym::ParAny(p)) => {
                    let ai = cx.tcx.params[p.0 as usize].index as usize;
                    match (starts.get(ai), targs.get(ai)) {
                        (Some(&s), Some(&a)) if (k as u32) < cx.slots(a) => idx.get(s as usize + k).copied().unwrap_or(u32::MAX),
                        _ => u32::MAX,
                    }
                }
                _ => u32::MAX,
            })
            .collect()
    }

    fn read(&self, st: &State, p: &Place) -> Vec<Set> {
        let n = self.cx.slots(p.ty) as usize;
        let Some(slots) = st.held.get(&p.local.0) else { return vec![Vec::new(); n] };
        let idx = self.place_slots(p);
        (0..n)
            .map(|k| match idx.get(k) {
                Some(&s) if s != u32::MAX => slots.get(s as usize).cloned().unwrap_or_default(),
                _ => Vec::new(),
            })
            .collect()
    }

    fn operand(&self, st: &State, o: &Operand) -> Vec<Set> {
        match o {
            Operand::Use(p) => self.read(st, p),
            Operand::Const(_, t) => vec![Vec::new(); self.cx.slots(*t) as usize],
        }
    }

    /// Replaces, or adds to, what `p`'s slots hold.
    fn write(&self, st: &mut State, p: &Place, vals: Vec<Set>, strong: bool, depth: u32) {
        if vals.iter().all(|v| v.is_empty()) && !strong {
            return;
        }
        let nslots = self.cx.slots(self.cfg.locals[p.local.0 as usize].ty) as usize;
        if p.proj.is_empty() && strong {
            if vals.iter().all(|v| v.is_empty()) {
                st.held.remove(&p.local.0);
            } else {
                let mut v = vals;
                v.resize(nslots, Vec::new());
                st.held.insert(p.local.0, v);
            }
            return;
        }
        let idx = self.place_slots(p);
        let slots = st.held.entry(p.local.0).or_insert_with(|| vec![Vec::new(); nslots]);
        for (k, v) in vals.iter().enumerate() {
            if let Some(&s) = idx.get(k)
                && s != u32::MAX
                && let Some(t) = slots.get_mut(s as usize)
            {
                union_into(t, v);
            }
        }
        // Through a reference: the places it borrows hold it too.
        if depth < 4
            && let Some(d) = self.first_deref_of_ref(p)
        {
            let prefix = Place { local: p.local, proj: p.proj[..d].to_vec(), ty: self.prefix_ty(p, d), at: None };
            let outer = self.read(st, &prefix).first().cloned().unwrap_or_default();
            for l in outer {
                let loan = &self.loans[l as usize];
                if loan.universal {
                    // What is stored in the caller's data lasts beyond the body.
                    let mut st_ids = self.stored.borrow_mut();
                    for v in &vals {
                        for &x in v {
                            if !self.loans[x as usize].universal && !st_ids.contains(&x) {
                                st_ids.push(x);
                            }
                        }
                    }
                    continue;
                }
                let mut proj = loan.place.proj.clone();
                proj.extend_from_slice(&p.proj[d + 1..]);
                let target = Place { local: loan.place.local, proj, ty: p.ty, at: None };
                self.write(st, &target, vals.clone(), false, depth + 1);
            }
        }
        if st.held.get(&p.local.0).is_some_and(|s| s.iter().all(|x| x.is_empty())) {
            st.held.remove(&p.local.0);
        }
    }

    /// The position of the first `*` in `p` of a reference.
    fn first_deref_of_ref(&self, p: &Place) -> Option<usize> {
        let mut t = self.cfg.locals[p.local.0 as usize].ty;
        for (i, pr) in p.proj.iter().enumerate() {
            if matches!(pr, Proj::Deref) && matches!(self.cx.tcx.kind(t), TyKind::Ref(..)) {
                return Some(i);
            }
            t = self.cx.after(t, pr);
        }
        None
    }

    /// The type of `p` cut to its first `n` projections.
    fn prefix_ty(&self, p: &Place, n: usize) -> Ty {
        let mut t = self.cfg.locals[p.local.0 as usize].ty;
        for pr in &p.proj[..n] {
            t = self.cx.after(t, pr);
        }
        t
    }

    // ---- drops ----

    /// Whether dropping a value of type `t` reads what it borrows.
    fn drop_uses(&mut self, solver: &mut Solver<'_, '_>, t: Ty, depth: u32) -> bool {
        self.drop_mask(solver, t, depth).iter().any(|&x| x)
    }

    /// For each slot of `t`, whether dropping a value of it reads what that
    /// slot borrows: a `Drop` of its own reads every slot but those of its
    /// `#[may_dangle]` parameters (one of a library's types is that for its
    /// type parameters, but not for its lifetimes), and what it holds is
    /// dropped in turn.
    fn drop_mask(&mut self, solver: &mut Solver<'_, '_>, t: Ty, depth: u32) -> Rc<Vec<bool>> {
        if let Some(c) = self.drop_use.get(&t) {
            return c.clone();
        }
        let cx = self.cx;
        let want = cx.slots(t) as usize;
        let mut m: Vec<bool> = Vec::with_capacity(want);
        if want > 0 && depth <= 5 {
            match cx.tcx.kind(t) {
                TyKind::Adt(d, _) if cx.tcx.lang.get("manually_drop") == Some(&d) => {}
                TyKind::Adt(d, args) => {
                    let user = !matches!(cx.crates[cx.r.defs[d.0 as usize].krate as usize].name.as_str(), "core" | "alloc" | "std");
                    let nl = cx.lifetimes(d) as usize;
                    let targs = cx.tcx.tys(args);
                    let has_drop = (user || nl > 0) && solver.has_drop_impl(t);
                    if has_drop {
                        let (dl, dt) = self.cx.may_dangle(d);
                        for i in 0..nl {
                            m.push(!dl.get(i).copied().unwrap_or(false));
                        }
                        for (j, a) in targs.into_iter().enumerate() {
                            if !user {
                                // A library type with lifetimes reads them, and drops
                                // what its type parameters are.
                                let inner = self.drop_mask(solver, a, depth + 1);
                                m.extend(inner.iter());
                            } else if dt.get(j).copied().unwrap_or(false) {
                                // `#[may_dangle]`: not read. Whether it is dropped
                                // depends on what holds it (not a `ManuallyDrop<T>` or
                                // a pointer), which is not looked at: nothing.
                                // (A `PhantomData` field says it owns one: its drop runs.)
                                let owns = cx.tcx.adts.get(&d).is_some_and(|ad| {
                                    ad.variants.iter().any(|v| v.fields.iter().any(|f| matches!(cx.tcx.kind(f.ty), TyKind::Adt(p, _) if cx.tcx.lang.get("phantom_data") == Some(&p))))
                                });
                                if owns {
                                    let inner = self.drop_mask(solver, a, depth + 1);
                                    m.extend(inner.iter());
                                } else {
                                    m.extend(std::iter::repeat_n(false, cx.slots(a) as usize));
                                }
                            } else {
                                m.extend(std::iter::repeat_n(true, cx.slots(a) as usize));
                            }
                        }
                    } else {
                        m.extend(std::iter::repeat_n(false, nl));
                        for &a in targs.iter() {
                            let inner = self.drop_mask(solver, a, depth + 1);
                            m.extend(inner.iter());
                        }
                        // What its fields hold that the arguments do not say
                        // (`struct S<'a>(Dr<'a>)`): all of it.
                        let params = cx.tcx.all_params(d);
                        let tys: Vec<Ty> = cx.tcx.adts.get(&d).map(|a| a.variants.iter().flat_map(|v| v.fields.iter().map(|f| f.ty)).collect()).unwrap_or_default();
                        let fields = tys.into_iter().any(|f| {
                            let mut f = crate::ty::collect::subst(cx.tcx, f, &params, &targs);
                            // (`<A as Tr>::As` of a type that has a destructor.)
                            if super::build::has_proj(cx.tcx, f) && !cx.tcx.has_error(f) && !cx.tcx.has_infer(f) {
                                f = solver.normalize(f);
                            }
                            self.drop_uses(solver, f, depth + 1)
                        });
                        if fields && !m.iter().any(|&x| x) {
                            m = vec![true; want];
                        }
                    }
                }
                TyKind::Tuple(l) => {
                    for a in cx.tcx.tys(l) {
                        let inner = self.drop_mask(solver, a, depth + 1);
                        m.extend(inner.iter());
                    }
                }
                TyKind::Array(e, _) | TyKind::Slice(e) => m.extend(self.drop_mask(solver, e, depth + 1).iter()),
                TyKind::Dyn(_) => m.push(true),
                // A closure or `async` block drops what it holds by value.
                TyKind::Closure(c, _, _) | TyKind::AsyncBlock(c, _, _) => {
                    let tys: Vec<Ty> = self.cfg.moved_caps.iter().filter(|(k, _)| *k == c).flat_map(|(_, t)| t.iter().copied()).collect();
                    m.push(tys.into_iter().any(|t| self.drop_uses(solver, t, depth + 1)));
                }
                // (A GAT's value may have a destructor that reads what it borrows.)
                TyKind::Projection(d, _) if cx.has_bounded_lifetime_param(d) => m.push(true),
                _ => {}
            }
        }
        m.resize(want, false);
        let m = Rc::new(m);
        self.drop_use.insert(t, m.clone());
        m
    }

    /// A move of all of a local leaves it without a value.
    fn move_out(&mut self, solver: &mut Solver<'_, '_>, st: &mut Bits, o: &Operand) {
        // (A part moved out leaves the rest to be dropped: still set.)
        if let Operand::Use(p) = o
            && !(!p.proj.is_empty() && p.proj.iter().all(|x| matches!(x, Proj::Field(..))) && matches!(self.cfg.locals[p.local.0 as usize].kind, LocalKind::Var | LocalKind::Arg) && matches!(self.cx.tcx.kind(self.cfg.locals[p.local.0 as usize].ty), TyKind::Adt(..)))
            && !self.is_copy(solver, p.ty)
        {
            st.set(p.local.0, false);
        }
    }

    /// The drops whose value may be set and that read what it borrows.
    fn drops(&mut self, solver: &mut Solver<'_, '_>) {
        let cfg = self.cfg;
        let nl = cfg.locals.len();
        let order = cfg.reachable();
        // Which locals may have a value: set by an assignment, unset by a move
        // of all of it, and when its storage comes or goes.
        let mut entry: Vec<Option<Bits>> = vec![None; cfg.blocks.len()];
        let mut first = Bits::new(nl);
        for l in 1..=cfg.arg_count as u32 {
            first.set(l, true);
        }
        entry[0] = Some(first);
        for round in 0..2 {
            for _ in 0..30 {
                let mut changed = false;
                for &b in &order {
                    let Some(mut st) = entry[b.0 as usize].clone() else { continue };
                    let data = &cfg.blocks[b.0 as usize];
                    for (i, s) in data.stmts.iter().enumerate() {
                        match &s.kind {
                            StmtKind::Assign(d, rv) => {
                                match rv {
                                    Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => self.move_out(solver, &mut st, o),
                                    Rvalue::Binary(_, a, b2) => {
                                        self.move_out(solver, &mut st, a);
                                        self.move_out(solver, &mut st, b2);
                                    }
                                    Rvalue::Aggregate(_, os) => os.iter().for_each(|o| self.move_out(solver, &mut st, o)),
                                    _ => {}
                                }
                                if d.proj.is_empty() {
                                    st.set(d.local.0, true);
                                }
                            }
                            StmtKind::StorageLive(l) | StmtKind::StorageDead(l) => st.set(l.0, false),
                            StmtKind::MaybeInit(p) => st.set(p.local.0, true),
                            StmtKind::Drop(p) => {
                                if round == 1 && p.proj.is_empty() && st.get(p.local.0) && self.drop_uses(solver, p.ty, 0) {
                                    self.drop_live.insert((b.0, i as u32));
                                    let m = self.drop_mask(solver, p.ty, 0);
                                    self.drop_slots.insert(p.local.0, m);
                                }
                            }
                        }
                    }
                    let Some((t, _)) = &data.term else { continue };
                    if let Term::Call { func, args, dest, .. } = t {
                        for a in args {
                            self.move_out(solver, &mut st, a);
                        }
                        if let Callee::Value(o) = func
                            && !matches!(o, Operand::Use(p) if matches!(self.cx.tcx.kind(p.ty), TyKind::Closure(..)))
                        {
                            self.move_out(solver, &mut st, o);
                        }
                        if dest.proj.is_empty() {
                            st.set(dest.local.0, true);
                        }
                    }
                    for s in t.successors() {
                        match &mut entry[s.0 as usize] {
                            Some(e) => changed |= e.or(&st),
                            slot @ None => {
                                *slot = Some(st.clone());
                                changed = true;
                            }
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
        }
    }

    // ---- liveness ----

    fn uses(&self, s: &StmtKind, pos: (u32, u32), out: &mut Vec<u32>) {
        let place = |p: &Place, out: &mut Vec<u32>| {
            // Assigning to part of a variable is not using it.
            out.push(p.local.0);
            for pr in &p.proj {
                if let Proj::Index(l, _) = pr {
                    out.push(l.0);
                }
            }
        };
        match s {
            StmtKind::Assign(d, rv) => {
                if !d.proj.is_empty() && d.proj.iter().any(|p| matches!(p, Proj::Deref | Proj::Index(..))) {
                    place(d, out);
                } else {
                    for pr in &d.proj {
                        if let Proj::Index(l, _) = pr {
                            out.push(l.0);
                        }
                    }
                }
                for p in rvalue_places(rv) {
                    place(p, out);
                }
            }
            StmtKind::Drop(p) => {
                // Dropping what may be set and has a `Drop` that reads its borrows.
                if self.drop_live.contains(&pos) {
                    out.push(p.local.0 | DROP_USE);
                }
            }
            StmtKind::MaybeInit(_) | StmtKind::StorageLive(_) | StmtKind::StorageDead(_) => {}
        }
    }

    fn term_uses(&self, t: &Term, out: &mut Vec<u32>) {
        let op = |o: &Operand, out: &mut Vec<u32>| {
            if let Operand::Use(p) = o {
                out.push(p.local.0);
                for pr in &p.proj {
                    if let Proj::Index(l, _) = pr {
                        out.push(l.0);
                    }
                }
            }
        };
        match t {
            Term::Switch { discr, .. } => op(discr, out),
            Term::Call { func, args, dest, .. } => {
                if let Callee::Value(o) = func {
                    op(o, out);
                }
                args.iter().for_each(|a| op(a, out));
                if dest.proj.iter().any(|p| matches!(p, Proj::Deref | Proj::Index(..))) {
                    out.push(dest.local.0);
                }
            }
            Term::Return => {
                // What the caller sees: the result, and everything an
                // argument points to.
                out.push(0);
                out.extend(1..=self.cfg.arg_count as u32);
            }
            Term::Goto(_) | Term::Unreachable => {}
        }
    }

    /// Applies a statement backwards: what is live before it.
    ///
    /// A liveness set has two bits for each local: `l`, live for any reason,
    /// and `nl + l`, live for more than its drop (which reads only the slots
    /// `drop_slots` says).
    fn live_before(&self, s: &StmtKind, pos: (u32, u32), live: &mut Bits) {
        let nl = self.cfg.locals.len() as u32;
        let kill = |live: &mut Bits, l: u32| {
            live.set(l, false);
            live.set(nl + l, false);
        };
        match s {
            StmtKind::Assign(d, _) if d.proj.is_empty() => kill(live, d.local.0),
            StmtKind::StorageDead(l) | StmtKind::StorageLive(l) => kill(live, l.0),
            _ => {}
        }
        let mut u = Vec::new();
        self.uses(s, pos, &mut u);
        for l in u {
            live.set(l & !DROP_USE, true);
            if l & DROP_USE == 0 {
                live.set(nl + l, true);
            }
        }
    }

    fn live_before_term(&self, t: &Term, live: &mut Bits) {
        let nl = self.cfg.locals.len() as u32;
        if let Term::Call { dest, .. } = t
            && dest.proj.is_empty()
        {
            live.set(dest.local.0, false);
            live.set(nl + dest.local.0, false);
        }
        let mut u = Vec::new();
        self.term_uses(t, &mut u);
        for l in u {
            live.set(l, true);
            live.set(nl + l, true);
        }
    }

    fn liveness(&mut self) {
        let n = self.cfg.blocks.len();
        let nl = self.cfg.locals.len();
        let mut live_in = vec![Bits::new(2 * nl); n];
        let order = self.cfg.reachable();
        loop {
            let mut changed = false;
            for &b in order.iter().rev() {
                let data = &self.cfg.blocks[b.0 as usize];
                let Some((t, _)) = &data.term else { continue };
                let mut live = Bits::new(2 * nl);
                for s in t.successors() {
                    live.or(&live_in[s.0 as usize]);
                }
                self.live_before_term(t, &mut live);
                for (i, s) in data.stmts.iter().enumerate().rev() {
                    self.live_before(&s.kind, (b.0, i as u32), &mut live);
                }
                if live != live_in[b.0 as usize] {
                    live_in[b.0 as usize] = live;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.live_in = live_in;
    }

    // ---- what is held ----

    /// A type that outlives `'static` by the function's bounds.
    fn holds_nothing(&self, t: Ty) -> bool {
        match self.cx.tcx.kind(t) {
            TyKind::Projection(..) => self.static_proj,
            TyKind::Param(p) => self.static_params.contains(&p),
            _ => false,
        }
    }

    /// Ends the loans of what an assignment to the part `d` of a variable
    /// overwrites: the part itself, and what is in it.
    fn kill_overwritten(&self, st: &mut State, d: &Place) {
        if d.proj.iter().any(|p| !matches!(p, Proj::Field(..) | Proj::Deref | Proj::Downcast(_))) {
            return;
        }
        let ids: Vec<u32> = self.rooted_ids(d.local).iter().copied().filter(|&l| self.loans[l as usize].place.proj.starts_with(&d.proj)).collect();
        st.kill(&ids);
    }

    fn rooted_ids(&self, l: Local) -> &[u32] {
        &self.rooted[l.0 as usize]
    }

    fn transfer_stmt(&self, b: u32, i: u32, s: &Stmt, st: &mut State) {
        match &s.kind {
            StmtKind::StorageLive(l) => {
                st.held.remove(&l.0);
            }
            StmtKind::StorageDead(l) => {
                st.held.remove(&l.0);
                st.kill(self.rooted_ids(*l));
            }
            StmtKind::Drop(_) | StmtKind::MaybeInit(_) => {}
            StmtKind::Assign(d, rv) => {
                if d.proj.is_empty() {
                    st.kill(self.rooted_ids(d.local));
                } else {
                    self.kill_overwritten(st, d);
                }
                let n = self.cx.slots(d.ty) as usize;
                let mut vals = match rv {
                    Rvalue::Use(o) | Rvalue::Repeat(o, _) => self.operand(st, o),
                    Rvalue::Cast(o, to) => {
                        let mut v = self.operand(st, o);
                        // An unsizing (`&R<T>` to `&R<dyn Tr>`) makes the
                        // data's regions one: the reference's own stays apart.
                        if n >= 2 && v.len() > n && matches!(self.cx.tcx.kind(*to), TyKind::Ref(..)) {
                            let mut rest: Set = Vec::new();
                            for s in &v[1..] {
                                union_into(&mut rest, s);
                            }
                            let first = v[0].clone();
                            v = std::iter::once(first).chain(std::iter::repeat(rest).take(n - 1)).collect();
                        }
                        v
                    }
                    Rvalue::Ref(_, p) => {
                        let mut v = vec![Vec::new()];
                        if let Some(&l) = self.loan_at.get(&(b, i)) {
                            v[0].push(l);
                        }
                        // A reborrow also holds what the references it goes
                        // through hold: from the last `*` back, as far as the
                        // first of a shared reference.
                        let mut t = self.cfg.locals[p.local.0 as usize].ty;
                        let mut derefs = Vec::new();
                        for (k, pr) in p.proj.iter().enumerate() {
                            if matches!(pr, Proj::Deref) && matches!(self.cx.tcx.kind(t), TyKind::Ref(..)) {
                                derefs.push((k, t));
                            }
                            t = self.cx.after(t, pr);
                        }
                        for &(k, rt) in derefs.iter().rev() {
                            let pre = Place { local: p.local, proj: p.proj[..k].to_vec(), ty: rt, at: None };
                            if let Some(o) = self.read(st, &pre).first() {
                                union_into(&mut v[0], o);
                            }
                            if matches!(self.cx.tcx.kind(rt), TyKind::Ref(Mutbl::Not, _)) {
                                break;
                            }
                        }
                        v.extend(self.read(st, p));
                        v
                    }
                    Rvalue::CaptureRef(p) => {
                        let mut v = vec![self.capture_loans.get(&(b, i)).cloned().unwrap_or_default()];
                        v.extend(self.read(st, p));
                        v
                    }
                    Rvalue::AddrOf(..) | Rvalue::Binary(..) | Rvalue::Unary(..) | Rvalue::Discriminant(_) | Rvalue::Len(_) => Vec::new(),
                    Rvalue::Aggregate(kind, ops) => self.aggregate(st, kind, ops, d.ty),
                };
                fit(&mut vals, n);
                if self.holds_nothing(d.ty) {
                    vals = vec![Vec::new(); n];
                }
                let agg_out = vals.clone();
                self.write(st, d, vals, d.proj.is_empty(), 0);
                // A `&mut` field shares a lifetime with another field
                // (`S { p: &mut p, y: &y }`, `p: &'a mut &'b T, y: &'b T`):
                // what is invariant is one region, so the referent holds
                // what the other field does.
                if let Rvalue::Aggregate(AggKind::Adt(ad, v, args), ops) = rv {
                    let identity: Vec<u32> = (0..n as u32).collect();
                    for (i, o) in ops.iter().enumerate() {
                        let Operand::Use(p) = o else { continue };
                        let TyKind::Ref(Mutbl::Mut, pointee) = self.cx.tcx.kind(p.ty) else { continue };
                        let own = self.operand(st, o);
                        let map = self.field_slots(*ad, *args, *v, i as u32, p.ty, &identity, own.len() as u32);
                        let Some(outer) = own.first() else { continue };
                        for (k, mine) in own.iter().enumerate().skip(1) {
                            let Some(&s) = map.get(k) else { continue };
                            let Some(all) = agg_out.get(s as usize) else { continue };
                            if s == u32::MAX || all.iter().all(|l| mine.contains(l)) {
                                continue;
                            }
                            for &l in outer {
                                let loan = &self.loans[l as usize];
                                if loan.universal {
                                    continue;
                                }
                                let target = Place { local: loan.place.local, proj: loan.place.proj.clone(), ty: pointee, at: None };
                                let mut vs = vec![Vec::new(); self.cx.slots(pointee) as usize];
                                if let Some(x) = vs.get_mut(k - 1) {
                                    *x = all.clone();
                                }
                                self.write(st, &target, vs, false, 0);
                            }
                        }
                    }
                }
                // What a closure stores through one capture of the borrow
                // it holds of another is held by the variable it borrows.
                if let Rvalue::Aggregate(AggKind::Closure(c), ops) = rv
                    && let Some(uses) = self.cx.closures.get(c)
                {
                    for (i, u) in uses.iter().enumerate() {
                        for &k in &u.stores {
                            let (Some(Operand::Use(oi)), Some(ok)) = (ops.get(i), ops.get(k)) else { continue };
                            let src = self.operand(st, ok).first().cloned().unwrap_or_default();
                            let targets: Vec<Local> = st.held.get(&oi.local.0).and_then(|h| h.first()).map(|ids| ids.iter().map(|&l| self.loans[l as usize].place.local).collect()).unwrap_or_default();
                            for t in targets {
                                let n = self.cx.slots(self.cfg.locals[t.0 as usize].ty) as usize;
                                if n == 0 {
                                    continue;
                                }
                                let slots = st.held.entry(t.0).or_insert_with(|| vec![Vec::new(); n]);
                                union_into(&mut slots[0], &src);
                            }
                        }
                    }
                }
            }
        }
    }

    fn aggregate(&self, st: &State, kind: &AggKind, ops: &[Operand], ty: Ty) -> Vec<Set> {
        let cx = self.cx;
        let n = cx.slots(ty) as usize;
        match kind {
            AggKind::Tuple => ops.iter().flat_map(|o| self.operand(st, o)).collect(),
            AggKind::Array => {
                let mut v = vec![Vec::new(); n];
                for o in ops {
                    for (a, b) in v.iter_mut().zip(self.operand(st, o)) {
                        union_into(a, &b);
                    }
                }
                v
            }
            AggKind::Closure(_) => {
                let mut all = Vec::new();
                for o in ops {
                    for s in self.operand(st, o) {
                        union_into(&mut all, &s);
                    }
                }
                vec![all]
            }
            AggKind::Adt(d, v, args) | AggKind::Union(d, v, args) => {
                let mut out = vec![Vec::new(); n];
                let identity: Vec<u32> = (0..n as u32).collect();
                for (i, o) in ops.iter().enumerate() {
                    let vals = self.operand(st, o);
                    let oty = match o { Operand::Use(p) => p.ty, Operand::Const(_, t) => *t };
                    let map = self.field_slots(*d, *args, *v, i as u32, oty, &identity, vals.len() as u32);
                    for (k, val) in vals.iter().enumerate() {
                        if let Some(&s) = map.get(k)
                            && s != u32::MAX
                            && let Some(t) = out.get_mut(s as usize)
                        {
                            union_into(t, val);
                        }
                    }
                }
                out
            }
        }
    }

    fn transfer_term(&self, t: &Term, st: &mut State) {
        let Term::Call { func, args, dest, .. } = t else { return };
        let n = self.cx.slots(dest.ty) as usize;
        let argv: Vec<Vec<Set>> = args.iter().map(|a| self.operand(st, a)).collect();
        let mut result = vec![Vec::new(); n];
        let mut writes: Vec<(usize, usize, Vec<u32>, Vec<(usize, usize)>)> = Vec::new();
        match func {
            Callee::Fn(d, targs) => self.call_flow(*d, *targs, dest.ty, args, &argv, n, &mut result, &mut writes),
            Callee::Value(o) => {
                // A closure or function pointer: what it holds (not what it
                // is given: its signature may not let that out).
                let mut all: Set = Vec::new();
                for s in self.operand(st, o) {
                    union_into(&mut all, &s);
                }
                // (Not the borrows of the variables it captured: it reads those.
                // Unless what it returns is a reference and it is given none: that
                // can only be into them, `|| &g`.)
                let own = match o {
                    Operand::Use(p) => match self.cx.tcx.kind(p.ty) {
                        TyKind::Closure(_, sig, _) => {
                            let sig = self.cx.tcx.sig_of(sig);
                            self.cx.tcx.tys(sig.inputs).iter().all(|&i| self.holds_nothing(i)) && !self.holds_nothing(dest.ty)
                        }
                        _ => false,
                    },
                    _ => false,
                };
                if !own {
                    all.retain(|&l| !self.loans[l as usize].capture);
                }
                // A closure given no signature by its use has one region for
                // its arguments and its result.
                let behind = |t: Ty| match self.cx.tcx.kind(t) {
                    TyKind::Ref(_, i) => i,
                    _ => t,
                };
                if let Operand::Use(p) = o
                    && let TyKind::Closure(c, _, _) = self.cx.tcx.kind(behind(p.ty))
                    && !self.cx.hr.contains_key(&c)
                    && self.cx.ties.contains(&c)
                    && matches!(self.cx.tcx.kind(dest.ty), TyKind::Ref(Mutbl::Not, _))
                {
                    let mut t = self.tied.borrow_mut();
                    let e = t.entry(c).or_default();
                    for (a, av) in args.iter().zip(&argv) {
                        let aty = match a {
                            Operand::Use(p) => p.ty,
                            Operand::Const(_, t) => *t,
                        };
                        if matches!(self.cx.tcx.kind(aty), TyKind::Ref(Mutbl::Not, _)) {
                            for sl in av {
                                union_into(e, sl);
                            }
                        }
                    }
                    union_into(&mut all, e);
                }
                result = vec![all; n];
                // A closure whose declared signature ties a lifetime of what
                // one `&mut` argument points to with another argument's
                // (`for<'a, 'b> FnMut(&'a mut &'b T, &'b T)`): that argument's
                // borrows may be stored through it.
                if let Operand::Use(p) = o
                    && let TyKind::Closure(c, _, _) = self.cx.tcx.kind(p.ty)
                    && let Some(tys) = self.cx.hr_tys.get(&c)
                    && tys.len() == args.len()
                {
                    let ds: Vec<Option<Vec<Vec<Sym>>>> = tys
                        .iter()
                        .zip(args)
                        .enumerate()
                        .map(|(j, (t, a))| {
                            let aty = match a {
                                Operand::Use(p) => p.ty,
                                Operand::Const(_, t) => *t,
                            };
                            let mut d = Vec::new();
                            desc(self.cx, t, aty, &mut d);
                            (d.len() == argv[j].len()).then_some(d)
                        })
                        .collect();
                    for (j, t) in tys.iter().enumerate() {
                        let (RTy::Ref(_, Mutbl::Mut, _), Some(dj)) = (t, &ds[j]) else { continue };
                        for (k, syms) in dj.iter().enumerate().skip(1) {
                            let mut loans: Set = Vec::new();
                            for (j2, d2) in ds.iter().enumerate() {
                                let Some(d2) = d2 else { continue };
                                if j2 == j {
                                    continue;
                                }
                                for (k2, s2) in d2.iter().enumerate() {
                                    if syms.iter().any(|a| matches!(a, Sym::Reg(Region::Bound(_))) && s2.iter().any(|b| a == b)) {
                                        union_into(&mut loans, &argv[j2][k2]);
                                    }
                                }
                            }
                            if !loans.is_empty() {
                                writes.push((j, k - 1, loans, Vec::new()));
                            }
                        }
                    }
                }
            }
        }
        // `&'a D<'a>` stored where one region `'a` is of both its parts:
        // what the reference borrows is held by what it points to too.
        let mut ties: Vec<(usize, usize, u32)> = Vec::new();
        for (j, k, _, srcs) in &writes {
            let Operand::Use(p) = &args[*j] else { continue };
            let Some(outer) = self.read(st, p).first().cloned() else { continue };
            let TyKind::Ref(_, pointee_ty) = self.cx.tcx.kind(p.ty) else { continue };
            for &l in &outer {
                let loan = &self.loans[l as usize];
                let target = Place { local: loan.place.local, proj: loan.place.proj.clone(), ty: pointee_ty, at: None };
                if let Some(&at) = self.place_slots(&target).get(*k) {
                    for &(j2, k2) in srcs {
                        ties.push((j2, k2, at | (loan.place.local.0 << 8)));
                    }
                }
            }
        }
        if self.trace { eprintln!("  writes={:?} ties={:?}", writes, ties); }
        for &(j2, k2, at) in &ties {
            if k2 != 0 {
                continue;
            }
            for &(j3, k3, at3) in &ties {
                if j3 != j2 || k3 == 0 || at3 != at {
                    continue;
                }
                for &l in &argv[j2][0] {
                    let loan = &self.loans[l as usize];
                    let inner = self.prefix_ty(&loan.place, loan.place.proj.len());
                    let target = Place { local: loan.place.local, proj: loan.place.proj.clone(), ty: inner, at: None };
                    let idx = self.place_slots(&target);
                    let mut vals = vec![Vec::new(); idx.len()];
                    if let Some(v) = vals.get_mut(k3 - 1) {
                        *v = argv[j2][0].clone();
                    }
                    self.write(st, &target, vals, false, 0);
                }
            }
        }
        for (j, k, loans, _) in writes {
            // Through the `&mut` that is argument `j`: into what it
            // points to (slot `k` of it).
            let Operand::Use(p) = &args[j] else { continue };
            let holder = self.read(st, p);
            let Some(outer) = holder.first().cloned() else { continue };
            for l in outer {
                let loan = &self.loans[l as usize];
                let pointee_ty = match self.cx.tcx.kind(p.ty) {
                    TyKind::Ref(_, i) => i,
                    _ => continue,
                };
                let target = Place { local: loan.place.local, proj: loan.place.proj.clone(), ty: pointee_ty, at: None };
                let idx = self.place_slots(&target);
                let nslots = self.cx.slots(self.cfg.locals[target.local.0 as usize].ty) as usize;
                let mut vals = vec![Vec::new(); idx.len()];
                if let Some(v) = vals.get_mut(k) {
                    *v = loans.clone();
                }
                let _ = nslots;
                self.write(st, &target, vals, false, 0);
            }
        }
        if dest.proj.is_empty() {
            st.kill(self.rooted_ids(dest.local));
        }
        fit(&mut result, n);
        if self.holds_nothing(dest.ty) {
            result = vec![Vec::new(); n];
        }
        self.write(st, dest, result, dest.proj.is_empty(), 0);
    }

    /// What a call to `d` gives its result, and what it adds to what its
    /// `&mut` arguments point to, from the signature.
    #[allow(clippy::too_many_arguments)]
    fn call_flow(&self, d: DefId, targs: crate::ty::List, dest_ty: Ty, args: &[Operand], argv: &[Vec<Set>], n: usize, result: &mut [Set], writes: &mut Vec<(usize, usize, Vec<u32>, Vec<(usize, usize)>)>) {
        let cx = self.cx;
        let Some(sig) = cx.sig(d) else { return };
        if sig.inputs.len() != args.len() {
            return;
        }
        let _ = targs;
        let mut ins: Vec<Option<Vec<Vec<Sym>>>> = Vec::new();
        let mut ins_w: Vec<Option<Vec<Vec<Sym>>>> = Vec::new();
        let mut self_dyn: Vec<usize> = Vec::new();
        for (j, t) in sig.inputs.iter().enumerate() {
            let mut ds = Vec::new();
            let aty = match &args[j] {
                Operand::Use(p) => p.ty,
                Operand::Const(_, t) => *t,
            };
            desc(cx, t, aty, &mut ds);
            // `o.set(&x)` on a `dyn Trait<'a>` object: its `Self` holds what the
            // trait's lifetime arguments stand for.
            if let RTy::Ref(_, Mutbl::Not, inner) = t
                && matches!(**inner, RTy::Param(_))
                && let TyKind::Ref(_, pointee) = cx.tcx.kind(aty)
                && matches!(cx.tcx.kind(pointee), TyKind::Dyn(_))
                && ds.len() == 2
                && let Some(parent) = sig::parent_of(cx.r, d)
            {
                for u in &sig.inputs {
                    let mut stack = vec![u];
                    while let Some(u) = stack.pop() {
                        match u {
                            RTy::Ref(_, _, i) => stack.push(i),
                            RTy::Adt(_, a) => stack.extend(a.iter().filter_map(|x| if let RArg::Ty(t) = x { Some(t) } else { None })),
                            RTy::Dyn(_, bs) => {
                                for b in bs.iter().filter(|b| b.trait_def == parent) {
                                    for x in &b.args {
                                        if let RArg::Region(g) = x {
                                            ds[1].push(Sym::Reg(*g));
                                            self_dyn.push(j);
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            // `T: 'a`: what a `T` holds outlives `'a`, so it is tied to it.
            for (ot, g) in &sig.ty_outlives {
                if let RTy::Param(q) = ot
                    && !matches!(g, Region::Static)
                {
                    for sl in ds.iter_mut() {
                        if sl.iter().any(|x| matches!(x, Sym::Par(pp, _) if pp == q)) && !sl.contains(&Sym::Reg(*g)) {
                            sl.push(Sym::Reg(*g));
                        }
                    }
                }
            }
            ins.push((ds.len() == argv[j].len()).then_some(ds));
            // (What an `impl Trait<Item = T>` argument is bound to is not what it holds.)
            let mut ws = Vec::new();
            if let RTy::Opaque(a, bs) = t {
                let bs2: Vec<_> = bs
                    .iter()
                    .map(|b| {
                        let mut b2 = b.clone();
                        let sugar = b.args.len() == 1 && matches!(&b.args[0], RArg::Ty(RTy::Tuple(_))) && b.assoc.iter().any(|(n, _)| n == "Output");
                        if !sugar {
                            b2.assoc.clear();
                        }
                        b2
                    })
                    .collect();
                desc(cx, &RTy::Opaque(a.clone(), bs2), aty, &mut ws);
            } else {
                ws = ins.last().and_then(|x| x.clone()).unwrap_or_default();
            }
            ins_w.push((ws.len() == argv[j].len()).then_some(ws));
        }
        let mut out_ds = Vec::new();
        desc(cx, &sig.output, dest_ty, &mut out_ds);
        if self.trace {
            eprintln!("  call {:?}: in={:?} out={:?} ins={:?} out_ds={:?} n={n}", d, sig.inputs, sig.output, ins, out_ds);
        }
        // `for<'a> T::Assoc<'a>: 'static` lets nothing out.
        let proj_static = sig.ty_outlives.iter().any(|(t, r)| *r == Region::Static && matches!(t, RTy::Proj(_)));
        // (What a trait's method returns as `impl Trait` is what the impl chooses.)
        let opaque_static = opaque_static(&sig.output) || (has_opaque(&sig.output) && sig::parent_of(cx.r, d).is_some_and(|p| cx.r.defs[p.0 as usize].kind == crate::resolve::DefKind::Trait));
        if out_ds.len() == n && !proj_static && !opaque_static {
            for (o, syms) in out_ds.iter().enumerate() {
                for (j, ds) in ins.iter().enumerate() {
                    let Some(ds) = ds else { continue };
                    for (k, d2) in ds.iter().enumerate() {
                        // (`where T: 'a`: what a `T` holds may be in a `'a` result.)
                        let outlived = |a: &Sym, b: &Sym| matches!((a, b), (Sym::Reg(r), Sym::Par(p, _) | Sym::ParAny(p)) if sig.ty_outlives.iter().any(|(t, x)| x == r && matches!(t, RTy::Param(q) if q == p)));
                        if syms.iter().any(|a| d2.iter().any(|b| a.ties(b) || outlived(a, b))) {
                            union_into(&mut result[o], &argv[j][k]);
                            // (`&'a &'b T`: `'b: 'a`, so what `'b` holds is held
                            // as long as `'a` is.)
                            if k == 0 && matches!(sig.inputs[j], RTy::Ref(..)) {
                                for deeper in argv[j].iter().skip(1) {
                                    union_into(&mut result[o], deeper);
                                }
                            }
                        }
                    }
                }
            }
        }
        // A result that is a bare type parameter built from the arguments by
        // a bound (`collect::<B>()` with `B: FromIterator<Self::Item>`) holds
        // what they borrow.
        fn borrows(cx: &Cx<'_, '_>, t: Ty) -> bool {
            let tcx = cx.tcx;
            match tcx.kind(t) {
                TyKind::Ref(..) | TyKind::Opaque(..) | TyKind::Closure(..) | TyKind::AsyncBlock(..) | TyKind::Coroutine(..) | TyKind::GenBlock(..) => true,
                TyKind::Adt(d, args) => cx.lifetimes(d) > 0 || tcx.tys(args).into_iter().any(|a| borrows(cx, a)),
                TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|a| borrows(cx, a)),
                TyKind::Array(e, _) | TyKind::Slice(e) => borrows(cx, e),
                _ => false,
            }
        }
        if let RTy::Param(p) = &sig.output
            && borrows(self.cx, dest_ty)
            && (sig.bounds.iter().any(|(t, b)| matches!(t, RTy::Param(q) if q == p) && !b.args.is_empty())
                // (`From::from(x)`, `x.into()`: the result holds what `x` does.)
                || sig::parent_of(cx.r, d).is_some_and(|q| {
                    let def = &cx.r.defs[q.0 as usize];
                    def.kind == crate::resolve::DefKind::Trait && matches!(&*def.name, "From" | "Into" | "FromResidual")
                }))
            && !proj_static
            && !opaque_static
            && !sig.inputs.iter().any(|t| matches!(t, RTy::Param(q) if q == p))
        {
            for o in 0..n.min(result.len()) {
                for av in argv {
                    for set in av {
                        union_into(&mut result[o], set);
                    }
                }
            }
        }
        // A `&mut` argument gets what its pointee shares a symbol with; so
        // does a `&` one where its pointee is invariant (`&Cell<T>`).
        for (j, t) in sig.inputs.iter().enumerate() {
            let RTy::Ref(_, m, _) = t else { continue };
            let Some(dj) = &ins[j] else { continue };
            let mut inv = Vec::new();
            let mut dyn_args = self_dyn.contains(&j);
            if dyn_args {
                inv = vec![true];
            }
            if *m == Mutbl::Not
                && let Operand::Use(p) = &args[j]
                && let TyKind::Ref(_, pointee) = cx.tcx.kind(p.ty)
            {
                cx.invariant_slots(pointee, false, &mut inv);
            }
            // `&'d dyn Trait<'d>`: a trait's lifetime argument is invariant.
            if *m == Mutbl::Not
                && let RTy::Ref(_, _, inner) = t
                && let RTy::Dyn(_, bs) = &**inner
                && bs.iter().any(|b| b.args.iter().any(|x| matches!(x, RArg::Region(_))))
                && let Operand::Use(p) = &args[j]
                && let TyKind::Ref(_, pointee) = cx.tcx.kind(p.ty)
                && matches!(cx.tcx.kind(pointee), TyKind::Dyn(_))
            {
                inv = vec![true];
                dyn_args = true;
            }
            for (k, syms) in dj.iter().enumerate().skip(1) {
                if *m == Mutbl::Not && !inv.get(k - 1).copied().unwrap_or(false) {
                    continue;
                }
                let mut loans: Set = Vec::new();
                let mut srcs: Vec<(usize, usize)> = Vec::new();
                // (`&'a mut Foo<'a>`: what it borrows lasts as long as what
                // it borrows holds.)
                // (A `dyn` bound is covariant, whatever the reference's region.)
                let dyn_pointee = matches!(t, RTy::Ref(_, _, inner) if matches!(**inner, RTy::Dyn(..)));
                if ((*m == Mutbl::Mut && !dyn_pointee) || dyn_args) && let Some(first) = dj.first() && syms.iter().any(|a| first.iter().any(|b| a.ties(b))) {
                    union_into(&mut loans, &argv[j][0]);
                }
                for (j2, d2) in ins_w.iter().enumerate() {
                    if j2 == j {
                        continue;
                    }
                    let Some(d2) = d2 else { continue };
                    for (k2, s2) in d2.iter().enumerate() {
                        if syms.iter().any(|a| s2.iter().any(|b| a.ties(b))) {
                            union_into(&mut loans, &argv[j2][k2]);
                            srcs.push((j2, k2));
                        }
                    }
                }
                if !loans.is_empty() {
                    writes.push((j, k - 1, loans, srcs));
                }
            }
        }
        // What is of a type parameter of this very function holds nothing made
        // here (`val: T`), whatever the callee's signature ties it to.
        let mut param_slot = Vec::new();
        cx_param_slots(self.cx, dest_ty, &mut param_slot);
        for (o, p) in param_slot.iter().enumerate() {
            if *p && o < result.len() {
                result[o].clear();
            }
        }
        let _ = args;
    }

    fn flow(&mut self) {
        let nb = self.cfg.blocks.len();
        self.entry = vec![None; nb];
        self.entry[0] = Some(self.init.clone());
        let order = self.cfg.reachable();
        for _ in 0..40 {
            let mut changed = false;
            for &b in &order {
                let Some(mut st) = self.entry[b.0 as usize].clone() else { continue };
                let data = &self.cfg.blocks[b.0 as usize];
                for (i, s) in data.stmts.iter().enumerate() {
                    self.transfer_stmt(b.0, i as u32, s, &mut st);
                }
                let Some((t, _)) = &data.term else { continue };
                self.transfer_term(t, &mut st);
                for s in t.successors() {
                    match &mut self.entry[s.0 as usize] {
                        Some(e) => changed |= e.join(&st),
                        slot @ None => {
                            *slot = Some(st.clone());
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    // ---- conflicts ----

    fn is_copy(&mut self, solver: &mut Solver<'_, '_>, t: Ty) -> bool {
        if let Some(&c) = self.copy.get(&t) {
            return c;
        }
        let c = matches!(self.cx.tcx.kind(t), TyKind::Ref(Mutbl::Mut, _)) || solver.may_be_copy(t) || self.cx.slots(t) == 0 && false;
        self.copy.insert(t, c);
        c
    }

    /// Whether an access to `a` and a loan of `b` are of the same memory.
    fn overlap(&self, b: &Place, a: &Place, shallow: bool) -> bool {
        if a.local != b.local {
            return false;
        }
        let n = a.proj.len().min(b.proj.len());
        let mut t = self.cfg.locals[a.local.0 as usize].ty;
        for k in 0..n {
            let len = match self.cx.tcx.kind(t) {
                TyKind::Array(_, c) => match self.cx.tcx.const_of(c) {
                    crate::ty::Const::Value(n) => Some(n as u64),
                    _ => None,
                },
                _ => None,
            };
            let norm = |p: &Proj| -> Proj {
                match (p, len) {
                    (Proj::ConstIndex(i, true, e, _), Some(l)) if *i <= l => Proj::ConstIndex(l - *i, false, *e, 0),
                    (Proj::Subslice(f, to, true, e), Some(l)) if *to <= l => Proj::Subslice(*f, l - *to, false, *e),
                    _ => p.clone(),
                }
            };
            let before = t;
            t = self.cx.after(t, &a.proj[k]);
            let (pa, pb) = (norm(&a.proj[k]), norm(&b.proj[k]));
            let in_union = matches!(self.cx.tcx.kind(before), TyKind::Adt(d, _) if self.cx.tcx.adts.get(&d).is_some_and(|a| a.kind == crate::ty::AdtKind::Union));
            match (&pa, &pb) {
                (Proj::Field(i, _), Proj::Field(j, _)) if i != j && !in_union => return false,
                (Proj::Downcast(i), Proj::Downcast(j)) if i != j => return false,
                (Proj::ConstIndex(i, e1, _, _), Proj::ConstIndex(j, e2, _, _)) if i != j && e1 == e2 => return false,
                // (From the start against from the end, of a length not known: a
                // pattern that has both asks for a length that tells them apart.)
                (Proj::ConstIndex(i, e1, _, m1), Proj::ConstIndex(j, e2, _, m2)) if e1 != e2 && { let (s, e) = if *e1 { (*j, *i) } else { (*i, *j) }; s + e < (*m1).max(*m2) } => return false,
                (Proj::Subslice(f1, t1, false, _), Proj::Subslice(f2, t2, false, _)) if t1 <= f2 || t2 <= f1 => return false,
                (Proj::ConstIndex(i, ie, _, _), Proj::Subslice(from, to, se, _)) | (Proj::Subslice(from, to, se, _), Proj::ConstIndex(i, ie, _, _))
                    if parts_disjoint(*i, *ie, *from, *to, *se) =>
                {
                    return false;
                }
                _ => {}
            }
        }
        // The access is of a prefix of the loan's place: shallow does not
        // reach through a reference.
        if shallow && a.proj.len() < b.proj.len() {
            let mut t = self.prefix_ty(b, a.proj.len());
            for pr in &b.proj[a.proj.len()..] {
                if matches!(pr, Proj::Deref) && matches!(self.cx.tcx.kind(t), TyKind::Ref(..) | TyKind::Ptr(..)) {
                    return false;
                }
                t = self.cx.after(t, pr);
            }
        }
        true
    }

    /// The loans live where `live` locals are, in `st`.
    fn live_loans(&self, st: &State, live: &Bits) -> Set {
        let nl = self.cfg.locals.len() as u32;
        let mut out: Set = Vec::new();
        for (l, slots) in &st.held {
            if live.get(nl + *l) {
                for s in slots {
                    union_into(&mut out, s);
                }
            } else if live.get(*l) {
                // Only its drop is to come: what that reads.
                let mask = self.drop_slots.get(l);
                for (k, s) in slots.iter().enumerate() {
                    if mask.is_none_or(|m| m.get(k).copied().unwrap_or(true)) {
                        union_into(&mut out, s);
                    }
                }
            }
        }
        out
    }

    /// What using `p` as an operand does: a `&mut` is reborrowed (it is
    /// `&mut *p` that is borrowed), what is `Copy` is read, the rest moved.
    fn operand_access(&mut self, solver: &mut Solver<'_, '_>, p: &Place, node: NodeId, moved: bool) -> Access {
        let at = p.at.unwrap_or(node);
        // (A `&mut` variable the builder says is moved, not reborrowed.)
        if moved && p.proj.is_empty() && matches!(self.cx.tcx.kind(p.ty), TyKind::Ref(Mutbl::Mut, _)) {
            return Access { place: p.clone(), kind: Kind::Move, node: at, shallow: false };
        }
        if let TyKind::Ref(Mutbl::Mut, inner) = self.cx.tcx.kind(p.ty) {
            return Access { place: p.project(Proj::Deref, inner), kind: Kind::MutBorrow, node: at, shallow: false };
        }
        let kind = if self.is_copy(solver, p.ty) { Kind::Read } else { Kind::Move };
        Access { place: p.clone(), kind, node: at, shallow: false }
    }

    fn accesses(&mut self, solver: &mut Solver<'_, '_>, s: &Stmt, at: (u32, u32)) -> (Vec<Access>, Vec<Access>) {
        // (What is read first, then what is written.)
        let mut reads = Vec::new();
        let mut writes = Vec::new();
        let StmtKind::Assign(d, rv) = &s.kind else {
            if let StmtKind::Drop(p) = &s.kind
                && p.proj.is_empty()
                && (!self.drop_loans.is_empty() || self.drop_slots.contains_key(&p.local.0))
            {
                writes.push(Access { place: p.clone(), kind: Kind::DropAt, node: s.node, shallow: false });
            }
            if let StmtKind::StorageDead(l) = &s.kind {
                let ty = self.cfg.locals[l.0 as usize].ty;
                writes.push(Access { place: Place::local(*l, ty), kind: Kind::Dead, node: s.node, shallow: true });
            }
            return (reads, writes);
        };
        let mut op = |this: &mut Self, o: &Operand, out: &mut Vec<Access>| {
            if let Operand::Use(p) = o {
                out.push(this.operand_access(solver, p, s.node, s.moved && matches!(rv, Rvalue::Use(_))));
            }
        };
        match rv {
            Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => op(self, o, &mut reads),
            Rvalue::Binary(_, a, b) => {
                op(self, a, &mut reads);
                op(self, b, &mut reads);
            }
            Rvalue::Aggregate(_, os) => os.iter().for_each(|o| op(self, o, &mut reads)),
            Rvalue::Ref(m, p) => {
                // (A two-phase borrow only reserves, as a shared one, until its call.)
                let reserving = s.two_phase && *m == Mutbl::Mut && self.has_activation(s);
                let kind = if *m == Mutbl::Mut && !reserving { Kind::MutBorrow } else if reserving { Kind::Reserve } else { Kind::SharedBorrow };
                reads.push(Access { place: p.clone(), kind, node: p.at.unwrap_or(s.node), shallow: false });
            }
            Rvalue::AddrOf(m, p) => {
                let kind = if *m == Mutbl::Mut { Kind::MutBorrow } else { Kind::SharedBorrow };
                reads.push(Access { place: p.clone(), kind, node: p.at.unwrap_or(s.node), shallow: false });
            }
            Rvalue::CaptureRef(p) => {
                let ids = self.capture_loans.get(&at).cloned().unwrap_or_default();
                for id in ids {
                    let loan = &self.loans[id as usize];
                    let kind = if loan.mutbl == Mutbl::Mut { Kind::MutBorrow } else { Kind::SharedBorrow };
                    reads.push(Access { place: loan.place.clone(), kind, node: s.node, shallow: false });
                }
            }
            Rvalue::Discriminant(p) if matches!(self.cx.tcx.kind(p.ty), TyKind::Adt(d, _) if self.cx.tcx.adts.get(&d).is_some_and(|a| a.variants.len() == 1 && { let def = &self.cx.r.defs[d.0 as usize]; !crate::session::has_attribute(&self.cx.crates[def.krate as usize].files[def.file as usize].ast, def.node, "non_exhaustive") })) => {}
            Rvalue::Discriminant(p) | Rvalue::Len(p) => reads.push(Access { place: p.clone(), kind: Kind::Read, node: p.at.unwrap_or(s.node), shallow: true }),
        }
        writes.push(Access { place: d.clone(), kind: Kind::Write, node: s.node, shallow: true });
        (reads, writes)
    }

    /// A capture that holds a variable uniquely: a closure (before the
    /// finer captures of 2021) that changes what a `&mut` variable that is
    /// not `mut` points to, so captures the variable itself.
    fn is_unique(&self, loan: &Loan) -> bool {
        let d = &self.cfg.locals[loan.place.local.0 as usize];
        loan.capture
            && loan.mutbl == Mutbl::Mut
            && matches!(loan.place.proj.first(), None | Some(Proj::Deref))
            && matches!(d.kind, LocalKind::Var | LocalKind::Arg)
            && (!d.mutable || loan.deref_only)
            && matches!(self.cx.tcx.kind(d.ty), TyKind::Ref(Mutbl::Mut, _))
            && matches!(self.cx.crates[self.cfg.krate as usize].edition, crate::lexer::Edition::E2015 | crate::lexer::Edition::E2018)
    }

    /// Whether the statement at `pt` makes a closure that holds `place` uniquely.
    fn unique_capture_at(&self, pt: (u32, u32), place: &Place) -> bool {
        self.capture_loans.get(&pt).is_some_and(|ids| {
            ids.iter().any(|&i| {
                let l = &self.loans[i as usize];
                l.place.local == place.local && l.place.proj == place.proj && self.is_unique(l)
            })
        })
    }

    fn conflict(&mut self, st: &State, live: &Bits, acc: &Access, except: Option<u32>, pt: (u32, u32), returns: &Set) {
        if self.const_mode && acc.kind != Kind::Dead {
            return;
        }
        let mut ids = self.live_loans(st, live);
        let mut selfs: Vec<u32> = Vec::new();
        // A value that holds a borrow of itself (`&'a D<'a>`) reads it in its
        // own drop.
        if acc.kind == Kind::DropAt
            && acc.place.proj.is_empty()
            && self.cfg.locals[acc.place.local.0 as usize].kind == LocalKind::Var
            && let Some(mask) = self.drop_slots.get(&acc.place.local.0)
            && let Some(slots) = st.held.get(&acc.place.local.0)
        {
            for (k, sl) in slots.iter().enumerate() {
                if mask.get(k).copied().unwrap_or(false) {
                    for &l in sl {
                        let lo = &self.loans[l as usize];
                        // (A part of it inside a destructor's reach is E0713, once.)
                        let part = !lo.place.proj.is_empty() && !lo.place.proj.iter().all(|x| matches!(x, Proj::Deref)) && self.drop_loans.contains_key(&l) && !selfs.iter().any(|s| self.drop_loans.contains_key(s));
                        let whole = lo.place.proj.iter().all(|x| matches!(x, Proj::Deref)) && !self.loans[..l as usize].iter().enumerate().any(|(oi, o)| o.place.local == acc.place.local && o.place.proj.is_empty() && !o.ignored && st.held.iter().any(|(&h, hs)| h != acc.place.local.0 && live.get(h) && hs.iter().any(|x| x.contains(&(oi as u32)))));
                        if lo.place.local == acc.place.local && (part || whole) {
                            union_into(&mut ids, &vec![l]);
                            selfs.push(l);
                        }
                    }
                }
            }
        }
        if !self.scope.is_empty() && !matches!(acc.kind, Kind::Dead | Kind::DropAt) {
            for &l in &self.scope {
                // (A shallow read, such as a slice's length, is not in the way of an element's loan.)
                if acc.shallow && self.loans[l as usize].place.proj.iter().any(|p| matches!(p, Proj::Index(..))) {
                    continue;
                }
                union_into(&mut ids, &vec![l]);
            }
        }
        if acc.shallow && acc.kind == Kind::Read {
            ids.retain(|&l| !self.loans[l as usize].place.proj.iter().any(|p| matches!(p, Proj::Index(..))));
        }
        // What an assignment overwrites is not in the way of its own loan.
        ids.retain(|&l| Some(l) != except && !self.skip.contains(&l));
        ids.sort_unstable();
        if self.trace { eprintln!("conflict {:?} ids={:?}", acc.kind, ids); }
        for l in ids {
            let loan = &self.loans[l as usize];
            if loan.ignored || !self.overlap(&loan.place, &acc.place, acc.shallow && !(acc.kind == Kind::Write && self.fake_loans.contains(&l))) {
                continue;
            }
            // A two-phase borrow only reserves until its call: it is as a
            // shared borrow to what only reads.
            let reserved = loan.reserved.contains(&pt);
            if self.fake_loans.contains(&l) {
                // A shallow borrow: only what changes the place itself, or
                // what holds it, is in its way.
                if matches!(acc.kind, Kind::Write | Kind::MutBorrow | Kind::Reserve)
                    && (acc.place.proj.len() <= loan.place.proj.len()
                        || acc.kind == Kind::Write && self.cfg.tested.iter().any(|t| {
                            t.local == loan.place.local
                                && t.proj.starts_with(&loan.place.proj)
                                && acc.place.proj.len() > loan.place.proj.len()
                                && acc.place.proj.len() <= t.proj.len()
                                && self.overlap(t, &acc.place, false)
                        }))
                {
                    self.out.push(Raw { kind: ErrorKind::MutateInGuard, node: acc.node, local: None, sub: 0, key: 0, upvar: None });
                }
                continue;
            }
            // What the guard borrowed of a binding is the scrutinee itself:
            // taking the binding's value (at its pattern) moves out of it.
            let rebind = acc.kind == Kind::Write
                && acc.place.proj.is_empty()
                && self.cfg.guard_locals.contains(&acc.place.local)
                && self.cfg.locals[acc.place.local.0 as usize].node == Some(acc.node);
            if rebind && loan.mutbl == Mutbl::Mut {
                continue;
            }
            let kind: ErrorKind = match (acc.kind, loan.mutbl) {
                _ if rebind => ErrorKind::MoveBorrowed,
                // A closure that holds a `&mut` variable uniquely, made while
                // it is borrowed; or a borrow while one holds it.
                (Kind::MutBorrow, _) if self.unique_capture_at(pt, &acc.place) => ErrorKind::UniqueWhileBorrowed,
                (Kind::Reserve | Kind::MutBorrow | Kind::SharedBorrow, _) if !reserved && self.is_unique(loan) => ErrorKind::BorrowWhileUnique,
                (Kind::Read, Mutbl::Mut) if !reserved => ErrorKind::UseWhileMutBorrowed,
                (Kind::Reserve, Mutbl::Mut) if !reserved => ErrorKind::MutBorrowTwice,
                (Kind::SharedBorrow, Mutbl::Mut) if !reserved => ErrorKind::SharedWhileMutBorrowed,
                (Kind::MutBorrow, Mutbl::Mut) => ErrorKind::MutBorrowTwice,
                (Kind::MutBorrow, Mutbl::Not) => ErrorKind::MutWhileShared,
                (Kind::Write, _) => ErrorKind::AssignBorrowed,
                (Kind::Move, _) => ErrorKind::MoveBorrowed,
                (Kind::DropAt, _) if self.drop_loans.contains_key(&l) => ErrorKind::BorrowedAtDrop,
                (Kind::DropAt, _) if selfs.contains(&l) => ErrorKind::DoesNotLiveLongEnough,
                (Kind::Dead, _) => {
                    let local = loan.place.local;
                    // (What a macro declares is not for us to judge.)
                    let decl = if self.cfg.locals[local.0 as usize].kind == LocalKind::Temp { self.def_node.get(&local.0).copied() } else { self.cfg.locals[local.0 as usize].node };
                    if let (Some(n), Some(orig)) = (decl, self.original)
                        && !orig(n)
                        && !self.is_vec_macro(local)
                        // (A `super let` of a macro lives as long as the block it is the value of.)
                        && !self.cfg.super_lets.contains(&local)
                        && !(self.cfg.locals[local.0 as usize].kind == LocalKind::Temp && !self.hidden_return && returns.binary_search(&l).is_ok())
                    {
                        continue;
                    }
                    if self.cfg.thread_locals.contains(&local) {
                        // (It lives as long as the thread: only what needs it longer is an error.)
                        continue;
                    } else if self.drop_loans.get(&l).is_some_and(|&deref| deref || returns.binary_search(&l).is_ok()) && !self.const_mode {
                        ErrorKind::BorrowedAtDrop
                    } else if self.const_mode {
                        // (Its temporaries are promoted; its variables are not.)
                        if self.cfg.locals[local.0 as usize].kind != LocalKind::Var || returns.binary_search(&l).is_err() || matches!(self.cx.tcx.kind(self.cfg.locals[0].ty), TyKind::Ptr(..)) {
                            continue;
                        }
                        ErrorKind::DoesNotLiveLongEnough
                    } else if loan.capture && returns.binary_search(&l).is_ok() && self.hidden_return && self.result_def(pt.0).1 {
                        ErrorKind::DoesNotLiveLongEnough
                    } else if loan.capture && returns.binary_search(&l).is_ok() && self.async_loans.contains(&l) {
                        ErrorKind::ReturnsLocalData
                    } else if loan.capture && returns.binary_search(&l).is_ok() {
                        self.e0373(&loan.place)
                    } else if returns.binary_search(&l).is_ok() && !self.hidden_return {
                        ErrorKind::ReturnsLocalData
                    } else if self.cfg.locals[local.0 as usize].kind == LocalKind::Temp {
                        ErrorKind::TemporaryDropped
                    } else if loan.capture
                        && self.async_loans.contains(&l)
                        && st.held.iter().any(|(&h, slots)| h != 0 && live.get(h) && slots.iter().any(|s| s.contains(&l)) && self.cfg.locals[h as usize].kind == LocalKind::Temp && self.flows_to_return(h))
                    {
                        // The future an `async` closure's call makes, returned.
                        ErrorKind::ReturnsLocalData
                    } else if loan.capture
                        && st.held.iter().any(|(&h, slots)| h != 0 && live.get(h) && slots.iter().any(|s| s.contains(&l)) && self.cfg.locals[h as usize].kind == LocalKind::Temp && self.flows_to_return(h))
                    {
                        // A closure on its way to being returned.
                        self.e0373(&loan.place)
                    } else if loan.capture
                        && st.held.iter().any(|(&h, slots)| h != 0 && h < local.0 && live.get(h) && slots.iter().any(|s| s.contains(&l)) && !self.moved_from_temp(h) && !self.holds_plain_ref(h))
                    {
                        // A closure that outlives what it borrows, held by a
                        // variable declared before it.
                        ErrorKind::ClosureOutlivesBlock
                    } else {
                        ErrorKind::DoesNotLiveLongEnough
                    }
                }
                _ => continue,
            };
            let code = kind.code();
            let node = match code {
                Some(Code::E0515) if returns.binary_search(&l).is_ok() => self.result_def(pt.0).0.unwrap_or(loan.node),
                Some(Code::E0597) if loan.capture => loan.use_node.unwrap_or(loan.node),
                Some(Code::E0597 | Code::E0515 | Code::E0373 | Code::E0712 | Code::E0713) => loan.node,
                Some(Code::E0716) => self.def_node.get(&loan.place.local.0).copied().unwrap_or(loan.node),
                _ => acc.node,
            };
            // (`&&x` returned: the local and the temporary holding `&x` are each reported.)
            let key = if matches!(code, Some(Code::E0515 | Code::E0505)) { loan.place.local.0 as usize + 1 } else { 0 };
            self.out.push(Raw { kind, node, local: None, sub: 0, key, upvar: None });
            // (One error for what dies, at the first borrow of it.)
            // (A closure's captures of different parts are each reported.)
            if acc.kind == Kind::Dead && code != Some(Code::E0373) {
                break;
            }
        }
    }

    /// The loans of a place inside a value that has a `Drop` impl: its
    /// destructor may use what is borrowed (E0713).
    fn find_drop_loans(&mut self, solver: &mut Solver<'_, '_>) {
        for i in 0..self.loans.len() {
            let loan = &self.loans[i];
            if loan.ignored || loan.capture {
                continue;
            }
            let place = loan.place.clone();
            if let Some(after) = self.drop_field(solver, &place) {
                self.drop_loans.insert(i as u32, after);
            }
        }
    }

    /// Whether `place` is inside a value that has a `Drop` impl, reached by
    /// fields and boxes; if so, whether a reference is dereferenced after.
    fn drop_field(&self, solver: &mut Solver<'_, '_>, place: &Place) -> Option<bool> {
        let tcx = self.cx.tcx;
        let mut ty = self.cfg.locals[place.local.0 as usize].ty;
        let mut field = false;
        let mut after = false;
        let mut owned = true;
        for pr in &place.proj {
            match pr {
                Proj::Field(_, t) => {
                    if owned && solver.has_drop_impl(ty) {
                        field = true;
                    }
                    ty = *t;
                }
                Proj::Deref => match tcx.kind(ty) {
                    TyKind::Adt(d, l) if tcx.lang.get("owned_box") == Some(&d) => ty = tcx.tys(l).first().copied().unwrap_or(ty),
                    TyKind::Ref(_, x) | TyKind::Ptr(_, x) => {
                        if field {
                            after = true;
                        } else {
                            owned = false;
                        }
                        ty = x;
                    }
                    _ => {}
                },
                Proj::Index(_, e) | Proj::ConstIndex(_, _, e, _) => ty = *e,
                Proj::Subslice(_, _, _, e) => ty = tcx.mk(TyKind::Slice(*e)),
                Proj::Downcast(_) => {}
            }
        }
        (field && owned).then_some(after)
    }

    /// Whether `l` is the temporary that a `vec![..]` makes, which is the
    /// program's own as much as a call's result is.
    fn is_vec_macro(&self, l: Local) -> bool {
        self.cfg.locals[l.0 as usize].kind == LocalKind::Temp
            && self.cfg.blocks.iter().any(|b| {
                matches!(&b.term, Some((Term::Call { func: Callee::Fn(d, _), dest, .. }, _))
                    if dest.local == l && dest.proj.is_empty() && self.cx.r.defs[d.0 as usize].name == "box_assume_init_into_vec_unsafe")
            })
    }

    /// Whether `h` is given a value by a call, or a block tail (a temporary
    /// moved into it): `let f = { let x = ..; || x };`.
    /// Whether the value of `h` is copied, moved or cast on into the
    /// function's result.
    fn flows_to_return(&self, h: u32) -> bool {
        let mut seen = vec![h];
        let mut i = 0;
        while i < seen.len() {
            let cur = seen[i];
            i += 1;
            for b in &self.cfg.blocks {
                for s in &b.stmts {
                    if let StmtKind::Assign(d, Rvalue::Use(Operand::Use(p)) | Rvalue::Cast(Operand::Use(p), _)) = &s.kind
                        && p.local.0 == cur
                        && p.proj.is_empty()
                        && d.proj.is_empty()
                        && !seen.contains(&d.local.0)
                    {
                        if d.local.0 == 0 {
                            return true;
                        }
                        seen.push(d.local.0);
                    }
                }
            }
        }
        false
    }

    fn moved_from_temp(&self, h: u32) -> bool {
        self.cfg.blocks.iter().any(|b| {
            matches!(&b.term, Some((Term::Call { dest, .. }, _)) if dest.local.0 == h) ||
            b.stmts.iter().any(|s| {
                matches!(&s.kind, StmtKind::Assign(d, Rvalue::Use(Operand::Use(p)))
                    if d.local.0 == h && d.proj.is_empty() && self.cfg.locals[p.local.0 as usize].kind == LocalKind::Temp)
            })
        })
    }

    /// One step of the sticky loans in scope: a borrow starts one, an
    /// assignment to the variable it goes through ends it.
    fn scope_step(&self, at: Option<(u32, u32)>, kind: Option<&StmtKind>, dest: Option<&Place>, scope: &mut Vec<u32>, live_after: Option<&Bits>) {
        if let Some(StmtKind::StorageDead(l)) = kind {
            let ids = self.rooted_ids(*l);
            scope.retain(|x| !ids.contains(x));
        }
        if let Some(at) = at
            && let Some(&l) = self.loan_at.get(&at)
            && (self.sticky.contains(&l) || self.wide.contains_key(&l))
        {
            union_into(scope, &vec![l]);
        }
        if let Some(d) = dest {
            if d.proj.is_empty() {
                let ids = self.rooted_ids(d.local);
                scope.retain(|x| !ids.contains(x));
            } else if d.proj.iter().all(|p| matches!(p, Proj::Field(..) | Proj::Deref | Proj::Downcast(_))) {
                scope.retain(|&x| !(self.rooted_ids(d.local).contains(&x) && self.loans[x as usize].place.proj.starts_with(&d.proj)));
            }
        }
        if let Some(live) = live_after {
            self.drop_dead_wide(live, scope);
        }
    }

    /// Ends the wide loans none of whose region's locals is live.
    fn drop_dead_wide(&self, live: &Bits, scope: &mut Vec<u32>) {
        let nl = self.cfg.locals.len() as u32;
        scope.retain(|l| self.wide.get(l).is_none_or(|r| r.iter().any(|&x| live.get(nl + x))));
    }

    /// What is live before and after each statement of a block.
    fn block_live(&self, b: u32) -> Vec<Bits> {
        let nl = self.cfg.locals.len();
        let data = &self.cfg.blocks[b as usize];
        let n = data.stmts.len();
        let mut live = vec![Bits::new(2 * nl); n + 2];
        let Some((term, _)) = &data.term else { return live };
        let mut out = Bits::new(2 * nl);
        for s in term.successors() {
            out.or(&self.live_in[s.0 as usize]);
        }
        live[n + 1] = out.clone();
        let mut cur = out;
        self.live_before_term(term, &mut cur);
        live[n] = cur.clone();
        for i in (0..n).rev() {
            self.live_before(&data.stmts[i].kind, (b, i as u32), &mut cur);
            live[i] = cur.clone();
        }
        live
    }

    /// Finds the loans to keep while a local they reach is live: where a
    /// holder was copied to another (earlier or later), the region is one.
    fn compute_wide(&mut self, held_ever: &FastMap<u32, Set>) {
        let cx = self.cx;
        let mut flows: Vec<(u32, u32, u32, u32)> = Vec::new();
        for b in self.cfg.reachable() {
            for (i, s) in self.cfg.blocks[b.0 as usize].stmts.iter().enumerate() {
                if let StmtKind::Assign(d, Rvalue::Use(Operand::Use(p)) | Rvalue::Cast(Operand::Use(p), _)) = &s.kind
                    && d.local != p.local
                    && cx.slots(d.ty) > 0
                    && cx.slots(p.ty) > 0
                {
                    flows.push((p.local.0, d.local.0, b.0, i as u32));
                }
            }
        }
        if flows.is_empty() {
            return;
        }
        let n = self.loans.len() as u32;
        let mut by_loan: FastMap<u32, Vec<u32>> = FastMap::default();
        for (&loc, ls) in held_ever {
            for &l in ls {
                by_loan.entry(l).or_default().push(loc);
            }
        }
        for (l, holders) in by_loan {
            let x = &self.loans[l as usize];
            if l >= n || x.ignored || x.universal || x.capture || self.fake_loans.contains(&l) || self.sticky.contains(&l) {
                continue;
            }
            // (A copy that can run after the borrow is followed already.)
            let (lb, li) = (x.block, x.idx);
            let mut after = vec![false; self.cfg.blocks.len()];
            let mut work: Vec<u32> = self.cfg.blocks[lb as usize].term.iter().flat_map(|(t, _)| t.successors()).map(|b| b.0).collect();
            while let Some(b) = work.pop() {
                if std::mem::replace(&mut after[b as usize], true) {
                    continue;
                }
                work.extend(self.cfg.blocks[b as usize].term.iter().flat_map(|(t, _)| t.successors()).map(|b| b.0));
            }
            let mut region = holders.clone();
            let mut i = 0;
            while i < region.len() {
                for &(a, b, fb, fi) in &flows {
                    if after[fb as usize] || fb == lb && fi >= li {
                        continue;
                    }
                    if a == region[i] && !region.contains(&b) {
                        region.push(b);
                    }
                }
                i += 1;
            }
            if region.len() > holders.len() {
                self.wide.insert(l, region);
            }
        }
    }

    /// The loans that reach the return value, and where each is in scope.
    fn compute_sticky(&mut self) -> Vec<Option<Vec<u32>>> {
        let cfg = self.cfg;
        let mut returned: Set = Vec::new();
        let mut held_ever: FastMap<u32, Set> = FastMap::default();
        for b in cfg.reachable() {
            let Some(mut st) = self.entry[b.0 as usize].clone() else { continue };
            let mut ever = |st: &State| {
                for (&loc, v) in &st.held {
                    for sl in v {
                        union_into(held_ever.entry(loc).or_default(), sl);
                    }
                }
            };
            let note = |st: &State, out: &mut Set| {
                if let Some(v) = st.held.get(&0) {
                    for s in v {
                        union_into(out, s);
                    }
                }
            };
            note(&st, &mut returned);
            ever(&st);
            for (i, s) in cfg.blocks[b.0 as usize].stmts.iter().enumerate() {
                self.transfer_stmt(b.0, i as u32, s, &mut st);
                note(&st, &mut returned);
                ever(&st);
            }
        }
        let n = self.loans.len() as u32;
        self.sticky = returned
            .into_iter()
            .filter(|&l| l < n && {
                let x = &self.loans[l as usize];
                !x.ignored && !x.universal && !x.capture && !self.fake_loans.contains(&l)
            })
            .collect();
        self.compute_wide(&held_ever);
        let mut scopes: Vec<Option<Vec<u32>>> = vec![None; cfg.blocks.len()];
        if self.sticky.is_empty() && self.wide.is_empty() {
            return scopes;
        }
        scopes[Cfg::ENTRY.0 as usize] = Some(Vec::new());
        let mut work = vec![Cfg::ENTRY];
        while let Some(b) = work.pop() {
            let mut sc = scopes[b.0 as usize].clone().unwrap_or_default();
            let data = &cfg.blocks[b.0 as usize];
            let live = self.block_live(b.0);
            for (i, s) in data.stmts.iter().enumerate() {
                let dest = if let StmtKind::Assign(d, _) = &s.kind { Some(d) } else { None };
                self.scope_step(Some((b.0, i as u32)), Some(&s.kind), dest, &mut sc, Some(&live[i + 1]));
            }
            let Some((term, _)) = &data.term else { continue };
            if let Term::Call { dest, .. } = term {
                self.scope_step(None, None, Some(dest), &mut sc, None);
            }
            for t in term.successors() {
                let mut sc = sc.clone();
                self.drop_dead_wide(&self.live_in[t.0 as usize], &mut sc);
                let e = &mut scopes[t.0 as usize];
                let changed = match e {
                    None => {
                        *e = Some(sc.clone());
                        true
                    }
                    Some(v) => {
                        let mut c = false;
                        for &l in &sc {
                            c |= union_into(v, &vec![l]);
                        }
                        c
                    }
                };
                if changed {
                    work.push(t);
                }
            }
        }
        scopes
    }

    fn report(mut self, solver: &mut Solver<'_, '_>) -> Vec<Raw> {
        let cfg = self.cfg;
        let nl = cfg.locals.len();
        if self.trace {
            eprintln!("drop_loans {:?}", self.drop_loans);
            eprintln!("=== {}", cfg.name);
            for (i, l) in self.loans.iter().enumerate() {
                eprintln!("loan {i}: {:?} {:?} ignored={} at bb{}#{}", l.mutbl, (l.place.local, &l.place.proj), l.ignored, l.block, l.idx);
            }
        }
        let polonius = self.cx.polonius.get(cfg.krate as usize).copied().unwrap_or(false);
        let scopes = if polonius || cfg.closure.is_some() || self.const_mode { Vec::new() } else { self.compute_sticky() };
        let annots = self.annotated_locals();
        for b in cfg.reachable() {
            let Some(mut st) = self.entry[b.0 as usize].clone() else { continue };
            let data = &cfg.blocks[b.0 as usize];
            let Some((term, term_node)) = &data.term else { continue };
            self.scope = scopes.get(b.0 as usize).cloned().flatten().unwrap_or_default();
            // What is live before each statement.
            let n = data.stmts.len();
            let mut live = vec![Bits::new(2 * nl); n + 2];
            let mut out = Bits::new(2 * nl);
            for s in term.successors() {
                out.or(&self.live_in[s.0 as usize]);
            }
            live[n + 1] = out.clone();
            let mut cur = out;
            self.live_before_term(term, &mut cur);
            live[n] = cur.clone();
            for i in (0..n).rev() {
                self.live_before(&data.stmts[i].kind, (b.0, i as u32), &mut cur);
                live[i] = cur.clone();
            }
            for (i, s) in data.stmts.iter().enumerate() {
                if self.trace {
                    eprintln!("bb{} #{i}: {:?}  live={:?}", b.0, s.kind, (0..nl as u32).filter(|&l| live[i].get(l)).collect::<Vec<_>>());
                    eprintln!("      held={:?}", st.held);
                }
                let (reads, writes) = self.accesses(solver, s, (b.0, i as u32));
                let own = self.loan_at.get(&(b.0, i as u32)).copied();
                // (The fake borrow of a scrutinee is no access of it.)
                let (reads, writes) = if own.is_some_and(|l| self.fake_loans.contains(&l)) { (Vec::new(), Vec::new()) } else { (reads, writes) };
                // (Its own loan is not in its way, unless something other than
                // what is assigned holds it: the loan of an earlier turn of a
                // loop.)
                let own = own.filter(|&l| match &s.kind {
                    StmtKind::Assign(d, _) => {
                        let nl = self.cfg.locals.len() as u32;
                        !self.scope.contains(&l) && !st.held.iter().any(|(&h, slots)| h != d.local.0 && (live[i].get(nl + h) || live[i].get(h)) && slots.iter().any(|sl| sl.contains(&l)))
                    }
                    _ => true,
                });
                let returns = st.held.get(&0).map(|v| v.iter().flatten().copied().collect::<Set>()).map(|mut v| {
                    v.sort_unstable();
                    v.dedup();
                    v
                });
                let returns = returns.unwrap_or_default();
                let before = self.out.len();
                for a in &reads {
                    self.conflict(&st, &live[i], a, own, (b.0, i as u32), &returns);
                }
                let used = self.out[before..].iter().any(|r| r.kind.code() == Some(Code::E0503));
                let read = self.out.len();
                for a in &writes {
                    // (A whole-variable assignment ends the loans of what it
                    // pointed to: they are not in its way unless it is.)
                    self.conflict(&st, &live[i + 1], a, own, (b.0, i as u32), &returns);
                }
                // (`x += 1` of what is mutably borrowed is one error, that of
                // its use; through a reference, it is both.)
                if used && writes.iter().all(|a| !a.place.proj.contains(&Proj::Deref)) {
                    let mut k = 0;
                    self.out.retain(|r| {
                        k += 1;
                        k <= read || r.kind.code() != Some(Code::E0506)
                    });
                }
                self.static_fields(s, &st);
                if let StmtKind::Assign(_, Rvalue::Use(Operand::Use(p))) = &s.kind
                    && self.is_copy(solver, p.ty)
                {
                    self.static_copy(p, &st, s.node);
                }
                // A `&mut` field of a value with a destructor, returned as it
                // is: reborrowed for as long as the result lives.
                if let StmtKind::Assign(d, Rvalue::Use(Operand::Use(p))) = &s.kind
                    && d.local.0 == 0
                    && d.proj.is_empty()
                    && !p.proj.is_empty()
                    && matches!(self.cx.tcx.kind(p.ty), TyKind::Ref(Mutbl::Mut, _))
                    && self.drop_field(solver, p).is_some()
                {
                    self.out.push(Raw { kind: ErrorKind::BorrowedAtDrop, node: p.at.unwrap_or(s.node), local: None, sub: 0, key: 0, upvar: None });
                }
                let env_before = self.env_holds(&st);
                self.transfer_stmt(b.0, i as u32, s, &mut st);
                if !self.sticky.is_empty() || !self.wide.is_empty() {
                    let mut sc = std::mem::take(&mut self.scope);
                    let dest = if let StmtKind::Assign(d, _) = &s.kind { Some(d) } else { None };
                    self.scope_step(Some((b.0, i as u32)), Some(&s.kind), dest, &mut sc, Some(&live[i + 1]));
                    self.scope = sc;
                }
                self.closure_env(env_before, &st, s.node);
                self.static_params(s, &st);
                if let StmtKind::Assign(d, _) = &s.kind
                    && d.proj.is_empty()
                    // (A static holds only what lives forever.)
                    && (self.cfg.static_vars.contains(&d.local) || self.cfg.locals[d.local.0 as usize].kind == LocalKind::Static)
                {
                    self.static_annotation(d.local, &st, s.node);
                }
            }
            // The terminator.
            let ti = n as u32;
            match term {
                Term::Call { func, args, dest, .. } => {
                    let mut reads: Vec<Access> = Vec::new();
                    let mut ops: Vec<&Operand> = args.iter().collect();
                    if let Callee::Value(o) = func {
                        ops.push(o);
                    }
                    for o in ops {
                        if let Operand::Use(p) = o {
                            let mut a = self.operand_access(solver, p, *term_node, false);
                            // (A closure called is borrowed, not moved.)
                            if matches!(func, Callee::Value(f) if std::ptr::eq(f, o)) && a.kind == Kind::Move && matches!(self.cx.tcx.kind(p.ty), TyKind::Closure(..)) {
                                a.kind = Kind::Read;
                            }
                            reads.push(a);
                            if self.is_copy(solver, p.ty) {
                                self.static_copy(p, &st, *term_node);
                            }
                        }
                    }
                    // Two-phase borrows of this call become mutable now.
                    let acts: Vec<u32> = (0..self.loans.len() as u32).filter(|&l| self.loans[l as usize].act == Some((b.0, ti))).collect();
                    let returns = Set::new();
                    for l in acts {
                        let place = self.loans[l as usize].place.clone();
                        let node = self.loans[l as usize].node;
                        let a = Access { place, kind: Kind::MutBorrow, node, shallow: false };
                        // (Two borrows made for one call: the later one is the one at fault.)
                        self.skip = (0..self.loans.len() as u32).filter(|&o| o > l && self.loans[o as usize].act == Some((b.0, ti))).collect();
                        self.conflict(&st, &live[n], &a, Some(l), (b.0, ti), &returns);
                        self.skip.clear();
                    }
                    for a in &reads {
                        self.conflict(&st, &live[n], a, None, (b.0, ti), &returns);
                    }
                    let w = Access { place: dest.clone(), kind: Kind::Write, node: *term_node, shallow: true };
                    self.conflict(&st, &live[n + 1], &w, None, (b.0, ti), &returns);
                    if let Callee::Fn(d, targs) = func {
                        // (`let f = S::<&'a u32>; f(&x)`: what the path says.)
                        let at = self.cfg.call_paths.iter().find(|x| x.0 == *term_node).map_or(*term_node, |x| x.1);
                        let user = self.user_args(at, *d, *targs);
                        let regions = self.user_regions(at, *d);
                        let tys = self.cx.tcx.tys(*targs);
                        // (A trait method: what the impl it runs says of its `Self`, as `dyn Trait + 'static`.)
                        let tr = crate::mono::trait_of(self.cx.r, *d);
                        let target = if tr.is_some() { solver.resolve_method(*d, &tys).map_or(*d, |x| x.0) } else { *d };
                        // (A default method: what the impl's header says of the trait's parameters.)
                        let header = match tr {
                            Some(tr) if target == *d => {
                                let ps = self.cx.tcx.all_params(tr);
                                self.impl_static(solver, tr, &tys).into_iter().map(|(j, k)| (ps[j], k)).collect()
                            }
                            // (`T: Trait` where the impl for the type given is for `Box<dyn X + 'static>`.)
                            None => self.bound_static(solver, *d, &tys),
                            _ => Vec::new(),
                        };
                        self.static_requirements(target, args, &st, *term_node, &user, &regions, &header);
                        self.shared_annotations(*d, args, &st, *term_node, &annots);
                        self.closure_requirements(*d, args, &st, *term_node);
                        self.check_closure_requirements(*d, args, &st);
                    }
                }
                Term::Switch { discr: Operand::Use(p), .. } => {
                    let a = Access { place: p.clone(), kind: Kind::Read, node: p.at.unwrap_or(*term_node), shallow: false };
                    self.conflict(&st, &live[n], &a, None, (b.0, ti), &Set::new());
                }
                Term::Return => {
                    // What is returned must not hold the function's own data.
                    if let Some(slots) = st.held.get(&0) {
                        let mut ids: Set = Vec::new();
                        for s in slots {
                            union_into(&mut ids, s);
                        }
                        // A closure whose result is a lifetime of its arguments
                        // (`F: Fn(&T) -> &T`) that returns a borrow of a variable it captured.
                        let ret_hr = self.cfg.closure.is_some_and(|c| self.cx.hr.get(&c).is_some_and(|v| v.len() == self.cfg.arg_count && v.last() == Some(&true)));
                        if ret_hr {
                            for &l in &ids {
                                let loan = &self.loans[l as usize];
                                if loan.place.local == Local(1) && !loan.universal && matches!(loan.place.proj.as_slice(), [Proj::Field(..), Proj::Deref]) {
                                    let node = loan.node;
                                    self.out.push(Raw { kind: ErrorKind::DoesNotLiveLongEnough, node, local: None, sub: 0, key: 0, upvar: None });
                                }
                            }
                        }
                        for l in ids {
                            let loan = &self.loans[l as usize];
                            if loan.ignored || self.through_ref(&loan.place) {
                                continue;
                            }
                            if self.const_mode {
                                // (Its temporaries are promoted; its variables are not.)
                                let local = loan.place.local;
                                if self.cfg.locals[local.0 as usize].kind == LocalKind::Var
                                    && let (Some(n), Some(orig)) = (self.cfg.locals[local.0 as usize].node, self.original)
                                    && orig(n)
                                {
                                    let node = loan.node;
                                    self.out.push(Raw { kind: ErrorKind::DoesNotLiveLongEnough, node, local: None, sub: 0, key: 0, upvar: None });
                                }
                                continue;
                            }
                            let (rnode, from_var) = self.result_def(b.0);
                            let node = rnode.unwrap_or(loan.node);
                            // (Returned as an `impl Trait` with no lifetime bound,
                            // rustc says the borrow does not live long enough.)
                            let temp = self.cfg.locals[loan.place.local.0 as usize].kind == LocalKind::Temp;
                            let kind = if self.cfg.thread_locals.contains(&loan.place.local) {
                                ErrorKind::ThreadLocalOutlives
                            } else if self.drop_loans.contains_key(&l) {
                                ErrorKind::BorrowedAtDrop
                            } else if loan.capture && self.hidden_return && from_var {
                                ErrorKind::DoesNotLiveLongEnough
                            } else if loan.capture {
                                self.e0373(&loan.place)
                            } else if self.hidden_return && temp {
                                ErrorKind::TemporaryDropped
                            } else if self.hidden_return {
                                ErrorKind::DoesNotLiveLongEnough
                            } else {
                                ErrorKind::ReturnsLocalData
                            };
                            let node = match kind.code() {
                                Some(Code::E0597) if loan.capture => loan.use_node.unwrap_or(loan.node),
                                Some(Code::E0597 | Code::E0373 | Code::E0712) => loan.node,
                                Some(Code::E0716) => self.def_node.get(&loan.place.local.0).copied().unwrap_or(loan.node),
                                _ => node,
                            };
                            let key = if kind.code() == Some(Code::E0515) { loan.place.local.0 as usize + 1 } else { 0 };
                            self.out.push(Raw { kind, node, local: None, sub: 0, key, upvar: None });
                        }
                    }
                }
                _ => {}
            }
            let env_before = self.env_holds(&st);
            self.transfer_term(term, &mut st);
            self.closure_env(env_before, &st, *term_node);
        }
        let mut seen = std::collections::HashSet::new();
        // (A closure that outlives several variables: an error for each.)
        self.out.retain(|r| seen.insert((r.kind.code(), r.node, r.key, (r.kind.code() == Some(Code::E0373)).then(|| match &r.kind {
            // (Two tuple fields of one variable are one error: rustc moves
            // the one that is not `Copy` into the closure, which we do not
            // tell apart.)
            ErrorKind::ClosureOutlivesFunction(Some(n)) if n.rsplit('.').next().is_some_and(|l| !l.is_empty() && l.bytes().all(|c| c.is_ascii_hexdigit() && c < b'a')) => {
                ErrorKind::ClosureOutlivesFunction(Some(n.rsplit_once('.').map_or(n.as_str(), |x| x.0).to_string()))
            }
            k => k.clone(),
        }))));
        self.out
    }

    /// Where the function's result is given its value: the node (a `return`'s
    /// operand, the tail), and whether it is copied from a variable (a closure
    /// returned through a variable is E0597, not E0373). In block `b` if it is
    /// there, else the last.
    /// Where the closure at `n` first names the variable `p` is of.
    fn capture_use(&self, n: NodeId, p: &Place) -> Option<NodeId> {
        use crate::ast::Kind;
        let decl = self.cfg.locals[p.local.0 as usize].node?;
        let (k, f) = (self.cfg.krate as usize, self.cfg.file as usize);
        let ast = &self.cx.crates[k].files[f].ast;
        // (A parameter: its pattern.)
        let decl = if ast.kind(decl) == Kind::Param { ast.children(decl).first().copied().unwrap_or(decl) } else { decl };
        let mut stack = vec![n];
        let mut best: Option<NodeId> = None;
        // (A use of the whole variable stands for the capture over one of a part of it.)
        let mut fielded: Vec<NodeId> = Vec::new();
        let mut best_field = false;
        while let Some(x) = stack.pop() {
            if ast.kind(x) == Kind::Field
                && let Some(&b) = ast.children(x).first()
            {
                fielded.push(b);
            }
            if ast.kind(x) == Kind::PathExpr
                && let Some(path) = ast.child(x, Kind::Path)
                && matches!(self.cx.r.res_of(k, f, path), Some(crate::resolve::Res::Local(d)) if *d == decl)
            {
                let field = fielded.contains(&x);
                if best.is_none_or(|b| (field, ast.node(x).first) < (best_field, ast.node(b).first)) {
                    best = Some(x);
                    best_field = field;
                }
                continue;
            }
            stack.extend(ast.children(x).iter().copied());
        }
        best
    }

    /// Whether local `h` is a reference to a plain value (never a closure
    /// holding the borrow).
    fn holds_plain_ref(&self, h: u32) -> bool {
        let tcx = self.cx.tcx;
        matches!(tcx.kind(self.cfg.locals[h as usize].ty), TyKind::Ref(_, i) if matches!(tcx.kind(i), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Bool | TyKind::Char | TyKind::Float(_)))
    }

    /// E0373 for a closure that borrows `p` and outlives the function.
    fn e0373(&self, p: &Place) -> ErrorKind {
        let Some(n) = &self.cfg.locals[p.local.0 as usize].name else {
            return ErrorKind::ClosureOutlivesFunction(None);
        };
        // `self.start.line`: the fields named, through any derefs.
        let mut name = n.clone();
        let mut t = self.cfg.locals[p.local.0 as usize].ty;
        for pr in &p.proj {
            if let Proj::Field(i, _) = pr {
                let f = match self.cx.tcx.kind(t) {
                    TyKind::Adt(d, _) => self.cx.tcx.adts.get(&d).and_then(|a| a.variants.first()).and_then(|v| v.fields.get(*i as usize)).map(|f| f.name.to_string()),
                    TyKind::Tuple(_) => Some(i.to_string()),
                    _ => None,
                };
                name.push('.');
                name.push_str(f.as_deref().unwrap_or("_"));
            }
            t = self.cx.after(t, pr);
        }
        ErrorKind::ClosureOutlivesFunction(Some(name))
    }

    fn result_def(&self, b: u32) -> (Option<NodeId>, bool) {
        let find = |data: &BlockData| {
            if let Some((Term::Call { dest, .. }, n)) = &data.term
                && dest.local == Local(0)
                && dest.proj.is_empty()
            {
                return Some((Some(*n), false));
            }
            data.stmts.iter().rev().find_map(|s| match &s.kind {
                StmtKind::Assign(d, rv) if d.local == Local(0) && d.proj.is_empty() => {
                    let from_var = matches!(rv, Rvalue::Use(Operand::Use(p)) if self.cfg.locals[p.local.0 as usize].kind == LocalKind::Var);
                    Some((Some(s.node), from_var))
                }
                _ => None,
            })
        };
        if let Some(r) = find(&self.cfg.blocks[b as usize]) {
            return r;
        }
        self.cfg.reachable().iter().rev().find_map(|x| find(&self.cfg.blocks[x.0 as usize])).unwrap_or((None, false))
    }

    /// `let x: &'static T = ..;`: what it holds must not be borrowed from
    /// the function's own data.
    fn static_annotation(&mut self, v: Local, st: &State, at: NodeId) {
        let Some(slots) = st.held.get(&v.0) else { return };
        // (`&'static T` is well-formed only when `T: 'static`: what `T` holds too.)
        let ids: Vec<u32> = slots.iter().flatten().copied().collect();
        let cm = std::mem::replace(&mut self.const_mode, false);
        self.flag_static(&ids, at);
        self.const_mode = cm;
    }


    /// A closure's parameters: each region of its declared type, that the
    /// callee names or that is `for<'x>`, is held on entry by a loan that
    /// stands for it (`region`), so that flows between them can be seen.
    fn closure_regions(&mut self) {
        let (cx, cfg) = (self.cx, self.cfg);
        let Some(c) = cfg.closure else { return };
        let Some(tys) = cx.hr_tys.get(&c) else { return };
        if self.const_mode {
            return;
        }
        for (i, t) in tys.iter().enumerate() {
            let a = 2 + i;
            if a > cfg.arg_count {
                continue;
            }
            let ty = cfg.locals[a].ty;
            let mut ds = Vec::new();
            desc(cx, t, ty, &mut ds);
            if ds.len() != cx.slots(ty) as usize {
                continue;
            }
            let mut slots = self.init.held.get(&(a as u32)).cloned().unwrap_or_else(|| vec![Vec::new(); ds.len()]);
            for (k, syms) in ds.iter().enumerate() {
                let [Sym::Reg(r @ (Region::Bound(_) | Region::Param(_)))] = syms.as_slice() else { continue };
                if let Some(&l) = slots[k].first() {
                    if self.loans[l as usize].universal {
                        self.loans[l as usize].region = Some(*r);
                    }
                    continue;
                }
                let id = self.loans.len() as u32;
                self.loans.push(Loan {
                    place: Place::local(Local(a as u32), ty),
                    mutbl: Mutbl::Not,
                    node: cfg.locals[a].node.unwrap_or(cfg.node),
                    block: 0,
                    idx: 0,
                    act: None,
                    reserved: Default::default(),
                    ignored: true,
                    capture: false,
                    universal: false,
                    use_node: None,
                    deref_only: false,
                    region: Some(*r),
                });
                slots[k] = vec![id];
            }
            self.init.held.insert(a as u32, slots);
        }
    }

    /// In a closure body: a call that stores a value holding one parameter
    /// region into a place invariant in another (`cell_a.set(cell_x.get())`)
    /// needs the first to outlive the second. What the declared parameter
    /// types do not give is a requirement of the creator: a `for<'x>`
    /// region on the longer side stands for any region, so only the free
    /// regions known to be shorter than it can be required to outlive
    /// `'static` (the shorter side, if `for<>`, is approximated by `'static`).
    fn closure_requirements(&mut self, d: DefId, args: &[Operand], st: &State, at: NodeId) {
        let cx = self.cx;
        let Some(c) = self.cfg.closure else { return };
        let Some(tys) = cx.hr_tys.get(&c) else { return };
        let Some(sig) = cx.sig(d) else { return };
        if sig.inputs.len() != args.len() {
            return;
        }
        let mut info = Vec::new();
        for (j, t) in sig.inputs.iter().enumerate() {
            let aty = match &args[j] {
                Operand::Use(p) => p.ty,
                Operand::Const(_, t) => *t,
            };
            let mut ds = Vec::new();
            desc(cx, t, aty, &mut ds);
            let slots = self.operand(st, &args[j]);
            let mut inv = Vec::new();
            cx.invariant_slots(aty, false, &mut inv);
            info.push((ds.len() == slots.len() && inv.len() == slots.len()).then_some((ds, inv, slots)));
        }
        let regions_of = |set: &Set| -> Vec<Region> {
            let mut v: Vec<Region> = set.iter().filter_map(|&l| self.loans[l as usize].region).collect();
            v.dedup();
            v
        };
        let mut found: Vec<(Region, Region)> = Vec::new();
        for (i, a) in info.iter().enumerate() {
            let Some((dsi, invi, sli)) = a else { continue };
            for s in 0..dsi.len() {
                let ms = regions_of(&sli[s]);
                let [m] = ms.as_slice() else { continue };
                if !invi[s] {
                    continue;
                }
                for (j, b) in info.iter().enumerate() {
                    let Some((dsj, _, slj)) = b else { continue };
                    for t in 0..dsj.len() {
                        if (i == j && s == t) || !dsi[s].iter().any(|x| dsj[t].iter().any(|y| x.ties(y))) {
                            continue;
                        }
                        for l in regions_of(&slj[t]) {
                            found.push((l, *m));
                        }
                    }
                }
            }
        }
        if found.is_empty() {
            return;
        }
        // What the declared types say: `&'r T` holds what `T` mentions, longer than `'r`.
        fn facts(t: &RTy, out: &mut Vec<(Region, Region)>) {
            match t {
                RTy::Ref(r, _, i) => {
                    let mut gs = Vec::new();
                    i.regions(&mut gs);
                    out.extend(gs.into_iter().map(|g| (g, *r)));
                    facts(i, out);
                }
                RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => facts(i, out),
                RTy::Tuple(ts) => ts.iter().for_each(|x| facts(x, out)),
                RTy::Adt(_, a) => {
                    for x in a {
                        if let RArg::Ty(t) = x {
                            facts(t, out);
                        }
                    }
                }
                _ => {}
            }
        }
        let mut fs: Vec<(Region, Region)> = Vec::new();
        tys.iter().for_each(|t| facts(t, &mut fs));
        // Transitively.
        loop {
            let mut grew = false;
            for (a, b) in fs.clone() {
                for (c2, d2) in fs.clone() {
                    if b == c2 && a != d2 && !fs.contains(&(a, d2)) {
                        fs.push((a, d2));
                        grew = true;
                    }
                }
            }
            if !grew {
                break;
            }
        }
        let free = |r: Region| matches!(r, Region::Param(_));
        let bound = |r: Region| matches!(r, Region::Bound(_));
        for (l, m) in found {
            if l == m || l == Region::Static || fs.contains(&(l, m)) {
                continue;
            }
            let m2 = if bound(m) { Region::Static } else { m };
            let alts: Vec<Region> = if bound(l) { fs.iter().filter(|(a, g)| *a == l && free(*g)).map(|x| x.1).collect() } else { vec![l] };
            if alts.is_empty() {
                // `'x: 'a` for a `for<'x>` and a free `'a`: nothing can show it.
                if free(m) {
                    self.out.push(Raw { kind: ErrorKind::EscapesClosure, node: at, local: None, sub: 0, key: 0, upvar: None });
                }
                continue;
            }
            // (Between two free regions the creator would need their relation: not kept.)
            if m2 == Region::Static && free(alts[0]) {
                let mut r = cx.reqs.borrow_mut();
                let v = r.entry(c).or_default();
                if !v.iter().any(|q| q.node == at && q.alts == alts) {
                    v.push(Req { alts, node: at });
                }
            }
        }
    }

    /// In the function that passes a closure to a call: what the closure
    /// requires of the callee's regions, with the regions the call is given.
    fn check_closure_requirements(&mut self, d: DefId, args: &[Operand], st: &State) {
        let cx = self.cx;
        let Some(sig) = cx.sig(d) else { return };
        if sig.inputs.len() != args.len() {
            return;
        }
        for a in args {
            let Operand::Use(p) = a else { continue };
            let TyKind::Closure(c, _, _) = cx.tcx.kind(p.ty) else { continue };
            let Some(reqs) = cx.reqs.borrow().get(&c).cloned() else { continue };
            let mut given: Vec<(Region, Set)> = Vec::new();
            for (j, t) in sig.inputs.iter().enumerate() {
                let aty = match &args[j] {
                    Operand::Use(p) => p.ty,
                    Operand::Const(_, t) => *t,
                };
                if matches!(cx.tcx.kind(aty), TyKind::Closure(..)) {
                    continue;
                }
                let mut ds = Vec::new();
                desc(cx, t, aty, &mut ds);
                let slots = self.operand(st, &args[j]);
                if ds.len() != slots.len() {
                    continue;
                }
                for (k, syms) in ds.iter().enumerate() {
                    if let [Sym::Reg(r @ Region::Param(_))] = syms.as_slice() {
                        given.push((*r, slots[k].clone()));
                    }
                }
            }
            for req in reqs {
                // Each alternative that is not shown to fail makes it hold.
                let mut failing: Vec<Set> = Vec::new();
                let mut ok = false;
                for alt in &req.alts {
                    let mut ids: Set = Vec::new();
                    for (r, s) in &given {
                        if r == alt {
                            union_into(&mut ids, s);
                        }
                    }
                    let bad = ids.iter().any(|&l| {
                        let loan = &self.loans[l as usize];
                        loan.universal || !(loan.ignored || self.through_ref(&loan.place))
                    });
                    if bad { failing.push(ids) } else { ok = true }
                }
                if ok {
                    continue;
                }
                for ids in failing {
                    if ids.iter().any(|&l| self.loans[l as usize].universal) {
                        self.out.push(Raw { kind: ErrorKind::EscapesFunction, node: req.node, local: None, sub: 0, key: 0, upvar: None });
                    }
                    let locals: Set = ids.into_iter().filter(|&l| !self.loans[l as usize].universal).collect();
                    self.flag_static(&locals, req.node);
                }
            }
        }
    }

    /// Loans of the function's own data that must outlive `'static`.
    fn flag_static(&mut self, ids: &[u32], _at: NodeId) {
        if self.const_mode {
            return;
        }
        for &l in ids {
            let loan = &self.loans[l as usize];
            // (A parameter stored where `'static` is wanted is a lifetime error without a code.)
            if loan.universal {
                continue;
            }
            if loan.ignored || self.through_ref(&loan.place) {
                continue;
            }
            let local = loan.place.local;
            let temp = self.cfg.locals[local.0 as usize].kind == LocalKind::Temp;
            let decl = if temp { self.def_node.get(&local.0).copied() } else { self.cfg.locals[local.0 as usize].node };
            if let (Some(n), Some(orig)) = (decl, self.original)
                && !orig(n)
            {
                continue;
            }
            let (kind, node) = if self.cfg.thread_locals.contains(&local) {
                (ErrorKind::ThreadLocalOutlives, loan.node)
            } else if temp { (ErrorKind::TemporaryDropped, self.def_node.get(&local.0).copied().unwrap_or(loan.node)) } else { (ErrorKind::DoesNotLiveLongEnough, loan.node) };
            self.out.push(Raw { kind, node, local: None, sub: 0, key: 0, upvar: None });
        }
    }

    /// Which lifetime parameters of `d` its `Copy` impl fixes to `'static`
    /// (`impl Copy for Foo<'static>`).
    fn copy_static(&self, d: DefId) -> Vec<bool> {
        use crate::ast::Kind;
        let cx = self.cx;
        let Some(copy) = cx.tcx.lang.get("copy") else { return Vec::new() };
        for i in &cx.tcx.impls {
            if !i.trait_ref.as_ref().is_some_and(|tr| tr.def == *copy) || !matches!(cx.tcx.kind(i.self_ty), TyKind::Adt(a, _) if a == d) {
                continue;
            }
            let def = &cx.r.defs[i.def.0 as usize];
            let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
            let self_ty = ast.children(def.node).iter().rev().copied().find(|&c| ast.kind(c) == Kind::PathType);
            let args: Vec<NodeId> = self_ty
                .and_then(|t| ast.child(t, Kind::Path))
                .and_then(|p| last_segment(ast, p))
                .and_then(|s| ast.child(s, Kind::GenericArgs))
                .map(|g| ast.children(g).to_vec())
                .unwrap_or_default();
            return args.iter().filter(|&&a| ast.kind(a) == Kind::Lifetime).map(|&a| ast.token(a).0 == "'static").collect();
        }
        Vec::new()
    }

    /// A copy of a value whose type is `Copy` only for `'static`.
    fn static_copy(&mut self, p: &Place, st: &State, at: NodeId) {
        let TyKind::Adt(d, _) = self.cx.tcx.kind(p.ty) else { return };
        let fixed = self.copy_static(d);
        if !fixed.iter().any(|&x| x) {
            return;
        }
        let held = self.read(st, p);
        for (k, &f) in fixed.iter().enumerate() {
            if f && let Some(ids) = held.get(k) {
                let ids = ids.clone();
                self.flag_static(&ids, at);
            }
        }
    }

    /// A value stored where the type says `'static`: into a field declared
    /// `&'static T`, before it is stored.
    fn static_fields(&mut self, s: &Stmt, st: &State) {
        let StmtKind::Assign(_, Rvalue::Aggregate(AggKind::Adt(d, v, targs), ops)) = &s.kind else { return };
        let cx = self.cx;
        let at = self.cfg.call_paths.iter().find(|x| x.0 == s.node).map_or(s.node, |x| x.1);
        let user = self.user_args(at, *d, *targs);
        let regions = self.user_adt_regions(at);
        let Some(fields) = cx.adt_fields(*d) else { return };
        let Some(fs) = fields.get(*v as usize) else { return };
        for (i, o) in ops.iter().enumerate() {
            let Some(rty) = fs.get(i) else { continue };
            let oty = match o { Operand::Use(p) => p.ty, Operand::Const(_, t) => *t };
            let mut ds = Vec::new();
            desc(cx, rty, oty, &mut ds);
            let vals = self.operand(st, o);
            if ds.len() != vals.len() {
                continue;
            }
            for (k, syms) in ds.iter().enumerate() {
                if syms.iter().any(|x| matches!(x, Sym::Reg(Region::Static)) || user_wants(&user, x) || matches!(x, Sym::Reg(r) if regions.contains(r))) {
                    let ids = vals[k].clone();
                    self.flag_static(&ids, s.node);
                }
            }
        }
    }

    /// A store into a parameter (through it) whose declared type says
    /// `'static` there.
    fn static_params(&mut self, s: &Stmt, st: &State) {
        let StmtKind::Assign(d, _) = &s.kind else { return };
        let a = d.local.0 as usize;
        if self.cfg.closure.is_some() || a == 0 || a > self.cfg.arg_count || self.cfg.locals[a].kind != LocalKind::Arg {
            return;
        }
        let cx = self.cx;
        let Some(sig) = cx.sig(self.cfg.owner) else { return };
        let Some(rty) = sig.inputs.get(a - 1) else { return };
        let mut ds = Vec::new();
        desc(cx, rty, self.cfg.locals[a].ty, &mut ds);
        let idx = self.place_slots(d);
        let Some(held) = st.held.get(&d.local.0) else { return };
        for &si in &idx {
            if si == u32::MAX {
                continue;
            }
            if ds.get(si as usize).is_some_and(|x| x.iter().any(|y| matches!(y, Sym::Reg(Region::Static)))) {
                let ids = held.get(si as usize).cloned().unwrap_or_default();
                self.flag_static(&ids, s.node);
            }
        }
    }

    /// What a closure's own parameters stand for must not reach what it
    /// captured (it lives longer than any call).
    fn env_holds(&self, st: &State) -> bool {
        self.cfg.closure.is_some() && st.held.get(&1).is_some_and(|slots| slots.iter().flatten().any(|&l| self.loans[l as usize].universal || self.own_env_loan(l)))
    }

    /// A borrow of a variable the closure owns (a by-move capture), which
    /// ends with the call.
    fn own_env_loan(&self, l: u32) -> bool {
        let loan = &self.loans[l as usize];
        !loan.ignored && !loan.capture && loan.place.local == Local(1) && matches!(loan.place.proj.as_slice(), [Proj::Field(..)])
    }

    fn closure_env(&mut self, before: bool, st: &State, at: NodeId) {
        if !before && self.env_holds(st) {
            self.out.push(Raw { kind: ErrorKind::EscapesClosure, node: at, local: None, sub: 0, key: 0, upvar: None });
        }
    }

    /// The slots of a trait's parameters that the header of the impl a call
    /// of its method runs names `'static` (`impl DebugWith<dyn Ctx> for Foo`).
    fn impl_static(&self, solver: &mut Solver<'_, '_>, tr: DefId, tys: &[Ty]) -> Vec<(usize, u32)> {
        use crate::typeck::ImplSource;
        let cx = self.cx;
        let params = cx.tcx.all_params(tr);
        if tys.len() < params.len() || params.is_empty() {
            return Vec::new();
        }
        let Some(ImplSource::Impl(i, _)) = solver.select(tys[0], tr, &tys[1..params.len()]) else { return Vec::new() };
        let Some(h) = sig::impl_header(cx.crates, cx.r, cx.tcx, cx.tcx.impls[i].def) else { return Vec::new() };
        let mut out = Vec::new();
        for (j, (a, &ty)) in h.iter().zip(tys).enumerate() {
            if let RArg::Ty(t) = a {
                let mut ds = Vec::new();
                desc(cx, t, ty, &mut ds);
                if ds.len() as u32 != cx.slots(ty) {
                    continue;
                }
                for (k, syms) in ds.iter().enumerate() {
                    if syms.iter().any(|s| matches!(s, Sym::Reg(Region::Static))) {
                        out.push((j, k as u32));
                    }
                }
            }
        }
        out
    }

    /// The slots of a function's type parameters whose bounds (`T: Trait`) are
    /// met by an impl whose header names `'static` there.
    fn bound_static(&self, solver: &mut Solver<'_, '_>, d: DefId, tys: &[Ty]) -> Vec<(ParamId, u32)> {
        let cx = self.cx;
        let Some(sig) = cx.sig(d) else { return Vec::new() };
        let params = cx.tcx.all_params(d);
        let mut out = Vec::new();
        for (t, b) in &sig.bounds {
            let RTy::Param(p) = t else { continue };
            let Some(j) = params.iter().position(|q| q == p) else { continue };
            if !b.args.is_empty() || j >= tys.len() || cx.tcx.params[p.0 as usize].is_const {
                continue;
            }
            for (_, k) in self.impl_static(solver, b.trait_def, &tys[j..j + 1]) {
                out.push((*p, k));
            }
        }
        out
    }

    /// A call whose signature wants `'static` (`&'static T`, `F: 'static`) of
    /// an argument that holds a borrow of the function's own data.
    fn static_requirements(&mut self, d: DefId, args: &[Operand], st: &State, at: NodeId, user: &[(ParamId, Vec<bool>)], regions: &[Region], header: &[(ParamId, u32)]) {
        let cx = self.cx;
        let Some(sig) = cx.sig(d) else { return };
        if sig.inputs.len() != args.len() {
            return;
        }
        let statics: Vec<ParamId> = sig.ty_outlives.iter().filter_map(|(t, r)| if let (RTy::Param(p), Region::Static) = (t, r) { Some(*p) } else { None }).collect();
        // (`T: 'a, 'a: 'b` with `'b` written in the call's turbofish: a
        // lifetime of the caller, so `T` must outlive the body.)
        let reaches = |r: &Region| {
            let mut seen = vec![r.clone()];
            let mut i = 0;
            while i < seen.len() {
                if regions.contains(&seen[i]) {
                    return true;
                }
                for (x, y) in &sig.outlives {
                    if *x == seen[i] && !seen.contains(y) {
                        seen.push(y.clone());
                    }
                }
                i += 1;
            }
            false
        };
        let named: Vec<ParamId> = sig.ty_outlives.iter().filter_map(|(t, r)| if let RTy::Param(p) = t { reaches(r).then_some(*p) } else { None }).collect();
        // `dyn Trait<'a> + 'static` (the default of a `Box<dyn Trait<'a>>`)
        // is made of a type that outlives `'static`, which `'a` is taken to
        // do too.
        let mut dyn_static: Vec<Region> = Vec::new();
        {
            let mut stack: Vec<&RTy> = sig.inputs.iter().collect();
            while let Some(u) = stack.pop() {
                match u {
                    RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => stack.push(i),
                    RTy::Tuple(ts) => stack.extend(ts.iter()),
                    RTy::Adt(_, a) => stack.extend(a.iter().filter_map(|x| if let RArg::Ty(t) = x { Some(t) } else { None })),
                    RTy::Dyn(Region::Static, bs) => {
                        for b in bs {
                            dyn_static.extend(b.args.iter().filter_map(|x| if let RArg::Region(g @ Region::Param(_)) = x { Some(*g) } else { None }));
                        }
                    }
                    _ => {}
                }
            }
        }
        // (The caller's own signature may imply `'a: 'static`: `-> S<&'a T>` with `struct S<T: 'static>`.)
        let implies_static = cx.sig(self.cfg.owner).is_some_and(|s| super::solver::shadow::sig_implies_static(cx, &s));
        for (j, t) in sig.inputs.iter().enumerate() {
            let aty = match &args[j] {
                Operand::Use(p) => p.ty,
                Operand::Const(_, t) => *t,
            };
            let mut ds = Vec::new();
            desc(cx, t, aty, &mut ds);
            let slots = self.operand(st, &args[j]);
            if ds.len() != slots.len() {
                continue;
            }
            for (k, syms) in ds.iter().enumerate() {
                let needs = syms.iter().any(|s| match s {
                    Sym::Reg(Region::Static) => true,
                    // (`'a: 'static`.)
                    Sym::Reg(r) => sig.outlives.iter().any(|(x, y)| x == r && *y == Region::Static) || dyn_static.contains(r),
                    Sym::Par(p, k) => statics.contains(p) || header.contains(&(*p, *k)) || named.contains(p),
                    Sym::ParAny(p) => statics.contains(p) || named.contains(p),
                });
                // (What the source's own type arguments name: a parameter's
                // borrow may be the very lifetime it names.)
                let user_only = !needs && syms.iter().any(|s| user_wants(user, s) || matches!(s, Sym::Reg(r) if regions.contains(r)));
                if !needs && !user_only {
                    continue;
                }
                for &l in &slots[k] {
                    let loan = &self.loans[l as usize];
                    if loan.universal && user_only {
                        continue;
                    }
                    if loan.universal && implies_static {
                        continue;
                    }
                    if loan.universal {
                        let node = match &args[j] {
                            Operand::Use(p) => p.at.unwrap_or(at),
                            Operand::Const(..) => at,
                        };
                        self.out.push(Raw { kind: ErrorKind::EscapesFunction, node, local: None, sub: 0, key: 0, upvar: None });
                        continue;
                    }
                    if loan.ignored || self.through_ref(&loan.place) {
                        continue;
                    }
                    let local = loan.place.local;
                    let decl = if self.cfg.locals[local.0 as usize].kind == LocalKind::Temp { self.def_node.get(&local.0).copied() } else { self.cfg.locals[local.0 as usize].node };
                    if let (Some(n), Some(orig)) = (decl, self.original)
                        && !orig(n)
                    {
                        continue;
                    }
                    let (kind, node) = if self.cfg.thread_locals.contains(&local) {
                        (ErrorKind::ThreadLocalOutlives, loan.node)
                    } else if loan.capture {
                        (self.e0373(&loan.place), loan.node)
                    } else if self.cfg.locals[local.0 as usize].kind == LocalKind::Temp {
                        (ErrorKind::TemporaryDropped, self.def_node.get(&local.0).copied().unwrap_or(loan.node))
                    } else {
                        (ErrorKind::DoesNotLiveLongEnough, loan.node)
                    };
                    self.out.push(Raw { kind, node, local: None, sub: 0, key: 0, upvar: None });
                }
            }
        }
    }

    /// The temporaries a path with written type arguments builds
    /// (`Enum::V::<Cell<&'static u32>>`): which of their slots the source
    /// fixes to `'static` or a named lifetime.
    fn annotated_locals(&self) -> std::collections::HashMap<u32, Vec<bool>> {
        let cx = self.cx;
        let mut out = std::collections::HashMap::new();
        for blk in &self.cfg.blocks {
            for s in &blk.stmts {
                let StmtKind::Assign(d, Rvalue::Aggregate(AggKind::Adt(ad, _, targs), _)) = &s.kind else { continue };
                if !d.proj.is_empty() || self.cfg.locals[d.local.0 as usize].kind != LocalKind::Temp {
                    continue;
                }
                let at = self.cfg.call_paths.iter().find(|x| x.0 == s.node).map_or(s.node, |x| x.1);
                let user = self.user_args(at, *ad, *targs);
                if user.is_empty() {
                    continue;
                }
                let Some(gs) = cx.tcx.generics.get(ad.0 as usize) else { continue };
                let mut v: Vec<bool> = vec![false; cx.lifetimes(*ad) as usize];
                for (&pid, ti) in gs.own.iter().zip(cx.tcx.tys(*targs)) {
                    match user.iter().find(|x| x.0 == pid) {
                        Some((_, bits)) if bits.len() == cx.slots(ti) as usize => v.extend(bits),
                        _ => v.extend(std::iter::repeat_n(false, cx.slots(ti) as usize)),
                    }
                }
                if v.len() == cx.slots(d.ty) as usize {
                    out.insert(d.local.0, v);
                }
            }
        }
        out
    }

    /// An argument written with a `'static` (or named) lifetime in a type
    /// argument fixes that type for the call: what the other arguments of
    /// the same signature type hold there must outlive it.
    fn shared_annotations(&mut self, d: DefId, args: &[Operand], st: &State, at: NodeId, annots: &std::collections::HashMap<u32, Vec<bool>>) {
        if annots.is_empty() {
            return;
        }
        let cx = self.cx;
        let Some(sig) = cx.sig(d) else { return };
        if sig.inputs.len() != args.len() {
            return;
        }
        let mut dss: Vec<Vec<Vec<Sym>>> = Vec::new();
        for (j, t) in sig.inputs.iter().enumerate() {
            let aty = match &args[j] {
                Operand::Use(p) => p.ty,
                Operand::Const(_, t) => *t,
            };
            let mut ds = Vec::new();
            desc(cx, t, aty, &mut ds);
            dss.push(ds);
        }
        for (j, a) in args.iter().enumerate() {
            let Operand::Use(p) = a else { continue };
            let Some(bits) = annots.get(&p.local.0).filter(|_| p.proj.is_empty()) else { continue };
            // (A bare `T`'s slots are the argument's own, one for one.)
            if !matches!(sig.inputs[j], RTy::Param(_)) || dss[j].len() != bits.len() {
                continue;
            }
            for (k, _) in bits.iter().enumerate().filter(|x| *x.1) {
                for (j2, a2) in args.iter().enumerate() {
                    if j2 == j || dss[j2].len() != dss[j].len() || !matches!(sig.inputs[j2], RTy::Param(_)) {
                        continue;
                    }
                    if annots.get(&match a2 { Operand::Use(q) => q.local.0, _ => u32::MAX }).is_some_and(|b| b.get(k) == Some(&true)) {
                        continue;
                    }
                    if dss[j2][k].iter().any(|x| dss[j][k].iter().any(|y| x.ties(y))) {
                        let slots = self.operand(st, a2);
                        let ids = slots.get(k).cloned().unwrap_or_default();
                        self.flag_static(&ids, at);
                    }
                }
            }
        }
    }

    /// The explicit type arguments the source gives a call, a method call or
    /// a struct expression at `at` (`f::<&'static u32>(..)`,
    /// `S::<&'a u32> { .. }`): for each of `d`'s own type parameters given
    /// one, which of its slots name a lifetime the body does not choose
    /// (`'static`, or a named one).
    fn user_args(&self, at: NodeId, d: DefId, targs: crate::ty::List) -> Vec<(ParamId, Vec<bool>)> {
        use crate::ast::Kind;
        let cx = self.cx;
        let ast = &cx.crates[self.cfg.krate as usize].files[self.cfg.file as usize].ast;
        let seg = match ast.kind(at) {
            Kind::Call => ast.children(at).first().filter(|&&c| ast.kind(c) == Kind::PathExpr).and_then(|&c| ast.child(c, Kind::Path)).and_then(|p| last_segment(ast, p)),
            Kind::PathExpr => ast.child(at, Kind::Path).and_then(|p| last_segment(ast, p)),
            Kind::StructExpr => ast.child(at, Kind::Path).and_then(|p| last_segment(ast, p)),
            Kind::MethodCall => ast.child(at, Kind::Segment),
            _ => None,
        };
        // `Self(..)`: the arguments the impl's type is written with.
        let seg = match seg {
            Some(s) if ast.children(s).first().is_some_and(|&n| ast.token(n).0 == "Self") => self.impl_self_segment().or(Some(s)),
            s => s,
        };
        let mut out = Vec::new();
        // `<&'static u32 as Trait<&'a u8>>::f`: the written types are the
        // trait's `Self` and its parameters.
        let qself = self.path_segments(at).into_iter().find(|&s| ast.kind(s) == Kind::QSelf);
        if let Some(q) = qself
            && let Some(parent) = cx.tcx.generics.get(d.0 as usize).and_then(|g| g.parent)
            && cx.r.defs[parent.0 as usize].kind == crate::resolve::DefKind::Trait
            && let Some(pg) = cx.tcx.generics.get(parent.0 as usize)
        {
            let tys = cx.tcx.tys(targs);
            let kids = ast.children(q).to_vec();
            let mut own = pg.own.iter().copied().filter(|p| !cx.tcx.params[p.0 as usize].is_const);
            if let Some(selfp) = own.next()
                && cx.tcx.params[selfp.0 as usize].name == "Self"
                && let Some(&t) = tys.get(cx.tcx.params[selfp.0 as usize].index as usize)
                && let Some(&sn) = kids.first()
            {
                let mut v = Vec::new();
                self.user_slots(ast, sn, t, &mut v);
                if v.iter().any(|&x| x) {
                    out.push((selfp, v));
                }
                let targs_written: Vec<NodeId> = kids
                    .get(1)
                    .and_then(|&tr| ast.child(tr, Kind::Path))
                    .and_then(|p| last_segment(ast, p))
                    .and_then(|s| ast.child(s, Kind::GenericArgs))
                    .map(|g| ast.children(g).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::AssocConstraint)).collect())
                    .unwrap_or_default();
                for (pid, &n) in own.zip(&targs_written) {
                    let Some(&t) = tys.get(cx.tcx.params[pid.0 as usize].index as usize) else { continue };
                    let mut v = Vec::new();
                    self.user_slots(ast, n, t, &mut v);
                    if v.iter().any(|&x| x) {
                        out.push((pid, v));
                    }
                }
            }
        }
        let Some(g) = seg.and_then(|s| ast.child(s, Kind::GenericArgs)) else { return out };
        let given: Vec<NodeId> = ast.children(g).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::AssocConstraint)).collect();
        let Some(gs) = cx.tcx.generics.get(d.0 as usize) else { return out };
        let tys = cx.tcx.tys(targs);
        for (&pid, &n) in gs.own.iter().zip(&given) {
            let par = &cx.tcx.params[pid.0 as usize];
            if par.is_const {
                continue;
            }
            let Some(&t) = tys.get(par.index as usize) else { continue };
            let mut v = Vec::new();
            self.user_slots(ast, n, t, &mut v);
            if v.iter().any(|&x| x) {
                out.push((pid, v));
            }
        }
        out
    }

    /// The segments of the path a call or struct expression at `at` names.
    fn path_segments(&self, at: NodeId) -> Vec<NodeId> {
        use crate::ast::Kind;
        let ast = &self.cx.crates[self.cfg.krate as usize].files[self.cfg.file as usize].ast;
        let path = match ast.kind(at) {
            Kind::Call => ast.children(at).first().filter(|&&c| ast.kind(c) == Kind::PathExpr).and_then(|&c| ast.child(c, Kind::Path)),
            Kind::StructExpr => ast.child(at, Kind::Path),
            Kind::PathExpr => ast.child(at, Kind::Path),
            _ => None,
        };
        path.map_or_else(Vec::new, |p| ast.children(p).to_vec())
    }

    /// The generic arguments of segment `s` of this body's file that are
    /// lifetimes: for each, whether it is one the body does not choose.
    fn lifetime_args(&self, s: NodeId) -> Vec<bool> {
        use crate::ast::Kind;
        let ast = &self.cx.crates[self.cfg.krate as usize].files[self.cfg.file as usize].ast;
        let Some(g) = ast.child(s, Kind::GenericArgs) else { return Vec::new() };
        ast.children(g).iter().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0 != "'_").collect()
    }

    /// The lifetimes of a struct (or its variant's enum) that a struct
    /// expression or constructor at `at` names: `S::<'a>(..)`.
    fn user_adt_regions(&self, at: NodeId) -> Vec<Region> {
        let Some(&last) = self.path_segments(at).last() else { return Vec::new() };
        self.lifetime_args(last).iter().enumerate().filter(|x| *x.1).map(|x| Region::Param(x.0 as u32)).collect()
    }

    /// The regions of `d`'s signature that the call at `at` names: its own
    /// (`f::<'a>(..)`), and those of its impl's type (`S::<'a>::new(..)`,
    /// `<S<'a>>::new(..)`).
    fn user_regions(&self, at: NodeId, d: DefId) -> Vec<Region> {
        use crate::ast::Kind;
        let cx = self.cx;
        let segs = self.path_segments(at);
        let Some((&last, init)) = segs.split_last() else { return Vec::new() };
        let own = self.lifetime_args(last);
        let ast = &cx.crates[self.cfg.krate as usize].files[self.cfg.file as usize].ast;
        let of_type = init.last().and_then(|&s| match ast.kind(s) {
            Kind::QSelf => ast.child(s, Kind::PathType).and_then(|t| ast.child(t, Kind::Path)).and_then(|p| last_segment(ast, p)),
            _ => Some(s),
        });
        let of_type = of_type.map(|s| self.lifetime_args(s)).unwrap_or_default();
        if !own.contains(&true) && !of_type.contains(&true) {
            return Vec::new();
        }
        let Some(sig) = cx.sig(d) else { return Vec::new() };
        let mut out = Vec::new();
        for (i, _) in sig.lifetimes.iter().enumerate().filter(|x| !x.1.parent).zip(&own).filter(|x| *x.1).map(|x| x.0) {
            out.push(Region::Param(i as u32));
        }
        // The impl's type, as written: its lifetimes by position.
        let Some(parent) = cx.tcx.generics[d.0 as usize].parent else { return out };
        let def = &cx.r.defs[parent.0 as usize];
        if def.kind != crate::resolve::DefKind::Impl {
            return out;
        }
        let iast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
        let Some(written) = iast
            .children(def.node)
            .iter()
            .rev()
            .copied()
            .find(|&c| iast.kind(c) == Kind::PathType)
            .and_then(|t| iast.child(t, Kind::Path))
            .and_then(|p| last_segment(iast, p))
            .and_then(|s| iast.child(s, Kind::GenericArgs))
        else {
            return out;
        };
        let names = iast.children(written).iter().filter(|&&c| iast.kind(c) == Kind::Lifetime).map(|&c| iast.token(c).0);
        for (name, _) in names.zip(&of_type).filter(|x| *x.1) {
            if let Some(i) = sig.lifetimes.iter().position(|l| l.parent && l.name == name) {
                out.push(Region::Param(i as u32));
            }
        }
        out
    }

    /// The last segment of the type of the impl this body is in, if
    /// written in the body's file.
    fn impl_self_segment(&self) -> Option<NodeId> {
        let cx = self.cx;
        let parent = cx.tcx.generics[self.cfg.owner.0 as usize].parent?;
        let def = &cx.r.defs[parent.0 as usize];
        if def.kind != crate::resolve::DefKind::Impl || def.krate != self.cfg.krate || def.file != self.cfg.file {
            return None;
        }
        let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
        let self_ty = ast.children(def.node).iter().rev().copied().find(|&c| ast.kind(c) == crate::ast::Kind::PathType)?;
        last_segment(ast, ast.child(self_ty, crate::ast::Kind::Path)?)
    }

    /// For each slot of `t`, which the written type `n` describes: whether
    /// it names `'static` or a lifetime parameter.
    fn user_slots(&self, ast: &crate::ast::Ast, n: NodeId, t: Ty, out: &mut Vec<bool>) {
        use crate::ast::Kind;
        let cx = self.cx;
        let start = out.len();
        let want = cx.slots(t) as usize;
        let named = |c: NodeId| ast.kind(c) == Kind::Lifetime && ast.token(c).0 != "'_";
        match (ast.kind(n), cx.tcx.kind(t)) {
            (Kind::RefType, TyKind::Ref(_, ti)) => {
                let kids = ast.children(n);
                out.push(kids.iter().any(|&c| named(c)));
                if let Some(&inner) = kids.last()
                    && ast.kind(inner) != Kind::Lifetime
                {
                    self.user_slots(ast, inner, ti, out);
                }
            }
            (Kind::PathType, TyKind::Adt(d, targs)) => {
                let Some(p) = ast.child(n, Kind::Path) else { return out.resize(start + want, false) };
                if !matches!(cx.r.res_of(self.cfg.krate as usize, self.cfg.file as usize, p), Some(crate::resolve::Res::Def(d2)) if *d2 == d) {
                    return out.resize(start + want, false);
                }
                let args: Vec<NodeId> = last_segment(ast, p).and_then(|s| ast.child(s, Kind::GenericArgs)).map(|g| ast.children(g).to_vec()).unwrap_or_default();
                let lts: Vec<NodeId> = args.iter().copied().filter(|&c| ast.kind(c) == Kind::Lifetime).collect();
                let nl = cx.lifetimes(d) as usize;
                for i in 0..nl {
                    out.push(lts.len() == nl && named(lts[i]));
                }
                let tys: Vec<NodeId> = args.iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::AssocConstraint)).collect();
                for (k, ti) in cx.tcx.tys(targs).into_iter().enumerate() {
                    match tys.get(k) {
                        Some(&tn) => self.user_slots(ast, tn, ti, out),
                        None => out.extend(std::iter::repeat_n(false, cx.slots(ti) as usize)),
                    }
                }
            }
            (Kind::TupleType, TyKind::Tuple(l)) => {
                let kids = ast.children(n);
                let tys = cx.tcx.tys(l);
                if kids.len() == tys.len() {
                    for (&c, ti) in kids.iter().zip(tys) {
                        self.user_slots(ast, c, ti, out);
                    }
                }
            }
            _ => {}
        }
        out.resize(start + want, false);
    }

    /// Whether `p` goes through a reference or a pointer (so it is not the
    /// function's own data).
    fn through_ref(&self, p: &Place) -> bool {
        let mut t = self.cfg.locals[p.local.0 as usize].ty;
        for pr in &p.proj {
            if matches!(pr, Proj::Deref) && matches!(self.cx.tcx.kind(t), TyKind::Ref(..) | TyKind::Ptr(..)) {
                return true;
            }
            t = self.cx.after(t, pr);
        }
        false
    }
}

/// Makes `v` have `n` sets: cut, or (if it is not what the type has)
/// filled with what it holds in all.
/// Marks a use that is only a drop (`uses`).
const DROP_USE: u32 = 1 << 31;
/// Whether `s` is a slot of a type parameter the source gave a type naming
/// a lifetime there.
fn user_wants(user: &[(ParamId, Vec<bool>)], s: &Sym) -> bool {
    match s {
        Sym::Par(p, k) => user.iter().any(|(q, v)| q == p && v.get(*k as usize).copied().unwrap_or(false)),
        Sym::ParAny(p) => user.iter().any(|(q, v)| q == p && v.iter().all(|&x| x)),
        _ => false,
    }
}

fn last_segment(ast: &crate::ast::Ast, p: NodeId) -> Option<NodeId> {
    ast.children(p).iter().rev().copied().find(|&s| ast.kind(s) == crate::ast::Kind::Segment)
}

fn fit(v: &mut Vec<Set>, n: usize) {
    if v.len() == n {
        return;
    }
    if v.len() > n || v.is_empty() {
        let mut all: Set = Vec::new();
        for s in v.iter() {
            union_into(&mut all, s);
        }
        *v = if n == 0 || all.is_empty() { vec![Vec::new(); n] } else { vec![all; n] };
        return;
    }
    let mut all: Set = Vec::new();
    for s in v.iter() {
        union_into(&mut all, s);
    }
    v.resize(n, all);
}

/// The places an rvalue reads.
fn rvalue_places(rv: &Rvalue) -> Vec<&Place> {
    fn op(o: &Operand) -> Option<&Place> {
        match o {
            Operand::Use(p) => Some(p),
            Operand::Const(..) => None,
        }
    }
    match rv {
        Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => op(o).into_iter().collect(),
        Rvalue::Binary(_, a, b) => op(a).into_iter().chain(op(b)).collect(),
        Rvalue::Aggregate(_, os) => os.iter().filter_map(|o| op(o)).collect(),
        Rvalue::Ref(_, p) | Rvalue::AddrOf(_, p) | Rvalue::CaptureRef(p) | Rvalue::Discriminant(p) | Rvalue::Len(p) => vec![p],
    }
}

/// The temporaries that are constants, which a borrow of is promoted to a
/// `'static` (`&[]`, `&0`, `&Foo { x: 1 }`): with whether it is an empty
/// array (which `&mut` is promoted too).
fn promotable(cfg: &Cfg, cx: &Cx, droppy: &FastSet<u32>) -> FastMap<u32, bool> {
    let mut calls: FastMap<u32, (DefId, &Vec<Operand>)> = FastMap::default();
    let mut defs: FastMap<u32, Vec<Option<&Rvalue>>> = FastMap::default();
    for b in cfg.reachable() {
        let data = &cfg.blocks[b.0 as usize];
        for s in &data.stmts {
            match &s.kind {
                StmtKind::Assign(d, rv) if d.proj.is_empty() => defs.entry(d.local.0).or_default().push(Some(rv)),
                StmtKind::Assign(d, _) => defs.entry(d.local.0).or_default().push(None),
                _ => {}
            }
        }
        if let Some((Term::Call { dest, func, args, .. }, _)) = &data.term {
            defs.entry(dest.local.0).or_default().push(None);
            if let (Callee::Fn(d, _), true) = (func, dest.proj.is_empty()) {
                let def = &cx.r.defs[d.0 as usize];
                let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
                if crate::session::has_attribute(ast, def.node, "rustc_promotable") {
                    calls.insert(dest.local.0, (*d, args));
                }
            }
        }
    }
    let mut out: FastMap<u32, bool> = FastMap::default();
    loop {
        let mut changed = false;
        for (l, ds) in &defs {
            if out.contains_key(l) || cfg.locals[*l as usize].kind != LocalKind::Temp || cfg.super_lets.contains(&Local(*l)) || ds.len() != 1 {
                continue;
            }
            // (A pointer made an integer, or compared, is not promoted. A named
            // constant that holds a `Cell` is, when its value has none: that needs
            // the constant's initialiser, not its type.)
            let ok = |o: &Operand| match o {
                Operand::Const(..) => true,
                Operand::Use(p) => {
                    out.contains_key(&p.local.0)
                        && p.proj.iter().all(|x| match x {
                            Proj::Field(..) | Proj::ConstIndex(..) | Proj::Downcast(_) => true,
                            Proj::Index(i, _) => out.contains_key(&i.0),
                            _ => false,
                        })
                }
            };
            if cfg.cell_temps.contains(&Local(*l)) {
                continue;
            }
            if let Some((_, cargs)) = calls.get(l) {
                if cargs.iter().all(ok) {
                    out.insert(*l, false);
                    changed = true;
                }
                continue;
            }
            let Some(rv) = ds[0] else { continue };
            let ptrish = |o: &Operand| {
                let t = match o {
                    Operand::Const(_, t) => *t,
                    Operand::Use(p) => p.ty,
                };
                matches!(cx.tcx.kind(t), TyKind::Ptr(..) | TyKind::FnPtr(_))
            };
            let good = match rv {
                Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Repeat(o, _) => ok(o),
                Rvalue::Cast(o, to) => ok(o) && !(ptrish(o) && matches!(cx.tcx.kind(*to), TyKind::Int(_) | TyKind::Uint(_))),
                Rvalue::Binary(_, a, b) => ok(a) && ok(b) && !ptrish(a) && !ptrish(b),
                Rvalue::Aggregate(k, os) => !matches!(k, AggKind::Union(..)) && !droppy.contains(l) && os.iter().all(ok),
                Rvalue::Ref(Mutbl::Not, p) => p.proj.is_empty() && out.contains_key(&p.local.0),
                _ => false,
            };
            if good {
                out.insert(*l, matches!(rv, Rvalue::Aggregate(AggKind::Array | AggKind::Tuple, os) if os.is_empty()));
                changed = true;
            }
        }
        if !changed {
            return out;
        }
    }
}

/// Whether element `i` (from the end if `ie`) is outside the subslice
/// `from..to` (`to` from the end if `se`).
fn parts_disjoint(i: u64, ie: bool, from: u64, to: u64, se: bool) -> bool {
    match (ie, se) {
        (false, true) => i < from,
        (true, true) => i <= to,
        (false, false) => i < from || i >= to,
        (true, false) => false,
    }
}

/// An `impl Trait + 'static`: it holds no loan.
fn opaque_static(t: &RTy) -> bool {
    match t {
        RTy::Opaque(a, _) => a.iter().any(|x| matches!(x, RArg::Region(Region::Static))),
        RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => opaque_static(i),
        RTy::Tuple(ts) => ts.iter().any(opaque_static),
        RTy::Adt(_, a) => a.iter().any(|x| matches!(x, RArg::Ty(t) if opaque_static(t))),
        _ => false,
    }
}

/// How a closure uses one of the variables it captured.
#[derive(Clone, Default, Debug)]
pub struct UpvarUse {
    /// It changes it (or reborrows it as `&mut`).
    pub mutated: bool,
    /// The parts of it used (field paths); empty if all of it is.
    pub paths: Vec<Vec<Proj>>,
    pub used: bool,
    /// Where the body first uses it.
    pub first: Option<NodeId>,
    /// Captured-by-reference variables (by index) whose borrow the body
    /// stores into this one (`|| p = &y`).
    pub stores: Vec<usize>,
}

/// For each closure, how its body uses each captured variable.
/// Which parameters of each closure the function it is passed to leaves
/// to any lifetime: `with_int(|y| ..)` for `F: FnOnce(&isize)`.
/// The closure a reference local was made from, through borrows and casts.
fn closure_behind(cfg: &Cfg, mut l: Local, tcx: &TyCtxt) -> Option<ClosureId> {
    for _ in 0..4 {
        let mut next = None;
        for b in &cfg.blocks {
            for s in &b.stmts {
                let StmtKind::Assign(d, rv) = &s.kind else { continue };
                if d.local != l || !d.proj.is_empty() {
                    continue;
                }
                match rv {
                    Rvalue::Ref(_, q) => {
                        if let TyKind::Closure(c, _, _) = tcx.kind(q.ty) {
                            return Some(c);
                        }
                    }
                    Rvalue::Use(Operand::Use(q)) | Rvalue::Cast(Operand::Use(q), _) if q.proj.is_empty() => next = Some(q.local),
                    _ => {}
                }
            }
        }
        l = next?;
    }
    None
}

/// The closures whose result may be derived from one of their arguments.
pub fn closure_ties(cfgs: &[Cfg]) -> FastSet<ClosureId> {
    let mut out = FastSet::default();
    for cfg in cfgs {
        let Some(c) = cfg.closure else { continue };
        let mut from: FastSet<u32> = (0..cfg.arg_count as u32).map(|i| i + 2).collect();
        loop {
            let mut changed = false;
            for b in cfg.reachable() {
                let data = &cfg.blocks[b.0 as usize];
                for s in &data.stmts {
                    if let StmtKind::Assign(d, rv) = &s.kind
                        && !from.contains(&d.local.0)
                        && rvalue_places(rv).iter().any(|p| from.contains(&p.local.0))
                    {
                        changed |= from.insert(d.local.0);
                    }
                }
                if let Some((Term::Call { dest, args, .. }, _)) = &data.term
                    && !from.contains(&dest.local.0)
                    && args.iter().any(|a| matches!(a, Operand::Use(p) if from.contains(&p.local.0)))
                {
                    changed |= from.insert(dest.local.0);
                }
            }
            if !changed {
                break;
            }
        }
        if from.contains(&0) {
            out.insert(c);
        }
    }
    out
}

pub fn closure_hr<'s>(cfgs: &[Cfg], crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>) -> (FastMap<ClosureId, Vec<bool>>, FastMap<ClosureId, Vec<RTy>>) {
    let mut out: FastMap<ClosureId, Vec<bool>> = FastMap::default();
    let mut tys: FastMap<ClosureId, Vec<RTy>> = FastMap::default();
    let mut sigs: FastMap<DefId, Option<FnRegions>> = FastMap::default();
    for cfg in cfgs {
        for b in &cfg.blocks {
            let Some((Term::Call { func: Callee::Fn(d, _), args, .. }, _)) = &b.term else { continue };
            for (j, a) in args.iter().enumerate() {
                let Operand::Use(p) = a else { continue };
                let sig = sigs.entry(*d).or_insert_with(|| sig::fn_regions(crates, r, tcx, *d));
                let Some(sig) = sig else { continue };
                if let Some(RTy::Ref(_, _, inner)) = sig.inputs.get(j) {
                    // `&mut |y| ..` unsized to `&mut dyn FnMut(&T)`.
                    if let RTy::Dyn(_, bs) = &**inner {
                        if let Some(c) = closure_behind(cfg, p.local, tcx) {
                            for bound in bs {
                                if let Some(RArg::Ty(RTy::Tuple(ts))) = bound.args.first() {
                                    let mut v: Vec<bool> = ts.iter().map(|t| matches!(t, RTy::Ref(Region::Bound(_), _, _))).collect();
                                    // (The last: its result is one of those lifetimes too.)
                                    v.push(bound.assoc.iter().any(|(n, t)| n == "Output" && matches!(t, RTy::Ref(Region::Bound(_), _, _))));
                                    out.insert(c, v);
 tys.insert(c, ts.clone());
                                }
                            }
                        }
                    }
                    continue;
                }
                let TyKind::Closure(c, _, _) = tcx.kind(p.ty) else { continue };
                // `impl FnOnce(&T) -> &T`.
                if let Some(RTy::Opaque(_, bs)) = sig.inputs.get(j) {
                    for bound in bs {
                        if let Some(RArg::Ty(RTy::Tuple(ts))) = bound.args.first() {
                            let mut v: Vec<bool> = ts.iter().map(|t| matches!(t, RTy::Ref(Region::Bound(_), _, _))).collect();
                            v.push(bound.assoc.iter().any(|(n, t)| n == "Output" && matches!(t, RTy::Ref(Region::Bound(_), _, _))));
                            out.insert(c, v);
 tys.insert(c, ts.clone());
                        }
                    }
                    continue;
                }
                let Some(RTy::Param(pp)) = sig.inputs.get(j) else { continue };
                for (t, bound) in &sig.bounds {
                    if !matches!(t, RTy::Param(q) if q == pp) {
                        continue;
                    }
                    let Some(RArg::Ty(RTy::Tuple(ts))) = bound.args.first() else { continue };
                    let mut v: Vec<bool> = ts.iter().map(|t| matches!(t, RTy::Ref(Region::Bound(_), _, _))).collect();
                                    // (The last: its result is one of those lifetimes too.)
                                    v.push(bound.assoc.iter().any(|(n, t)| n == "Output" && matches!(t, RTy::Ref(Region::Bound(_), _, _))));
                                    out.insert(c, v);
 tys.insert(c, ts.clone());
                }
            }
        }
    }
    (out, tys)
}

pub fn closure_uses(cfgs: &[Cfg], tcx: &TyCtxt) -> FastMap<ClosureId, Vec<UpvarUse>> {
    let is_mut_ref = |t: Ty| matches!(tcx.kind(t), TyKind::Ref(Mutbl::Mut, _));
    let mut out: FastMap<ClosureId, Vec<UpvarUse>> = FastMap::default();
    // (A closure's own closures come after it: theirs are known first.)
    for cfg in cfgs.iter().rev() {
        let Some(c) = cfg.closure else { continue };
        let mut uses = vec![UpvarUse::default(); cfg.upvars.len()];
        // The temporaries that a closure in this body changes what it
        // captured through.
        let mut changed: Vec<Local> = Vec::new();
        for b in cfg.reachable() {
            for s in &cfg.blocks[b.0 as usize].stmts {
                let StmtKind::Assign(_, Rvalue::Aggregate(AggKind::Closure(inner), ops)) = &s.kind else { continue };
                for (k, o) in ops.iter().enumerate() {
                    if let Operand::Use(t) = o
                        && out.get(inner).and_then(|u| u.get(k)).is_some_and(|u| u.mutated)
                    {
                        changed.push(t.local);
                    }
                }
            }
        }
        let mut visit = |p: &Place, mutating: bool| {
            if p.local != Local(1) {
                return;
            }
            let Some(Proj::Field(i, _)) = p.proj.first() else { return };
            let Some(&(_, by_value, uty)) = cfg.upvars.get(*i as usize) else { return };
            let start = if by_value { 1 } else { 2 };
            let rest = p.proj.get(start..).unwrap_or(&[]);
            // (The one variant of an enum is told apart from none: its fields are parts.)
            let mut t = uty;
            let path: Vec<Proj> = rest
                .iter()
                .take_while(|x| {
                    let ok = match x {
                        Proj::Field(..) | Proj::Deref => true,
                        Proj::Downcast(_) => matches!(tcx.kind(t), TyKind::Adt(d, _) if tcx.adts.get(&d).is_some_and(|a| a.variants.len() == 1)),
                        _ => false,
                    };
                    t = match x {
                        Proj::Deref => match tcx.kind(t) {
                            TyKind::Ref(_, i) | TyKind::Ptr(_, i) => i,
                            _ => t,
                        },
                        Proj::Field(_, f) => *f,
                        _ => t,
                    };
                    ok
                })
                .cloned()
                .collect();
            let u = &mut uses[*i as usize];
            u.used = true;
            if u.first.is_none() {
                u.first = p.at;
            }
            u.mutated |= mutating;
            if !u.paths.contains(&path) {
                u.paths.push(path);
            }
        };
        for b in cfg.reachable() {
            let data = &cfg.blocks[b.0 as usize];
            for s in &data.stmts {
                if let StmtKind::Assign(d, rv) = &s.kind {
                    visit(d, true);
                    match rv {
                        Rvalue::CaptureRef(p) => visit(p, changed.contains(&d.local)),
                        Rvalue::Ref(m, p) | Rvalue::AddrOf(m, p) => visit(p, *m == Mutbl::Mut),
                        _ => {
                            for p in rvalue_places(rv) {
                                // A `&mut` passed on is reborrowed: used uniquely.
                                visit(p, is_mut_ref(p.ty) && matches!(rv, Rvalue::Use(_) | Rvalue::Aggregate(..)));
                            }
                        }
                    }
                }
            }
            if let Some((Term::Call { func, args, dest, .. }, _)) = &data.term {
                visit(dest, true);
                for a in args {
                    if let Operand::Use(p) = a {
                        visit(p, is_mut_ref(p.ty));
                    }
                }
                if let Callee::Value(Operand::Use(p)) = func {
                    visit(p, false);
                }
            }
        }
        // `*_1.i = &*_1.k` (maybe through a temporary): the borrow of `k` is
        // stored in `i`.
        let mut made: FastMap<Local, usize> = FastMap::default();
        let by_ref_field = |p: &Place| -> Option<usize> {
            if p.local != Local(1) {
                return None;
            }
            match (p.proj.first(), p.proj.get(1)) {
                (Some(Proj::Field(k, _)), Some(Proj::Deref)) if p.proj.len() == 2 && cfg.upvars.get(*k as usize).is_some_and(|u| !u.1) => Some(*k as usize),
                _ => None,
            }
        };
        let mut stored: Vec<(usize, usize)> = Vec::new();
        let mut origin: FastMap<Local, usize> = FastMap::default();
        for b in cfg.reachable() {
            for s in &cfg.blocks[b.0 as usize].stmts {
                let StmtKind::Assign(d, rv) = &s.kind else { continue };
                // A closure in this body that stores one capture's borrow in
                // another, of what this body itself captured.
                match rv {
                    Rvalue::CaptureRef(q) | Rvalue::Ref(_, q) if d.proj.is_empty() && q.local == Local(1) => {
                        if let Some(Proj::Field(k, _)) = q.proj.first() {
                            origin.insert(d.local, *k as usize);
                        }
                    }
                    Rvalue::Aggregate(AggKind::Closure(inner), ops) => {
                        if let Some(iu) = out.get(inner) {
                            for (i, u) in iu.iter().enumerate() {
                                for &k in &u.stores {
                                    if let (Some(Operand::Use(oi)), Some(Operand::Use(ok))) = (ops.get(i), ops.get(k))
                                        && let (Some(&a), Some(&b)) = (origin.get(&oi.local), origin.get(&ok.local))
                                        && a != b
                                    {
                                        stored.push((a, b));
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
                let src = match rv {
                    Rvalue::Ref(_, q) => by_ref_field(q),
                    Rvalue::Use(Operand::Use(t)) if t.proj.is_empty() => made.get(&t.local).copied(),
                    _ => None,
                };
                if d.proj.is_empty() {
                    if let Some(k) = src {
                        made.insert(d.local, k);
                    }
                } else if let (Some(k), Some(Proj::Field(i, _))) = (src, d.proj.first())
                    && d.local == Local(1)
                    && *i as usize != k
                {
                    stored.push((*i as usize, k));
                }
            }
        }
        for (i, k) in stored {
            if let Some(u) = uses.get_mut(i)
                && !u.stores.contains(&k)
            {
                u.stores.push(k);
            }
        }
        out.insert(c, uses);
    }
    out
}
