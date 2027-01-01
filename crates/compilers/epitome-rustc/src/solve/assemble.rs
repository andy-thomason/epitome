//! Candidate assembly for `Trait` goals (design 4.3) over the real `TyCtxt`.
//!
//! A goal `T: Tr<A..>` has, as candidates: the impls of `Tr` (`Impl`, with
//! the impl's parameters made fresh variables and its `where` clauses as
//! nested goals), the clauses of the goal's environment (`ParamEnv`), the
//! bounds a `dyn` type (`Object`) or a rigid alias or `impl Trait`
//! (`AliasBound`) brings with it, and what the compiler implements itself
//! (`Builtin`, answered in `builtin.rs`).
//!
//! Each candidate is tried in a probe (`Evaluator::candidates`), the answers
//! reduced by `prefer::reduce`, and the winner run again for real, so that
//! what it learnt of the goal's variables stays. Only candidates that are
//! not `No` are kept.
//!
//! Left out on purpose (stage 3, projections), each pinned by a test:
//! `Projection` predicates of impls and the `Item = X` bindings and
//! `Item: Bound` bounds of `where` clauses are not goals yet (they are
//! assumed to hold), and a self type that is an alias nothing is known of
//! answers `Maybe(Ambiguity)` rather than `No`.

use super::eval::{Evaluator, MAX_DEPTH};
use super::goal::{Goal, PredKind};
use super::infer_api::{InferDelegate, Universe, children};
use super::prefer::{self, Reduced};
use super::response::{Certainty, MaybeCause, Response, Solution};
use crate::resolve::DefId;
use crate::ty::collect::subst;
use crate::ty::{ParamId, Pred, TraitRef, Ty, TyCtxt, TyKind};

/// Which impls of a trait might apply to a self type (indices into
/// `TyCtxt::impls`). The checker answers from its index by the head of the
/// type; `ScanImpls` is every impl of the trait.
pub trait ImplLookup {
    fn impls_of(&self, tr: DefId, self_ty: Ty) -> Vec<usize>;
    /// The negative impls (`impl !Send for X`) of a trait that might apply to a self type: they
    /// override an auto trait's structural rule (`builtin.rs`). None by default.
    fn negative_impls_of(&self, _tr: DefId, _self_ty: Ty) -> Vec<usize> {
        Vec::new()
    }
    /// The item of impl `imp` (an index into `TyCtxt::impls`) that gives the
    /// associated type `assoc` of its trait: `None` if it leaves it out (the
    /// trait's default is taken) or the lookup cannot tell.
    fn impl_assoc(&self, _imp: usize, _assoc: DefId) -> Option<DefId> {
        None
    }
}

/// Every impl of the trait that is a real impl (not negative, not a `default impl`,
/// not for a type that is an error), found by scanning `TyCtxt::impls`.
pub struct ScanImpls<'a, 's>(pub &'a TyCtxt<'s>);

impl ImplLookup for ScanImpls<'_, '_> {
    fn impls_of(&self, tr: DefId, _self_ty: Ty) -> Vec<usize> {
        let tcx = self.0;
        tcx.impls
            .iter()
            .enumerate()
            .filter(|(_, i)| !i.negative && !i.partial && i.trait_ref.as_ref().is_some_and(|t| t.def == tr) && !tcx.has_error(i.self_ty))
            .map(|(n, _)| n)
            .collect()
    }

    fn negative_impls_of(&self, tr: DefId, _self_ty: Ty) -> Vec<usize> {
        let tcx = self.0;
        tcx.impls.iter().enumerate().filter(|(_, i)| i.negative && !i.partial && i.trait_ref.as_ref().is_some_and(|t| t.def == tr)).map(|(n, _)| n).collect()
    }
}

