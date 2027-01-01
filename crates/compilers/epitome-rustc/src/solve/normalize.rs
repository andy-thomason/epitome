//! Projection goals (design 4.6, stage 3): `NormalizesTo`, `Projection`
//! and `AliasRelate`, the guide's "lazy normalization".
//!
//! Types may hold aliases (`<T as Tr>::A`, `TyKind::Projection`) anywhere.
//! They are not normalized by a pass over the type but by a goal:
//!
//! * the unifier (`InferDelegate::unify`, through `relate_aliases`) never
//!   fails on an alias against another type: it leaves an `AliasRelate`
//!   goal, which the candidate being tried proves with its other goals;
//! * `AliasRelate(a, b)` normalizes the alias side one step
//!   (`normalize_step`, a `NormalizesTo` with a fresh variable as its term)
//!   and relates the result to the other side again; an alias that cannot be
//!   normalized further is **rigid** and is equated structurally;
//! * `NormalizesTo { alias, term }` is one step: its candidates are the
//!   environment's `Projection` clauses (`ParamEnv`), the bounds of a rigid
//!   alias, an opaque type or a `dyn` type (`AliasBound`, `Object`), the
//!   impls of the trait (the impl's associated type instantiated with its
//!   fresh parameters, its `where` clauses as nested goals; the trait's
//!   default if the impl leaves it out), and what the compiler implements
//!   (`Builtin`: a stub answering `Maybe(Ambiguity)`, the closure `Output`,
//!   `Pointee::Metadata` and `DiscriminantKind` are not done yet). They are
//!   reduced by `prefer::reduce` as for trait goals; a `where` bound that
//!   proves the trait goal shadows the impls: with no clause that names the
//!   associated type, the alias stays rigid.
//! * a `Projection` goal is an `AliasRelate` of the alias and the term.
//!
//! There is no subtyping in `ty/`: `Sub` and `Super` are taken as `Equate`.

use super::assemble::{BuiltinKind, Candidate, CandidateSource, full_args, has_param, item_bounds};
use super::eval::{Evaluator, MAX_DEPTH};
use super::goal::{AliasTy, Dir, EnvId, Goal, PredKind};
use super::infer_api::{InferDelegate, NoSolution, Universe, children, with_children, zip_children};
use super::prefer::{self, Reduced};
use super::response::{Certainty, MaybeCause, Response};
use crate::resolve::DefId;
use crate::ty::collect::subst;
use crate::ty::{ParamId, Pred, Ty, TyCtxt, TyKind};

/// The environment of a goal a delegate's `unify` leaves: the caller fills in its own.
pub const NO_ENV: EnvId = EnvId(u32::MAX);

/// Whether `t` mentions an alias anywhere.
pub fn has_alias(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Projection(..) => true,
        k => children(tcx, k).into_iter().any(|c| has_alias(tcx, c)),
    }
}

/// The trait an associated type belongs to (`None` for one that does not).
pub fn trait_of(tcx: &TyCtxt, item: DefId) -> Option<DefId> {
    let p = tcx.generics.get(item.0 as usize)?.parent?;
    tcx.traits.contains_key(&p).then_some(p)
}

