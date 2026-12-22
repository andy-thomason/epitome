use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use crate::raw::{GroupKind, RawIter, RawTable, buckets_for};
use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::Index;
use std::ptr::{self, NonNull};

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
pub type FxBuildHasher = BuildHasherDefault<FxHasher>;

/// Hash map on a control-byte table, with an AVX512BW probe where the CPU has
/// it and an 8-byte SWAR probe everywhere else, whose table is charged to a
/// [`Budget`]. Load factor 7/8; one tag byte per bucket; a lookup compares a
/// whole group of tags at once and touches a key only when its tag matches.
///
/// Methods that can grow the table are `async` and have `try_*` forms. The
/// hasher's top bits should be well mixed (the default Fx hasher's are).
pub struct AHashMap<K, V, S = FxBuildHasher> {
    table: RawTable<(K, V)>,
    hasher: S,
    meter: Meter, // last: drops after `table`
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

    /// Like [`new_in`](Self::new_in) but forcing a probe implementation
    /// (panics if this CPU cannot run it). For tests and benchmarks.
    #[doc(hidden)]
    pub fn new_in_with_group(budget: &'static Budget, kind: GroupKind) -> Self {
        Self::with_hasher_in_with_group(budget, FxBuildHasher::default(), kind)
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
    /// Bytes a table of `buckets` buckets occupies: the buckets, one control
    /// byte each, and 64 repeated control bytes. This is what the budget is
    /// charged. (Capacity is 7/8 of the buckets, or `buckets - 1` below 8.)
    pub const fn table_bytes_for(buckets: usize) -> usize {
        RawTable::<(K, V)>::bytes_for(buckets)
    }

    /// A map with your own hasher, charging the global budget.
    pub fn with_hasher(hasher: S) -> Self {
        Self::with_hasher_in(crate::global(), hasher)
    }

    pub fn with_hasher_in(budget: &'static Budget, hasher: S) -> Self {
        AHashMap { table: RawTable::new(GroupKind::detect()), hasher, meter: Meter::new(budget) }
    }

    /// Your own hasher and a forced probe implementation (panics if this CPU
    /// cannot run it). For tests and benchmarks.
    #[doc(hidden)]
    pub fn with_hasher_in_with_group(budget: &'static Budget, hasher: S, kind: GroupKind) -> Self {
        assert!(GroupKind::supported().contains(&kind), "{kind:?} is not supported on this CPU");
        AHashMap { table: RawTable::new(kind), hasher, meter: Meter::new(budget) }
    }

    pub fn hasher(&self) -> &S {
        &self.hasher
    }
    pub fn budget(&self) -> &'static Budget {
        self.meter.budget()
    }
    pub fn len(&self) -> usize {
        self.table.len()
    }
    pub fn is_empty(&self) -> bool {
        self.table.len() == 0
    }
    /// Entries that fit before the table next grows.
    pub fn capacity(&self) -> usize {
        self.table.capacity()
    }
    /// Buckets in the table (zero before the first insert).
    pub fn buckets(&self) -> usize {
        self.table.buckets()
    }
    /// Bytes the table holds, which is what this map has charged.
    pub fn table_bytes(&self) -> usize {
        self.table.bytes()
    }
    /// The probe implementation this map uses.
    pub fn group_kind(&self) -> GroupKind {
        self.table.kind()
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter { table: &self.table, raw: self.table.iter(), _lt: PhantomData }
    }
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut { table: &self.table, raw: self.table.iter(), _lt: PhantomData }
    }
    pub fn keys(&self) -> Keys<'_, K, V> {
        Keys(self.iter())
    }
    pub fn values(&self) -> Values<'_, K, V> {
        Values(self.iter())
    }
    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        ValuesMut(self.iter_mut())
    }
    pub fn into_keys(self) -> impl Iterator<Item = K> {
        self.into_iter().map(|(k, _)| k)
    }
    pub fn into_values(self) -> impl Iterator<Item = V> {
        self.into_iter().map(|(_, v)| v)
    }

    /// Drop all entries, keeping the table (and its charge).
    pub fn clear(&mut self) {
        self.table.clear();
    }

    /// Drop all entries and return the table's memory to the budget.
    pub fn clear_and_shrink(&mut self) {
        self.table = RawTable::new(self.table.kind());
        self.meter.settle(0);
    }

    /// Remove and yield every entry, keeping the (now empty) table. The map
    /// is emptied up front, so leaking the iterator is safe (it then leaks the
    /// table's memory too, which stays charged).
    pub fn drain(&mut self) -> Drain<'_, K, V> {
        let empty = RawTable::new(self.table.kind());
        let old = std::mem::replace(&mut self.table, empty);
        let raw = old.iter();
        Drain { orig: NonNull::from(&mut self.table), table: ManuallyDrop::new(old), raw, _lt: PhantomData }
    }
}

