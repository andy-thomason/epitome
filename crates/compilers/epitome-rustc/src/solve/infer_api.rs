//! What the solver needs from inference, and a fake for tests.
//! (Not used by the checker yet: `typeck/infer.rs` does not implement it.)
//!
//! The design (11.8) also has region methods; `ty/` has no regions, so they
//! are left out until there is something to record.

use super::goal::Goal;
use crate::ty::{ClosureId, Pred, Ty, TyCtxt, TyKind};

/// Unification failed: the types cannot be equal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NoSolution;

/// A universe of variables: placeholders of an outer binder are in a lower one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Universe(pub u32);

/// A point to roll back to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Snap(pub u32);

pub trait InferDelegate {
    /// A new type variable.
    fn fresh_ty(&mut self, u: Universe) -> Ty;
    /// Makes `a` and `b` equal, giving the goals that follow (alias
    /// equalities left for the solver: `AliasRelate` goals with the
    /// environment `normalize::NO_ENV`, which the caller fills in); changes
    /// nothing on failure. An implementation calls `normalize::relate_aliases`.
    fn unify(&mut self, a: Ty, b: Ty) -> Result<Vec<Goal>, NoSolution>;
    /// Structural unification: an alias is equal only to the same alias (or
    /// a variable takes it). Changes nothing on failure.
    fn unify_raw(&mut self, a: Ty, b: Ty) -> Result<(), NoSolution>;
    fn snapshot(&mut self) -> Snap;
    fn rollback(&mut self, s: Snap);
    fn commit(&mut self, s: Snap);
    /// `t` with every variable known replaced, throughout.
    fn resolve(&self, t: Ty) -> Ty;
    /// `t` with its head variable, if it is one, replaced.
    fn shallow(&self, t: Ty) -> Ty;
    fn enter_universe(&mut self) -> Universe;
    /// The variable's number if `t` is an unbound one.
    fn var_of(&self, t: Ty) -> Option<u32>;
    /// Whether `t` is an unbound variable known to be an integer or a float
    /// (from a literal): such a variable is not a flounder, as its
    /// candidates are still those impls whose self type is a number.
    fn numeric_var(&self, _t: Ty) -> bool {
        false
    }
    /// The universe an unbound variable lives in (`Universe(0)` by default).
    fn universe_of(&self, _t: Ty) -> Universe {
        Universe(0)
    }
    /// The bounds registered on the unbound variable `t` (the checker's
    /// obligations: `?2: FnOnce<?0>`): what a goal whose self type is that
    /// variable may assume. None by default.
    fn var_bounds(&self, _t: Ty) -> Vec<Pred> {
        Vec::new()
    }
    /// The types a closure (or `async` block) holds, for the traits that look
    /// inside it (`Clone`, `Copy`, the auto traits); `None` if not known.
    fn closure_upvars(&self, _c: ClosureId) -> Option<Vec<Ty>> {
        None
    }
}

/// The children of a type, in order (the types inside, not the constants).
pub fn children(tcx: &TyCtxt, k: TyKind) -> Vec<Ty> {
    match k {
        TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) | TyKind::Projection(_, l) => tcx.tys(l).to_vec(),
        TyKind::Ref(_, t) | TyKind::Ptr(_, t) | TyKind::Slice(t) | TyKind::Array(t, _) => vec![t],
        _ => Vec::new(),
    }
}

/// `k` with its children replaced by `cs` (as many as `children` gave).
pub fn with_children(tcx: &TyCtxt, k: TyKind, cs: &[Ty]) -> TyKind {
    match k {
        TyKind::Tuple(_) => TyKind::Tuple(tcx.list(cs.to_vec())),
        TyKind::Adt(d, _) => TyKind::Adt(d, tcx.list(cs.to_vec())),
        TyKind::FnDef(d, _) => TyKind::FnDef(d, tcx.list(cs.to_vec())),
        TyKind::Projection(d, _) => TyKind::Projection(d, tcx.list(cs.to_vec())),
        TyKind::Ref(m, _) => TyKind::Ref(m, cs[0]),
        TyKind::Ptr(m, _) => TyKind::Ptr(m, cs[0]),
        TyKind::Slice(_) => TyKind::Slice(cs[0]),
        TyKind::Array(_, n) => TyKind::Array(cs[0], n),
        k => k,
    }
}

