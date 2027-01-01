//! Region subtyping of function pointer types (`docs/typeck-regions-design.md`).
//!
//! `Ty` has no regions, so `fn(&'static u8)` and `for<'a> fn(&'a u8)` are one type to the
//! checker. Here the declared types of locals, function items, casts and calls are read again
//! from the source (`regions::sig`) and compared where a value is used as another type: a
//! `let` with a type, an assignment, an argument, the arms of a `match`, an `#[eii]`
//! implementation. An error is reported only where a region relation is certainly false.

use std::cell::OnceCell;

use crate::ast::{Ast, Kind, NodeId};
use crate::error::ErrorKind;
use crate::hash::{FastMap, FastSet};
use crate::regions::sig::{annot_ty, fn_regions, impl_self, item_ty, RArg, RTy, Region};
use crate::regions::variance::{ParamKind, Variance, Variances};
use crate::resolve::{DefId, DefKind, Res, Resolver};
use crate::session::{ParsedCrate, Session};
use crate::ty::{Mutbl, ParamId, TyCtxt};

/// A region as one side of a comparison sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Atom {
    /// Chosen by the caller: bound by the subtype's `for<>`.
    E(u32),
    /// Any: bound by the supertype's `for<>`.
    P(u32),
    Static,
    /// A lifetime parameter of the enclosing item.
    F(u32),
    /// Not known: nothing is said of it.
    U,
}

fn holds(x: Atom, y: Atom) -> bool {
    match (x, y) {
        (Atom::U, _) | (_, Atom::U) => true,
        _ if x == y => true,
        (Atom::Static, _) => true,
        (Atom::P(_), _) => false,
        (Atom::F(_), Atom::P(_)) => false,
        _ => true,
    }
}

/// The regions a `for<>` binds, on one side of a comparison.
struct Scope {
    got: bool,
    ids: Vec<u32>,
    exist: bool,
    tag: u32,
}

#[derive(Default)]
struct Solver {
    tag: u32,
    /// An invariant argument or object type is in it.
    doubled: bool,
    lower: FastMap<u32, Vec<Atom>>,
    upper: FastMap<u32, Vec<Atom>>,
    bad: bool,
}

impl Solver {
    /// `x` outlives `y`.
    fn outlives(&mut self, x: Atom, y: Atom) {
        match (x, y) {
            (Atom::E(_), Atom::E(_)) => {}
            (Atom::E(i), y) => self.upper.entry(i).or_default().push(y),
            (x, Atom::E(i)) => self.lower.entry(i).or_default().push(x),
            _ => {
                if !holds(x, y) {
                    self.bad = true;
                }
            }
        }
    }