// --- lookups and updates ---------------------------------------------------

impl<K: Hash + Eq, V, S: BuildHasher> AHashMap<K, V, S> {
    #[inline]
    fn find_hashed<Q>(&self, hash: u64, k: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
        Q: Eq + ?Sized,
    {
        self.table.find(hash, |b| b.0.borrow() == k)
    }

    #[inline]
    fn find<Q>(&self, k: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find_hashed(self.hasher.hash_one(k), k)
    }

    /// The entry for `k`, if present.
    #[inline]
    fn find_ptr<Q>(&self, k: &Q) -> *mut (K, V)
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let hash = self.hasher.hash_one(k);
        self.table.find_bucket(hash, |b| b.0.borrow() == k)
    }

    #[inline]
    fn entry_at(&self, i: usize) -> &(K, V) {
        unsafe { &*self.table.bucket(i) }
    }
    #[inline]
    fn entry_at_mut(&mut self, i: usize) -> &mut (K, V) {
        unsafe { &mut *self.table.bucket(i) }
    }

    pub fn get<Q>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        unsafe { self.find_ptr(k).as_ref().map(|e| &e.1) }
    }
    /// Look up every key and call `f(key, value)` for each, in order. All the
    /// lookups run inside one call into the probe code, which is cheaper than
    /// calling `get` in a loop when the probe uses wide SIMD (AVX512).
    pub fn get_each<'k, Q, I, F>(&self, keys: I, mut f: F)
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized + 'k,
        I: IntoIterator<Item = &'k Q>,
        F: FnMut(&'k Q, Option<&V>),
    {
        self.table.find_batch(
            keys.into_iter(),
            |k| self.hasher.hash_one(*k),
            |k, e| e.0.borrow() == *k,
            |k, p| f(k, unsafe { p.as_ref().map(|e| &e.1) }),
        )
    }
    pub fn get_key_value<Q>(&self, k: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        unsafe { self.find_ptr(k).as_ref().map(|e| (&e.0, &e.1)) }
    }
    pub fn get_mut<Q>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        unsafe { self.find_ptr(k).as_mut().map(|e| &mut e.1) }
    }
    pub fn contains_key<Q>(&self, k: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        !self.find_ptr(k).is_null()
    }

    /// Buckets for the next insert when the table is out of room: grow when
    /// it is full, or rebuild at the same size to clear tombstones.
    fn buckets_for_one_more(&self) -> usize {
        buckets_for(self.table.len() + 1).max(self.table.buckets())
    }

    /// Move every entry into a table of `buckets`, and bring the charge to the
    /// new size. Memory for a larger table must already be charged by the
    /// caller.
    fn rebuild(&mut self, buckets: usize) {
        let hasher = &self.hasher;
        self.table.resize(buckets, |b| hasher.hash_one(&b.0));
        // The old table is freed by now: charge exactly the new one.
        self.meter.settle(self.table.bytes());
    }

    /// Rehashing holds the old and new tables at once, so the accurate charge
    /// is the whole new table on top of the old. If that does not fit, charge
    /// only the growth and wait for that: the final size is what the caller
    /// asked for, and insisting on the transient peak could make a table
    /// deadlock against itself. The peak is then under-counted by the old
    /// table's size for the duration of the rehash.
    async fn grow_buckets(&mut self, buckets: usize) -> Result<(), OverBudget> {
        let full = Self::table_bytes_for(buckets);
        if self.meter.try_charge(full).is_err() {
            let net = full.saturating_sub(self.meter.charged());
            self.meter.charge(net).await?;
        }
        self.rebuild(buckets);
        Ok(())
    }

    fn try_grow_buckets(&mut self, buckets: usize) -> Result<(), OverBudget> {
        let full = Self::table_bytes_for(buckets);
        if self.meter.try_charge(full).is_err() {
            let net = full.saturating_sub(self.meter.charged());
            self.meter.try_charge(net)?;
        }
        self.rebuild(buckets);
        Ok(())
    }

    /// Make room for `additional` more entries without growing again.
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        if additional > self.table.growth_left() {
            let want = buckets_for(self.table.len().saturating_add(additional)).max(self.table.buckets());
            self.grow_buckets(want).await?;
        }
        Ok(())
    }

    /// Never suspends.
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        if additional > self.table.growth_left() {
            let want = buckets_for(self.table.len().saturating_add(additional)).max(self.table.buckets());
            self.try_grow_buckets(want)?;
        }
        Ok(())
    }

    /// Shrink the table to fit the entries, returning memory to the budget.
    pub fn shrink_to_fit(&mut self) {
        self.shrink_to(0);
    }

    /// Shrink the table, keeping room for at least `min_capacity` entries.
    pub fn shrink_to(&mut self, min_capacity: usize) {
        let want = buckets_for(self.table.len().max(min_capacity));
        if want == 0 {
            self.clear_and_shrink();
        } else if want < self.table.buckets() {
            self.rebuild(want);
        }
    }

    /// Insert, growing the table if needed (suspends while the budget is
    /// full). Replacing an existing key never grows. On failure the pair is
    /// handed back.
    pub async fn insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        let hash = self.hasher.hash_one(&k);
        if let Some(i) = self.find_hashed(hash, &k) {
            return Ok(Some(std::mem::replace(&mut self.entry_at_mut(i).1, v)));
        }
        if self.table.growth_left() == 0 && self.grow_buckets(self.buckets_for_one_more()).await.is_err() {
            return Err(OverBudget((k, v)));
        }
        self.table.insert_no_grow(hash, (k, v));
        Ok(None)
    }

    /// Never suspends.
    pub fn try_insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        let hash = self.hasher.hash_one(&k);
        if let Some(i) = self.find_hashed(hash, &k) {
            return Ok(Some(std::mem::replace(&mut self.entry_at_mut(i).1, v)));
        }
        if self.table.growth_left() == 0 && self.try_grow_buckets(self.buckets_for_one_more()).is_err() {
            return Err(OverBudget((k, v)));
        }
        self.table.insert_no_grow(hash, (k, v));
        Ok(None)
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
        self.remove_entry(k).map(|(_, v)| v)
    }

    pub fn remove_entry<Q>(&mut self, k: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let i = self.find(k)?;
        Some(self.table.remove(i))
    }

    /// Keep only the entries for which `f` returns true, visiting each once.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut f: F) {
        let mut it = self.table.iter();
        while let Some(i) = it.next() {
            let (k, v) = unsafe { &mut *self.table.bucket(i) };
            if !f(k, v) {
                drop(self.table.remove(i));
            }
        }
    }

    /// Look a key up for in-place update or insertion.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        let hash = self.hasher.hash_one(&key);
        match self.find_hashed(hash, &key) {
            Some(idx) => Entry::Occupied(OccupiedEntry { map: self, idx }),
            None => Entry::Vacant(VacantEntry { map: self, key, hash }),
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
        meter.try_charge(self.table.bytes())?;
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
        meter.charge(self.table.bytes()).await?;
        Ok(self.clone_with(meter))
    }

    fn clone_with(&self, meter: Meter) -> Self
    where
        K: Clone,
        V: Clone,
        S: Clone,
    {
        AHashMap { table: self.table.clone_table(), hasher: self.hasher.clone(), meter }
    }
}

