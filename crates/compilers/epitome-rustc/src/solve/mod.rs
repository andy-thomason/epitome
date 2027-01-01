//! A from-scratch trait solver (`docs/typeck-solver-design.md`).
//!
//! **Not used by the checker yet.** This module is the skeleton of stage 1
//! of the plan: the data types of goals and responses, the inference
//! interface the solver needs (`InferDelegate`), a fake implementation of
//! it for tests, and one tiny evaluator (`eval`) over a toy environment, so
//! that the unit test harness is proven end to end. Nothing in `typeck/`
//! calls it; the checker's behaviour is unchanged.
//!
//! The solver has no dependency on `typeck/`: it depends on `ty/` (the
//! interned `Ty`, `List`, `Pred`) and `resolve/` (`DefId`), and reaches
//! inference only through `InferDelegate`.
//!
//! Layout so far (the rest of section 10 of the design comes later):
//!
//! * `goal`: `Goal`, `PredKind`, `EnvId` (an interned param env);
//! * `response`: `Certainty`, `MaybeCause`, `Response`, `Solution`;
//! * `infer_api`: the `InferDelegate` trait and `FakeInfer`;
//! * `builtin`: the compiler's own impls (`Sized`, auto traits, `Copy`/`Clone`, `Fn*`, ...) and bounds on variables;
//! * `normalize`: projection goals (`NormalizesTo`, `Projection`, `AliasRelate`) and the
//!   alias-aware unification (stage 3);
//! * `eval`: `Evaluator::evaluate` for `Trait` goals with `ParamEnv` and
//!   `Impl` candidates only.
//!
//! Differences from the design, found while writing it: there are no
//! regions in `ty/`, so `Outlives` and region variables are left out; goals
//! hold a `PredKind` directly (no `PredId`: it is `Copy` and small); an
//! environment keeps its clauses in the order given (deduplicated), as
//! `ty::Pred` has no order to sort by.

pub mod assemble;
pub mod builtin;
pub mod diff;
pub mod canon;
pub mod eval;
pub mod goal;
pub mod graph;
pub mod infer_api;
pub mod normalize;
pub mod prefer;
pub mod response;

pub use assemble::{BuiltinKind, Candidate, CandidateSource, ImplLookup, ScanImpls};
pub use prefer::Reduced;
pub use canon::{CanonicalGoal, CanonicalResponse, CanonicalVarKind, canonicalize_goal, canonicalize_response, instantiate_goal, instantiate_response};
pub use graph::{Delegate, InductiveCycle, SearchGraph};
pub use eval::{Evaluator, ToyImpl};
pub use goal::{AliasTy, Dir, EnvId, EnvInterner, Goal, PredKind};
pub use infer_api::{FakeInfer, InferDelegate, NoSolution, Snap, Universe};
pub use response::{Certainty, MaybeCause, Response, Solution};

#[cfg(test)]
mod tests;
