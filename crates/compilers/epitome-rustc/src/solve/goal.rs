//! Goals: a predicate to prove in a parameter environment.
//! (Not used by the checker yet.)

use crate::hash::FastMap;
use crate::resolve::DefId;
use crate::ty::{ConstId, List, Pred, Ty};

/// An interned parameter environment: the clauses (with supertraits
/// already expanded by whoever builds it) that may be assumed. Two goals
/// with the same environment have equal `EnvId`s.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct EnvId(pub u32);

/// The table of environments.
#[derive(Default)]
pub struct EnvInterner {
    envs: Vec<Vec<Pred>>,
    ids: FastMap<Vec<Pred>, EnvId>,
}

impl EnvInterner {
    pub fn new() -> Self {
        Self::default()
    }

    /// The id of the environment of `clauses` (duplicates dropped, order kept).
    pub fn intern(&mut self, clauses: Vec<Pred>) -> EnvId {
        let mut seen: Vec<Pred> = Vec::new();
        for c in clauses {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        if let Some(&id) = self.ids.get(&seen) {
            return id;
        }
        let id = EnvId(self.envs.len() as u32);
        self.envs.push(seen.clone());
        self.ids.insert(seen, id);
        id
    }

    /// The empty environment.
    pub fn empty(&mut self) -> EnvId {
        self.intern(Vec::new())
    }

    pub fn clauses(&self, id: EnvId) -> &[Pred] {
        &self.envs[id.0 as usize]
    }
}

/// `<args[0] as Trait<args[1..]>>::item`: an associated type applied.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AliasTy {
    pub item: DefId,
    pub args: List,
}

/// The direction of an `AliasRelate` goal.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Dir {
    Equate,
    Sub,
    Super,
}

/// What a goal asks (section 11.1). Only `Trait` is evaluated so far.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PredKind {
    /// `self_ty: tr<args>`.
    Trait { self_ty: Ty, tr: DefId, args: List },
    /// `<alias> == term`.
    Projection { alias: AliasTy, term: Ty },
    /// One step of normalizing `alias`, into a term left free.
    NormalizesTo { alias: AliasTy, term: Ty },
    /// Deferred alias equality.
    AliasRelate { a: Ty, b: Ty, dir: Dir },
    WellFormed(Ty),
    ConstEvaluatable(ConstId),
    Subtype(Ty, Ty),
    Coerce(Ty, Ty),
}

/// A predicate to prove, in an environment.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Goal {
    pub env: EnvId,
    pub pred: PredKind,
}

impl Goal {
    pub fn new(env: EnvId, pred: PredKind) -> Goal {
        Goal { env, pred }
    }

    /// `self_ty: tr<args>` in `env`.
    pub fn trait_goal(env: EnvId, self_ty: Ty, tr: DefId, args: List) -> Goal {
        Goal { env, pred: PredKind::Trait { self_ty, tr, args } }
    }
}