/// What the compiler implements itself (the list is section 4.3's, by the
/// lang item of the trait and the shape of the self type).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BuiltinKind {
    /// `Sized`, `MetaSized`, `PointeeSized`: trivial, preferred first.
    Sized,
    /// An auto trait (`Send`, `Sync`, `Unpin`, ...).
    Auto,
    /// `Copy` and `Clone` of tuples, closures, function items and pointers, `!`, pattern types.
    CopyClone,
    /// `Fn`, `FnMut`, `FnOnce` of closures, function items and pointers.
    Fn,
    /// `AsyncFn*` of the same.
    AsyncFn,
    /// `Tuple` of a tuple, `FnPtr` of a function pointer.
    Shape,
    /// `Unsize`, `CoerceUnsized`.
    Unsize,
    /// `Destruct`, `Freeze`, `DiscriminantKind`, `Pointee`, `TransmuteFrom`, `Field`.
    Marker,
    /// `Coroutine`, `Future` of an `async` block, `Iterator` of a `gen` block.
    Generated,
}

impl BuiltinKind {
    /// Whether the candidate is preferred before any other.
    pub fn trivial(self) -> bool {
        self == BuiltinKind::Sized
    }
}

/// Where a candidate comes from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CandidateSource {
    /// Impl number `n` of `TyCtxt::impls`.
    Impl(usize),
    /// Clause `idx` of the environment; `global` if it names no parameter
    /// and no variable (such a clause is given no preference).
    ParamEnv { idx: usize, global: bool },
    /// Bound `n` of a rigid alias or `impl Trait`.
    AliasBound(usize),
    /// Bound `n` of a `dyn` type (with its supertraits).
    Object(usize),
    Builtin(BuiltinKind),
}

/// A candidate and what it gives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    pub source: CandidateSource,
    pub response: Response,
}

/// A candidate before it is tried: its source, and the clause it is, if it is one.
#[derive(Clone, Debug)]
struct Assembled {
    source: CandidateSource,
    clause: Option<Pred>,
}

// ---- helpers over types and predicates ----

/// Whether `t` mentions a generic parameter (a `dyn`, a closure, ... are taken to).
pub fn has_param(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Param(_) | TyKind::Dyn(_) | TyKind::Closure(..) | TyKind::Opaque(..) | TyKind::AsyncBlock(..) | TyKind::Coroutine(..) | TyKind::GenBlock(..) | TyKind::ConstArg(_) => true,
        TyKind::FnPtr(s) => {
            let s = tcx.sig_of(s);
            has_param(tcx, s.output) || tcx.tys(s.inputs).iter().any(|&x| has_param(tcx, x))
        }
        TyKind::Array(x, c) => has_param(tcx, x) || !matches!(tcx.const_of(c), crate::ty::Const::Value(_)),
        k => children(tcx, k).into_iter().any(|c| has_param(tcx, c)),
    }
}

/// `tr` with `params` replaced by `args`.
pub fn subst_trait_ref(tcx: &TyCtxt, tr: &TraitRef, params: &[ParamId], args: &[Ty]) -> TraitRef {
    TraitRef {
        def: tr.def,
        args: tcx.list(tcx.tys(tr.args).iter().map(|&x| subst(tcx, x, params, args)).collect()),
        bindings: tr.bindings.iter().map(|&(d, t)| (d, subst(tcx, t, params, args))).collect(),
        assoc_bounds: tr.assoc_bounds.iter().map(|(d, b)| (*d, subst_trait_ref(tcx, b, params, args))).collect(),
    }
}

/// The trait arguments (without `Self`) of `tr` with the ones not written
/// filled in: by their default (`T: PartialEq` is `PartialEq<T>`), else by
/// fresh variables.
pub fn full_args<D: InferDelegate>(tcx: &TyCtxt, d: &mut D, tr: DefId, self_ty: Ty, mut args: Vec<Ty>) -> Vec<Ty> {
    let g = &tcx.generics[tr.0 as usize];
    let n = g.own.len().saturating_sub(1);
    if args.len() >= n {
        return args;
    }
    let params = tcx.all_params(tr);
    for i in args.len()..n {
        let t = match g.defaults.get(i + 1).copied().flatten() {
            Some(def) => {
                let mut all = vec![self_ty];
                all.extend(args.iter().copied());
                while all.len() < params.len() {
                    all.push(d.fresh_ty(Universe(0)));
                }
                subst(tcx, def, &params, &all)
            }
            None => d.fresh_ty(Universe(0)),
        };
        args.push(t);
    }
    args
}