/// The pairs of children to equate if `a` and `b` have the same head
/// (constructor and everything that is not a child), else `None`.
pub fn zip_children(tcx: &TyCtxt, a: Ty, b: Ty) -> Option<Vec<(Ty, Ty)>> {
    let (ka, kb) = (tcx.kind(a), tcx.kind(b));
    let (ca, cb) = (children(tcx, ka), children(tcx, kb));
    if ca.len() != cb.len() {
        return None;
    }
    let blank = vec![Ty(0); ca.len()];
    if with_children(tcx, ka, &blank) != with_children(tcx, kb, &blank) {
        return None;
    }
    Some(ca.into_iter().zip(cb).collect())
}

/// A test double: variables, unification by structural equality with
/// variable binding, and snapshots.
pub struct FakeInfer<'a> {
    tcx: &'a TyCtxt<'a>,
    /// `bound[n]` is what variable `n` is, once it is.
    bound: Vec<Option<Ty>>,
    /// What each variable may become: 0 any type, 1 an integer, 2 a float.
    kinds: Vec<u8>,
    /// Variables bound, in order, for rollback.
    log: Vec<u32>,
    /// `log` lengths of the open snapshots (and how many variables existed).
    snaps: Vec<(usize, usize)>,
    universes: u32,
    /// The universe each variable was made in.
    var_universes: Vec<Universe>,
    /// Bounds on variables, as the checker's obligations (`var_bounds`).
    pub bounds: Vec<Pred>,
    /// What each closure holds (`closure_upvars`).
    pub upvars: std::collections::HashMap<ClosureId, Vec<Ty>>,
}

impl<'a> FakeInfer<'a> {
    pub fn new(tcx: &'a TyCtxt<'a>) -> Self {
        FakeInfer { tcx, bound: Vec::new(), kinds: Vec::new(), log: Vec::new(), snaps: Vec::new(), universes: 0, var_universes: Vec::new(), bounds: Vec::new(), upvars: Default::default() }
    }

    fn occurs(&self, v: u32, t: Ty) -> bool {
        let t = self.shallow(t);
        if self.var_of(t) == Some(v) {
            return true;
        }
        children(self.tcx, self.tcx.kind(t)).into_iter().any(|c| self.occurs(v, c))
    }

    /// Whether variable `v` may become `t` (an integer variable only an integer type).
    fn kind_ok(&self, v: u32, t: Ty) -> bool {
        match self.kinds[v as usize] {
            1 => matches!(self.tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_)),
            2 => matches!(self.tcx.kind(t), TyKind::Float(_)),
            _ => true,
        }
    }

    fn unify_in(&mut self, a: Ty, b: Ty) -> bool {
        let (a, b) = (self.shallow(a), self.shallow(b));
        if a == b {
            return true;
        }
        match (self.var_of(a), self.var_of(b)) {
            // Two variables: the one with no kind goes to the other.
            (Some(x), Some(y)) => {
                let (kx, ky) = (self.kinds[x as usize], self.kinds[y as usize]);
                if kx == 0 {
                    self.bind(x, b);
                } else if ky == 0 || kx == ky {
                    self.bind(y, a);
                } else {
                    return false;
                }
                true
            }
            (Some(x), None) => {
                if self.occurs(x, b) || !self.kind_ok(x, b) {
                    return false;
                }
                self.bind(x, b);
                true
            }
            (None, Some(y)) => {
                if self.occurs(y, a) || !self.kind_ok(y, a) {
                    return false;
                }
                self.bind(y, a);
                true
            }
            (None, None) => match zip_children(self.tcx, a, b) {
                Some(pairs) => pairs.into_iter().all(|(x, y)| self.unify_in(x, y)),
                None => false,
            },
        }
    }

    /// A new variable that can only become an integer (`float`: a float) type, as a literal's.
    pub fn fresh_numeric(&mut self, float: bool) -> Ty {
        let t = self.fresh_ty(Universe(0));
        let n = self.bound.len() - 1;
        self.kinds[n] = if float { 2 } else { 1 };
        t
    }

    fn bind(&mut self, v: u32, t: Ty) {
        self.bound[v as usize] = Some(t);
        self.log.push(v);
    }
}

