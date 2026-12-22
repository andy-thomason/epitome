use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::borrow::Borrow;
use std::collections::{BTreeMap, btree_map};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::size_of;
use std::ops::{Index, RangeBounds};

/// Bytes charged per entry beyond the key and value themselves: an estimate
/// of the share of node headers, child pointers and slack. `std`'s B-tree
/// allocates nodes of up to 11 entries, so this is approximate; the charge is
/// exactly balanced (every insert is refunded by its remove), but it is not
/// the allocator's true byte count.
pub const ENTRY_OVERHEAD: usize = 8;

/// A `BTreeMap` charged to a [`Budget`] at a fixed estimated cost per entry.
pub struct ABTreeMap<K, V> {
    m: BTreeMap<K, V>,
    meter: Meter, // last: drops after `m`
}

impl<K, V> ABTreeMap<K, V> {
    /// Bytes charged for one entry.
    pub const fn entry_cost() -> usize {
        size_of::<K>() + size_of::<V>() + ENTRY_OVERHEAD
    }

    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }

    /// Charge a specific budget.
    pub fn new_in(budget: &'static Budget) -> Self {
        ABTreeMap { m: BTreeMap::new(), meter: Meter::new(budget) }
    }
    pub fn budget(&self) -> &'static Budget {
        self.meter.budget()
    }
    pub fn len(&self) -> usize {
        self.m.len()
    }
    pub fn is_empty(&self) -> bool {
        self.m.is_empty()
    }
    pub fn iter(&self) -> btree_map::Iter<'_, K, V> {
        self.m.iter()
    }
    pub fn iter_mut(&mut self) -> btree_map::IterMut<'_, K, V> {
        self.m.iter_mut()
    }
    pub fn keys(&self) -> btree_map::Keys<'_, K, V> {
        self.m.keys()
    }
    pub fn values(&self) -> btree_map::Values<'_, K, V> {
        self.m.values()
    }
    pub fn values_mut(&mut self) -> btree_map::ValuesMut<'_, K, V> {
        self.m.values_mut()
    }
    pub fn into_keys(self) -> impl Iterator<Item = K> {
        self.into_iter().map(|(k, _)| k)
    }
    pub fn into_values(self) -> impl Iterator<Item = V> {
        self.into_iter().map(|(_, v)| v)
    }
    pub fn clear(&mut self) {
        self.m.clear();
        self.meter.refund(usize::MAX);
    }
}

