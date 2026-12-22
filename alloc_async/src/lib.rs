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
mod btreeset;
mod budget;
mod deque;
mod hash;
mod hashset;
mod meter;
mod raw;
mod string;
mod sysmem;
mod vec;

pub use budget::{Acquire, Budget, OverBudget, global};
pub use btree::{ABTreeMap, ENTRY_OVERHEAD};
pub use btreeset::ABTreeSet;
pub mod btree_map {
    //! Types named in the signatures of [`ABTreeMap`](crate::ABTreeMap).
    pub use crate::btree::{Entry, IntoIter, OccupiedEntry, VacantEntry};
}
pub mod btree_set {
    //! Types named in the signatures of [`ABTreeSet`](crate::ABTreeSet).
    pub use crate::btreeset::IntoIter;
}
pub use deque::AVecDeque;
pub use hash::{AHashMap, FxBuildHasher, FxHasher};
pub use raw::GroupKind;
pub use hashset::AHashSet;
pub mod hash_set {
    //! Types named in the signatures of [`AHashSet`](crate::AHashSet).
    pub use crate::hashset::{Drain, IntoIter, Iter};
}
pub mod hash_map {
    //! Types named in the signatures of [`AHashMap`](crate::AHashMap).
    pub use crate::hash::{Drain, Entry, IntoIter, Iter, IterMut, Keys, OccupiedEntry, VacantEntry, Values, ValuesMut};
}
pub use string::AString;
pub use sysmem::physical_memory;
pub use vec::AVec;
