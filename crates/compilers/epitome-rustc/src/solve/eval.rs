//! The one real evaluator so far: `Trait` goals with `ParamEnv` and `Impl`
//! candidates only, over a toy environment of impls given by the test.
//! (Not used by the checker yet.)
//!
//! It shows the shape the full solver has (assemble candidates in a probe,
//! reduce them, commit the winner, answer `Yes`, `Maybe` or `No`) without
//! canonicalization, a search graph, projections or builtin traits.

use super::canon::{CanonicalGoal, CanonicalResponse, canonicalize_goal, canonicalize_response, instantiate_goal, instantiate_response};
use super::goal::{Goal, PredKind};
use super::graph::{Delegate, SearchGraph};
use super::infer_api::{InferDelegate, Snap, Universe, children, with_children};
use super::response::{Certainty, MaybeCause, Response, Solution};
use super::assemble::{CandidateSource, ImplLookup};
use super::EnvInterner;
use crate::resolve::DefId;
use crate::ty::{Pred, Ty, TyCtxt, TyKind, ParamId};

/// `impl<P0..Pn> tr<args> for self_ty where clauses`, its parameters
/// written as `TyKind::Param(ParamId(i))`.
#[derive(Clone, Debug)]
pub struct ToyImpl {
    pub params: u32,
    pub self_ty: Ty,
    pub tr: DefId,
    pub args: Vec<Ty>,
    /// `(type, trait, args)` bounds.
    pub wheres: Vec<(Ty, DefId, Vec<Ty>)>,
}

/// The nesting of impls a proof may go through.
pub const MAX_DEPTH: u32 = 16;

/// How many goals one `evaluate` may try before it gives up (`Overflow`).
pub const FUEL: u32 = 20_000;

pub struct Evaluator<'a, 's, D: InferDelegate> {
    pub tcx: &'a TyCtxt<'s>,
    pub delegate: &'a mut D,
    pub envs: &'a EnvInterner,
    /// The toy impls (`new`); unused on the real path.
    pub impls: &'a [ToyImpl],
    /// Where the impls of the real tables are found: set, the evaluator uses
    /// candidate assembly (`assemble.rs`) instead of the toy path.
    pub lookup: Option<&'a dyn ImplLookup>,
    /// Goals still allowed (the real path).
    pub fuel: u32,
    /// What the last `evaluate` of the real path picked (`None` if it merged or found none).
    pub picked: Option<CandidateSource>,
    /// While a candidate runs: a unification failed only where an unnormalized alias is in it.
    pub(super) alias_doubt: bool,
    /// The (type, trait) pairs of structural builtin goals being proven (`builtin.rs`): a repeat is a coinductive cycle.
    pub(super) auto_stack: Vec<(Ty, DefId)>,
    /// Structural goals proven without a cycle assumption (and with no variable): not proven again.
    pub(super) auto_done: std::collections::HashSet<(super::EnvId, Ty, DefId)>,
    /// How many times a goal was taken to hold by a cycle (`auto_stack`).
    pub(super) auto_hits: u32,
    /// Whether an alias against another type is an `AliasRelate` goal (stage 3) and a
    /// projection `where` clause a goal; off, the stage-2 rule: the candidate is left in doubt.
    pub lazy_aliases: bool,
    /// Goals a candidate's unifications left (`InferDelegate::unify`), to prove with it.
    pub(super) pending: Vec<Goal>,
    /// The environment of the goal being run, for those.
    pub(super) cur_env: super::goal::EnvId,
    /// Traits whose cycles are coinductive (the auto traits).
    coinductive: Vec<DefId>,
    /// The search graph of the canonical path (`evaluate_canonical`).
    graph: SearchGraph,
    /// Nested goals go through canonicalization and the graph.
    canonical: bool,
}

enum Source {
    Env(usize),
    Impl(usize),
}

impl<'a, 's, D: InferDelegate> Evaluator<'a, 's, D> {
    pub fn new(tcx: &'a TyCtxt<'s>, delegate: &'a mut D, envs: &'a EnvInterner, impls: &'a [ToyImpl]) -> Self {
        Evaluator { tcx, delegate, envs, impls, lookup: None, fuel: FUEL, picked: None, alias_doubt: false, auto_stack: Vec::new(), auto_done: Default::default(), auto_hits: 0, lazy_aliases: true, pending: Vec::new(), cur_env: super::normalize::NO_ENV, coinductive: Vec::new(), graph: SearchGraph::default(), canonical: false }
    }