impl<K: Ord, V> ABTreeMap<K, V> {
    pub fn first_key_value(&self) -> Option<(&K, &V)> {
        self.m.first_key_value()
    }
    pub fn last_key_value(&self) -> Option<(&K, &V)> {
        self.m.last_key_value()
    }
    pub fn get<Q>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.m.get(k)
    }
    pub fn get_key_value<Q>(&self, k: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.m.get_key_value(k)
    }
    pub fn get_mut<Q>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.m.get_mut(k)
    }
    pub fn contains_key<Q>(&self, k: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.m.contains_key(k)
    }
    pub fn range<Q, R>(&self, r: R) -> btree_map::Range<'_, K, V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        R: RangeBounds<Q>,
    {
        self.m.range(r)
    }
    pub fn range_mut<Q, R>(&mut self, r: R) -> btree_map::RangeMut<'_, K, V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        R: RangeBounds<Q>,
    {
        self.m.range_mut(r)
    }

    /// Insert, suspending while the entry's cost does not fit. Replacing an
    /// existing key costs nothing. On failure the pair is handed back.
    pub async fn insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if let Some(slot) = self.m.get_mut(&k) {
            return Ok(Some(std::mem::replace(slot, v)));
        }
        if self.meter.charge(Self::entry_cost()).await.is_err() {
            return Err(OverBudget((k, v)));
        }
        self.m.insert(k, v);
        Ok(None)
    }

    /// Never suspends.
    pub fn try_insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if let Some(slot) = self.m.get_mut(&k) {
            return Ok(Some(std::mem::replace(slot, v)));
        }
        if self.meter.try_charge(Self::entry_cost()).is_err() {
            return Err(OverBudget((k, v)));
        }
        self.m.insert(k, v);
        Ok(None)
    }

    pub async fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) -> Result<(), OverBudget<(K, V)>> {
        for (k, v) in iter {
            self.insert(k, v).await?;
        }
        Ok(())
    }

    /// Build a map from an iterator, waiting for memory as needed.
    pub async fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Result<Self, OverBudget<(K, V)>> {
        Self::from_iter_in(crate::global(), iter).await
    }

    pub async fn from_iter_in<I: IntoIterator<Item = (K, V)>>(
        budget: &'static Budget,
        iter: I,
    ) -> Result<Self, OverBudget<(K, V)>> {
        let mut m = Self::new_in(budget);
        m.extend(iter).await?;
        Ok(m)
    }

    /// Move every entry of `other` into `self`, waiting for memory. Later
    /// values replace earlier ones, as in `BTreeMap::append`. On failure the
    /// entry that did not fit is handed back; entries already moved stay in
    /// `self` and the rest stay in `other`.
    pub async fn append(&mut self, other: &mut Self) -> Result<(), OverBudget<(K, V)>> {
        while let Some((k, v)) = other.pop_first() {
            self.insert(k, v).await?;
        }
        Ok(())
    }

    /// Split at `key`: entries `>= key` move to the returned map. The memory
    /// only moves, so this never waits and never fails; the charge moves too.
    pub fn split_off<Q>(&mut self, key: &Q) -> Self
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let tail = self.m.split_off(key);
        let bytes = tail.len() * Self::entry_cost();
        let mut meter = Meter::new(self.meter.budget());
        meter.settle(bytes);
        self.meter.refund(bytes);
        ABTreeMap { m: tail, meter }
    }

    /// Removing frees the entry's charge at once (the allocator may keep the
    /// node until it empties; the estimate follows entries, not nodes).
    pub fn remove<Q>(&mut self, k: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.remove_entry(k).map(|(_, v)| v)
    }
    pub fn remove_entry<Q>(&mut self, k: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let kv = self.m.remove_entry(k)?;
        self.meter.refund(Self::entry_cost());
        Some(kv)
    }
    pub fn pop_first(&mut self) -> Option<(K, V)> {
        let kv = self.m.pop_first()?;
        self.meter.refund(Self::entry_cost());
        Some(kv)
    }
    pub fn pop_last(&mut self) -> Option<(K, V)> {
        let kv = self.m.pop_last()?;
        self.meter.refund(Self::entry_cost());
        Some(kv)
    }
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, f: F) {
        let before = self.m.len();
        self.m.retain(f);
        self.meter.refund((before - self.m.len()) * Self::entry_cost());
    }

    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        let ABTreeMap { m, meter } = self;
        match m.entry(key) {
            btree_map::Entry::Occupied(inner) => Entry::Occupied(OccupiedEntry { inner, meter }),
            btree_map::Entry::Vacant(inner) => Entry::Vacant(VacantEntry { inner, meter }),
        }
    }
    pub fn first_entry(&mut self) -> Option<OccupiedEntry<'_, K, V>> {
        let ABTreeMap { m, meter } = self;
        m.first_entry().map(|inner| OccupiedEntry { inner, meter })
    }
    pub fn last_entry(&mut self) -> Option<OccupiedEntry<'_, K, V>> {
        let ABTreeMap { m, meter } = self;
        m.last_entry().map(|inner| OccupiedEntry { inner, meter })
    }

    /// Copy the map without waiting.
    pub fn try_clone(&self) -> Result<Self, OverBudget>
    where
        K: Clone,
        V: Clone,
    {
        let mut meter = Meter::new(self.meter.budget());
        meter.try_charge(self.len() * Self::entry_cost())?;
        Ok(ABTreeMap { m: self.m.clone(), meter })
    }

    /// Copy the map, waiting for memory.
    pub async fn clone_async(&self) -> Result<Self, OverBudget>
    where
        K: Clone,
        V: Clone,
    {
        let mut meter = Meter::new(self.meter.budget());
        meter.charge(self.len() * Self::entry_cost()).await?;
        Ok(ABTreeMap { m: self.m.clone(), meter })
    }
}

// --- the entry API ---------------------------------------------------------

/// A view into one key of an [`ABTreeMap`], occupied or vacant.
pub enum Entry<'a, K, V> {
    Occupied(OccupiedEntry<'a, K, V>),
    Vacant(VacantEntry<'a, K, V>),
}

pub struct OccupiedEntry<'a, K, V> {
    inner: btree_map::OccupiedEntry<'a, K, V>,
    meter: &'a mut Meter,
}

pub struct VacantEntry<'a, K, V> {
    inner: btree_map::VacantEntry<'a, K, V>,
    meter: &'a mut Meter,
}