    fn ok(&self) -> bool {
        if self.bad {
            return false;
        }
        for (i, ls) in &self.lower {
            let Some(us) = self.upper.get(i) else { continue };
            for &l in ls {
                for &u in us {
                    if !holds(l, u) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn flip(v: Variance) -> Variance {
    match v {
        Variance::Co => Variance::Contra,
        Variance::Contra => Variance::Co,
        v => v,
    }
}

/// How a parameter that varies as `pv` varies in a place that varies as `ctx`.
fn compose(ctx: Variance, pv: Variance) -> Variance {
    match (ctx, pv) {
        (Variance::Bi, _) | (_, Variance::Bi) => Variance::Bi,
        (_, Variance::Inv) | (Variance::Inv, _) => Variance::Inv,
        (c, Variance::Co) => c,
        (c, Variance::Contra) => flip(c),
    }
}

/// The regions of two types of one shape, side by side.
fn region_pairs(a: &RTy, b: &RTy, out: &mut Vec<(Region, Region)>) {
    match (a, b) {
        (RTy::Ref(r1, _, t1), RTy::Ref(r2, _, t2)) => {
            out.push((*r1, *r2));
            region_pairs(t1, t2, out);
        }
        (RTy::Ptr(_, x), RTy::Ptr(_, y)) | (RTy::Slice(x), RTy::Slice(y)) | (RTy::Array(x), RTy::Array(y)) => region_pairs(x, y, out),
        (RTy::Tuple(x), RTy::Tuple(y)) if x.len() == y.len() => x.iter().zip(y).for_each(|(p, q)| region_pairs(p, q, out)),
        (RTy::Adt(d1, x), RTy::Adt(d2, y)) if d1 == d2 && x.len() == y.len() => {
            for (p, q) in x.iter().zip(y) {
                match (p, q) {
                    (RArg::Region(r1), RArg::Region(r2)) => out.push((*r1, *r2)),
                    (RArg::Ty(t1), RArg::Ty(t2)) => region_pairs(t1, t2, out),
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn has_fnptr(t: &RTy) -> bool {
    match t {
        RTy::FnPtr(..) | RTy::Dyn(..) => true,
        RTy::Ref(_, _, t) | RTy::Ptr(_, t) | RTy::Slice(t) | RTy::Array(t) => has_fnptr(t),
        RTy::Tuple(ts) => ts.iter().any(has_fnptr),
        RTy::Adt(_, a) => a.iter().any(|x| matches!(x, RArg::Ty(t) if has_fnptr(t))),
        _ => false,
    }
}

/// `t` with each of its regions replaced.
fn map_regions(t: &RTy, f: &mut dyn FnMut(Region) -> Region) -> RTy {
    let args = |a: &[RArg], f: &mut dyn FnMut(Region) -> Region| -> Vec<RArg> {
        a.iter()
            .map(|x| match x {
                RArg::Region(r) => RArg::Region(f(*r)),
                RArg::Ty(t) => RArg::Ty(map_regions(t, f)),
                x => x.clone(),
            })
            .collect()
    };
    match t {
        RTy::Ref(r, m, t) => {
            let r = f(*r);
            RTy::Ref(r, *m, Box::new(map_regions(t, f)))
        }
        RTy::Ptr(m, t) => RTy::Ptr(*m, Box::new(map_regions(t, f))),
        RTy::Slice(t) => RTy::Slice(Box::new(map_regions(t, f))),
        RTy::Array(t) => RTy::Array(Box::new(map_regions(t, f))),
        RTy::Tuple(ts) => RTy::Tuple(ts.iter().map(|t| map_regions(t, f)).collect()),
        RTy::Adt(d, a) => RTy::Adt(*d, args(a, f)),
        RTy::FnPtr(b, i, o) => RTy::FnPtr(b.clone(), i.iter().map(|t| map_regions(t, f)).collect(), Box::new(map_regions(o, f))),
        t => t.clone(),
    }
}

/// `t` with type parameters replaced.
fn subst(t: &RTy, m: &FastMap<ParamId, RTy>) -> RTy {
    match t {
        RTy::Param(p) => m.get(p).cloned().unwrap_or_else(|| t.clone()),
        RTy::Ref(r, mu, t) => RTy::Ref(*r, *mu, Box::new(subst(t, m))),
        RTy::Ptr(mu, t) => RTy::Ptr(*mu, Box::new(subst(t, m))),
        RTy::Slice(t) => RTy::Slice(Box::new(subst(t, m))),
        RTy::Array(t) => RTy::Array(Box::new(subst(t, m))),
        RTy::Tuple(ts) => RTy::Tuple(ts.iter().map(|t| subst(t, m)).collect()),
        RTy::Adt(d, a) => RTy::Adt(
            *d,
            a.iter()
                .map(|x| match x {
                    RArg::Ty(t) => RArg::Ty(subst(t, m)),
                    x => x.clone(),
                })
                .collect(),
        ),
        RTy::FnPtr(b, i, o) => RTy::FnPtr(b.clone(), i.iter().map(|t| subst(t, m)).collect(), Box::new(subst(o, m))),
        t => t.clone(),
    }
}

/// Whether `imp`, the type an impl is for, cannot be the `want` as far as the binders of function
/// pointers go: a lifetime bound by one's `for<>` (written or elided in `fn(&T)`) is not the
/// `'static` or the impl's own lifetime of the other, nor what a type parameter stands for.
fn binder_mismatch(imp: &RTy, want: &RTy, ib: &mut Vec<u32>, wb: &mut Vec<u32>) -> bool {
    fn region(a: Region, b: Region, ib: &[u32], wb: &[u32]) -> bool {
        let fixed = |r: Region| matches!(r, Region::Static | Region::Param(_));
        let (x, y) = (matches!(a, Region::Bound(i) if ib.contains(&i)), matches!(b, Region::Bound(i) if wb.contains(&i)));
        x && fixed(b) || y && fixed(a)
    }
    fn mentions_bound(t: &RTy, wb: &[u32]) -> bool {
        let mut rs = Vec::new();
        t.regions(&mut rs);
        rs.iter().any(|r| matches!(r, Region::Bound(i) if wb.contains(i)))
    }
    match (imp, want) {
        (RTy::FnPtr(b1, i1, o1), RTy::FnPtr(b2, i2, o2)) if i1.len() == i2.len() => {
            let (n1, n2) = (ib.len(), wb.len());
            ib.extend(b1);
            wb.extend(b2);
            let bad = i1.iter().zip(i2).chain(std::iter::once((&**o1, &**o2))).any(|(x, y)| binder_mismatch(x, y, ib, wb));
            ib.truncate(n1);
            wb.truncate(n2);
            bad
        }
        (RTy::Ref(r1, _, t1), RTy::Ref(r2, _, t2)) => region(*r1, *r2, ib, wb) || binder_mismatch(t1, t2, ib, wb),
        (RTy::Ptr(_, x), RTy::Ptr(_, y)) | (RTy::Slice(x), RTy::Slice(y)) | (RTy::Array(x), RTy::Array(y)) => binder_mismatch(x, y, ib, wb),
        (RTy::Tuple(x), RTy::Tuple(y)) if x.len() == y.len() => x.iter().zip(y).any(|(p, q)| binder_mismatch(p, q, ib, wb)),
        (RTy::Adt(d1, x), RTy::Adt(d2, y)) if d1 == d2 && x.len() == y.len() => x.iter().zip(y).any(|(p, q)| match (p, q) {
            (RArg::Region(r1), RArg::Region(r2)) => region(*r1, *r2, ib, wb),
            (RArg::Ty(t1), RArg::Ty(t2)) => binder_mismatch(t1, t2, ib, wb),
            _ => false,
        }),
        // A parameter is one type, which cannot name a lifetime bound inside the other.
        (RTy::Param(_), w) => mentions_bound(w, wb),
        _ => false,
    }
}

/// Whether two types are of one kind, so that an impl for the one may be for the other.
fn same_head(a: &RTy, b: &RTy) -> bool {
    matches!((a, b), (RTy::FnPtr(..), RTy::FnPtr(..))) || matches!((a, b), (RTy::Adt(x, _), RTy::Adt(y, _)) if x == y)
}

struct Check<'a, 's> {
    session: &'a Session,
    crates: &'a [ParsedCrate<'s>],
    r: &'a Resolver<'s>,
    tcx: &'a TyCtxt<'s>,
    variances: OnceCell<Variances>,
    out: Vec<(u32, u32, NodeId, ErrorKind)>,
    // The function being walked.
    k: usize,
    f: usize,
    owner: DefId,
    ast: &'a Ast<'s>,
    locals: FastMap<NodeId, RTy>,
}

impl<'a, 's> Check<'a, 's> {
    fn variances(&self) -> &Variances {
        self.variances.get_or_init(|| self.session.variances(self.crates, self.r, self.tcx))
    }

    fn report(&mut self, n: NodeId) {
        self.out.push((self.k as u32, self.f as u32, n, ErrorKind::MismatchedTypes));
    }

    // ---- the relation ----

    fn atom(&self, r: Region, got: bool, ctx: &[Scope]) -> Atom {
        match r {
            Region::Static => Atom::Static,
            Region::Bound(i) => {
                for sc in ctx.iter().rev() {
                    if sc.got == got && sc.ids.contains(&i) {
                        let k = (sc.tag << 16) | i;
                        return if sc.exist { Atom::E(k) } else { Atom::P(k) };
                    }
                }
                Atom::U
            }
            Region::Param(i) => Atom::F(i),
            _ => Atom::U,
        }
    }

    fn region(&self, a: Region, b: Region, o: Variance, ctx: &[Scope], s: &mut Solver) {
        let (x, y) = (self.atom(a, true, ctx), self.atom(b, false, ctx));
        match o {
            Variance::Co => s.outlives(x, y),
            Variance::Contra => s.outlives(y, x),
            Variance::Inv => {
                s.outlives(x, y);
                s.outlives(y, x);
            }
            Variance::Bi => {}
        }
    }

    /// The constraints for `g` used as `w` at a place of orientation `o`: `Co` is `g <: w`,
    /// `Contra` is `w <: g`, `Inv` both.
    fn relate(&self, g: &RTy, w: &RTy, o: Variance, ctx: &mut Vec<Scope>, s: &mut Solver) {
        if o == Variance::Bi {
            return;
        }
        match (g, w) {
            (RTy::Ref(r1, m1, t1), RTy::Ref(r2, _, t2)) => {
                self.region(*r1, *r2, o, ctx, s);
                self.relate(t1, t2, if *m1 == Mutbl::Mut { Variance::Inv } else { o }, ctx, s);
            }
            (RTy::Ptr(m1, t1), RTy::Ptr(_, t2)) => self.relate(t1, t2, if *m1 == Mutbl::Mut { Variance::Inv } else { o }, ctx, s),
            (RTy::Slice(a), RTy::Slice(b)) | (RTy::Array(a), RTy::Array(b)) => self.relate(a, b, o, ctx, s),
            (RTy::Tuple(a), RTy::Tuple(b)) if a.len() == b.len() => {
                for (x, y) in a.iter().zip(b) {
                    self.relate(x, y, o, ctx, s);
                }
            }
            (RTy::Adt(d1, a1), RTy::Adt(d2, a2)) if d1 == d2 && a1.len() == a2.len() => {
                let Some(ps) = self.variances().of(*d1) else { return };
                if ps.len() != a1.len() {
                    return;
                }
                for ((x, y), p) in a1.iter().zip(a2).zip(ps) {
                    let v = compose(o, p.variance);
                    if v == Variance::Inv && matches!(x, RArg::Region(_) | RArg::Ty(RTy::FnPtr(..))) {
                        s.doubled = true;
                    }
                    match (x, y) {
                        (RArg::Region(a), RArg::Region(b)) if p.kind == ParamKind::Lifetime => self.region(*a, *b, v, ctx, s),
                        (RArg::Ty(a), RArg::Ty(b)) => self.relate(a, b, v, ctx, s),
                        _ => {}
                    }
                }
            }
            (RTy::FnPtr(gb, gi, go), RTy::FnPtr(wb, wi, wo)) => {
                if gi.len() != wi.len() {
                    return;
                }
                // (`g <: w` has `g`'s binder chosen by the caller; `w <: g`, `w`'s.)
                let passes: &[(bool, Variance, Variance)] = match o {
                    Variance::Co => &[(true, Variance::Contra, Variance::Co)],
                    Variance::Contra => &[(false, Variance::Co, Variance::Contra)],
                    _ => &[(true, Variance::Inv, Variance::Inv), (false, Variance::Inv, Variance::Inv)],
                };
                for &(eg, io, oo) in passes {
                    s.tag += 1;
                    let tag = s.tag;
                    ctx.push(Scope { got: true, ids: gb.clone(), exist: eg, tag });
                    ctx.push(Scope { got: false, ids: wb.clone(), exist: !eg, tag });
                    for (a, b) in gi.iter().zip(wi) {
                        self.relate(a, b, io, ctx, s);
                    }
                    self.relate(go, wo, oo, ctx, s);
                    ctx.pop();
                    ctx.pop();
                }
            }
            (RTy::Dyn(_, b1), RTy::Dyn(_, b2)) if b1.len() == b2.len() => {
                if o == Variance::Inv {
                    s.doubled = true;
                }
                let passes: &[bool] = match o {
                    Variance::Co => &[true],
                    Variance::Contra => &[false],
                    _ => &[true, false],
                };
                for &eg in passes {
                    for (x, y) in b1.iter().zip(b2) {
                        if x.trait_def != y.trait_def || x.args.len() != y.args.len() {
                            continue;
                        }
                        s.tag += 1;
                        let tag = s.tag;
                        ctx.push(Scope { got: true, ids: x.binder.clone(), exist: eg, tag });
                        ctx.push(Scope { got: false, ids: y.binder.clone(), exist: !eg, tag });
                        for (a, b) in x.args.iter().zip(&y.args) {
                            match (a, b) {
                                (RArg::Region(a), RArg::Region(b)) => self.region(*a, *b, Variance::Inv, ctx, s),
                                (RArg::Ty(a), RArg::Ty(b)) => self.relate(a, b, Variance::Inv, ctx, s),
                                _ => {}
                            }
                        }
                        ctx.pop();
                        ctx.pop();
                    }
                }
            }
            _ => {}
        }
    }

    /// How many errors using a `g` as a `w` is (0: it may be fine).
    fn mismatches(&self, g: &RTy, w: &RTy, o: Variance) -> usize {
        let mut s = Solver::default();
        self.relate(g, w, o, &mut Vec::new(), &mut s);
        if s.ok() {
            0
        } else if s.doubled {
            2
        } else {
            1
        }
    }

    // ---- what an expression is declared to be ----

    fn annot(&self, n: NodeId) -> Option<RTy> {
        annot_ty(self.crates, self.r, self.tcx, self.owner, self.k, self.f, n)
    }

    fn contains(&self, n: NodeId, kind: Kind) -> bool {
        self.ast.kind(n) == kind || self.ast.children(n).iter().any(|&c| self.contains(c, kind))
    }

    /// A function item as a function pointer: the late bound lifetimes and the elided ones are bound.
    fn item_fn(&self, d: DefId, subst_map: &FastMap<ParamId, RTy>, fresh: bool) -> Option<(Vec<RTy>, RTy, Vec<u32>)> {
        let fr = fn_regions(self.crates, self.r, self.tcx, d)?;
        let late: Vec<bool> = fr.lifetimes.iter().map(|l| l.late).collect();
        // (An early bound lifetime of the function itself is chosen at the use.)
        let free: Vec<bool> = fr.lifetimes.iter().map(|l| !l.late && !l.parent).collect();
        let base = fr.bound;
        let mut ids: Vec<u32> = Vec::new();
        let mut map = |r: Region| match r {
            Region::Param(i) if free.get(i as usize).copied().unwrap_or(false) => {
                if fresh { Region::Param(1_000_000 + i) } else { Region::Unknown }
            }
            Region::Param(i) if late.get(i as usize).copied().unwrap_or(false) => {
                let id = base + i;
                if !ids.contains(&id) {
                    ids.push(id);
                }
                Region::Bound(id)
            }
            Region::Elided(i) => {
                let id = base + late.len() as u32 + i;
                if !ids.contains(&id) {
                    ids.push(id);
                }
                Region::Bound(id)
            }
            r => r,
        };
        let inputs: Vec<RTy> = fr.inputs.iter().map(|t| subst(&map_regions(t, &mut map), subst_map)).collect();
        let output = subst(&map_regions(&fr.output, &mut map), subst_map);
        Some((inputs, output, ids))
    }

    /// The generic arguments written on a path's last segments, as types.
    fn turbofish(&self, path: NodeId) -> Vec<RTy> {
        let ast = self.ast;
        let segs: Vec<NodeId> = ast.children(path).iter().copied().filter(|&c| ast.kind(c) == Kind::Segment).collect();
        let mut out = Vec::new();
        for &s in segs.iter().rev().take(2).rev() {
            if let Some(g) = ast.child(s, Kind::GenericArgs) {
                for &a in ast.children(g) {
                    if crate::ty::lower::is_type(ast.kind(a)) {
                        out.push(self.annot(a).unwrap_or(RTy::Plain));
                    }
                }
            }
        }
        out
    }

    fn param_map(&self, d: DefId, path: NodeId) -> FastMap<ParamId, RTy> {
        let written = self.turbofish(path);
        let mut m = FastMap::default();
        let own: Vec<ParamId> = self.tcx.generics[d.0 as usize].own.iter().copied().filter(|&p| !self.tcx.params[p.0 as usize].is_const).collect();
        for (p, t) in own.into_iter().zip(written) {
            m.insert(p, t);
        }
        m
    }

    fn path_res(&self, e: NodeId) -> Option<&'a Res> {
        let p = self.ast.child(e, Kind::Path)?;
        self.r.res_of(self.k, self.f, p)
    }

    fn expr_rty(&mut self, e: NodeId) -> Option<RTy> {
        let ast = self.ast;
        match ast.kind(e) {
            Kind::Paren => ast.children(e).last().copied().and_then(|c| self.expr_rty(c)),
            Kind::Block => {
                if ast.children(e).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 != "unsafe") {
                    return None;
                }
                let tail = ast.children(e).last().copied().filter(|&c| crate::lower::is_expr(ast.kind(c)))?;
                // (Only a block that ends in the expression: not `{ f(); }`.)
                self.expr_rty(tail)
            }
            Kind::Cast => {
                let ty = *ast.children(e).last()?;
                if self.contains(ty, Kind::InferType) {
                    return None;
                }
                self.annot(ty)
            }
            Kind::PathExpr => {
                let path = ast.child(e, Kind::Path)?;
                match self.path_res(e)? {
                    Res::Local(p) => self.locals.get(p).cloned(),
                    &Res::Def(d) => match self.r.defs[d.0 as usize].kind {
                        DefKind::Fn | DefKind::AssocFn => {
                            let m = self.param_map(d, path);
                            let (i, o, ids) = self.item_fn(d, &m, false)?;
                            Some(RTy::FnPtr(ids, i, Box::new(o)))
                        }
                        DefKind::Static | DefKind::Const => item_ty(self.crates, self.r, self.tcx, d),
                        DefKind::Variant => {
                            let en = self.tcx.generics[d.0 as usize].parent?;
                            let written = self.turbofish(path);
                            let def = &self.r.defs[en.0 as usize];
                            let dast = &self.crates[def.krate as usize].files[def.file as usize].ast;
                            let mut ti = 0;
                            let mut args = Vec::new();
                            for &p in dast.child(def.node, Kind::Generics).map(|g| dast.children(g)).unwrap_or(&[]) {
                                match dast.kind(p) {
                                    Kind::LifetimeParam => args.push(RArg::Region(Region::Unknown)),
                                    Kind::TypeParam => {
                                        args.push(RArg::Ty(written.get(ti).cloned().unwrap_or(RTy::Plain)));
                                        ti += 1;
                                    }
                                    _ => args.push(RArg::Const),
                                }
                            }
                            Some(RTy::Adt(en, args))
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
            Kind::Call => {
                let kids = ast.children(e);
                let callee = *kids.first()?;
                if ast.kind(callee) != Kind::PathExpr {
                    return None;
                }
                let &Res::Def(d) = self.path_res(callee)? else { return None };
                if !matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn) {
                    return None;
                }
                let path = ast.child(callee, Kind::Path)?;
                let m = self.param_map(d, path);
                let (_, o, _) = self.item_fn(d, &m, true)?;
                // (What it returns has no region of the call's.)
                let mut rs = Vec::new();
                o.regions(&mut rs);
                rs.iter().all(|r| matches!(r, Region::Static | Region::Bound(_)) || matches!(r, Region::Param(i) if *i >= 1_000_000)).then_some(o)
            }
            _ => None,
        }
    }

    /// `<fn(&())>::make()` and `B::<for<'a> fn(&'a ())>::method(..)`: the function is of an impl
    /// whose type is that written, as far as the regions of function pointers say; if no impl's is,
    /// there is no such function (E0599).
    fn self_shape(&mut self, callee: NodeId) {
        let ast = self.ast;
        let Some(path) = ast.child(callee, Kind::Path) else { return };
        let segs: Vec<NodeId> = ast.children(path).iter().copied().filter(|&c| ast.kind(c) == Kind::Segment).collect();
        let Some(&last) = segs.last() else { return };
        let name = ast.token(last).0;
        let written: Option<RTy> = if let Some(q) = ast.child(path, Kind::QSelf) {
            if ast.children(q).iter().any(|&c| ast.kind(c) == Kind::Path) {
                return;
            }
            let Some(t) = ast.children(q).iter().copied().find(|&c| crate::ty::lower::is_type(ast.kind(c))) else { return };
            if self.contains(t, Kind::InferType) {
                return;
            }
            self.annot(t)
        } else if segs.len() == 2 && ast.child(segs[0], Kind::GenericArgs).is_some() {
            None
        } else {
            return;
        };
        let mut impls = Vec::new();
        for imp in self.tcx.impls.iter().filter(|i| !i.negative) {
            let def = &self.r.defs[imp.def.0 as usize];
            if def.kind != DefKind::Impl {
                continue;
            }
            let iast = &self.crates[def.krate as usize].files[def.file as usize].ast;
            let has = iast.children(def.node).iter().any(|&m| iast.kind(m) == Kind::Fn && iast.child(m, Kind::Name).is_some_and(|x| iast.token(x).ident_name() == name));
            if has && let Some(t) = impl_self(self.crates, self.r, self.tcx, imp.def) {
                impls.push(t);
            }
        }
        let want = match written {
            Some(w) => w,
            None => {
                // `B::<T>::f`: B's own arguments, as written.
                let def = match self.path_res(callee) {
                    Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::AssocFn => {
                        let Some(imp) = self.tcx.generics[d.0 as usize].parent else { return };
                        let Some(RTy::Adt(a, _)) = impl_self(self.crates, self.r, self.tcx, imp) else { return };
                        a
                    }
                    Some(Res::Partial(base, _)) => match **base {
                        Res::Def(a) if matches!(self.r.defs[a.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union) => a,
                        _ => return,
                    },
                    _ => return,
                };
                let g = ast.child(segs[0], Kind::GenericArgs).unwrap();
                let args: Vec<RArg> = ast
                    .children(g)
                    .iter()
                    .filter_map(|&a| match ast.kind(a) {
                        Kind::Lifetime => Some(RArg::Region(Region::Unknown)),
                        k if crate::ty::lower::is_type(k) => Some(RArg::Ty(self.annot(a).unwrap_or(RTy::Plain))),
                        Kind::AssocConstraint => None,
                        _ => Some(RArg::Const),
                    })
                    .collect();
                RTy::Adt(def, args)
            }
        };
        if !has_fnptr(&want) {
            return;
        }
        let near: Vec<&RTy> = impls.iter().filter(|t| same_head(t, &want)).collect();
        if !near.is_empty() && near.iter().all(|t| binder_mismatch(t, &want, &mut Vec::new(), &mut Vec::new())) {
            self.out.push((self.k as u32, self.f as u32, callee, ErrorKind::MethodNotFound));
        }
    }

    // ---- the walk ----

    fn pat_name(&self, pat: NodeId) -> bool {
        self.ast.kind(pat) == Kind::IdentPat && !self.ast.children(pat).iter().any(|&c| crate::lower::is_pattern(self.ast.kind(c)))
    }

    fn check_use(&mut self, at: NodeId, alt: NodeId, got: &RTy, want: &RTy) {
        self.check_use_in(at, alt, got, want, Variance::Co);
    }

    fn check_use_in(&mut self, at: NodeId, alt: NodeId, got: &RTy, want: &RTy, o: Variance) {
        if has_fnptr(got) && has_fnptr(want) {
            let n = self.mismatches(got, want, o);
            for i in 0..n {
                // (Said twice: at the value, and where it is used, on one line.)
                self.report(if i == 0 { at } else { alt });
            }
        }
    }

    fn walk(&mut self, n: NodeId) {
        let ast = self.ast;
        match ast.kind(n) {
            Kind::LetStmt => {
                let kids = ast.children(n).to_vec();
                // Inits first: what they mention is outside the new name.
                for &c in &kids {
                    self.walk(c);
                }
                let pat = kids.iter().copied().find(|&c| crate::lower::is_pattern(ast.kind(c)));
                let ty = kids.iter().copied().find(|&c| crate::ty::lower::is_type(ast.kind(c)));
                let init = kids.iter().copied().find(|&c| crate::lower::is_expr(ast.kind(c)));
                let got = init.and_then(|i| self.expr_rty(i));
                let want = ty.filter(|&t| !self.contains(t, Kind::InferType)).and_then(|t| self.annot(t));
                // A `ref mut` binding lets what it points to be written as the other type: invariant.
                let by_mut = pat.is_some_and(|p| ast.tokens_of(p).windows(2).any(|w| w[0].0 == "ref" && w[1].0 == "mut"));
                if let (Some(g), Some(w), Some(i)) = (&got, &want, init) {
                    self.check_use_in(i, ty.unwrap_or(i), g, w, if by_mut { Variance::Inv } else { Variance::Co });
                }
                if let Some(p) = pat.filter(|&p| self.pat_name(p)) {
                    if let Some(t) = want.or(got) {
                        self.locals.insert(p, t);
                    }
                }
                return;
            }
            Kind::Binary => {
                let kids = ast.children(n).to_vec();
                for &c in &kids {
                    self.walk(c);
                }
                if kids.len() == 3 && ast.token(kids[1]).0 == "=" && ast.kind(kids[0]) == Kind::PathExpr {
                    if let (Some(w), Some(g)) = (self.expr_rty(kids[0]), self.expr_rty(kids[2])) {
                        self.check_use(kids[2], kids[0], &g, &w);
                    }
                }
                return;
            }
            Kind::Call => {
                let kids = ast.children(n).to_vec();
                for &c in &kids {
                    self.walk(c);
                }
                if let Some(&callee) = kids.first()
                    && ast.kind(callee) == Kind::PathExpr
                {
                    self.self_shape(callee);
                }
                if let (Some(&callee), Some(&list)) = (kids.first(), kids.get(1))
                    && ast.kind(callee) == Kind::PathExpr
                    && let Some(&Res::Def(d)) = self.path_res(callee)
                    && matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn)
                    && let Some(path) = ast.child(callee, Kind::Path)
                {
                    let m = self.param_map(d, path);
                    if let Some((inputs, _, _)) = self.item_fn(d, &m, false) {
                        let args: Vec<NodeId> = ast.children(list).iter().copied().filter(|&a| crate::lower::is_expr(ast.kind(a))).collect();
                        if args.len() == inputs.len() {
                            for (a, w) in args.into_iter().zip(&inputs) {
                                if has_fnptr(w)
                                    && let Some(g) = self.expr_rty(a)
                                {
                                    self.check_use(a, callee, &g, w);
                                }
                            }
                        }
                    }
                }
                return;
            }
            Kind::Match => {
                let kids = ast.children(n).to_vec();
                for &c in &kids {
                    self.walk(c);
                }
                let mut first: Option<RTy> = None;
                for &arm in kids.iter().skip(1).filter(|&&a| ast.kind(a) == Kind::MatchArm) {
                    let Some(&body) = ast.children(arm).last() else { continue };
                    let t = self.expr_rty(body);
                    let Some(t) = t else { continue };
                    if !has_fnptr(&t) {
                        continue;
                    }
                    match &first {
                        None => first = Some(t),
                        Some(f) => {
                            // (The arms' types must be equal.)
                            let n = self.mismatches(f, &t, Variance::Inv);
                            for i in 0..n {
                                self.report(if i == 0 { body } else { arm });
                            }
                        }
                    }
                }
                return;
            }
            // (A function inside: its own definition.)
            Kind::Fn => return,
            _ => {}
        }
        for &c in ast.children(n).to_vec().iter() {
            self.walk(c);
        }
    }

    fn function(&mut self, d: DefId) {
        let def = &self.r.defs[d.0 as usize];
        let node = def.node;
        let ast = self.ast;
        let Some(body) = ast.child(node, Kind::Block) else { return };
        self.locals.clear();
        self.owner = d;
        if let Some(ps) = ast.child(node, Kind::Params) {
            for &p in ast.children(ps) {
                if ast.kind(p) != Kind::Param {
                    continue;
                }
                let kids = ast.children(p);
                let (Some(&pat), Some(&ty)) = (kids.iter().find(|&&c| crate::lower::is_pattern(ast.kind(c))), kids.last()) else { continue };
                if self.pat_name(pat)
                    && let Some(t) = self.annot(ty)
                {
                    self.locals.insert(pat, t);
                }
            }
        }
        self.walk(body);
        // The value of the body is the declared result.
        if let Some(rt) = ast.child(node, Kind::RetType)
            && let Some(&rn) = ast.children(rt).first()
            && !self.contains(rn, Kind::InferType)
            && let Some(want) = self.annot(rn)
            && has_fnptr(&want)
            && !ast.children(body).iter().any(|&c| ast.kind(c) == Kind::Keyword)
            && let Some(tail) = ast.children(body).last().copied().filter(|&c| crate::lower::is_expr(ast.kind(c)))
            && let Some(got) = self.expr_rty(tail)
        {
            self.check_use(tail, rn, &got, &want);
        }
    }
}

/// The function pointer region errors of `crates`.
pub(super) fn check<'s>(session: &Session, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>) -> Vec<(u32, u32, NodeId, ErrorKind)> {
    let mut with_fnptr: FastSet<(usize, usize)> = FastSet::default();
    for (k, c) in crates.iter().enumerate() {
        for (f, file) in c.files.iter().enumerate() {
            let ast = &file.ast;
            if (0..ast.nodes.len() as u32).any(|i| matches!(ast.kind(NodeId(i)), Kind::FnPtrType | Kind::ForLifetimes)) {
                with_fnptr.insert((k, f));
            }
        }
    }
    let mut out = Vec::new();
    let first_ast = &crates[0].files[0].ast;
    let mut c = Check {
        session,
        crates,
        r,
        tcx,
        variances: OnceCell::new(),
        out: Vec::new(),
        k: 0,
        f: 0,
        owner: DefId(0),
        ast: first_ast,
        locals: FastMap::default(),
    };
    for (i, def) in r.defs.iter().enumerate() {
        if !matches!(def.kind, DefKind::Fn | DefKind::AssocFn) {
            continue;
        }
        let (k, f) = (def.krate as usize, def.file as usize);
        if !with_fnptr.contains(&(k, f)) {
            continue;
        }
        c.k = k;
        c.f = f;
        c.ast = &crates[k].files[f].ast;
        c.function(DefId(i as u32));
    }
    out.append(&mut c.out);
    for (i, def) in r.defs.iter().enumerate() {
        if def.kind == DefKind::AssocConst {
            const_against_trait(crates, r, tcx, DefId(i as u32), &mut out);
        }
        if def.kind == DefKind::AssocFn {
            self_types(session, crates, r, tcx, DefId(i as u32), &mut out);
            against_trait(crates, r, tcx, DefId(i as u32), &mut out);
        }
    }
    // `impl Eq for &dyn T` where `PartialEq` is implemented only for `&(dyn T + 'static)`: the supertrait's `Self`
    // has the object lifetime of the reference, which that impl is not for.
    let header = |ast: &Ast, n: NodeId| -> String {
        let t = ast.text(n);
        t.split('{').next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")
    };
    for (i, def) in r.defs.iter().enumerate() {
        if def.kind != DefKind::Impl {
            continue;
        }
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        let h = header(ast, def.node);
        let Some((_, target)) = h.split_once(" Eq for ") else { continue };
        let Some(name) = target.split("dyn ").nth(1).map(|t| t.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("").to_string()) else { continue };
        if name.is_empty() || target.contains('+') || target.contains("'static") || !h.starts_with("impl") {
            continue;
        }
        let only_static = r.defs.iter().any(|o| {
            o.kind == DefKind::Impl && o.krate == def.krate && o.file == def.file && {
                let oh = header(ast, o.node);
                oh.contains(" PartialEq for ") && oh.contains(&format!("dyn {name} + 'static")) && !oh.contains("PartialEq<")
            }
        });
        if only_static {
            out.push((def.krate, def.file, def.node, ErrorKind::MismatchedTypes));
        }
        let _ = i;
    }
    // `#[eii]`: an implementation's type is a subtype of the declaration's.
    for (name, decl, imp) in eii_pairs(crates, r) {
        let (Some(dt), Some(it)) = (item_ty(crates, r, tcx, decl), item_ty(crates, r, tcx, imp)) else { continue };
        if has_fnptr(&dt) && has_fnptr(&it) && c.mismatches(&it, &dt, Variance::Co) > 0 {
            let def = &r.defs[imp.0 as usize];
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            let at = ast.child(def.node, Kind::Name).unwrap_or(def.node);
            let _ = name;
            out.push((def.krate, def.file, at, ErrorKind::MismatchedTypes));
        }
    }
    out
}

/// Each `#[eii(name)] static` and the `#[name] static` that implements it.
fn eii_pairs<'s>(crates: &[ParsedCrate<'s>], r: &Resolver<'s>) -> Vec<(String, DefId, DefId)> {
    let mut decls: FastMap<(u32, u32, String), DefId> = FastMap::default();
    let mut imps: Vec<(String, DefId)> = Vec::new();
    for (i, def) in r.defs.iter().enumerate() {
        if def.kind != DefKind::Static {
            continue;
        }
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        for &a in ast.children(def.node) {
            if ast.kind(a) != Kind::Attribute {
                continue;
            }
            let t = ast.text(a);
            if let Some(rest) = t.strip_prefix("#[eii(") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                decls.insert((def.krate, def.file, name), DefId(i as u32));
            } else if let Some(rest) = t.strip_prefix("#[") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if !name.is_empty() && t.trim() == format!("#[{name}]") {
                    imps.push((name, DefId(i as u32)));
                }
            }
        }
    }
    imps.into_iter()
        .filter_map(|(name, imp)| {
            let def = &r.defs[imp.0 as usize];
            let decl = *decls.get(&(def.krate, def.file, name.clone()))?;
            (decl != imp).then_some((name, decl, imp))
        })
        .collect()
}

/// `fn f(self: &Foo<'b, 'a>)` in `impl<'a, 'b> Foo<'a, 'b>`: the receiver's regions are not the impl's.
fn self_types<'s>(_session: &Session, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, d: DefId, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    let def = &r.defs[d.0 as usize];
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    let Some(sp) = ast.child(def.node, Kind::Params).and_then(|p| ast.child(p, Kind::SelfParam)) else { return };
    let Some(&written) = ast.children(sp).iter().find(|&&c| crate::ty::lower::is_type(ast.kind(c))) else { return };
    // (`Self` is the impl's type, whatever is around it.)
    fn mentions_self(ast: &Ast, n: NodeId) -> bool {
        (ast.kind(n) == Kind::Name && ast.token(n).0 == "Self") || ast.children(n).iter().any(|&c| mentions_self(ast, c))
    }
    if mentions_self(ast, written) {
        return;
    }
    let Some(imp) = def.parent.and_then(|m| r.modules[m.0 as usize].def).filter(|&p| r.defs[p.0 as usize].kind == DefKind::Impl) else { return };
    let Some(fr) = fn_regions(crates, r, tcx, d) else { return };
    let Some(first) = fr.inputs.first() else { return };
    let Some(me) = impl_self(crates, r, tcx, imp) else { return };
    let mut t = first;
    while let RTy::Ref(_, _, inner) = t {
        t = inner;
    }
    let mut pairs = Vec::new();
    region_pairs(t, &me, &mut pairs);
    let different = |a: Region, b: Region| {
        a != b
            && matches!(a, Region::Static | Region::Param(_) | Region::Elided(_) | Region::ImplAnon(_))
            && matches!(b, Region::Static | Region::Param(_) | Region::Elided(_) | Region::ImplAnon(_))
    };
    if pairs.iter().any(|&(a, b)| different(a, b)) {
        out.push((def.krate, def.file, sp, ErrorKind::MismatchedTypes));
        out.push((def.krate, def.file, written, ErrorKind::MismatchedTypes));
    }
}

/// A method of a trait impl that asks for an impl lifetime where the trait's method takes any.
fn against_trait<'s>(crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, d: DefId, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    let def = &r.defs[d.0 as usize];
    let Some(imp) = def.parent.and_then(|m| r.modules[m.0 as usize].def).filter(|&p| r.defs[p.0 as usize].kind == DefKind::Impl) else { return };
    let Some(tr) = tcx.impl_index.get(&imp).and_then(|&i| tcx.impls[i].trait_ref.as_ref()).map(|t| t.def) else { return };
    let Some(tm) = r.defs[tr.0 as usize].module else { return };
    let Some(Res::Def(td)) = r.lookup(tm, def.name, crate::resolve::Ns::Value, tm) else { return };
    if r.defs[td.0 as usize].kind != DefKind::AssocFn {
        return;
    }
    let (Some(mine), Some(theirs)) = (fn_regions(crates, r, tcx, d), fn_regions(crates, r, tcx, td)) else { return };
    if mine.inputs.len() != theirs.inputs.len() {
        return;
    }
    let mut pairs = Vec::new();
    for (a, b) in mine.inputs.iter().zip(&theirs.inputs) {
        region_pairs(a, b, &mut pairs);
    }
    // (The trait's `&self` is any lifetime; the impl's `&'a self` is the impl's.)
    let asks = pairs.iter().any(|&(a, b)| matches!(a, Region::Param(i) if mine.lifetimes.get(i as usize).is_some_and(|l| l.parent)) && matches!(b, Region::Elided(_)));
    if asks {
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        out.push((def.krate, def.file, ast.child(def.node, Kind::Name).unwrap_or(def.node), ErrorKind::MismatchedTypes));
    }
}

/// An associated const of a trait impl whose type asks for a lifetime the trait's does not give: one
/// that the impl's header does not mention, or an impl's own lifetime where the trait has `'static`.
fn const_against_trait<'s>(crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, d: DefId, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    fn lifetimes(ast: &Ast, n: NodeId, out: &mut Vec<String>) {
        if ast.kind(n) == Kind::Lifetime {
            out.push(ast.text(n).trim().to_string());
        }
        for &c in ast.children(n) {
            lifetimes(ast, c, out);
        }
    }
    let def = &r.defs[d.0 as usize];
    let Some(imp) = def.parent.and_then(|m| r.modules[m.0 as usize].def).filter(|&p| r.defs[p.0 as usize].kind == DefKind::Impl) else { return };
    let Some(tr) = tcx.impl_index.get(&imp).and_then(|&i| tcx.impls[i].trait_ref.as_ref()).map(|t| t.def) else { return };
    let Some(tm) = r.defs[tr.0 as usize].module else { return };
    let Some(Res::Def(td)) = r.lookup(tm, def.name, crate::resolve::Ns::Value, tm) else { return };
    if r.defs[td.0 as usize].kind != DefKind::AssocConst {
        return;
    }
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    let tdef = &r.defs[td.0 as usize];
    let tast = &crates[tdef.krate as usize].files[tdef.file as usize].ast;
    let (Some(&mt), Some(&tt)) = (
        ast.children(def.node).iter().find(|&&c| crate::ty::lower::is_type(ast.kind(c))),
        tast.children(tdef.node).iter().find(|&&c| crate::ty::lower::is_type(tast.kind(c))),
    ) else {
        return;
    };
    let (mut mine, mut theirs) = (Vec::new(), Vec::new());
    lifetimes(ast, mt, &mut mine);
    lifetimes(tast, tt, &mut theirs);
    let idef = &r.defs[imp.0 as usize];
    let iast = &crates[idef.krate as usize].files[idef.file as usize].ast;
    let mut declared = Vec::new();
    let mut header = Vec::new();
    for &c in iast.children(idef.node) {
        match iast.kind(c) {
            Kind::Generics => lifetimes(iast, c, &mut declared),
            Kind::ImplTrait => lifetimes(iast, c, &mut header),
            k if crate::ty::lower::is_type(k) => lifetimes(iast, c, &mut header),
            _ => {}
        }
    }
    // (A lifetime bounded by `'static` is no lifetime of its own.)
    if declared.iter().any(|l| l == "'static") {
        return;
    }
    let own = |l: &String| l != "'static" && l != "'_" && declared.contains(l);
    let unconstrained = mine.iter().any(|l| own(l) && !header.contains(l));
    let asks_static = mine.len() == theirs.len() && mine.iter().zip(&theirs).any(|(m, t)| t == "'static" && own(m));
    if unconstrained || asks_static {
        out.push((def.krate, def.file, def.node, ErrorKind::MismatchedTypes));
    }
}