/// `t: tr`, its bindings as projections, and the same for each supertrait,
/// into `out` (once each): what a bound brings with it.
pub fn elaborate(tcx: &TyCtxt, t: Ty, tr: &TraitRef, out: &mut Vec<Pred>) {
    let p = Pred::Trait(t, tr.clone());
    if out.contains(&p) || out.len() > 256 {
        return;
    }
    out.push(p);
    let mut self_args = vec![t];
    self_args.extend(tcx.tys(tr.args).iter().copied());
    for &(assoc, b) in &tr.bindings {
        out.push(Pred::Projection(t, assoc, tcx.list(self_args.clone()), b));
    }
    for (assoc, b) in &tr.assoc_bounds {
        let p = tcx.mk(TyKind::Projection(*assoc, tcx.list(self_args.clone())));
        elaborate(tcx, p, b, out);
    }
    let Some(def) = tcx.traits.get(&tr.def) else { return };
    let params = tcx.all_params(tr.def);
    let mut args = self_args;
    // (Arguments not written take their defaults.)
    let defaults = &tcx.generics[tr.def.0 as usize].defaults;
    while args.len() < params.len() {
        let Some(d) = defaults.get(args.len()).copied().flatten() else { break };
        let a = subst(tcx, d, &params[..args.len()], &args);
        args.push(a);
    }
    for sup in &def.supertraits {
        let sup = subst_trait_ref(tcx, sup, &params, &args);
        elaborate(tcx, t, &sup, out);
    }
}

/// What the body of `owner` may assume: its and its parents' predicates,
/// `Self: Trait` in a trait, and all their supertraits (the environment of a
/// goal, design 4.3).
pub fn env_clauses(tcx: &TyCtxt, owner: DefId) -> Vec<Pred> {
    let mut preds = Vec::new();
    let mut o = Some(owner);
    while let Some(d) = o {
        preds.extend(tcx.predicates[d.0 as usize].iter().cloned());
        if tcx.traits.contains_key(&d) {
            let params = tcx.all_params(d);
            if let Some((&s, rest)) = params.split_first() {
                let self_ty = tcx.mk(TyKind::Param(s));
                let args: Vec<Ty> = rest.iter().map(|&p| tcx.param_arg(p)).collect();
                preds.push(Pred::Trait(self_ty, TraitRef { def: d, args: tcx.list(args), bindings: Vec::new(), assoc_bounds: Vec::new() }));
            }
        }
        o = tcx.generics[d.0 as usize].parent;
    }
    let mut out = Vec::new();
    for p in preds {
        match p {
            Pred::Trait(t, tr) => elaborate(tcx, t, &tr, &mut out),
            p => {
                if !out.contains(&p) {
                    out.push(p)
                }
            }
        }
    }
    out
}

/// The bounds `t` brings with it when it is a `dyn` type (the second is
/// whether they are `dyn`'s), an `impl Trait`, or an associated type
/// (what its trait declares of it).
pub fn item_bounds(tcx: &TyCtxt, t: Ty) -> (Vec<Pred>, bool) {
    let mut out = Vec::new();
    match tcx.kind(t) {
        TyKind::Dyn(d) => {
            for tr in tcx.dyn_of(d).traits {
                elaborate(tcx, t, &tr, &mut out);
            }
            return (out, true);
        }
        TyKind::Opaque(o, l) => {
            let def = tcx.opaque(o);
            let params = tcx.all_params(def.owner);
            let args = tcx.tys(l);
            for tr in def.bounds {
                let tr = subst_trait_ref(tcx, &tr, &params, &args);
                elaborate(tcx, t, &tr, &mut out);
            }
        }
        TyKind::Projection(a, l) => {
            let params = tcx.all_params(a);
            let args = tcx.tys(l);
            if args.len() >= params.len() {
                for p in &tcx.predicates[a.0 as usize] {
                    if let Pred::Trait(pt, tr) = p
                        && subst(tcx, *pt, &params, &args) == t
                    {
                        let tr = subst_trait_ref(tcx, tr, &params, &args);
                        elaborate(tcx, t, &tr, &mut out);
                    }
                }
            }
        }
        _ => {}
    }
    (out, false)
}