/// Unifies `a` and `b` where an alias is not an obstacle: each alias (not a
/// variable's whole value) is replaced by a fresh variable, the types unified
/// as they are (so what only the delegate knows, constants and signatures, is
/// its), and each replaced alias is left as an `AliasRelate(alias, variable)`
/// goal (environment `NO_ENV`). Changes nothing on failure. Types without
/// aliases are unified as they are.
pub fn relate_aliases<D: InferDelegate + ?Sized>(tcx: &TyCtxt, d: &mut D, a: Ty, b: Ty) -> Result<Vec<Goal>, NoSolution> {
    let (ra, rb) = (d.resolve(a), d.resolve(b));
    if ra == rb {
        return Ok(Vec::new());
    }
    if !has_alias(tcx, ra) && !has_alias(tcx, rb) {
        return d.unify_raw(a, b).map(|_| Vec::new());
    }
    // A variable takes whatever it is given, an alias too (it is normalized where it is looked at).
    // (A number variable takes no alias: that may become anything.)
    let plain_var = |d: &D, t: Ty| d.var_of(t).is_some() && !d.numeric_var(t);
    if plain_var(d, ra) || plain_var(d, rb) {
        return d.unify_raw(a, b).map(|_| Vec::new());
    }
    let s = d.snapshot();
    let mut replaced = Vec::new();
    let mut raw = Vec::new();
    descend(tcx, d, ra, rb, &mut raw, &mut replaced);
    if raw.into_iter().all(|(x, y)| d.unify_raw(x, y).is_ok()) {
        d.commit(s);
        Ok(replaced.into_iter().map(|(alias, v)| Goal::new(NO_ENV, PredKind::AliasRelate { a: alias, b: v, dir: Dir::Equate })).collect())
    } else {
        d.rollback(s);
        Err(NoSolution)
    }
}

/// The pairs to unify as they are (`raw`) once the common structure and the
/// identical parts are set aside; where the heads differ or one is an alias,
/// the aliases are replaced.
fn descend<D: InferDelegate + ?Sized>(tcx: &TyCtxt, d: &mut D, a: Ty, b: Ty, raw: &mut Vec<(Ty, Ty)>, replaced: &mut Vec<(Ty, Ty)>) {
    if a == b {
        return;
    }
    if !has_alias(tcx, a) && !has_alias(tcx, b) {
        raw.push((a, b));
        return;
    }
    let top = |t: Ty| matches!(tcx.kind(t), TyKind::Projection(..));
    if !top(a)
        && !top(b)
        && let Some(pairs) = zip_children(tcx, a, b)
    {
        for (x, y) in pairs {
            descend(tcx, d, x, y, raw, replaced);
        }
        return;
    }
    raw.push((replace_aliases(tcx, d, a, replaced), replace_aliases(tcx, d, b, replaced)));
}

/// `t` with each outermost alias replaced by a fresh variable (pushed to `out` with it).
fn replace_aliases<D: InferDelegate + ?Sized>(tcx: &TyCtxt, d: &mut D, t: Ty, out: &mut Vec<(Ty, Ty)>) -> Ty {
    let k = tcx.kind(t);
    if matches!(k, TyKind::Projection(..)) {
        let v = d.fresh_ty(Universe(0));
        out.push((t, v));
        return v;
    }
    let cs = children(tcx, k);
    if cs.is_empty() {
        return t;
    }
    let ns: Vec<Ty> = cs.iter().map(|&c| replace_aliases(tcx, d, c, out)).collect();
    if ns == cs { t } else { tcx.mk(with_children(tcx, k, &ns)) }
}

/// What one step of normalizing an alias came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Norm {
    /// It normalized: the term given was unified with what it became.
    To,
    /// Nothing normalizes it, and it is well-formed as it is: a rigid alias.
    Rigid,
    /// Not known yet.
    Maybe(MaybeCause),
    /// It cannot be normalized and is not rigid: the projection does not hold.
    No,
}

/// `(source, clause)`: a normalization candidate before it is tried.
type NAsm = (CandidateSource, Option<Pred>);