    /// An evaluator over the real tables of `tcx` (`TyCtxt::impls`, traits, ...): its impls are found by `lookup`.
    pub fn real(tcx: &'a TyCtxt<'s>, delegate: &'a mut D, envs: &'a EnvInterner, lookup: &'a dyn ImplLookup) -> Self {
        Evaluator { tcx, delegate, envs, impls: &[], lookup: Some(lookup), fuel: FUEL, picked: None, alias_doubt: false, auto_stack: Vec::new(), auto_done: Default::default(), auto_hits: 0, lazy_aliases: true, pending: Vec::new(), cur_env: super::normalize::NO_ENV, coinductive: Vec::new(), graph: SearchGraph::default(), canonical: false }
    }
    /// Makes cycles through these traits coinductive (as for auto traits).
    pub fn with_coinductive(mut self, traits: Vec<DefId>) -> Self {
        self.coinductive = traits;
        self
    }

    /// Replaces the search graph (to choose its depth and policy).
    pub fn with_graph(mut self, g: SearchGraph) -> Self {
        self.graph = g;
        self
    }

    /// Takes the search graph out (leaving a fresh one).
    pub fn take_graph(&mut self) -> SearchGraph {
        std::mem::take(&mut self.graph)
    }

    pub fn graph(&self) -> &SearchGraph {
        &self.graph
    }

    /// Like `evaluate`, but the goal and every nested goal are canonicalized
    /// and go through the search graph: cycles, caching and overflow are the
    /// graph's.
    pub fn evaluate_canonical(&mut self, goal: Goal) -> Response {
        let saved = std::mem::replace(&mut self.canonical, true);
        let r = self.eval_graph(goal);
        self.canonical = saved;
        r
    }

    fn eval_graph(&mut self, goal: Goal) -> Response {
        let (cg, originals) = canonicalize_goal(self.tcx, &*self.delegate, goal);
        let mut g = std::mem::take(&mut self.graph);
        let cr = g.evaluate_goal(self, cg);
        self.graph = g;
        instantiate_response(self.tcx, &mut *self.delegate, &originals, &cr).unwrap_or(Response::No)
    }

    /// Proves `goal`. Anything but a `Trait` goal is `Maybe(Ambiguity)`.
    pub fn evaluate(&mut self, goal: Goal) -> Response {
        self.eval(goal, 0)
    }

    pub(super) fn eval(&mut self, goal: Goal, depth: u32) -> Response {
        if self.lookup.is_some() {
            return self.eval_real(goal, depth);
        }
        if depth > MAX_DEPTH {
            return Response::maybe(MaybeCause::Overflow);
        }
        let PredKind::Trait { self_ty, tr, args } = goal.pred else {
            return Response::maybe(MaybeCause::Ambiguity);
        };
        let mut all = vec![self_ty];
        all.extend(self.tcx.tys(args).iter().copied());
        // A goal whose self type is unknown floundered.
        if self.delegate.var_of(all[0]).is_some() {
            return Response::maybe(MaybeCause::Ambiguity);
        }
        let mut cands: Vec<(Source, Response)> = Vec::new();
        let n_env = self.envs.clauses(goal.env).len();
        for i in 0..n_env {
            if let Some(r) = self.probe(goal, &all, tr, Source::Env(i), depth) {
                cands.push((Source::Env(i), r));
            }
        }
        for i in 0..self.impls.len() {
            if self.impls[i].tr == tr
                && let Some(r) = self.probe(goal, &all, tr, Source::Impl(i), depth)
            {
                cands.push((Source::Impl(i), r));
            }
        }
        // Candidates that hold or may hold.
        cands.retain(|c| !c.1.is_no());
        if cands.is_empty() {
            return Response::No;
        }
        // An assumption beats an impl.
        let env_yes = cands.iter().position(|c| matches!(c.0, Source::Env(_)) && c.1.is_yes());
        let pick = match env_yes {
            Some(i) => Some(i),
            None if cands.len() == 1 => Some(0),
            None => None,
        };
        let Some(i) = pick else {
            return Response::maybe(MaybeCause::Ambiguity);
        };
        // Again for real: what unifying said stays.
        let (src, _) = cands.swap_remove(i);
        self.run(goal, &all, tr, &src, depth, true).unwrap_or(Response::No)
    }

