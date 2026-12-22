use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::borrow::Borrow;
use std::collections::HashMap;
use std::collections::hash_map;
use std::fmt;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::iter::FusedIterator;
use std::ops::Index;

pub use std::collections::hash_map::{Drain, Iter, IterMut, Keys, Values, ValuesMut};

/// Multiply-and-rotate hash: no `RandomState`, no per-map seed. Not
/// resistant to collision attacks, so only for keys you trust.
#[derive(Default, Clone, Copy)]
pub struct FxHasher {
    hash: u64,
}

const K: u64 = 0xf135_7aea_2e62_a9c5;

impl FxHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(26) ^ word).wrapping_mul(K);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for c in &mut chunks {
            self.add(u64::from_le_bytes(c.try_into().unwrap()));
        }
        let rest = chunks.remainder();
        if !rest.is_empty() {
            let mut buf = [0u8; 8];
            buf[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(buf) ^ ((rest.len() as u64) << 56));
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    #[inline]
    fn finish(&self) -> u64 {
        // A multiply leaves its best bits at the top. The table takes the
        // bucket from the low bits and the tag from the top seven, so swing
        // the good high bits down.
        self.hash.rotate_left(26)
    }
}

/// The default hasher: Fx, with no per-map seed.

/// The default hasher: Fx, with no per-map seed.
pub type FxBuildHasher = BuildHasherDefault<FxHasher>;

// --- the table's size, which std does not report ----------------------------
//
// `std`'s `HashMap` is `hashbrown`: one allocation of `buckets` slots plus a
// control byte per bucket plus a trailing group, 7/8 full. It reports its
// capacity (entries held plus entries that still fit) but not the bucket
// count, so the byte count here is rebuilt from the capacity. It is an
// estimate of what the allocator was asked for, exact for today's `std` on
// x86_64 (16-byte groups) and a few bytes off on targets with 8-byte groups.

/// Width of hashbrown's control-byte group, which pads every table.
const GROUP: usize = if cfg!(target_arch = "x86_64") { 16 } else { 8 };

/// Buckets of a table whose full capacity is `cap` (zero if unallocated).
const fn buckets_of_cap(cap: usize) -> usize {
    if cap == 0 {
        0
    } else if cap < 8 {
        cap + 1
    } else {
        cap / 7 * 8
    }
}

/// Entries a table of `buckets` holds before it must grow.
const fn cap_of_buckets(buckets: usize) -> usize {
    if buckets < 8 { buckets.saturating_sub(1) } else { buckets / 8 * 7 }
}

/// Buckets the table is given to hold `cap` entries.
fn buckets_for_cap(cap: usize) -> usize {
    if cap == 0 {
        0
    } else if cap < 4 {
        4
    } else if cap < 8 {
        8
    } else {
        cap.saturating_mul(8).saturating_div(7).checked_next_power_of_two().unwrap_or(usize::MAX)
    }
}

/// Hash map on `std`'s `HashMap` (hashbrown) and an Fx hasher, whose table is
/// charged to a [`Budget`].
///
/// Methods that can grow the table are `async` and have `try_*` forms; the
/// growth is charged *before* the table is allocated, so a full budget
/// suspends the caller instead of allocating. The hasher's low bits pick the
/// bucket and its top seven bits are the tag, so a custom hasher needs
/// well-mixed bits at both ends (the default Fx hasher's are).
pub struct AHashMap<K, V, S = FxBuildHasher> {
    map: HashMap<K, V, S>,
    /// Entries the current allocation holds when full (zero: no allocation).
    /// Tracked here because `std` does not report it.
    full_cap: usize,
    meter: Meter, // last: drops after `map`
}

// --- construction ----------------------------------------------------------

impl<K, V> AHashMap<K, V, FxBuildHasher> {
    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }

    /// Charge a specific budget.
    pub fn new_in(budget: &'static Budget) -> Self {
        Self::with_hasher_in(budget, FxBuildHasher::default())
    }
}