/// Which of the compiler's own projections `item` is, for a self type of this shape
/// (the answer is not given yet).
fn norm_builtin(tcx: &TyCtxt, self_ty: Ty, item: DefId, tr: DefId) -> Option<BuiltinKind> {
    let is = |n: &str| tcx.lang.get(n) == Some(&item);
    let tis = |n: &str| tcx.lang.get(n) == Some(&tr);
    let kind = tcx.kind(self_ty);
    if is("metadata_type") || is("discriminant_type") {
        return Some(BuiltinKind::Marker);
    }
    if matches!(kind, TyKind::Closure(..) | TyKind::FnDef(..) | TyKind::FnPtr(_)) {
        if is("fn_once_output") {
            return Some(BuiltinKind::Fn);
        }
        if ["async_fn_once_output", "call_once_future", "call_ref_future"].iter().any(|n| is(n)) {
            return Some(BuiltinKind::AsyncFn);
        }
    }
    match kind {
        TyKind::AsyncBlock(..) if is("future_output") => return Some(BuiltinKind::Generated),
        TyKind::Coroutine(..) if is("coroutine_yield") || is("coroutine_return") => return Some(BuiltinKind::Generated),
        TyKind::GenBlock(_, _, _, a) if tis(if a { "async_iterator" } else { "iterator" }) => return Some(BuiltinKind::Generated),
        _ => {}
    }
    None
}

impl<'a, 's, D: InferDelegate> Evaluator<'a, 's, D> {
    /// The goals an impl's `where` clauses are, its parameters replaced by `fresh`: its
    /// trait bounds, and its projection bounds (`where I: Iterator<Item = u8>`) unless the
    /// stage-2 rule is on (`lazy_aliases` off: they are assumed to hold).
    pub(super) fn impl_nested(&mut self, env: EnvId, i: usize, params: &[ParamId], fresh: &[Ty]) -> Vec<Goal> {
        let tcx = self.tcx;
        let imp = &tcx.impls[i];
        let mut nested = Vec::new();
        for p in &tcx.predicates[imp.def.0 as usize] {
            match p {
                Pred::Trait(pt, ptr) => {
                    if ["sized", "meta_sized", "pointee_sized"].iter().any(|n| tcx.lang.get(n) == Some(&ptr.def)) {
                        continue;
                    }
                    let pt = subst(tcx, *pt, params, fresh);
                    let pa: Vec<Ty> = tcx.tys(ptr.args).iter().map(|&x| subst(tcx, x, params, fresh)).collect();
                    let pa = full_args(tcx, self.delegate, ptr.def, pt, pa);
                    nested.push(Goal::trait_goal(env, pt, ptr.def, tcx.list(pa)));
                }
                Pred::Projection(_, assoc, l, ty) => {
                    if !self.lazy_aliases {
                        continue;
                    }
                    // (An associated constant's binding is a tuple led by a constant: not a type.)
                    if matches!(tcx.kind(*ty), TyKind::Tuple(ll) if tcx.tys(ll).first().is_some_and(|&v| matches!(tcx.kind(v), TyKind::ConstArg(_)))) {
                        continue;
                    }
                    let args: Vec<Ty> = tcx.tys(*l).iter().map(|&x| subst(tcx, x, params, fresh)).collect();
                    let term = subst(tcx, *ty, params, fresh);
                    nested.push(Goal::new(env, PredKind::Projection { alias: AliasTy { item: *assoc, args: tcx.list(args) }, term }));
                }
            }
        }
        nested
    }

    /// `alias == term` after one step of normalizing: the goal `NormalizesTo { alias, term }`.
    /// A rigid alias normalizes to itself.
    pub(super) fn eval_normalizes_to(&mut self, goal: Goal, alias: AliasTy, term: Ty, depth: u32) -> Response {
        let mut all: Vec<Ty> = self.tcx.tys(alias.args).to_vec();
        all.push(term);
        let vars = self.goal_vars(&all);
        match self.normalize_step(goal.env, alias, term, depth) {
            Norm::To => self.answer(&vars, Certainty::Yes),
            Norm::Rigid => {
                let rigid = self.tcx.mk(TyKind::Projection(alias.item, alias.args));
                match self.delegate.unify_raw(term, rigid) {
                    Ok(()) => self.answer(&vars, Certainty::Yes),
                    Err(_) => Response::No,
                }
            }
            Norm::Maybe(c) => Response::maybe(c),
            Norm::No => Response::No,
        }
    }