    fn probe(&mut self, goal: Goal, all: &[Ty], tr: DefId, src: Source, depth: u32) -> Option<Response> {
        let s: Snap = self.delegate.snapshot();
        let r = self.run(goal, all, tr, &src, depth, false);
        self.delegate.rollback(s);
        r
    }

    /// The candidate's answer, its unifications made (`commit`) or not
    /// (the caller rolls back); `None` if its header does not fit.
    fn run(&mut self, goal: Goal, all: &[Ty], tr: DefId, src: &Source, depth: u32, commit: bool) -> Option<Response> {
        let s = self.delegate.snapshot();
        let out = self.run_in(goal, all, tr, src, depth);
        match (&out, commit) {
            (Some(r), true) if !r.is_no() => self.delegate.commit(s),
            _ => self.delegate.rollback(s),
        }
        out
    }

    fn run_in(&mut self, goal: Goal, all: &[Ty], tr: DefId, src: &Source, depth: u32) -> Option<Response> {
        match *src {
            Source::Env(i) => {
                let Pred::Trait(t, r) = self.envs.clauses(goal.env)[i].clone() else { return None };
                if r.def != tr {
                    return None;
                }
                let mut header = vec![t];
                header.extend(self.tcx.tys(r.args).iter().copied());
                if header.len() != all.len() {
                    return None;
                }
                for (&a, &b) in all.iter().zip(&header) {
                    self.delegate.unify(a, b).ok()?;
                }
                Some(Response::yes())
            }
            Source::Impl(i) => {
                let imp = self.impls[i].clone();
                let vars: Vec<Ty> = (0..imp.params).map(|_| self.delegate.fresh_ty(Universe(0))).collect();
                let mut header = vec![self.subst(imp.self_ty, &vars)];
                header.extend(imp.args.iter().map(|&a| self.subst(a, &vars)));
                if header.len() != all.len() {
                    return None;
                }
                for (&a, &b) in all.iter().zip(&header) {
                    self.delegate.unify(a, b).ok()?;
                }
                let mut certainty = Certainty::Yes;
                for (t, wtr, wargs) in &imp.wheres {
                    let t = self.subst(*t, &vars);
                    let wargs: Vec<Ty> = wargs.iter().map(|&a| self.subst(a, &vars)).collect();
                    let list = self.tcx.list(wargs);
                    let nested = Goal::trait_goal(goal.env, t, *wtr, list);
                    match if self.canonical { self.eval_graph(nested) } else { self.eval(nested, depth + 1) } {
                        Response::No => return Some(Response::No),
                        Response::Ok(s) => certainty = certainty.and(s.certainty),
                    }
                }
                Some(Response::Ok(Solution { certainty, var_values: Vec::new(), nested: Vec::new() }))
            }
        }
    }

    /// `t` with parameter `i` replaced by `vars[i]`.
    fn subst(&self, t: Ty, vars: &[Ty]) -> Ty {
        let k = self.tcx.kind(t);
        if let TyKind::Param(ParamId(i)) = k {
            return vars.get(i as usize).copied().unwrap_or(t);
        }
        let cs = children(self.tcx, k);
        if cs.is_empty() {
            return t;
        }
        let cs: Vec<Ty> = cs.into_iter().map(|c| self.subst(c, vars)).collect();
        self.tcx.mk(with_children(self.tcx, k, &cs))
    }
}

impl<D: InferDelegate> Delegate for Evaluator<'_, '_, D> {
    fn is_coinductive(&self, g: &CanonicalGoal) -> bool {
        matches!(g.goal.pred, PredKind::Trait { tr, .. } if self.coinductive.contains(&tr))
    }

    fn compute(&mut self, graph: &mut SearchGraph, cg: CanonicalGoal) -> CanonicalResponse {
        // The graph being used is the one the caller holds: nested goals
        // reach it through `self.graph` meanwhile.
        std::mem::swap(&mut self.graph, graph);
        let saved = std::mem::replace(&mut self.canonical, true);
        let snap = self.delegate.snapshot();
        let (goal, vars) = instantiate_goal(self.tcx, &mut *self.delegate, &cg);
        let r = self.eval(goal, 0);
        let out = canonicalize_response(self.tcx, &*self.delegate, &vars, &r);
        self.delegate.rollback(snap);
        self.canonical = saved;
        std::mem::swap(&mut self.graph, graph);
        out
    }
}