impl<K: Hash + Eq, V> AHashMap<K, V, FxBuildHasher> {
    pub async fn with_capacity(entries: usize) -> Result<Self, OverBudget> {
        Self::with_capacity_in(crate::global(), entries).await
    }

    pub async fn with_capacity_in(budget: &'static Budget, entries: usize) -> Result<Self, OverBudget> {
        let mut m = Self::new_in(budget);
        m.reserve(entries).await?;
        Ok(m)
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
}

impl<K, V, S> AHashMap<K, V, S> {
    /// Bytes a table of `buckets` buckets occupies: the buckets (padded to the
    /// control bytes' alignment), one control byte each, and one trailing
    /// group. This is what the budget is charged. Capacity is 7/8 of the
    /// buckets, or `buckets - 1` below 8.
    pub const fn table_bytes_for(buckets: usize) -> usize {
        if buckets == 0 {
            return 0;
        }
        let align = if align_of::<(K, V)>() > GROUP { align_of::<(K, V)>() } else { GROUP };
        let slots = buckets.saturating_mul(size_of::<(K, V)>());
        slots.saturating_add(align - 1).saturating_div(align).saturating_mul(align).saturating_add(buckets).saturating_add(GROUP)
    }

    /// A map with your own hasher, charging the global budget.
    pub fn with_hasher(hasher: S) -> Self {
        Self::with_hasher_in(crate::global(), hasher)
    }

    pub fn with_hasher_in(budget: &'static Budget, hasher: S) -> Self {
        AHashMap { map: HashMap::with_hasher(hasher), full_cap: 0, meter: Meter::new(budget) }
    }