/// The built-in way, if any, that `self_ty: tr` holds (the answer itself is
/// not given yet). `self_ty` is shallowly resolved.
pub fn builtin_kind(tcx: &TyCtxt, self_ty: Ty, tr: DefId, numeric_var: bool) -> Option<BuiltinKind> {
    let is = |name: &str| tcx.lang.get(name) == Some(&tr);
    if is("sized") || is("meta_sized") || is("pointee_sized") {
        return Some(BuiltinKind::Sized);
    }
    if tcx.traits.get(&tr).is_some_and(|d| d.is_auto) {
        return Some(BuiltinKind::Auto);
    }
    if ["unsize", "coerce_unsized"].iter().any(|n| is(n)) {
        return Some(BuiltinKind::Unsize);
    }
    if ["destruct", "freeze", "discriminant_kind", "pointee_trait", "transmute_trait", "bikeshed_guaranteed_no_drop", "field"].iter().any(|n| is(n)) {
        return Some(BuiltinKind::Marker);
    }
    let kind = tcx.kind(self_ty);
    match kind {
        TyKind::Tuple(_) if is("tuple_trait") => return Some(BuiltinKind::Shape),
        TyKind::FnPtr(_) if is("fn_ptr_trait") => return Some(BuiltinKind::Shape),
        TyKind::Coroutine(..) if is("coroutine") => return Some(BuiltinKind::Generated),
        TyKind::AsyncBlock(..) if is("future_trait") => return Some(BuiltinKind::Generated),
        TyKind::GenBlock(_, _, _, a) if is(if a { "async_iterator" } else { "iterator" }) => return Some(BuiltinKind::Generated),
        _ => {}
    }
    if matches!(kind, TyKind::Closure(..) | TyKind::FnDef(..) | TyKind::FnPtr(_)) {
        if ["fn", "fn_mut", "fn_once"].iter().any(|n| is(n)) {
            return Some(BuiltinKind::Fn);
        }
        if ["async_fn", "async_fn_mut", "async_fn_once"].iter().any(|n| is(n)) {
            return Some(BuiltinKind::AsyncFn);
        }
    }
    if matches!(kind, TyKind::Tuple(_) | TyKind::Array(..) | TyKind::Closure(..) | TyKind::FnDef(..) | TyKind::FnPtr(_) | TyKind::Never | TyKind::Pat(..)) && (is("copy") || is("clone")) {
        return Some(BuiltinKind::CopyClone);
    }
    let _ = numeric_var;
    None
}

// ---- the evaluator over the real tables ----

impl<'a, 's, D: InferDelegate> Evaluator<'a, 's, D> {
    /// The goal's types, its self type first, its trait arguments not written filled in.
    pub(super) fn goal_types(&mut self, self_ty: Ty, tr: DefId, args: crate::ty::List) -> Vec<Ty> {
        let args = full_args(self.tcx, self.delegate, tr, self_ty, self.tcx.tys(args).to_vec());
        let mut all = vec![self_ty];
        all.extend(args);
        all
    }

    /// The unbound variables among `all`, once resolved.
    pub(super) fn goal_vars(&self, all: &[Ty]) -> Vec<u32> {
        fn walk<D: InferDelegate>(tcx: &TyCtxt, d: &D, t: Ty, out: &mut Vec<u32>) {
            if let Some(v) = d.var_of(t) {
                if !out.contains(&v) {
                    out.push(v);
                }
                return;
            }
            for c in children(tcx, tcx.kind(t)) {
                walk(tcx, d, c, out);
            }
        }
        let mut out = Vec::new();
        for &t in all {
            let r = self.delegate.resolve(t);
            walk(self.tcx, &*self.delegate, r, &mut out);
        }
        out
    }

