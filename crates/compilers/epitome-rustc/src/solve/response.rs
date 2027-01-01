//! What evaluating a goal gives. (Not used by the checker yet.)

use super::goal::Goal;
use crate::ty::Ty;

/// Why a result is not certain.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MaybeCause {
    /// Not enough is known (an unresolved variable, or several candidates).
    Ambiguity,
    /// The depth limit was reached.
    Overflow,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Certainty {
    Yes,
    Maybe(MaybeCause),
}

impl Certainty {
    /// Both must hold: `Yes` only if both are; else the first doubt.
    pub fn and(self, other: Certainty) -> Certainty {
        match (self, other) {
            (Certainty::Yes, x) | (x, Certainty::Yes) => x,
            (Certainty::Maybe(MaybeCause::Overflow), _) | (_, Certainty::Maybe(MaybeCause::Overflow)) => Certainty::Maybe(MaybeCause::Overflow),
            (x, _) => x,
        }
    }
}

/// What a proof leaves: how sure it is, what the variables of the goal
/// became, and the goals left for the caller (design: `ExternalConstraints`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Solution {
    pub certainty: Certainty,
    /// (variable, value) pairs, for the variables of the goal.
    pub var_values: Vec<(u32, Ty)>,
    pub nested: Vec<Goal>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Response {
    /// It cannot hold.
    No,
    Ok(Solution),
}

impl Response {
    pub fn yes() -> Response {
        Response::Ok(Solution { certainty: Certainty::Yes, var_values: Vec::new(), nested: Vec::new() })
    }

    pub fn maybe(c: MaybeCause) -> Response {
        Response::Ok(Solution { certainty: Certainty::Maybe(c), var_values: Vec::new(), nested: Vec::new() })
    }

    pub fn certainty(&self) -> Option<Certainty> {
        match self {
            Response::No => None,
            Response::Ok(s) => Some(s.certainty),
        }
    }

    pub fn is_yes(&self) -> bool {
        self.certainty() == Some(Certainty::Yes)
    }

    pub fn is_no(&self) -> bool {
        matches!(self, Response::No)
    }
}