    pub fn hasher(&self) -> &S {
        self.map.hasher()
    }
    pub fn budget(&self) -> &'static Budget {
        self.meter.budget()
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Entries the map holds plus entries that fit before the table next grows.
    pub fn capacity(&self) -> usize {
        self.map.capacity()
    }
    /// Buckets in the table (zero before the first insert).
    pub fn buckets(&self) -> usize {
        buckets_of_cap(self.full_cap)
    }
    /// Bytes the table holds, which is what this map has charged.
    pub fn table_bytes(&self) -> usize {
        Self::table_bytes_for(self.buckets())
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        self.map.iter()
    }
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        self.map.iter_mut()
    }
    pub fn keys(&self) -> Keys<'_, K, V> {
        self.map.keys()
    }
    pub fn values(&self) -> Values<'_, K, V> {
        self.map.values()
    }
    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        self.map.values_mut()
    }
    pub fn into_keys(self) -> impl Iterator<Item = K> {
        self.into_iter().map(|(k, _)| k)
    }
    pub fn into_values(self) -> impl Iterator<Item = V> {
        self.into_iter().map(|(_, v)| v)
    }

    /// Drop all entries, keeping the table (and its charge).
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// Remove and yield every entry, keeping the (now empty) table.
    pub fn drain(&mut self) -> Drain<'_, K, V> {
        self.map.drain()
    }

    /// Bring the byte charge in line with the table `std` now holds. Called
    /// after anything that can allocate or free the table.
    fn resync(&mut self) {
        let cap = self.map.capacity();
        // A grown or rebuilt table has no tombstones, so its capacity is its
        // full capacity; a table with tombstones reports less than full.
        if cap > self.full_cap {
            self.full_cap = cap;
        }
        self.meter.settle(Self::table_bytes_for(buckets_of_cap(self.full_cap)));
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> AHashMap<K, V, S> {
    /// Drop all entries and return the table's memory to the budget.
    pub fn clear_and_shrink(&mut self) {
        self.map.clear();
        self.map.shrink_to(0);
        self.full_cap = 0;
        self.resync();
    }

    // --- growth ---------------------------------------------------------

    /// The full capacity of the table after `reserve(additional)`, or `None`
    /// if that allocates nothing: there is room, or the table has enough
    /// tombstones to be rehashed in place. This follows hashbrown's rule, and
    /// `resync` corrects the charge afterwards if it ever drifts.
    fn reserve_target(&self, additional: usize) -> Option<usize> {
        let len = self.map.len();
        if additional <= self.map.capacity() - len {
            return None;
        }
        let items = len.saturating_add(additional);
        if items <= self.full_cap / 2 {
            return None;
        }
        Some(cap_of_buckets(buckets_for_cap(items.max(self.full_cap + 1))))
    }

    /// Rehashing holds the old and new tables at once, so the accurate charge
    /// is the whole new table on top of the old. If that does not fit, charge
    /// only the growth and wait for that: the final size is what the caller
    /// asked for, and insisting on the transient peak could make a table
    /// deadlock against itself. The peak is then under-counted by the old
    /// table's size for the duration of the rehash.
    async fn grow(&mut self, additional: usize) -> Result<(), OverBudget> {
        if let Some(target) = self.reserve_target(additional) {
            let full = Self::table_bytes_for(buckets_of_cap(target));
            if self.meter.try_charge(full).is_err() {
                let net = full.saturating_sub(self.meter.charged());
                self.meter.charge(net).await?;
            }
            self.map.reserve(additional);
            self.resync();
        }
        Ok(())
    }

    fn try_grow(&mut self, additional: usize) -> Result<(), OverBudget> {
        if let Some(target) = self.reserve_target(additional) {
            let full = Self::table_bytes_for(buckets_of_cap(target));
            if self.meter.try_charge(full).is_err() {
                let net = full.saturating_sub(self.meter.charged());
                self.meter.try_charge(net)?;
            }
            self.map.reserve(additional);
            self.resync();
        }
        Ok(())
    }

    /// Does an insert of a new key allocate or rehash?
    fn full(&self) -> bool {
        self.map.len() == self.map.capacity()
    }

    /// Make room for `additional` more entries without growing again.
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        self.grow(additional).await
    }

    /// Never suspends.
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        self.try_grow(additional)
    }

    /// Shrink the table to fit the entries, returning memory to the budget.
    pub fn shrink_to_fit(&mut self) {
        self.shrink_to(0);
    }

    /// Shrink the table, keeping room for at least `min_capacity` entries.
    pub fn shrink_to(&mut self, min_capacity: usize) {
        // hashbrown shrinks to the buckets for max(len, min_capacity), and
        // only if that is fewer than it has (no entries: it frees the table).
        let want = self.map.len().max(min_capacity);
        let buckets = if want == 0 { 0 } else { buckets_for_cap(want) };
        self.map.shrink_to(min_capacity);
        if buckets < self.buckets() {
            self.full_cap = cap_of_buckets(buckets);
        }
        self.resync();
    }

    // --- lookups and updates ----------------------------------------------

    pub fn get<Q>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.get(k)
    }
    pub fn get_key_value<Q>(&self, k: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.get_key_value(k)
    }
    pub fn get_mut<Q>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.get_mut(k)
    }
    pub fn contains_key<Q>(&self, k: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.contains_key(k)
    }

    /// Insert, growing the table if needed (suspends while the budget is
    /// full). Replacing an existing key never grows. On failure the pair is
    /// handed back.
    pub async fn insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if self.full() {
            if let Some(slot) = self.map.get_mut(&k) {
                return Ok(Some(std::mem::replace(slot, v)));
            }
            if self.grow(1).await.is_err() {
                return Err(OverBudget((k, v)));
            }
        }
        Ok(self.map.insert(k, v))
    }

    /// Never suspends.
    pub fn try_insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if self.full() {
            if let Some(slot) = self.map.get_mut(&k) {
                return Ok(Some(std::mem::replace(slot, v)));
            }
            if self.try_grow(1).is_err() {
                return Err(OverBudget((k, v)));
            }
        }
        Ok(self.map.insert(k, v))
    }

    /// Insert every pair. Pre-sizes the table with `try_reserve` only (it
    /// never waits for a size hint), then inserts one at a time. On failure
    /// the pair that did not fit is handed back.
    pub async fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) -> Result<(), OverBudget<(K, V)>> {
        let iter = iter.into_iter();
        let (lo, _) = iter.size_hint();
        let _ = self.try_reserve(if self.is_empty() { lo } else { lo.div_ceil(2) });
        for (k, v) in iter {
            self.insert(k, v).await?;
        }
        Ok(())
    }

    /// Remove a key. The table does not shrink; see `shrink_to_fit`.
    pub fn remove<Q>(&mut self, k: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.remove(k)
    }

    pub fn remove_entry<Q>(&mut self, k: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.remove_entry(k)
    }

    /// Keep only the entries for which `f` returns true, visiting each once.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, f: F) {
        self.map.retain(f);
    }

    /// Look a key up for in-place update or insertion.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        if self.map.contains_key(&key) {
            Entry::Occupied(OccupiedEntry { map: self, key })
        } else {
            Entry::Vacant(VacantEntry { map: self, key })
        }
    }

    /// Copy the map without waiting. Fails if the table does not fit now.
    pub fn try_clone(&self) -> Result<Self, OverBudget>
    where
        K: Clone,
        V: Clone,
        S: Clone,
    {
        let mut meter = Meter::new(self.meter.budget());
        meter.try_charge(self.table_bytes())?;
        Ok(self.clone_with(meter))
    }

    /// Copy the map, waiting for memory for the new table.
    pub async fn clone_async(&self) -> Result<Self, OverBudget>
    where
        K: Clone,
        V: Clone,
        S: Clone,
    {
        let mut meter = Meter::new(self.meter.budget());
        meter.charge(self.table_bytes()).await?;
        Ok(self.clone_with(meter))
    }

    fn clone_with(&self, meter: Meter) -> Self
    where
        K: Clone,
        V: Clone,
        S: Clone,
    {
        // A clone keeps the bucket count of the table it copies.
        AHashMap { map: self.map.clone(), full_cap: self.full_cap, meter }
    }
}

