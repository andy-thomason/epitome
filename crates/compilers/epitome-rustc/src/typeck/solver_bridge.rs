//! The checker's side of the new trait solver (`crate::solve`): the inference
//! delegate over the checker's real variables, the impl lookup over its
//! index, and the differential mode of `FnCtxt::select` (`solve::diff`).
//! Nothing here changes a result of the checker.

use super::check::{FnCtxt, Head, Index, head};
use super::infer::{Infer, Snapshot, VarKind};
use super::traits::Select;
use crate::resolve::DefId;
use crate::solve::diff::{self, Answer};
use crate::solve::{Certainty, EnvId, EnvInterner, Evaluator, Goal, ImplLookup, InferDelegate, MaybeCause, NoSolution, Response, Snap, Universe};
use crate::ty::{ClosureId, Pred, Ty, TyCtxt, TyKind};

/// The solver's view of a body's inference variables. Universes are a counter for now.
pub struct CheckerInfer<'x, 't, 's> {
    infer: &'x mut Infer<'t, 's>,
    /// The checker's snapshots, by the solver's `Snap` (the stack depth).
    snaps: Vec<Snapshot>,
    universe: u32,
    /// The checker's obligations: bounds on variables (`InferDelegate::var_bounds`).
    bounds: &'x [Pred],
    /// What the closures in the goal hold (`InferDelegate::closure_upvars`).
    upvars: crate::hash::FastMap<ClosureId, Vec<Ty>>,
}

impl<'x, 't, 's> CheckerInfer<'x, 't, 's> {
    pub fn new(infer: &'x mut Infer<'t, 's>) -> Self {
        CheckerInfer { infer, snaps: Vec::new(), universe: 0, bounds: &[], upvars: Default::default() }
    }

    /// With the checker's obligations, and what the closures hold.
    pub fn with_extras(mut self, bounds: &'x [Pred], upvars: crate::hash::FastMap<ClosureId, Vec<Ty>>) -> Self {
        self.bounds = bounds;
        self.upvars = upvars;
        self
    }
}

impl InferDelegate for CheckerInfer<'_, '_, '_> {
    fn fresh_ty(&mut self, _u: Universe) -> Ty {
        self.infer.fresh()
    }

    /// An alias against another type is an `AliasRelate` goal left for the solver.
    fn unify(&mut self, a: Ty, b: Ty) -> Result<Vec<crate::solve::Goal>, NoSolution> {
        let tcx = self.infer.tcx;
        crate::solve::normalize::relate_aliases(tcx, self, a, b)
    }

    /// (`Infer::unify` leaves what it bound when it fails: undone here.) An
    /// alias is equal only to the same alias.
    fn unify_raw(&mut self, a: Ty, b: Ty) -> Result<(), NoSolution> {
        let s = self.infer.snapshot();
        if self.infer.unify(a, b) {
            Ok(())
        } else {
            self.infer.rollback(s);
            Err(NoSolution)
        }
    }

    fn snapshot(&mut self) -> Snap {
        self.snaps.push(self.infer.snapshot());
        Snap(self.snaps.len() as u32 - 1)
    }

    fn rollback(&mut self, s: Snap) {
        let sn = self.snaps[s.0 as usize];
        self.snaps.truncate(s.0 as usize);
        self.infer.rollback(sn);
    }

    fn commit(&mut self, s: Snap) {
        self.snaps.truncate(s.0 as usize);
    }

    fn resolve(&self, t: Ty) -> Ty {
        self.infer.resolve(t)
    }

    fn shallow(&self, t: Ty) -> Ty {
        self.infer.shallow(t)
    }

    fn enter_universe(&mut self) -> Universe {
        self.universe += 1;
        Universe(self.universe)
    }

    fn var_of(&self, t: Ty) -> Option<u32> {
        let t = self.infer.shallow(t);
        match self.infer.tcx.kind(t) {
            TyKind::Infer(n) if self.infer.var_kind(t).is_some() => Some(n),
            _ => None,
        }
    }

    fn numeric_var(&self, t: Ty) -> bool {
        let t = self.infer.shallow(t);
        matches!(self.infer.var_kind(t), Some(VarKind::Int | VarKind::Float))
    }

    fn var_bounds(&self, t: Ty) -> Vec<Pred> {
        let t = self.infer.shallow(t);
        if self.infer.var_kind(t).is_none() {
            return Vec::new();
        }
        self.bounds.iter().filter(|p| matches!(p, Pred::Trait(x, _) if self.infer.shallow(*x) == t)).cloned().collect()
    }

    fn closure_upvars(&self, c: ClosureId) -> Option<Vec<Ty>> {
        self.upvars.get(&c).cloned()
    }
}

