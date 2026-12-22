use crate::budget::{Budget, OverBudget};
use crate::hash::{self, AHashMap, FxBuildHasher};
use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::iter::FusedIterator;

/// A hash set whose table is charged to a [`Budget`]: an [`AHashMap`] with
/// no values.
pub struct AHashSet<T, S = FxBuildHasher> {
    map: AHashMap<T, (), S>,
}

impl<T> AHashSet<T, FxBuildHasher> {
    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        AHashSet { map: AHashMap::new() }
    }
    pub fn new_in(budget: &'static Budget) -> Self {
        AHashSet { map: AHashMap::new_in(budget) }
    }
}

impl<T: Hash + Eq> AHashSet<T, FxBuildHasher> {
    pub async fn with_capacity(entries: usize) -> Result<Self, OverBudget> {
        Ok(AHashSet { map: AHashMap::with_capacity(entries).await? })
    }
    pub async fn with_capacity_in(budget: &'static Budget, entries: usize) -> Result<Self, OverBudget> {
        Ok(AHashSet { map: AHashMap::with_capacity_in(budget, entries).await? })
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
}

impl<T, S> AHashSet<T, S> {
    pub fn with_hasher(hasher: S) -> Self {
        AHashSet { map: AHashMap::with_hasher(hasher) }
    }
    pub fn with_hasher_in(budget: &'static Budget, hasher: S) -> Self {
        AHashSet { map: AHashMap::with_hasher_in(budget, hasher) }
    }
    pub fn hasher(&self) -> &S {
        self.map.hasher()
    }
    pub fn budget(&self) -> &'static Budget {
        self.map.budget()
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn capacity(&self) -> usize {
        self.map.capacity()
    }
    pub fn iter(&self) -> Iter<'_, T> {
        Iter(self.map.keys())
    }
    pub fn clear(&mut self) {
        self.map.clear()
    }
    pub fn drain(&mut self) -> Drain<'_, T> {
        Drain(self.map.drain())
    }
}

impl<T: Hash + Eq, S: BuildHasher> AHashSet<T, S> {
    /// Drop all elements and return the table's memory to the budget.
    pub fn clear_and_shrink(&mut self) {
        self.map.clear_and_shrink()
    }
}

impl<T: Hash + Eq, S: BuildHasher> AHashSet<T, S> {
    pub fn contains<Q>(&self, v: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.contains_key(v)
    }
    pub fn get<Q>(&self, v: &Q) -> Option<&T>
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.get_key_value(v).map(|(k, _)| k)
    }

    /// Insert, waiting for memory. Returns whether the value was new; if it
    /// was already present nothing changes. On failure the value is handed back.
    pub async fn insert(&mut self, v: T) -> Result<bool, OverBudget<T>> {
        if self.map.contains_key(&v) {
            return Ok(false);
        }
        match self.map.insert(v, ()).await {
            Ok(_) => Ok(true),
            Err(OverBudget((v, ()))) => Err(OverBudget(v)),
        }
    }

    /// Never suspends.
    pub fn try_insert(&mut self, v: T) -> Result<bool, OverBudget<T>> {
        if self.map.contains_key(&v) {
            return Ok(false);
        }
        match self.map.try_insert(v, ()) {
            Ok(_) => Ok(true),
            Err(OverBudget((v, ()))) => Err(OverBudget(v)),
        }
    }

    /// Insert, replacing an equal element and returning it.
    pub async fn replace(&mut self, v: T) -> Result<Option<T>, OverBudget<T>> {
        match self.map.remove_entry(&v) {
            // The slot just freed guarantees room, so this never grows.
            Some((old, ())) => {
                let _ = self.map.try_insert(v, ());
                Ok(Some(old))
            }
            None => self.insert(v).await.map(|_| None),
        }
    }

    pub fn remove<Q>(&mut self, v: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.remove(v).is_some()
    }
    pub fn take<Q>(&mut self, v: &Q) -> Option<T>
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.remove_entry(v).map(|(k, ())| k)
    }
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut f: F) {
        self.map.retain(|k, _| f(k))
    }

    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        self.map.reserve(additional).await
    }
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        self.map.try_reserve(additional)
    }
    pub fn shrink_to_fit(&mut self) {
        self.map.shrink_to_fit()
    }
    pub fn shrink_to(&mut self, min_capacity: usize) {
        self.map.shrink_to(min_capacity)
    }

    pub async fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) -> Result<(), OverBudget<T>> {
        let iter = iter.into_iter();
        let (lo, _) = iter.size_hint();
        let _ = self.try_reserve(if self.is_empty() { lo } else { lo.div_ceil(2) });
        for v in iter {
            self.insert(v).await?;
        }
        Ok(())
    }

    pub fn try_clone(&self) -> Result<Self, OverBudget>
    where
        T: Clone,
        S: Clone,
    {
        Ok(AHashSet { map: self.map.try_clone()? })
    }
    pub async fn clone_async(&self) -> Result<Self, OverBudget>
    where
        T: Clone,
        S: Clone,
    {
        Ok(AHashSet { map: self.map.clone_async().await? })
    }

    // Set algebra: lazy, borrowing, never allocating.

    pub fn difference<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = &'a T> + 'a {
        self.iter().filter(move |v| !other.contains(*v))
    }
    pub fn intersection<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = &'a T> + 'a {
        self.iter().filter(move |v| other.contains(*v))
    }
    pub fn symmetric_difference<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = &'a T> + 'a {
        self.difference(other).chain(other.difference(self))
    }
    pub fn union<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = &'a T> + 'a {
        self.iter().chain(other.difference(self))
    }
    pub fn is_subset(&self, other: &Self) -> bool {
        self.len() <= other.len() && self.iter().all(|v| other.contains(v))
    }
    pub fn is_superset(&self, other: &Self) -> bool {
        other.is_subset(self)
    }
    pub fn is_disjoint(&self, other: &Self) -> bool {
        self.iter().all(|v| !other.contains(v))
    }
}

pub struct Iter<'a, T>(hash::Keys<'a, T, ()>);
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<T> ExactSizeIterator for Iter<'_, T> {}

pub struct IntoIter<T>(hash::IntoIter<T, ()>);
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.next().map(|(k, ())| k)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<T> ExactSizeIterator for IntoIter<T> {}
impl<T> FusedIterator for IntoIter<T> {}

pub struct Drain<'a, T>(hash::Drain<'a, T, ()>);
impl<T> Iterator for Drain<'_, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.next().map(|(k, ())| k)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<T> ExactSizeIterator for Drain<'_, T> {}

impl<T, S> IntoIterator for AHashSet<T, S> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        IntoIter(self.map.into_iter())
    }
}
impl<'a, T, S> IntoIterator for &'a AHashSet<T, S> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

impl<T, S: Default> Default for AHashSet<T, S> {
    fn default() -> Self {
        AHashSet { map: AHashMap::default() }
    }
}
impl<T: fmt::Debug, S> fmt::Debug for AHashSet<T, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}
impl<T: Hash + Eq, S: BuildHasher> PartialEq for AHashSet<T, S> {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
    }
}
impl<T: Hash + Eq, S: BuildHasher> Eq for AHashSet<T, S> {}