    /// `a == b` where either may be (or hold) an alias: the alias side is
    /// normalized one step and the result related to the other side again.
    pub(super) fn eval_alias_relate(&mut self, env: EnvId, a: Ty, b: Ty, depth: u32) -> Response {
        if depth > MAX_DEPTH || self.fuel == 0 {
            return Response::maybe(MaybeCause::Overflow);
        }
        self.fuel -= 1;
        let (a, b) = (self.delegate.shallow(a), self.delegate.shallow(b));
        if a == b {
            return Response::yes();
        }
        let vars = self.goal_vars(&[a, b]);
        let is_alias = |t: Ty| matches!(self.tcx.kind(t), TyKind::Projection(..));
        match (is_alias(a), is_alias(b)) {
            (false, false) => match self.delegate.unify(a, b) {
                Err(_) => Response::No,
                Ok(goals) => {
                    let goals: Vec<Goal> = goals.into_iter().map(|g| Goal::new(env, g.pred)).collect();
                    match self.prove_all(goals, depth + 1) {
                        None => Response::No,
                        Some(c) => self.answer(&vars, c),
                    }
                }
            },
            (true, _) => self.alias_relate_side(env, a, b, depth),
            (false, true) => self.alias_relate_side(env, b, a, depth),
        }
    }

    /// `alias == other`, `alias` being an alias.
    fn alias_relate_side(&mut self, env: EnvId, alias: Ty, other: Ty, depth: u32) -> Response {
        let tcx = self.tcx;
        let TyKind::Projection(item, args) = tcx.kind(alias) else { return Response::No };
        let vars = self.goal_vars(&[alias, other]);
        let v = self.delegate.fresh_ty(Universe(0));
        match self.normalize_step(env, AliasTy { item, args }, v, depth + 1) {
            Norm::To => {
                let n = self.delegate.shallow(v);
                self.eval_alias_relate(env, n, other, depth + 1)
            }
            Norm::Rigid => {
                let TyKind::Projection(item2, args2) = tcx.kind(other) else {
                    // Rigid against a type that is no alias: only a variable can take it.
                    return match self.delegate.unify_raw(alias, other) {
                        Ok(()) => self.answer(&vars, Certainty::Yes),
                        Err(_) => Response::No,
                    };
                };
                let v2 = self.delegate.fresh_ty(Universe(0));
                match self.normalize_step(env, AliasTy { item: item2, args: args2 }, v2, depth + 1) {
                    Norm::To => {
                        let n = self.delegate.shallow(v2);
                        self.eval_alias_relate(env, alias, n, depth + 1)
                    }
                    Norm::Rigid => {
                        // Two rigid aliases are equal if they are the same alias.
                        if item != item2 {
                            return Response::No;
                        }
                        let (x, y) = (tcx.tys(args).to_vec(), tcx.tys(args2).to_vec());
                        if x.len() != y.len() {
                            return Response::No;
                        }
                        let mut goals = Vec::new();
                        for (&p, &q) in x.iter().zip(&y) {
                            match self.delegate.unify(p, q) {
                                Ok(g) => goals.extend(g.into_iter().map(|g| Goal::new(env, g.pred))),
                                Err(_) => return Response::No,
                            }
                        }
                        match self.prove_all(goals, depth + 1) {
                            None => Response::No,
                            Some(c) => self.answer(&vars, c),
                        }
                    }
                    Norm::Maybe(c) => Response::maybe(c),
                    Norm::No => Response::No,
                }
            }
            Norm::Maybe(c) => Response::maybe(c),
            Norm::No => Response::No,
        }
    }

