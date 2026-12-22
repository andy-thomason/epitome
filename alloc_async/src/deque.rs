use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::collections::VecDeque;
use std::mem::size_of;

const FLOOR: usize = 4;

/// A `VecDeque` whose capacity is charged to a [`Budget`].
pub struct AVecDeque<T> {
    d: VecDeque<T>,
    meter: Meter, // last: drops after `d`
}

impl<T> AVecDeque<T> {
    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }

    /// Charge a specific budget.
    pub fn new_in(budget: &'static Budget) -> Self {
        AVecDeque { d: VecDeque::new(), meter: Meter::new(budget) }
    }

    pub fn capacity(&self) -> usize {
        self.d.capacity()
    }

    fn commit(&mut self, new_cap: usize) {
        self.d.reserve_exact(new_cap - self.d.len());
        self.meter.settle(self.d.capacity().saturating_mul(size_of::<T>()));
    }

    async fn grow_to(&mut self, min_cap: usize) -> Result<(), OverBudget> {
        if min_cap <= self.d.capacity() {
            return Ok(());
        }
        let cap = self.meter.grow(self.d.capacity(), min_cap, size_of::<T>(), FLOOR).await?;
        self.commit(cap);
        Ok(())
    }

    fn try_grow_one(&mut self) -> Result<(), OverBudget> {
        if self.d.len() == self.d.capacity() {
            let cap = self.meter.try_grow(self.d.capacity(), self.d.len() + 1, size_of::<T>(), FLOOR)?;
            self.commit(cap);
        }
        Ok(())
    }

    /// Make room for `additional` more elements (exactly).
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        let need = self.d.len().saturating_add(additional);
        if need <= self.d.capacity() {
            return Ok(());
        }
        self.meter.grow_exact(self.d.capacity(), need, size_of::<T>()).await?;
        self.commit(need);
        Ok(())
    }

    pub async fn push_back(&mut self, item: T) -> Result<(), OverBudget<T>> {
        if self.grow_to(self.d.len() + 1).await.is_err() {
            return Err(OverBudget(item));
        }
        self.d.push_back(item);
        Ok(())
    }
    pub async fn push_front(&mut self, item: T) -> Result<(), OverBudget<T>> {
        if self.grow_to(self.d.len() + 1).await.is_err() {
            return Err(OverBudget(item));
        }
        self.d.push_front(item);
        Ok(())
    }
    pub fn try_push_back(&mut self, item: T) -> Result<(), OverBudget<T>> {
        if self.try_grow_one().is_err() {
            return Err(OverBudget(item));
        }
        self.d.push_back(item);
        Ok(())
    }
    pub fn try_push_front(&mut self, item: T) -> Result<(), OverBudget<T>> {
        if self.try_grow_one().is_err() {
            return Err(OverBudget(item));
        }
        self.d.push_front(item);
        Ok(())
    }
    pub async fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) -> Result<(), OverBudget<T>> {
        for item in iter {
            self.push_back(item).await?;
        }
        Ok(())
    }

    // Synchronous.

    pub fn pop_front(&mut self) -> Option<T> {
        self.d.pop_front()
    }
    pub fn pop_back(&mut self) -> Option<T> {
        self.d.pop_back()
    }
    pub fn front(&self) -> Option<&T> {
        self.d.front()
    }
    pub fn back(&self) -> Option<&T> {
        self.d.back()
    }
    pub fn get(&self, i: usize) -> Option<&T> {
        self.d.get(i)
    }
    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        self.d.get_mut(i)
    }
    pub fn len(&self) -> usize {
        self.d.len()
    }
    pub fn is_empty(&self) -> bool {
        self.d.is_empty()
    }
    pub fn iter(&self) -> std::collections::vec_deque::Iter<'_, T> {
        self.d.iter()
    }
    pub fn as_slices(&self) -> (&[T], &[T]) {
        self.d.as_slices()
    }
    pub fn truncate(&mut self, len: usize) {
        self.d.truncate(len)
    }
    pub fn clear(&mut self) {
        self.d.clear()
    }
    /// Give unused capacity back to the budget (waking waiters).
    pub fn shrink_to_fit(&mut self) {
        self.d.shrink_to_fit();
        self.meter.settle(self.d.capacity().saturating_mul(size_of::<T>()));
    }
}
