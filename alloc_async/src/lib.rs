//! Containers whose growth is protected by a shared memory budget.
//!
//! `Type::new()` charges the process-wide [`global`] budget (unlimited until
//! you set a limit); `Type::new_in(&BUDGET)` charges a budget of your own.
//!
//! A [`Budget`] holds an atomic count of bytes in use and a limit. Every
//! container method that can extend memory is `async`: it reserves the bytes
//! first and, if the budget is full, returns `Poll::Pending` until another
//! container frees memory. Methods that only read or shrink stay synchronous.
//!
//! Accounting is by capacity, since that is what is actually held: `pop`
//! does not give memory back, `shrink_to_fit` and dropping do. The exception
//! is [`ABTreeMap`], whose nodes are private to `std`: it charges an
//! estimated fixed cost per entry instead.

mod btree;
mod budget;
mod deque;
mod hash;
mod meter;
mod string;
mod sysmem;
mod vec;

pub use budget::{Acquire, Budget, OverBudget, global};
pub use btree::{ABTreeMap, ENTRY_OVERHEAD};
pub use deque::AVecDeque;
pub use hash::{AHashMap, FxHasher};
pub use string::AString;
pub use sysmem::physical_memory;
pub use vec::AVec;