    /// What the goal's variables (`vars`) became, with `certainty`.
    pub(super) fn answer(&self, vars: &[u32], certainty: Certainty) -> Response {
        let mut var_values = Vec::new();
        for &v in vars {
            let x = self.tcx.mk(TyKind::Infer(v));
            let r = self.delegate.resolve(x);
            if r != x {
                var_values.push((v, r));
            }
        }
        Response::Ok(Solution { certainty, var_values, nested: Vec::new() })
    }

    /// The candidates of `self_ty: tr<..>`, not yet tried.
    fn assemble(&mut self, goal: Goal, self_ty: Ty, tr: DefId) -> Vec<Assembled> {
        let tcx = self.tcx;
        let mut out = Vec::new();
        for (idx, c) in self.envs.clauses(goal.env).iter().enumerate() {
            if let Pred::Trait(t, r) = c
                && r.def == tr
            {
                let global = !has_param(tcx, *t) && !tcx.tys(r.args).iter().any(|&a| has_param(tcx, a) || tcx.has_infer(a)) && !tcx.has_infer(*t);
                out.push(Assembled { source: CandidateSource::ParamEnv { idx, global }, clause: Some(c.clone()) });
            }
        }
        let (bounds, is_dyn) = item_bounds(tcx, self_ty);
        for (n, b) in bounds.into_iter().enumerate() {
            if let Pred::Trait(_, r) = &b
                && r.def == tr
            {
                let source = if is_dyn { CandidateSource::Object(n) } else { CandidateSource::AliasBound(n) };
                out.push(Assembled { source, clause: Some(b) });
            }
        }
        if let Some(l) = self.lookup {
            for i in l.impls_of(tr, self_ty) {
                out.push(Assembled { source: CandidateSource::Impl(i), clause: None });
            }
        }
        let numeric = self.delegate.numeric_var(self_ty);
        if let Some(b) = builtin_kind(tcx, self_ty, tr, numeric) {
            out.push(Assembled { source: CandidateSource::Builtin(b), clause: None });
        }
        out
    }

    /// Tries the candidate `a`: what it gives, its unifications kept if `commit`
    /// and the answer is not `No` (else undone). `None`: it does not fit.
    fn run_candidate(&mut self, goal: Goal, all: &[Ty], tr: DefId, a: &Assembled, vars: &[u32], depth: u32, commit: bool) -> Option<Response> {
        let s = self.delegate.snapshot();
        let saved = std::mem::replace(&mut self.alias_doubt, false);
        let saved_pending = std::mem::take(&mut self.pending);
        let saved_env = std::mem::replace(&mut self.cur_env, goal.env);
        let out = match (a.source, a.clause.as_ref()) {
            (CandidateSource::Impl(i), _) => self.run_impl(goal, all, tr, i, vars, depth),
            (CandidateSource::Builtin(b), _) => self.run_builtin(goal, all, tr, b, vars, depth),
            (_, Some(c)) => self.run_clause(all, tr, c, vars, depth),
            (_, None) => None,
        };
        self.pending = saved_pending;
        self.cur_env = saved_env;
        // An alias that may yet be normalized (stage 3) made a difference: not a sure answer.
        let doubt = std::mem::replace(&mut self.alias_doubt, saved);
        let out = match out {
            Some(Response::Ok(sol)) if doubt && sol.certainty == Certainty::Yes => Some(Response::Ok(Solution { certainty: Certainty::Maybe(MaybeCause::Ambiguity), ..sol })),
            o => o,
        };
        match &out {
            Some(r) if commit && !r.is_no() => self.delegate.commit(s),
            _ => self.delegate.rollback(s),
        }
        out
    }

