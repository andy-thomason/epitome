//! Canonical goals and responses (design 4.4 / 11.2). (Not used by the
//! checker yet.)
//!
//! Canonical form: every unresolved inference variable of a value becomes
//! an existential *bound variable*, numbered by first occurrence; it is
//! written `TyKind::Infer(n)`. `ty/` has no bound-variable kind, and adding
//! one would touch every `match` of the crate, so the canonical form reuses
//! `Infer`: **inside a canonical value every `Infer(n)` is bound variable
//! `n`**, never a live variable. Placeholders (universal variables) are the
//! `TyKind::Param`s of the value, left as they are (the guide treats generic
//! parameters of the input as placeholders of the root universe).
//!
//! Limits: only the types `infer_api::children` reaches are walked (ADTs,
//! tuples, references, slices, arrays, projections, fn items); variables
//! inside closures, opaque types, `dyn` and constants are not seen.

use super::goal::{AliasTy, Goal, PredKind};
use super::infer_api::{InferDelegate, NoSolution, Universe, children, with_children};
use super::response::{Response, Solution};
use crate::hash::FastMap;
use crate::ty::{Ty, TyCtxt, TyKind};

/// What a bound variable of a canonical value is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanonicalVarKind {
    /// An existential type variable made in this universe.
    Ty(Universe),
}

/// A goal with its variables abstracted: the cache key.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct CanonicalGoal {
    pub goal: Goal,
    pub vars: Vec<CanonicalVarKind>,
}

/// A response over its own bound variables. `var_values` of the solution
/// says what goal variable `i` (a bound variable of the *goal*) became, in
/// terms of the response's bound variables.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CanonicalResponse {
    pub resp: Response,
    pub vars: Vec<CanonicalVarKind>,
}

impl CanonicalResponse {
    pub fn new(resp: Response) -> CanonicalResponse {
        CanonicalResponse { resp, vars: Vec::new() }
    }
}

/// `t` with `f` applied to every type, outermost first: where `f` gives
/// `Some(u)`, `u` replaces the type (not walked further).
pub fn map_ty(tcx: &TyCtxt, t: Ty, f: &mut dyn FnMut(Ty) -> Option<Ty>) -> Ty {
    if let Some(u) = f(t) {
        return u;
    }
    let k = tcx.kind(t);
    let cs = children(tcx, k);
    if cs.is_empty() {
        return t;
    }
    let cs: Vec<Ty> = cs.into_iter().map(|c| map_ty(tcx, c, f)).collect();
    tcx.mk(with_children(tcx, k, &cs))
}

fn map_tys(tcx: &TyCtxt, l: crate::ty::List, f: &mut dyn FnMut(Ty) -> Option<Ty>) -> crate::ty::List {
    let v: Vec<Ty> = tcx.tys(l).to_vec().into_iter().map(|t| map_ty(tcx, t, f)).collect();
    tcx.list(v)
}

fn map_alias(tcx: &TyCtxt, a: AliasTy, f: &mut dyn FnMut(Ty) -> Option<Ty>) -> AliasTy {
    AliasTy { item: a.item, args: map_tys(tcx, a.args, f) }
}

/// A predicate with `f` applied to its types, in field order.
pub fn map_pred(tcx: &TyCtxt, p: PredKind, f: &mut dyn FnMut(Ty) -> Option<Ty>) -> PredKind {
    match p {
        PredKind::Trait { self_ty, tr, args } => {
            let self_ty = map_ty(tcx, self_ty, f);
            PredKind::Trait { self_ty, tr, args: map_tys(tcx, args, f) }
        }
        PredKind::Projection { alias, term } => {
            let alias = map_alias(tcx, alias, f);
            PredKind::Projection { alias, term: map_ty(tcx, term, f) }
        }
        PredKind::NormalizesTo { alias, term } => {
            let alias = map_alias(tcx, alias, f);
            PredKind::NormalizesTo { alias, term: map_ty(tcx, term, f) }
        }
        PredKind::AliasRelate { a, b, dir } => {
            let a = map_ty(tcx, a, f);
            PredKind::AliasRelate { a, b: map_ty(tcx, b, f), dir }
        }
        PredKind::WellFormed(t) => PredKind::WellFormed(map_ty(tcx, t, f)),
        PredKind::ConstEvaluatable(c) => PredKind::ConstEvaluatable(c),
        PredKind::Subtype(a, b) => {
            let a = map_ty(tcx, a, f);
            PredKind::Subtype(a, map_ty(tcx, b, f))
        }
        PredKind::Coerce(a, b) => {
            let a = map_ty(tcx, a, f);
            PredKind::Coerce(a, map_ty(tcx, b, f))
        }
    }
}

pub fn map_goal(tcx: &TyCtxt, g: Goal, f: &mut dyn FnMut(Ty) -> Option<Ty>) -> Goal {
    Goal { env: g.env, pred: map_pred(tcx, g.pred, f) }
}

/// Numbers the unresolved variables met, in order of first occurrence.
struct Numbering<'d, D: InferDelegate> {
    delegate: &'d D,
    /// Variable number -> bound index.
    map: FastMap<u32, u32>,
    originals: Vec<Ty>,
    vars: Vec<CanonicalVarKind>,
}

impl<D: InferDelegate> Numbering<'_, D> {
    fn ty(&mut self, tcx: &TyCtxt, t: Ty) -> Ty {
        let t = self.delegate.resolve(t);
        let mut f = |x: Ty| match tcx.kind(x) {
            TyKind::Infer(v) => {
                let next = self.map.len() as u32;
                let n = *self.map.entry(v).or_insert(next);
                if n == next {
                    self.originals.push(x);
                    self.vars.push(CanonicalVarKind::Ty(self.delegate.universe_of(x)));
                }
                Some(tcx.mk(TyKind::Infer(n)))
            }
            _ => None,
        };
        map_ty(tcx, t, &mut f)
    }
}