    /// One step of normalizing `alias`, its result unified with `term`.
    pub(super) fn normalize_step(&mut self, env: EnvId, alias: AliasTy, term: Ty, depth: u32) -> Norm {
        if depth > MAX_DEPTH || self.fuel == 0 {
            return Norm::Maybe(MaybeCause::Overflow);
        }
        self.fuel -= 1;
        let tcx = self.tcx;
        let mut args: Vec<Ty> = tcx.tys(alias.args).to_vec();
        let Some(tr) = trait_of(tcx, alias.item) else { return Norm::Maybe(MaybeCause::Ambiguity) };
        if args.is_empty() {
            return Norm::Maybe(MaybeCause::Ambiguity);
        }
        // The self type is normalized first (`<<T as A>::B as C>::D`): what it becomes replaces it.
        let mut self_ty = self.delegate.shallow(args[0]);
        // (An alias it becomes is normalized in turn, until a rigid one or no alias is left.)
        let mut steps = 0;
        while let TyKind::Projection(i2, a2) = tcx.kind(self_ty) {
            steps += 1;
            if steps > MAX_DEPTH {
                return Norm::Maybe(MaybeCause::Overflow);
            }
            let v = self.delegate.fresh_ty(Universe(0));
            match self.normalize_step(env, AliasTy { item: i2, args: a2 }, v, depth + 1) {
                Norm::To => {
                    self_ty = self.delegate.shallow(v);
                    args[0] = self_ty;
                }
                Norm::Rigid => break,
                r => return r,
            }
        }
        if self.delegate.var_of(self_ty).is_some() || tcx.kind(self_ty) == TyKind::Error {
            return Norm::Maybe(MaybeCause::Ambiguity);
        }
        let ntr = tcx.all_params(tr).len().max(1).min(args.len());
        let trait_args = full_args(tcx, self.delegate, tr, self_ty, args[1..ntr].to_vec());
        let own: Vec<Ty> = args[ntr..].to_vec();
        let mut all = vec![self_ty];
        all.extend(trait_args);
        let mut every = all.clone();
        every.push(term);
        every.extend(own.iter().copied());
        let vars = self.goal_vars(&every);

        let sources = self.assemble_norm(env, alias.item, tr, self_ty);
        let mut tried: Vec<(NAsm, Response)> = Vec::new();
        for a in sources {
            if let Some(r) = self.run_norm_candidate(env, &a, alias.item, tr, &all, &own, term, &vars, depth, false)
                && !r.is_no()
            {
                tried.push((a, r));
            }
        }
        // A bound of the environment (or of the alias) that proves the trait goal shadows the impls:
        // where none of them names the associated type, the alias is rigid.
        let named = tried.iter().any(|(a, _)| !matches!(a.0, CandidateSource::Impl(_) | CandidateSource::Builtin(_)));
        if !named && self.trait_in_scope(env, self_ty, tr, &all) {
            return Norm::Rigid;
        }
        let cands: Vec<Candidate> = tried.iter().map(|(a, r)| Candidate { source: a.0, response: r.clone() }).collect();
        match prefer::reduce(&cands) {
            Reduced::Empty => {
                let r = self.delegate.resolve(self_ty);
                if has_param(tcx, r) || has_alias(tcx, r) {
                    Norm::Rigid
                } else {
                    Norm::No
                }
            }
            Reduced::Merged(r) => Norm::Maybe(match r.certainty() {
                Some(Certainty::Maybe(c)) => c,
                _ => MaybeCause::Ambiguity,
            }),
            Reduced::Pick(i) => {
                let (a, r) = &tried[i];
                let again = self.run_norm_candidate(env, a, alias.item, tr, &all, &own, term, &vars, depth, true).unwrap_or_else(|| r.clone());
                match again.certainty() {
                    Some(Certainty::Yes) => Norm::To,
                    Some(Certainty::Maybe(c)) => Norm::Maybe(c),
                    None => Norm::No,
                }
            }
        }
    }

