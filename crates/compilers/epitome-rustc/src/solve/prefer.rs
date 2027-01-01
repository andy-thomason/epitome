//! Which candidate wins (design 4.3, "Preference"). The candidates given are
//! those that are not `No`.
//!
//! 1. a trivial builtin (`Sized` and kin) first;
//! 2. once a non-global `ParamEnv` candidate exists, all `ParamEnv`
//!    candidates over everything else (a global one, naming no parameter,
//!    gets no preference);
//! 3. alias bounds (and a `dyn` type's own bounds) over impls;
//! 4. else merge: the same answer from all is that answer (the first is
//!    picked, for what it did to the variables), a different one is
//!    `Maybe(Ambiguity)` (`Maybe(Overflow)` if one overflowed).

use super::assemble::{Candidate, CandidateSource};
use super::response::{Certainty, MaybeCause, Response};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reduced {
    /// No candidate.
    Empty,
    /// This candidate (an index into the slice given) is the answer.
    Pick(usize),
    /// Several that do not agree: this response.
    Merged(Response),
}

pub fn reduce(cands: &[Candidate]) -> Reduced {
    if cands.is_empty() {
        return Reduced::Empty;
    }
    if let Some(i) = cands.iter().position(|c| matches!(c.source, CandidateSource::Builtin(b) if b.trivial())) {
        return Reduced::Pick(i);
    }
    let mut keep: Vec<usize> = (0..cands.len()).collect();
    if cands.iter().any(|c| matches!(c.source, CandidateSource::ParamEnv { global: false, .. })) {
        keep.retain(|&i| matches!(cands[i].source, CandidateSource::ParamEnv { .. }));
    } else if cands.iter().any(|c| matches!(c.source, CandidateSource::AliasBound(_) | CandidateSource::Object(_))) {
        keep.retain(|&i| !matches!(cands[i].source, CandidateSource::Impl(_)));
    }
    let first = keep[0];
    if keep.iter().all(|&i| cands[i].response == cands[first].response) {
        return Reduced::Pick(first);
    }
    let overflow = keep.iter().any(|&i| cands[i].response.certainty() == Some(Certainty::Maybe(MaybeCause::Overflow)));
    Reduced::Merged(Response::maybe(if overflow { MaybeCause::Overflow } else { MaybeCause::Ambiguity }))
}