// --- the entry API ---------------------------------------------------------

/// A view into one key of an [`AHashMap`], occupied or vacant.
pub enum Entry<'a, K, V, S> {
    Occupied(OccupiedEntry<'a, K, V, S>),
    Vacant(VacantEntry<'a, K, V, S>),
}

pub struct OccupiedEntry<'a, K, V, S> {
    map: &'a mut AHashMap<K, V, S>,
    idx: usize,
}

pub struct VacantEntry<'a, K, V, S> {
    map: &'a mut AHashMap<K, V, S>,
    key: K,
    hash: u64,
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
                let key = e.into_room().await?;
                let v = f(key.key());
                Ok(key.place(v))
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
        &self.map.entry_at(self.idx).0
    }
    pub fn get(&self) -> &V {
        &self.map.entry_at(self.idx).1
    }
    pub fn get_mut(&mut self) -> &mut V {
        &mut self.map.entry_at_mut(self.idx).1
    }
    pub fn into_mut(self) -> &'a mut V {
        &mut self.map.entry_at_mut(self.idx).1
    }
    /// Replace the value, returning the old one.
    pub fn insert(&mut self, v: V) -> V {
        std::mem::replace(self.get_mut(), v)
    }
    pub fn remove(self) -> V {
        self.remove_entry().1
    }
    pub fn remove_entry(self) -> (K, V) {
        self.map.table.remove(self.idx)
    }
}