/// The impls of a trait from the checker's index, by the head of the self type,
/// those the body's crate can see.
pub struct IndexLookup<'a, 's> {
    pub tcx: &'a TyCtxt<'s>,
    pub index: &'a Index<'s>,
    pub r: &'a crate::resolve::Resolver<'s>,
    pub crates: &'a [crate::session::ParsedCrate<'s>],
    pub k: u32,
}

impl ImplLookup for IndexLookup<'_, '_> {
    fn impls_of(&self, tr: DefId, self_ty: Ty) -> Vec<usize> {
        let Some(ti) = self.index.trait_impls.get(&tr) else { return Vec::new() };
        let mut v: Vec<usize> = match head(self.tcx, self_ty) {
            Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
            None if matches!(self.tcx.kind(self_ty), TyKind::Infer(_)) => ti.all.clone(),
            None => ti.blanket.clone(),
        };
        v.retain(|&i| self.can_use(self.tcx.impls[i].def));
        v
    }

    fn negative_impls_of(&self, tr: DefId, _self_ty: Ty) -> Vec<usize> {
        let mut v = self.index.negative_impls.get(&tr).cloned().unwrap_or_default();
        v.retain(|&i| self.can_use(self.tcx.impls[i].def));
        v
    }

    fn impl_assoc(&self, imp: usize, assoc: DefId) -> Option<DefId> {
        let m = self.r.defs[self.tcx.impls[imp].def.0 as usize].module?;
        match self.r.modules[m.0 as usize].names.get(&(self.r.defs[assoc.0 as usize].name, crate::resolve::Ns::Type)).map(|b| &b.res) {
            Some(crate::resolve::Res::Def(d)) => Some(*d),
            _ => None,
        }
    }
}

impl IndexLookup<'_, '_> {
    /// As `FnCtxt::can_use`.
    fn can_use(&self, d: DefId) -> bool {
        let c = self.r.defs[d.0 as usize].krate;
        c == self.k || self.crates[c as usize].deps.is_none() || self.crates[self.k as usize].deps.as_ref().is_none_or(|deps| deps.contains(&self.crates[c as usize].name))
    }
}

/// `Head` is named so that a change of the index's key breaks here, not silently.
#[allow(dead_code)]
type _HeadKey = Head;

/// What the new solver says, as the log's answer.
pub fn answer_of(r: &Response) -> Answer {
    match r {
        Response::No => Answer::No,
        Response::Ok(s) => match s.certainty {
            Certainty::Yes => Answer::Yes,
            Certainty::Maybe(MaybeCause::Ambiguity) => Answer::Maybe("Ambiguity"),
            Certainty::Maybe(MaybeCause::Overflow) => Answer::Maybe("Overflow"),
        },
    }
}