    /// Whether the environment (or the bounds of `self_ty`) has a bound proving `self_ty: tr<..>`.
    fn trait_in_scope(&mut self, env: EnvId, self_ty: Ty, tr: DefId, all: &[Ty]) -> bool {
        let tcx = self.tcx;
        let mut clauses: Vec<Pred> = Vec::new();
        for c in self.envs.clauses(env) {
            if let Pred::Trait(t, r) = c
                && r.def == tr
            {
                let global = !has_param(tcx, *t) && !tcx.tys(r.args).iter().any(|&a| has_param(tcx, a)) && !tcx.has_infer(*t);
                if !global {
                    clauses.push(c.clone());
                }
            }
        }
        for b in item_bounds(tcx, self_ty).0 {
            if matches!(&b, Pred::Trait(_, r) if r.def == tr) {
                clauses.push(b);
            }
        }
        for c in clauses {
            let Pred::Trait(t, r) = &c else { continue };
            let s = self.delegate.snapshot();
            let saved = std::mem::take(&mut self.pending);
            let args = full_args(tcx, self.delegate, tr, *t, tcx.tys(r.args).to_vec());
            let mut ok = 1 + args.len() == all.len() && self.unify_part(all[0], *t).is_some();
            for (&x, &y) in all[1..].iter().zip(&args) {
                ok = ok && self.unify_part(x, y).is_some();
            }
            self.pending = saved;
            self.delegate.rollback(s);
            if ok {
                return true;
            }
        }
        false
    }

    /// The candidates of the normalization of associated type `item` of `self_ty`, not yet tried.
    fn assemble_norm(&mut self, env: EnvId, item: DefId, tr: DefId, self_ty: Ty) -> Vec<NAsm> {
        let tcx = self.tcx;
        let mut out: Vec<NAsm> = Vec::new();
        for (idx, c) in self.envs.clauses(env).iter().enumerate() {
            if let Pred::Projection(pt, a, l, _) = c
                && *a == item
            {
                let global = !has_param(tcx, *pt) && !tcx.has_infer(*pt) && !tcx.tys(*l).iter().any(|&x| has_param(tcx, x) || tcx.has_infer(x));
                out.push((CandidateSource::ParamEnv { idx, global }, Some(c.clone())));
            }
        }
        let (bounds, is_dyn) = item_bounds(tcx, self_ty);
        for (n, b) in bounds.into_iter().enumerate() {
            if matches!(&b, Pred::Projection(_, a, _, _) if *a == item) {
                out.push((if is_dyn { CandidateSource::Object(n) } else { CandidateSource::AliasBound(n) }, Some(b)));
            }
        }
        if let Some(l) = self.lookup {
            for i in l.impls_of(tr, self_ty) {
                out.push((CandidateSource::Impl(i), None));
            }
        }
        if let Some(b) = norm_builtin(tcx, self_ty, item, tr) {
            out.push((CandidateSource::Builtin(b), None));
        }
        out
    }

    /// Tries one candidate: what it gives, its unifications kept if `commit` and the answer is not `No`.
    #[allow(clippy::too_many_arguments)]
    fn run_norm_candidate(&mut self, env: EnvId, a: &NAsm, item: DefId, tr: DefId, all: &[Ty], own: &[Ty], term: Ty, vars: &[u32], depth: u32, commit: bool) -> Option<Response> {
        let s = self.delegate.snapshot();
        let saved_pending = std::mem::take(&mut self.pending);
        let saved_env = std::mem::replace(&mut self.cur_env, env);
        let out = match (a.0, a.1.as_ref()) {
            (CandidateSource::Impl(i), _) => self.norm_impl(env, i, item, tr, all, own, term, vars, depth),
            (CandidateSource::Builtin(_), _) => Some(Response::maybe(MaybeCause::Ambiguity)),
            (_, Some(c)) => self.norm_clause(c, item, tr, all, own, term, vars, depth),
            (_, None) => None,
        };
        self.pending = saved_pending;
        self.cur_env = saved_env;
        match &out {
            Some(r) if commit && !r.is_no() => self.delegate.commit(s),
            _ => self.delegate.rollback(s),
        }
        out
    }

