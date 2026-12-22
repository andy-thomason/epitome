use crate::btree::ENTRY_OVERHEAD;
use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::borrow::Borrow;
use std::collections::{BTreeSet, btree_set};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::size_of;
use std::ops::RangeBounds;

/// A `BTreeSet` charged to a [`Budget`] at a fixed estimated cost per
/// element (see [`ENTRY_OVERHEAD`]).
pub struct ABTreeSet<T> {
    s: BTreeSet<T>,
    meter: Meter, // last: drops after `s`
}

impl<T> ABTreeSet<T> {
    /// Bytes charged for one element.
    pub const fn entry_cost() -> usize {
        size_of::<T>() + ENTRY_OVERHEAD
    }

    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }
    pub fn new_in(budget: &'static Budget) -> Self {
        ABTreeSet { s: BTreeSet::new(), meter: Meter::new(budget) }
    }
    pub fn budget(&self) -> &'static Budget {
        self.meter.budget()
    }
    pub fn len(&self) -> usize {
        self.s.len()
    }
    pub fn is_empty(&self) -> bool {
        self.s.is_empty()
    }
    pub fn iter(&self) -> btree_set::Iter<'_, T> {
        self.s.iter()
    }
    pub fn clear(&mut self) {
        self.s.clear();
        self.meter.refund(usize::MAX);
    }
}

