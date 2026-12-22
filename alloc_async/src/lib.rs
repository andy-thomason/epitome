//! Containers whose growth is protected by a shared memory budget.
//!
//! A [`Budget`] holds an atomic count of bytes in use and a limit. Every
//! container method that can extend memory is `async`: it reserves the bytes
//! first and, if the budget is full, returns `Poll::Pending` until another
//! container frees memory. Methods that only read or shrink stay synchronous.
//!
//! Accounting is by capacity, since that is what is actually held: `pop`
//! does not give memory back, `shrink_to_fit` and dropping do.

mod budget;
mod hash;
mod vec;

pub use budget::{Acquire, Budget, OverBudget};
pub use hash::{AHashMap, FxHasher};
pub use vec::AVec;