    /// A clause `<pt as Tr<..>>::item == ty` (of the environment, or a bound of an alias, an opaque or a `dyn` type).
    #[allow(clippy::too_many_arguments)]
    fn norm_clause(&mut self, clause: &Pred, item: DefId, tr: DefId, all: &[Ty], own: &[Ty], term: Ty, vars: &[u32], depth: u32) -> Option<Response> {
        let tcx = self.tcx;
        let Pred::Projection(pt, ca, l, ty) = clause else { return None };
        if *ca != item {
            return None;
        }
        let lt = tcx.tys(*l).to_vec();
        let ntr = tcx.all_params(tr).len().max(1).min(lt.len().max(1));
        let cargs = full_args(tcx, self.delegate, tr, *pt, lt.get(1..ntr).unwrap_or(&[]).to_vec());
        if 1 + cargs.len() != all.len() {
            return None;
        }
        self.unify_part(all[0], *pt)?;
        for (&x, &y) in all[1..].iter().zip(&cargs) {
            self.unify_part(x, y)?;
        }
        let cown = lt.get(ntr..).unwrap_or(&[]);
        if !cown.is_empty() && cown.len() == own.len() {
            for (&x, &y) in own.iter().zip(cown) {
                self.unify_part(x, y)?;
            }
        }
        self.unify_part(term, *ty)?;
        let pending = std::mem::take(&mut self.pending);
        let c = self.prove_all(pending, depth + 1)?;
        Some(self.answer(vars, c))
    }

    /// Impl `i`: its header unified with the alias's trait reference, its `where` clauses as goals, its
    /// associated type (else the trait's default) unified with the term.
    #[allow(clippy::too_many_arguments)]
    fn norm_impl(&mut self, env: EnvId, i: usize, item: DefId, tr: DefId, all: &[Ty], own: &[Ty], term: Ty, vars: &[u32], depth: u32) -> Option<Response> {
        let tcx = self.tcx;
        let imp = &tcx.impls[i];
        let itr = imp.trait_ref.as_ref()?;
        if itr.def != tr {
            return None;
        }
        let params = tcx.all_params(imp.def);
        let fresh: Vec<Ty> = params.iter().map(|_| self.delegate.fresh_ty(Universe(0))).collect();
        let st = subst(tcx, imp.self_ty, &params, &fresh);
        let iargs: Vec<Ty> = tcx.tys(itr.args).iter().map(|&x| subst(tcx, x, &params, &fresh)).collect();
        let iargs = full_args(tcx, self.delegate, tr, st, iargs);
        if 1 + iargs.len() != all.len() {
            return None;
        }
        self.unify_part(st, all[0])?;
        for (&x, &y) in iargs.iter().zip(&all[1..]) {
            self.unify_part(x, y)?;
        }
        let mut nested = self.impl_nested(env, i, &params, &fresh);
        // What the impl says the type is: its own item, else the trait's default.
        let lookup = self.lookup;
        let value = match lookup.and_then(|l| l.impl_assoc(i, item)) {
            Some(it) => {
                let Some(t) = tcx.type_of(it) else { return Some(Response::maybe(MaybeCause::Ambiguity)) };
                let ip = tcx.all_params(it);
                let mut a = fresh.clone();
                a.extend_from_slice(own);
                while a.len() < ip.len() {
                    a.push(self.delegate.fresh_ty(Universe(0)));
                }
                subst(tcx, t, &ip, &a)
            }
            None => {
                let d = tcx.type_of(item).filter(|&d| !tcx.has_error(d) && !matches!(tcx.kind(d), TyKind::Projection(a, _) if a == item));
                let Some(d) = d else { return Some(Response::maybe(MaybeCause::Ambiguity)) };
                let ip = tcx.all_params(item);
                let mut a = all.to_vec();
                a.extend_from_slice(own);
                if a.len() != ip.len() {
                    return Some(Response::maybe(MaybeCause::Ambiguity));
                }
                subst(tcx, d, &ip, &a)
            }
        };
        self.unify_part(term, value)?;
        nested.extend(std::mem::take(&mut self.pending));
        let c = self.prove_all(nested, depth + 1)?;
        Some(self.answer(vars, c))
    }
}