    /// Unifies a part of a header: `None` if it cannot be. A failure with an alias in either side
    /// is no failure yet (it may be normalized to what fits): the candidate goes on, in doubt.
    pub(super) fn unify_part(&mut self, a: Ty, b: Ty) -> Option<()> {
        if self.lazy_aliases {
            // An alias against another type is a goal (`AliasRelate`), proved with the candidate's others.
            let goals = self.delegate.unify(a, b).ok()?;
            let env = self.cur_env;
            self.pending.extend(goals.into_iter().map(|g| Goal::new(env, g.pred)));
            return Some(());
        }
        fn has_alias(tcx: &TyCtxt, t: Ty) -> bool {
            match tcx.kind(t) {
                TyKind::Projection(..) => true,
                k => children(tcx, k).into_iter().any(|c| has_alias(tcx, c)),
            }
        }
        if self.delegate.unify_raw(a, b).is_ok() {
            return Some(());
        }
        let (ra, rb) = (self.delegate.resolve(a), self.delegate.resolve(b));
        if has_alias(self.tcx, ra) || has_alias(self.tcx, rb) {
            self.alias_doubt = true;
            return Some(());
        }
        None
    }

    /// A clause of the environment or an item bound: its self type and arguments unify with the goal's.
    pub(super) fn run_clause(&mut self, all: &[Ty], tr: DefId, clause: &Pred, vars: &[u32], depth: u32) -> Option<Response> {
        let Pred::Trait(t, r) = clause else { return None };
        if r.def != tr {
            return None;
        }
        let args = full_args(self.tcx, self.delegate, tr, *t, self.tcx.tys(r.args).to_vec());
        if 1 + args.len() != all.len() {
            return None;
        }
        self.unify_part(all[0], *t)?;
        for (&x, &y) in all[1..].iter().zip(&args) {
            self.unify_part(x, y)?;
        }
        let pending = std::mem::take(&mut self.pending);
        let c = self.prove_all(pending, depth + 1)?;
        Some(self.answer(vars, c))
    }

    /// Impl `i`: its parameters fresh variables, its header unified with the
    /// goal, its `where` clauses as goals to prove.
    fn run_impl(&mut self, goal: Goal, all: &[Ty], tr: DefId, i: usize, vars: &[u32], depth: u32) -> Option<Response> {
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
        // (The impl's variables go to the goal's types, not the reverse.)
        self.unify_part(st, all[0])?;
        for (&x, &y) in iargs.iter().zip(&all[1..]) {
            self.unify_part(x, y)?;
        }
        let mut nested = self.impl_nested(goal.env, i, &params, &fresh);
        nested.extend(std::mem::take(&mut self.pending));
        let c = self.prove_all(nested, depth + 1)?;
        Some(self.answer(vars, c))
    }

    /// Proves each goal (again, while some are still ambiguous and the
    /// others have made progress): `None` if one cannot hold, else how sure.
    pub(super) fn prove_all(&mut self, mut goals: Vec<Goal>, depth: u32) -> Option<Certainty> {
        let mut last;
        loop {
            let before = goals.len();
            let mut left = Vec::new();
            let mut cert = Certainty::Yes;
            for g in goals {
                match self.eval(g, depth) {
                    Response::No => return None,
                    Response::Ok(s) if s.certainty == Certainty::Yes => {}
                    Response::Ok(s) => {
                        cert = cert.and(s.certainty);
                        left.push(g);
                    }
                }
            }
            last = cert;
            if left.is_empty() || left.len() == before || cert == Certainty::Maybe(MaybeCause::Overflow) {
                break;
            }
            goals = left;
        }
        Some(last)
    }

    /// Every candidate of `goal` and what it gives (a probe each, nothing
    /// kept). Those that do not fit are `No`.
    pub fn candidates(&mut self, goal: Goal) -> Vec<Candidate> {
        let PredKind::Trait { self_ty, tr, args } = goal.pred else { return Vec::new() };
        let self_ty = self.delegate.shallow(self_ty);
        let all = self.goal_types(self_ty, tr, args);
        let vars = self.goal_vars(&all);
        let mut out = Vec::new();
        for a in self.assemble(goal, self_ty, tr) {
            let response = self.run_candidate(goal, &all, tr, &a, &vars, 0, false).unwrap_or(Response::No);
            out.push(Candidate { source: a.source, response });
        }
        out
    }