impl InferDelegate for FakeInfer<'_> {
    fn fresh_ty(&mut self, u: Universe) -> Ty {
        self.bound.push(None);
        self.kinds.push(0);
        self.var_universes.push(u);
        self.tcx.mk(TyKind::Infer(self.bound.len() as u32 - 1))
    }

    fn unify(&mut self, a: Ty, b: Ty) -> Result<Vec<Goal>, NoSolution> {
        let tcx = self.tcx;
        super::normalize::relate_aliases(tcx, self, a, b)
    }

    fn unify_raw(&mut self, a: Ty, b: Ty) -> Result<(), NoSolution> {
        let s = self.snapshot();
        if self.unify_in(a, b) {
            self.commit(s);
            Ok(())
        } else {
            self.rollback(s);
            Err(NoSolution)
        }
    }

    fn snapshot(&mut self) -> Snap {
        self.snaps.push((self.log.len(), self.bound.len()));
        Snap(self.snaps.len() as u32 - 1)
    }

    fn rollback(&mut self, s: Snap) {
        let (at, _) = self.snaps[s.0 as usize];
        self.snaps.truncate(s.0 as usize);
        while self.log.len() > at {
            let v = self.log.pop().unwrap();
            self.bound[v as usize] = None;
        }
    }

    fn commit(&mut self, s: Snap) {
        self.snaps.truncate(s.0 as usize);
    }

    fn resolve(&self, t: Ty) -> Ty {
        let t = self.shallow(t);
        let k = self.tcx.kind(t);
        let cs = children(self.tcx, k);
        if cs.is_empty() {
            return t;
        }
        let cs: Vec<Ty> = cs.into_iter().map(|c| self.resolve(c)).collect();
        self.tcx.mk(with_children(self.tcx, k, &cs))
    }

    fn shallow(&self, mut t: Ty) -> Ty {
        while let TyKind::Infer(v) = self.tcx.kind(t) {
            match self.bound.get(v as usize).copied().flatten() {
                Some(b) => t = b,
                None => break,
            }
        }
        t
    }

    fn enter_universe(&mut self) -> Universe {
        self.universes += 1;
        Universe(self.universes)
    }

    fn var_of(&self, t: Ty) -> Option<u32> {
        match self.tcx.kind(self.shallow(t)) {
            TyKind::Infer(v) => Some(v),
            _ => None,
        }
    }

    fn numeric_var(&self, t: Ty) -> bool {
        self.var_of(t).is_some_and(|v| self.kinds[v as usize] != 0)
    }

    fn universe_of(&self, t: Ty) -> Universe {
        match self.var_of(t) {
            Some(v) => self.var_universes[v as usize],
            None => Universe(0),
        }
    }

    fn var_bounds(&self, t: Ty) -> Vec<Pred> {
        let Some(v) = self.var_of(t) else { return Vec::new() };
        self.bounds.iter().filter(|p| matches!(p, Pred::Trait(x, _) if self.var_of(*x) == Some(v))).cloned().collect()
    }

    fn closure_upvars(&self, c: ClosureId) -> Option<Vec<Ty>> {
        self.upvars.get(&c).cloned()
    }
}
