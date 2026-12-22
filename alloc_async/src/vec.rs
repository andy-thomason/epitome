use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::mem::size_of;
use std::ops::{Deref, DerefMut};

const FLOOR: usize = 4;

/// A `Vec` whose capacity is charged to a [`Budget`].
pub struct AVec<T> {
    v: Vec<T>,
    meter: Meter, // last: drops after `v`
}

impl<T> AVec<T> {
    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }

    /// Charge a specific budget.
    pub fn new_in(budget: &'static Budget) -> Self {
        AVec { v: Vec::new(), meter: Meter::new(budget) }
    }

    pub async fn with_capacity(cap: usize) -> Result<Self, OverBudget> {
        Self::with_capacity_in(crate::global(), cap).await
    }

    pub async fn with_capacity_in(budget: &'static Budget, cap: usize) -> Result<Self, OverBudget> {
        let mut a = Self::new_in(budget);
        a.reserve(cap).await?;
        Ok(a)
    }

    pub fn budget(&self) -> &'static Budget {
        self.meter.budget()
    }
    pub fn capacity(&self) -> usize {
        self.v.capacity()
    }

    fn commit(&mut self, new_cap: usize) {
        self.v.reserve_exact(new_cap - self.v.len());
        self.meter.settle(self.v.capacity().saturating_mul(size_of::<T>()));
    }

    async fn grow_to(&mut self, min_cap: usize) -> Result<(), OverBudget> {
        if min_cap <= self.v.capacity() {
            return Ok(());
        }
        let cap = self.meter.grow(self.v.capacity(), min_cap, size_of::<T>(), FLOOR).await?;
        self.commit(cap);
        Ok(())
    }

    /// Make room for `additional` more elements (exactly, like `reserve_exact`).
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        let need = self.v.len().saturating_add(additional);
        if need <= self.v.capacity() {
            return Ok(());
        }
        self.meter.grow_exact(self.v.capacity(), need, size_of::<T>()).await?;
        self.commit(need);
        Ok(())
    }

    pub async fn push(&mut self, item: T) -> Result<(), OverBudget<T>> {
        if self.grow_to(self.v.len() + 1).await.is_err() {
            return Err(OverBudget(item));
        }
        self.v.push(item);
        Ok(())
    }

    /// Never suspends: hands the item back if growth does not fit right now.
    pub fn try_push(&mut self, item: T) -> Result<(), OverBudget<T>> {
        if self.v.len() == self.v.capacity() {
            match self.meter.try_grow(self.v.capacity(), self.v.len() + 1, size_of::<T>(), FLOOR) {
                Ok(cap) => self.commit(cap),
                Err(_) => return Err(OverBudget(item)),
            }
        }
        self.v.push(item);
        Ok(())
    }

    pub async fn insert(&mut self, index: usize, item: T) -> Result<(), OverBudget<T>> {
        assert!(index <= self.v.len(), "insertion index out of bounds");
        if self.grow_to(self.v.len() + 1).await.is_err() {
            return Err(OverBudget(item));
        }
        self.v.insert(index, item);
        Ok(())
    }

    pub async fn extend_from_slice(&mut self, s: &[T]) -> Result<(), OverBudget>
    where
        T: Clone,
    {
        self.grow_to(self.v.len() + s.len()).await?;
        self.v.extend_from_slice(s);
        Ok(())
    }

    pub async fn resize(&mut self, new_len: usize, value: T) -> Result<(), OverBudget>
    where
        T: Clone,
    {
        self.grow_to(new_len).await?;
        self.v.resize(new_len, value);
        Ok(())
    }

    /// Pushes items one at a time; on failure the item that did not fit is
    /// handed back and the rest of the iterator is left unconsumed.
    pub async fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) -> Result<(), OverBudget<T>> {
        for item in iter {
            self.push(item).await?;
        }
        Ok(())
    }

    // Synchronous: none of these can grow memory.

    pub fn pop(&mut self) -> Option<T> {
        self.v.pop()
    }
    pub fn remove(&mut self, index: usize) -> T {
        self.v.remove(index)
    }
    pub fn swap_remove(&mut self, index: usize) -> T {
        self.v.swap_remove(index)
    }
    pub fn truncate(&mut self, len: usize) {
        self.v.truncate(len)
    }
    pub fn clear(&mut self) {
        self.v.clear()
    }
    /// Give unused capacity back to the budget (waking waiters).
    pub fn shrink_to_fit(&mut self) {
        self.v.shrink_to_fit();
        self.meter.settle(self.v.capacity().saturating_mul(size_of::<T>()));
    }
    pub fn as_slice(&self) -> &[T] {
        &self.v
    }
}

impl<T> Deref for AVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.v
    }
}
impl<T> DerefMut for AVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.v
    }
}