// --- the entry API ---------------------------------------------------------
//
// `std`'s own entry would allocate while it is being made, before the budget
// had been asked, so these look the key up again when they need the slot.

/// A view into one key of an [`AHashMap`], occupied or vacant.
pub enum Entry<'a, K, V, S> {
    Occupied(OccupiedEntry<'a, K, V, S>),
    Vacant(VacantEntry<'a, K, V, S>),
}

pub struct OccupiedEntry<'a, K, V, S> {
    map: &'a mut AHashMap<K, V, S>,
    key: K,
}

pub struct VacantEntry<'a, K, V, S> {
    map: &'a mut AHashMap<K, V, S>,
    key: K,
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> Entry<'a, K, V, S> {
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(e) => e.key(),
            Entry::Vacant(e) => e.key(),
        }
    }

    /// Run `f` on the value if the entry is occupied.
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

    /// Like `or_insert`, but `f` runs only once the memory is secured, so it
    /// is never called for an insert that fails. Failure returns the key.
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
                let VacantEntry { map, key } = e;
                if map.full() && map.grow(1).await.is_err() {
                    return Err(OverBudget(key));
                }
                let v = f(&key);
                Ok(place(map, key, v))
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

impl<'a, K: Hash + Eq, V, S: BuildHasher> OccupiedEntry<'a, K, V, S> {
    pub fn key(&self) -> &K {
        &self.key
    }
    pub fn get(&self) -> &V {
        self.map.map.get(&self.key).expect("occupied entry")
    }
    pub fn get_mut(&mut self) -> &mut V {
        self.map.map.get_mut(&self.key).expect("occupied entry")
    }
    pub fn into_mut(self) -> &'a mut V {
        let OccupiedEntry { map, key } = self;
        map.map.get_mut(&key).expect("occupied entry")
    }
    /// Replace the value, returning the old one.
    pub fn insert(&mut self, v: V) -> V {
        std::mem::replace(self.get_mut(), v)
    }
    pub fn remove(self) -> V {
        self.remove_entry().1
    }
    pub fn remove_entry(self) -> (K, V) {
        self.map.map.remove_entry(&self.key).expect("occupied entry")
    }
}