impl<'a, K: Ord, V> Entry<'a, K, V> {
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(e) => e.key(),
            Entry::Vacant(e) => e.key(),
        }
    }

    pub fn and_modify<F: FnOnce(&mut V)>(mut self, f: F) -> Self {
        if let Entry::Occupied(e) = &mut self {
            f(e.get_mut());
        }
        self
    }

    /// Insert `default` if vacant (waiting for memory), and return the value.
    pub async fn or_insert(self, default: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        match self {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => e.insert(default).await,
        }
    }

    /// Like `or_insert`, but `f` runs only once the memory is secured.
    pub async fn or_insert_with<F: FnOnce() -> V>(self, f: F) -> Result<&'a mut V, OverBudget<K>> {
        match self {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => e.insert_with(f).await,
        }
    }

    pub async fn or_insert_with_key<F: FnOnce(&K) -> V>(self, f: F) -> Result<&'a mut V, OverBudget<K>> {
        match self {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => {
                if e.meter.charge(ABTreeMap::<K, V>::entry_cost()).await.is_err() {
                    return Err(OverBudget(e.inner.into_key()));
                }
                let v = f(e.inner.key());
                Ok(e.inner.insert(v))
            }
        }
    }

    pub async fn or_default(self) -> Result<&'a mut V, OverBudget<K>>
    where
        V: Default,
    {
        self.or_insert_with(V::default).await
    }

    /// Never suspends.
    pub fn try_or_insert(self, default: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        match self {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => e.try_insert(default),
        }
    }
}

impl<'a, K: Ord, V> OccupiedEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        self.inner.key()
    }
    pub fn get(&self) -> &V {
        self.inner.get()
    }
    pub fn get_mut(&mut self) -> &mut V {
        self.inner.get_mut()
    }
    pub fn into_mut(self) -> &'a mut V {
        self.inner.into_mut()
    }
    pub fn insert(&mut self, v: V) -> V {
        self.inner.insert(v)
    }
    pub fn remove(self) -> V {
        self.remove_entry().1
    }
    pub fn remove_entry(self) -> (K, V) {
        let kv = self.inner.remove_entry();
        self.meter.refund(ABTreeMap::<K, V>::entry_cost());
        kv
    }
}

impl<'a, K: Ord, V> VacantEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        self.inner.key()
    }
    pub fn into_key(self) -> K {
        self.inner.into_key()
    }

    /// Insert, waiting for memory. On failure the pair is handed back.
    pub async fn insert(self, v: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        if self.meter.charge(ABTreeMap::<K, V>::entry_cost()).await.is_err() {
            return Err(OverBudget((self.inner.into_key(), v)));
        }
        Ok(self.inner.insert(v))
    }

    /// Wait for memory first, then build the value with `f`.
    pub async fn insert_with<F: FnOnce() -> V>(self, f: F) -> Result<&'a mut V, OverBudget<K>> {
        if self.meter.charge(ABTreeMap::<K, V>::entry_cost()).await.is_err() {
            return Err(OverBudget(self.inner.into_key()));
        }
        Ok(self.inner.insert(f()))
    }

    /// Never suspends.
    pub fn try_insert(self, v: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        if self.meter.try_charge(ABTreeMap::<K, V>::entry_cost()).is_err() {
            return Err(OverBudget((self.inner.into_key(), v)));
        }
        Ok(self.inner.insert(v))
    }
}

// --- iteration and traits --------------------------------------------------

/// Owning iterator. Keeps the entries' charge until it is dropped.
pub struct IntoIter<K, V> {
    inner: btree_map::IntoIter<K, V>,
    _meter: Meter, // last: the nodes are freed first
}
impl<K, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<(K, V)> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
impl<K, V> DoubleEndedIterator for IntoIter<K, V> {
    fn next_back(&mut self) -> Option<(K, V)> {
        self.inner.next_back()
    }
}
impl<K, V> ExactSizeIterator for IntoIter<K, V> {}

impl<K, V> IntoIterator for ABTreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;
    fn into_iter(self) -> IntoIter<K, V> {
        let ABTreeMap { m, meter } = self;
        IntoIter { inner: m.into_iter(), _meter: meter }
    }
}
impl<'a, K, V> IntoIterator for &'a ABTreeMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = btree_map::Iter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.m.iter()
    }
}
impl<'a, K, V> IntoIterator for &'a mut ABTreeMap<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = btree_map::IterMut<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.m.iter_mut()
    }
}

impl<K, V> Default for ABTreeMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for ABTreeMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.m.iter()).finish()
    }
}
impl<K: PartialEq, V: PartialEq> PartialEq for ABTreeMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.m == other.m
    }
}
impl<K: Eq, V: Eq> Eq for ABTreeMap<K, V> {}
impl<K: PartialOrd, V: PartialOrd> PartialOrd for ABTreeMap<K, V> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.m.partial_cmp(&other.m)
    }
}
impl<K: Ord, V: Ord> Ord for ABTreeMap<K, V> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.m.cmp(&other.m)
    }
}
impl<K: Hash, V: Hash> Hash for ABTreeMap<K, V> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.m.hash(state)
    }
}
impl<K, Q, V> Index<&Q> for ABTreeMap<K, V>
where
    K: Ord + Borrow<Q>,
    Q: Ord + ?Sized,
{
    type Output = V;
    fn index(&self, k: &Q) -> &V {
        self.m.get(k).expect("no entry found for key")
    }
}
