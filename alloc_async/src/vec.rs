use crate::budget::{Budget, OverBudget};
use std::mem::size_of;
use std::ops::{Deref, DerefMut};

/// A `Vec` whose capacity is charged to a [`Budget`].
pub struct AVec<T> {
    v: Vec<T>,
    budget: Budget,
    /// Bytes charged: always `v.capacity() * size_of::<T>()` between calls.
    charged: usize,
}

impl<T> AVec<T> {
    pub fn new(budget: &Budget) -> Self {
        AVec { v: Vec::new(), budget: budget.clone(), charged: 0 }
    }

    pub async fn with_capacity(budget: &Budget, cap: usize) -> Result<Self, OverBudget> {
        let mut a = Self::new(budget);
        a.reserve(cap).await?;
        Ok(a)
    }

    pub fn budget(&self) -> &Budget {
        &self.budget
    }
    pub fn capacity(&self) -> usize {
        self.v.capacity()
    }

    /// Bring the charge in line with the capacity the allocator really gave.
    fn settle(&mut self) {
        let actual = self.v.capacity().saturating_mul(size_of::<T>());
        if actual > self.charged {
            self.budget.force_acquire(actual - self.charged);
        } else {
            self.budget.release(self.charged - actual);
        }
        self.charged = actual;
    }

    fn target_cap(&self, min_cap: usize) -> usize {
        min_cap.max(self.v.capacity().saturating_mul(2)).max(4)
    }

    fn bytes_for(&self, new_cap: usize) -> usize {
        (new_cap - self.v.capacity()).saturating_mul(size_of::<T>())
    }

    /// Allocate to `new_cap` after its extra bytes were acquired.
    fn commit(&mut self, new_cap: usize, acquired: usize) {
        self.charged += acquired;
        self.v.reserve_exact(new_cap - self.v.len());
        self.settle();
    }

    /// Make room for `min_cap` elements in total. Takes the amortised
    /// (doubled) size if it fits right now, else just what is needed.
    async fn grow_to(&mut self, min_cap: usize) -> Result<(), OverBudget> {
        if min_cap <= self.v.capacity() {
            return Ok(());
        }
        let want = self.target_cap(min_cap);
        let want_bytes = self.bytes_for(want);
        if self.budget.try_acquire(want_bytes).is_ok() {
            self.commit(want, want_bytes);
            return Ok(());
        }
        let need_bytes = self.bytes_for(min_cap);
        self.budget.acquire(need_bytes).await?;
        // No await from here on, so a cancelled call never leaks a charge.
        self.commit(min_cap, need_bytes);
        Ok(())
    }

    /// Make room for `additional` more elements (exactly, like `reserve_exact`).
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        let need = self.v.len().saturating_add(additional);
        if need <= self.v.capacity() {
            return Ok(());
        }
        let bytes = self.bytes_for(need);
        self.budget.acquire(bytes).await?;
        self.commit(need, bytes);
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
            let min = self.v.len() + 1;
            let want = self.target_cap(min);
            let (cap, bytes) = if self.budget.try_acquire(self.bytes_for(want)).is_ok() {
                (want, self.bytes_for(want))
            } else if self.budget.try_acquire(self.bytes_for(min)).is_ok() {
                (min, self.bytes_for(min))
            } else {
                return Err(OverBudget(item));
            };
            self.commit(cap, bytes);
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

    /// Pushes items one at a time; on failure the rest of the iterator is
    /// left unconsumed beyond the item that did not fit.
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
        self.settle();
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

impl<T> Drop for AVec<T> {
    fn drop(&mut self) {
        // Free the memory first, then tell the budget.
        self.v = Vec::new();
        self.budget.release(std::mem::take(&mut self.charged));
    }
}