/// A vacant entry whose room in the table is secured: `place` cannot fail.
struct Placed<'a, K, V, S> {
    map: &'a mut AHashMap<K, V, S>,
    key: K,
    hash: u64,
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> Placed<'a, K, V, S> {
    fn key(&self) -> &K {
        &self.key
    }
    fn place(self, v: V) -> &'a mut V {
        let i = self.map.table.insert_no_grow(self.hash, (self.key, v));
        &mut self.map.entry_at_mut(i).1
    }
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> VacantEntry<'a, K, V, S> {
    pub fn key(&self) -> &K {
        &self.key
    }
    pub fn into_key(self) -> K {
        self.key
    }

    /// Wait for room, handing back the key if it can never fit.
    async fn into_room(self) -> Result<Placed<'a, K, V, S>, OverBudget<K>> {
        let VacantEntry { map, key, hash } = self;
        if map.table.growth_left() == 0 && map.grow_buckets(map.buckets_for_one_more()).await.is_err() {
            return Err(OverBudget(key));
        }
        Ok(Placed { map, key, hash })
    }

    /// Insert, waiting for memory. On failure the pair is handed back.
    pub async fn insert(self, v: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        match self.into_room().await {
            Ok(p) => Ok(p.place(v)),
            Err(OverBudget(key)) => Err(OverBudget((key, v))),
        }
    }

    /// Wait for memory first, then build the value with `f`.
    pub async fn insert_with<F: FnOnce() -> V>(self, f: F) -> Result<&'a mut V, OverBudget<K>> {
        let p = self.into_room().await?;
        Ok(p.place(f()))
    }

    /// Never suspends.
    pub fn try_insert(self, v: V) -> Result<&'a mut V, OverBudget<(K, V)>> {
        let VacantEntry { map, key, hash } = self;
        if map.table.growth_left() == 0 && map.try_grow_buckets(map.buckets_for_one_more()).is_err() {
            return Err(OverBudget((key, v)));
        }
        Ok(Placed { map, key, hash }.place(v))
    }
}

// --- iterators -------------------------------------------------------------

pub struct Iter<'a, K, V> {
    table: &'a RawTable<(K, V)>,
    raw: RawIter,
    _lt: PhantomData<&'a (K, V)>,
}
impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let i = self.raw.next()?;
        let (k, v) = unsafe { &*self.table.bucket(i) };
        Some((k, v))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.raw.remaining(), Some(self.raw.remaining()))
    }
}
impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}
impl<K, V> FusedIterator for Iter<'_, K, V> {}
impl<K, V> Clone for Iter<'_, K, V> {
    fn clone(&self) -> Self {
        Iter { table: self.table, raw: self.raw.clone(), _lt: PhantomData }
    }
}