/// Insert into a table known to have room: `std` allocates nothing.
fn place<'a, K: Hash + Eq, V, S: BuildHasher>(map: &'a mut AHashMap<K, V, S>, key: K, v: V) -> &'a mut V {
    match map.map.entry(key) {
        hash_map::Entry::Vacant(e) => e.insert(v),
        hash_map::Entry::Occupied(_) => unreachable!("vacant entry's key is present"),
    }
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> VacantEntry<'a, K, V, S> {
    pub fn key(&self) -> &K {
        &self.key
    }
    pub fn into_key(self) -> K {
        self.key
    }

    /// Insert, waiting for memory. On failure the pair is handed back.
    pub async fn insert(self, v: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        let VacantEntry { map, key } = self;
        if map.full() && map.grow(1).await.is_err() {
            return Err(OverBudget((key, v)));
        }
        Ok(place(map, key, v))
    }

    /// Wait for memory first, then build the value with `f`.
    pub async fn insert_with<F: FnOnce() -> V>(self, f: F) -> Result<&'a mut V, OverBudget<K>> {
        let VacantEntry { map, key } = self;
        if map.full() && map.grow(1).await.is_err() {
            return Err(OverBudget(key));
        }
        Ok(place(map, key, f()))
    }

    /// Never suspends.
    pub fn try_insert(self, v: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        let VacantEntry { map, key } = self;
        if map.full() && map.try_grow(1).is_err() {
            return Err(OverBudget((key, v)));
        }
        Ok(place(map, key, v))
    }
}

// --- by-value iteration ----------------------------------------------------

/// Owning iterator. It holds the budget charge until the table is freed.
pub struct IntoIter<K, V> {
    inner: hash_map::IntoIter<K, V>,
    _meter: Meter, // last: released after the table is freed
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
impl<K, V> ExactSizeIterator for IntoIter<K, V> {}
impl<K, V> FusedIterator for IntoIter<K, V> {}

impl<K, V, S> IntoIterator for AHashMap<K, V, S> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;
    fn into_iter(self) -> IntoIter<K, V> {
        let AHashMap { map, meter, .. } = self;
        IntoIter { inner: map.into_iter(), _meter: meter }
    }
}

impl<'a, K, V, S> IntoIterator for &'a AHashMap<K, V, S> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;
    fn into_iter(self) -> Iter<'a, K, V> {
        self.iter()
    }
}
impl<'a, K, V, S> IntoIterator for &'a mut AHashMap<K, V, S> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;
    fn into_iter(self) -> IterMut<'a, K, V> {
        self.iter_mut()
    }
}

// --- traits ----------------------------------------------------------------

impl<K, V, S: Default> Default for AHashMap<K, V, S> {
    fn default() -> Self {
        Self::with_hasher_in(crate::global(), S::default())
    }
}

impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for AHashMap<K, V, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: Hash + Eq, V: PartialEq, S: BuildHasher> PartialEq for AHashMap<K, V, S> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k).is_some_and(|ov| v == ov))
    }
}
impl<K: Hash + Eq, V: Eq, S: BuildHasher> Eq for AHashMap<K, V, S> {}

impl<K, Q, V, S> Index<&Q> for AHashMap<K, V, S>
where
    K: Hash + Eq + Borrow<Q>,
    Q: Hash + Eq + ?Sized,
    S: BuildHasher,
{
    type Output = V;
    fn index(&self, k: &Q) -> &V {
        self.get(k).expect("no entry found for key")
    }
}