impl<'a, 's> FnCtxt<'a, 's> {
    /// Whether, and how, `t: tr<targs>`. With `EPITOME_SOLVER_DIFF` set, the
    /// new solver is asked first (in a probe, undone) for the outermost
    /// question, and a disagreement is logged; the answer is the old one's.
    pub(super) fn select(&mut self, t: Ty, tr: DefId, targs: &[Ty], depth: u32) -> Select {
        let Some(sink) = diff::sink() else { return self.select_old(t, tr, targs, depth) };
        sink.selects.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self.select_nesting != 0 {
            return self.select_old(t, tr, targs, depth);
        }
        let (mut new, text, at, test, by_impl) = self.ask_new_solver(t, tr, targs);
        let sel = self.select_old(t, tr, targs, depth);
        let old = match sel {
            Select::Yes(_) => Answer::Yes,
            Select::No => Answer::No,
            Select::Ambiguous => Answer::Maybe("Ambiguous"),
        };
        // The old `Yes` says which impl applies, its `where` clauses left as obligations: the new solver's
        // `Maybe` with one impl picked and only its nested goals in doubt is the same (counted apart).
        if old == Answer::Yes && new == Answer::Maybe("Ambiguity") && by_impl {
            sink.selected.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            new = Answer::Yes;
        }
        // A bound on a variable, and a supertrait of it: the new solver knows what the old one does not.
        if matches!(old, Answer::Maybe(_)) && new == Answer::Yes && self.infer.var_kind(self.infer.shallow(t)) == Some(VarKind::General) {
            sink.improved.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        sink.record(&test, &at, &text, old, new);
        sel
    }

    /// The new solver's answer to `t: tr<targs>` in the body's environment, the goal as text, and where the body is.
    /// Whatever it does to inference is undone, and a panic is an answer.
    fn ask_new_solver(&mut self, t: Ty, tr: DefId, targs: &[Ty]) -> (Answer, String, String, String, bool) {
        let tcx = self.tcx;
        let snap = self.infer.snapshot();
        let mut text = String::new();
        let mut at = String::new();
        let mut by_impl = false;
        let upvars = self.upvars_of_goal(t, targs);
        let skip_assumed = self.skip_assumed;
        let n_env = self.env_preds.len();
        if self.diff_env.as_ref().is_none_or(|e| e.0 != n_env) {
            let mut envs = EnvInterner::new();
            let id = envs.intern(self.env_preds.clone());
            self.diff_env = Some((n_env, envs, id));
        }
        let (r, crates, k, index) = (self.r, self.crates, self.k, self.index);
        let cur = self.cur_expr;
        let (file, ast) = (self.file, self.ast);
        let res = {
            let infer = &mut self.infer;
            // (The old solver looks at no obligation while it checks the obligations themselves: `skip_assumed`.)
            let bounds = if skip_assumed { &[][..] } else { &self.obligations[..] };
            let (_, envs, env): &(usize, EnvInterner, EnvId) = self.diff_env.as_ref().unwrap();
            let (envs, env) = (envs, *env);
            diff::IN_SOLVER.with(|f| f.set(true));
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let rt = infer.resolve(t);
                let args: Vec<Ty> = targs.iter().map(|&a| infer.resolve(a)).collect();
                let mut s = tcx.display(r, rt);
                s.push_str(": ");
                s.push_str(r.defs[tr.0 as usize].name);
                if !args.is_empty() {
                    s.push('<');
                    s.push_str(&args.iter().map(|&a| tcx.display(r, a)).collect::<Vec<_>>().join(", "));
                    s.push('>');
                }
                text = s;
                if let Some(n) = cur {
                    let src = crates[k as usize].files[file as usize].source;
                    let tx = ast.tokens_of(n).first().map_or("", |t| t.0);
                    if !tx.is_empty() && src.contains(tx) {
                        let l = src.locate(tx);
                        at = format!("{}:{}", l.name, l.line);
                    }
                }
                let lookup = IndexLookup { tcx, index, r, crates, k };
                let mut d = CheckerInfer::new(infer).with_extras(bounds, upvars);
                let goal = Goal::trait_goal(env, t, tr, tcx.list(targs.to_vec()));
                let mut ev = Evaluator::real(tcx, &mut d, envs, &lookup);
                ev.lazy_aliases = std::env::var_os("EPITOME_SOLVER_CLASSIC").is_none();
                let r = ev.evaluate(goal);
                by_impl = matches!(ev.picked, Some(crate::solve::CandidateSource::Impl(_)));
                answer_of(&r)
            }));
            diff::IN_SOLVER.with(|f| f.set(false));
            res
        };
        self.infer.rollback(snap);
        if at.is_empty() {
            at = format!("{}:{}", self.crates[self.k as usize].files[self.file as usize].path.display(), self.r.defs[self.owner.0 as usize].name);
        }
        let test = format!("{} {}", self.crates[self.k as usize].name, self.crates[self.k as usize].files.first().map_or(String::new(), |f| f.path.display().to_string()));
        (res.unwrap_or(Answer::Panic), text, at, test, by_impl)
    }

    /// What each closure (or `async` block) in the goal holds, and those it holds, as the old solver
    /// sees it: the body's own closures by their captures, other bodies' by what was found of them.
    fn upvars_of_goal(&mut self, t: Ty, targs: &[Ty]) -> crate::hash::FastMap<ClosureId, Vec<Ty>> {
        fn closures(tcx: &TyCtxt, t: Ty, out: &mut Vec<ClosureId>, depth: u32) {
            if depth > 8 {
                return;
            }
            if let TyKind::Closure(c, ..) | TyKind::AsyncBlock(c, ..) = tcx.kind(t)
                && !out.contains(&c)
            {
                out.push(c);
            }
            for x in crate::solve::infer_api::children(tcx, tcx.kind(t)) {
                closures(tcx, x, out, depth + 1);
            }
        }
        let tcx = self.tcx;
        let mut found = Vec::new();
        for &x in std::iter::once(&t).chain(targs) {
            let r = self.infer.resolve(x);
            closures(tcx, r, &mut found, 0);
        }
        let mut out: crate::hash::FastMap<ClosureId, Vec<Ty>> = Default::default();
        let mut i = 0;
        while i < found.len() && i < 32 {
            let c = found[i];
            i += 1;
            let held = if self.closures.contains(&c) {
                Some(self.captured_types(c))
            } else if let Some(v) = self.foreign_captured.get(&c) {
                Some(v.clone())
            } else {
                self.held_upvars.clone().and_then(|h| h.get(&c).cloned()).filter(|(owner, _)| *owner == self.owner).map(|(_, v)| v)
            };
            if let Some(held) = held {
                for &x in &held {
                    let r = self.infer.resolve(x);
                    closures(tcx, r, &mut found, 0);
                }
                out.insert(c, held);
            }
        }
        out
    }
}