pub struct IterMut<'a, K, V> {
    table: &'a RawTable<(K, V)>,
    raw: RawIter,
    _lt: PhantomData<&'a mut (K, V)>,
}
impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let i = self.raw.next()?;
        let (k, v) = unsafe { &mut *self.table.bucket(i) };
        Some((&*k, v))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.raw.remaining(), Some(self.raw.remaining()))
    }
}
impl<K, V> ExactSizeIterator for IterMut<'_, K, V> {}
impl<K, V> FusedIterator for IterMut<'_, K, V> {}

pub struct Keys<'a, K, V>(Iter<'a, K, V>);
impl<'a, K, V> Iterator for Keys<'a, K, V> {
    type Item = &'a K;
    fn next(&mut self) -> Option<&'a K> {
        self.0.next().map(|(k, _)| k)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<K, V> ExactSizeIterator for Keys<'_, K, V> {}

pub struct Values<'a, K, V>(Iter<'a, K, V>);
impl<'a, K, V> Iterator for Values<'a, K, V> {
    type Item = &'a V;
    fn next(&mut self) -> Option<&'a V> {
        self.0.next().map(|(_, v)| v)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<K, V> ExactSizeIterator for Values<'_, K, V> {}

pub struct ValuesMut<'a, K, V>(IterMut<'a, K, V>);
impl<'a, K, V> Iterator for ValuesMut<'a, K, V> {
    type Item = &'a mut V;
    fn next(&mut self) -> Option<&'a mut V> {
        self.0.next().map(|(_, v)| v)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<K, V> ExactSizeIterator for ValuesMut<'_, K, V> {}

/// Owning iterator. Keeps the table's charge until it is dropped.
pub struct IntoIter<K, V> {
    table: RawTable<(K, V)>,
    raw: RawIter,
    _meter: Meter, // last: the table is freed first
}
impl<K, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<(K, V)> {
        let i = self.raw.next()?;
        Some(unsafe { ptr::read(self.table.bucket(i)) })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.raw.remaining(), Some(self.raw.remaining()))
    }
}
impl<K, V> ExactSizeIterator for IntoIter<K, V> {}
impl<K, V> FusedIterator for IntoIter<K, V> {}
impl<K, V> Drop for IntoIter<K, V> {
    fn drop(&mut self) {
        // Drop what was not yielded; the rest of the table holds nothing.
        while let Some(i) = self.raw.next() {
            unsafe { ptr::drop_in_place(self.table.bucket(i)) };
        }
        self.table.forget_items();
    }
}

/// Iterator returned by [`AHashMap::drain`].
pub struct Drain<'a, K, V> {
    orig: NonNull<RawTable<(K, V)>>,
    table: ManuallyDrop<RawTable<(K, V)>>,
    raw: RawIter,
    _lt: PhantomData<&'a mut (K, V)>,
}
unsafe impl<K: Send, V: Send> Send for Drain<'_, K, V> {}
unsafe impl<K: Sync, V: Sync> Sync for Drain<'_, K, V> {}
impl<K, V> Iterator for Drain<'_, K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<(K, V)> {
        let i = self.raw.next()?;
        Some(unsafe { ptr::read(self.table.bucket(i)) })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.raw.remaining(), Some(self.raw.remaining()))
    }
}
impl<K, V> ExactSizeIterator for Drain<'_, K, V> {}
impl<K, V> FusedIterator for Drain<'_, K, V> {}
impl<K, V> Drop for Drain<'_, K, V> {
    fn drop(&mut self) {
        while let Some(i) = self.raw.next() {
            unsafe { ptr::drop_in_place(self.table.bucket(i)) };
        }
        self.table.clear_no_drop();
        // Hand the emptied table back to the map it came from.
        unsafe { ptr::write(self.orig.as_ptr(), ManuallyDrop::take(&mut self.table)) };
    }
}

impl<K, V, S> IntoIterator for AHashMap<K, V, S> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;
    fn into_iter(self) -> IntoIter<K, V> {
        let AHashMap { table, meter, .. } = self;
        let raw = table.iter();
        IntoIter { table, raw, _meter: meter }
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