impl<T: Ord> ABTreeSet<T> {
    pub fn first(&self) -> Option<&T> {
        self.s.first()
    }
    pub fn last(&self) -> Option<&T> {
        self.s.last()
    }
    pub fn contains<Q>(&self, v: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.s.contains(v)
    }
    pub fn get<Q>(&self, v: &Q) -> Option<&T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.s.get(v)
    }
    pub fn range<K, R>(&self, r: R) -> btree_set::Range<'_, T>
    where
        K: Ord + ?Sized,
        T: Borrow<K>,
        R: RangeBounds<K>,
    {
        self.s.range(r)
    }

    /// Insert, waiting for memory. Returns whether the value was new. On
    /// failure the value is handed back.
    pub async fn insert(&mut self, v: T) -> Result<bool, OverBudget<T>> {
        if self.s.contains(&v) {
            return Ok(false);
        }
        if self.meter.charge(Self::entry_cost()).await.is_err() {
            return Err(OverBudget(v));
        }
        self.s.insert(v);
        Ok(true)
    }

    /// Never suspends.
    pub fn try_insert(&mut self, v: T) -> Result<bool, OverBudget<T>> {
        if self.s.contains(&v) {
            return Ok(false);
        }
        if self.meter.try_charge(Self::entry_cost()).is_err() {
            return Err(OverBudget(v));
        }
        self.s.insert(v);
        Ok(true)
    }

    /// Insert, replacing an equal element and returning it.
    pub async fn replace(&mut self, v: T) -> Result<Option<T>, OverBudget<T>> {
        if self.s.contains(&v) {
            return Ok(self.s.replace(v));
        }
        self.insert(v).await.map(|_| None)
    }

    pub async fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) -> Result<(), OverBudget<T>> {
        for v in iter {
            self.insert(v).await?;
        }
        Ok(())
    }

    pub async fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Result<Self, OverBudget<T>> {
        Self::from_iter_in(crate::global(), iter).await
    }
    pub async fn from_iter_in<I: IntoIterator<Item = T>>(
        budget: &'static Budget,
        iter: I,
    ) -> Result<Self, OverBudget<T>> {
        let mut s = Self::new_in(budget);
        s.extend(iter).await?;
        Ok(s)
    }

    /// Move every element of `other` into `self`, waiting for memory. On
    /// failure the element that did not fit is handed back.
    pub async fn append(&mut self, other: &mut Self) -> Result<(), OverBudget<T>> {
        while let Some(v) = other.pop_first() {
            self.insert(v).await?;
        }
        Ok(())
    }

    /// Elements `>= value` move to the returned set; the charge moves too.
    pub fn split_off<Q>(&mut self, value: &Q) -> Self
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let tail = self.s.split_off(value);
        let bytes = tail.len() * Self::entry_cost();
        let mut meter = Meter::new(self.meter.budget());
        meter.settle(bytes);
        self.meter.refund(bytes);
        ABTreeSet { s: tail, meter }
    }

    pub fn remove<Q>(&mut self, v: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let had = self.s.remove(v);
        if had {
            self.meter.refund(Self::entry_cost());
        }
        had
    }
    pub fn take<Q>(&mut self, v: &Q) -> Option<T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let t = self.s.take(v)?;
        self.meter.refund(Self::entry_cost());
        Some(t)
    }
    pub fn pop_first(&mut self) -> Option<T> {
        let t = self.s.pop_first()?;
        self.meter.refund(Self::entry_cost());
        Some(t)
    }
    pub fn pop_last(&mut self) -> Option<T> {
        let t = self.s.pop_last()?;
        self.meter.refund(Self::entry_cost());
        Some(t)
    }
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, f: F) {
        let before = self.s.len();
        self.s.retain(f);
        self.meter.refund((before - self.s.len()) * Self::entry_cost());
    }

    pub fn try_clone(&self) -> Result<Self, OverBudget>
    where
        T: Clone,
    {
        let mut meter = Meter::new(self.meter.budget());
        meter.try_charge(self.len() * Self::entry_cost())?;
        Ok(ABTreeSet { s: self.s.clone(), meter })
    }
    pub async fn clone_async(&self) -> Result<Self, OverBudget>
    where
        T: Clone,
    {
        let mut meter = Meter::new(self.meter.budget());
        meter.charge(self.len() * Self::entry_cost()).await?;
        Ok(ABTreeSet { s: self.s.clone(), meter })
    }

    // Set algebra: lazy and borrowing, in sorted order.

    pub fn difference<'a>(&'a self, other: &'a Self) -> btree_set::Difference<'a, T> {
        self.s.difference(&other.s)
    }
    pub fn intersection<'a>(&'a self, other: &'a Self) -> btree_set::Intersection<'a, T> {
        self.s.intersection(&other.s)
    }
    pub fn symmetric_difference<'a>(&'a self, other: &'a Self) -> btree_set::SymmetricDifference<'a, T> {
        self.s.symmetric_difference(&other.s)
    }
    pub fn union<'a>(&'a self, other: &'a Self) -> btree_set::Union<'a, T> {
        self.s.union(&other.s)
    }
    pub fn is_subset(&self, other: &Self) -> bool {
        self.s.is_subset(&other.s)
    }
    pub fn is_superset(&self, other: &Self) -> bool {
        self.s.is_superset(&other.s)
    }
    pub fn is_disjoint(&self, other: &Self) -> bool {
        self.s.is_disjoint(&other.s)
    }
}

/// Owning iterator. Keeps the elements' charge until it is dropped.
pub struct IntoIter<T> {
    inner: btree_set::IntoIter<T>,
    _meter: Meter,
}
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        self.inner.next_back()
    }
}
impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T> IntoIterator for ABTreeSet<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        let ABTreeSet { s, meter } = self;
        IntoIter { inner: s.into_iter(), _meter: meter }
    }
}
impl<'a, T> IntoIterator for &'a ABTreeSet<T> {
    type Item = &'a T;
    type IntoIter = btree_set::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.s.iter()
    }
}

impl<T> Default for ABTreeSet<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: fmt::Debug> fmt::Debug for ABTreeSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.s.iter()).finish()
    }
}
impl<T: PartialEq> PartialEq for ABTreeSet<T> {
    fn eq(&self, other: &Self) -> bool {
        self.s == other.s
    }
}
impl<T: Eq> Eq for ABTreeSet<T> {}
impl<T: PartialOrd> PartialOrd for ABTreeSet<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.s.partial_cmp(&other.s)
    }
}
impl<T: Ord> Ord for ABTreeSet<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.s.cmp(&other.s)
    }
}
impl<T: Hash> Hash for ABTreeSet<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.s.hash(state)
    }
}