    /// `goal` over the real tables: assemble, try, prefer, and keep what the
    /// winner says of the goal's variables.
    pub(super) fn eval_real(&mut self, goal: Goal, depth: u32) -> Response {
        if depth > MAX_DEPTH || self.fuel == 0 {
            return Response::maybe(MaybeCause::Overflow);
        }
        self.fuel -= 1;
        let (self_ty, tr, args) = match goal.pred {
            PredKind::Trait { self_ty, tr, args } => (self_ty, tr, args),
            PredKind::NormalizesTo { alias, term } => return self.eval_normalizes_to(goal, alias, term, depth),
            PredKind::Projection { alias, term } => {
                let a = self.tcx.mk(TyKind::Projection(alias.item, alias.args));
                return self.eval_alias_relate(goal.env, a, term, depth);
            }
            PredKind::AliasRelate { a, b, .. } => return self.eval_alias_relate(goal.env, a, b, depth),
            _ => return Response::maybe(MaybeCause::Ambiguity),
        };
        let mut self_ty = self.delegate.shallow(self_ty);
        // An alias as the self type is normalized first (one step; a rigid one stays).
        let mut unnormalized = false;
        if let TyKind::Projection(item, aargs) = self.tcx.kind(self_ty) {
            if self.lazy_aliases {
                let v = self.delegate.fresh_ty(Universe(0));
                match self.normalize_step(goal.env, super::goal::AliasTy { item, args: aargs }, v, depth + 1) {
                    super::normalize::Norm::To => {
                        let n = self.delegate.shallow(v);
                        return self.eval_real(Goal::new(goal.env, PredKind::Trait { self_ty: n, tr, args }), depth + 1);
                    }
                    super::normalize::Norm::Rigid => {}
                    super::normalize::Norm::Maybe(_) => unnormalized = true,
                    super::normalize::Norm::No => return Response::No,
                }
            } else {
                unnormalized = true;
            }
        }
        self_ty = self.delegate.shallow(self_ty);
        let all = self.goal_types(self_ty, tr, args);
        // A goal whose self type is still unknown floundered (a number is known to be one).
        if self.delegate.var_of(self_ty).is_some() && !self.delegate.numeric_var(self_ty) {
            return self.var_bound_answer(&all, tr);
        }
        if self.tcx.kind(self_ty) == TyKind::Error {
            return Response::maybe(MaybeCause::Ambiguity);
        }
        let vars = self.goal_vars(&all);
        let sources = self.assemble(goal, self_ty, tr);
        // An alias nothing is known of may still be normalized: no answer (`unnormalized`).
        if sources.is_empty() {
            self.picked = None;
            return if unnormalized { Response::maybe(MaybeCause::Ambiguity) } else { Response::No };
        }
        // One candidate: tried once, for real.
        if let [a] = &sources[..] {
            let r = self.run_candidate(goal, &all, tr, a, &vars, depth, true);
            return match r {
                Some(r) if !r.is_no() => {
                    self.note_pick(depth, a.source);
                    r
                }
                _ if unnormalized => Response::maybe(MaybeCause::Ambiguity),
                _ => {
                    self.picked = None;
                    Response::No
                }
            };
        }
        let mut tried: Vec<(Assembled, Response)> = Vec::new();
        for a in sources {
            if let Some(r) = self.run_candidate(goal, &all, tr, &a, &vars, depth, false)
                && !r.is_no()
            {
                tried.push((a, r));
            }
        }
        let cands: Vec<Candidate> = tried.iter().map(|(a, r)| Candidate { source: a.source, response: r.clone() }).collect();
        match prefer::reduce(&cands) {
            Reduced::Empty if unnormalized => Response::maybe(MaybeCause::Ambiguity),
            Reduced::Empty => {
                self.picked = None;
                Response::No
            }
            Reduced::Merged(r) => {
                self.picked = None;
                r
            }
            Reduced::Pick(i) => {
                let (a, r) = &tried[i];
                // Again for real, for what unifying said.
                let out = self.run_candidate(goal, &all, tr, a, &vars, depth, true).unwrap_or_else(|| r.clone());
                // (After: the nested goals it ran reset it.)
                self.note_pick(depth, a.source);
                out
            }
        }
    }

    fn note_pick(&mut self, depth: u32, s: CandidateSource) {
        if depth == 0 {
            self.picked = Some(s);
        }
    }
}