/// The canonical form of `goal`, and the original variables in order of
/// their bound index.
pub fn canonicalize_goal<D: InferDelegate>(tcx: &TyCtxt, delegate: &D, goal: Goal) -> (CanonicalGoal, Vec<Ty>) {
    let mut n = Numbering { delegate, map: FastMap::default(), originals: Vec::new(), vars: Vec::new() };
    let pred = map_pred(tcx, goal.pred, &mut |t| Some(n.ty(tcx, t)));
    (CanonicalGoal { goal: Goal { env: goal.env, pred }, vars: n.vars }, n.originals)
}

/// A goal with fresh variables for the bound variables of `cg`, and them.
pub fn instantiate_goal<D: InferDelegate>(tcx: &TyCtxt, delegate: &mut D, cg: &CanonicalGoal) -> (Goal, Vec<Ty>) {
    let fresh: Vec<Ty> = cg.vars.iter().map(|CanonicalVarKind::Ty(u)| delegate.fresh_ty(*u)).collect();
    (subst_bound(tcx, cg.goal, &fresh), fresh)
}

fn subst_bound(tcx: &TyCtxt, g: Goal, vals: &[Ty]) -> Goal {
    map_goal(tcx, g, &mut |t| match tcx.kind(t) {
        TyKind::Infer(n) => Some(vals[n as usize]),
        _ => None,
    })
}

/// The canonical form of `resp`, the answer to a goal instantiated with
/// `goal_vars`: what each of them became (resolved), and the nested goals,
/// with the variables still unresolved made bound. A goal variable left
/// alone (nothing else mentions it) has no entry in `var_values`.
pub fn canonicalize_response<D: InferDelegate>(tcx: &TyCtxt, delegate: &D, goal_vars: &[Ty], resp: &Response) -> CanonicalResponse {
    let Response::Ok(sol) = resp else {
        return CanonicalResponse::new(Response::No);
    };
    let values: Vec<(u32, Ty)> = goal_vars.iter().enumerate().map(|(i, &v)| (i as u32, delegate.resolve(v))).collect();
    let nested: Vec<Goal> = sol.nested.iter().map(|&g| map_goal(tcx, g, &mut |t| Some(delegate.resolve(t)))).collect();
    // How often each unresolved variable occurs in all of it.
    let mut count: FastMap<u32, u32> = FastMap::default();
    let mut tally = |t: Ty| {
        map_ty(tcx, t, &mut |x| {
            if let TyKind::Infer(v) = tcx.kind(x) {
                *count.entry(v).or_insert(0) += 1;
            }
            None
        });
    };
    for &(_, t) in &values {
        tally(t);
    }
    for g in &nested {
        map_goal(tcx, *g, &mut |x| {
            tally(x);
            Some(x)
        });
    }
    let kept: Vec<(u32, Ty)> = values
        .into_iter()
        .filter(|&(_, t)| match tcx.kind(t) {
            TyKind::Infer(v) => count[&v] > 1,
            _ => true,
        })
        .collect();
    let mut n = Numbering { delegate, map: FastMap::default(), originals: Vec::new(), vars: Vec::new() };
    let var_values: Vec<(u32, Ty)> = kept.into_iter().map(|(i, t)| (i, n.ty(tcx, t))).collect();
    let nested: Vec<Goal> = nested
        .into_iter()
        .map(|g| map_goal(tcx, g, &mut |t| Some(n.ty(tcx, t))))
        .collect();
    CanonicalResponse { resp: Response::Ok(Solution { certainty: sol.certainty, var_values, nested }), vars: n.vars }
}

/// Puts a canonical response into the caller's context: fresh variables
/// for its bound variables (a bound variable that is exactly the value of
/// goal variable `i` is that original variable instead), then the original
/// values are unified with the response's. The nested goals are returned,
/// with those the unifications left. `Err` if they cannot be equal.
pub fn instantiate_response<D: InferDelegate>(tcx: &TyCtxt, delegate: &mut D, originals: &[Ty], cr: &CanonicalResponse) -> Result<Response, NoSolution> {
    let Response::Ok(sol) = &cr.resp else {
        return Ok(Response::No);
    };
    let mut vals: Vec<Option<Ty>> = vec![None; cr.vars.len()];
    for &(i, t) in &sol.var_values {
        if let TyKind::Infer(b) = tcx.kind(t)
            && vals[b as usize].is_none()
            && delegate.var_of(originals[i as usize]).is_some()
        {
            vals[b as usize] = Some(originals[i as usize]);
        }
    }
    let vals: Vec<Ty> = vals.into_iter().enumerate().map(|(b, v)| v.unwrap_or_else(|| {
        let CanonicalVarKind::Ty(u) = cr.vars[b];
        delegate.fresh_ty(u)
    })).collect();
    let mut f = |t: Ty| match tcx.kind(t) {
        TyKind::Infer(n) => Some(vals[n as usize]),
        _ => None,
    };
    let mut nested: Vec<Goal> = sol.nested.iter().map(|&g| map_goal(tcx, g, &mut f)).collect();
    let snap = delegate.snapshot();
    for &(i, t) in &sol.var_values {
        let v = map_ty(tcx, t, &mut f);
        match delegate.unify(originals[i as usize], v) {
            Ok(gs) => nested.extend(gs),
            Err(e) => {
                delegate.rollback(snap);
                return Err(e);
            }
        }
    }
    delegate.commit(snap);
    Ok(Response::Ok(Solution { certainty: sol.certainty, var_values: Vec::new(), nested }))
}
