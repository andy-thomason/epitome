use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem::size_of;
use std::ops::Index;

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
        self.hash
    }
}

/// The default hasher: Fx, with no per-map seed.
pub type FxBuildHasher = BuildHasherDefault<FxHasher>;

const MIN_SLOTS: usize = 8;

/// Slots (a power of two) needed to hold `entries` at a load factor of 3/4.
fn slots_for(entries: usize) -> usize {
    if entries == 0 {
        0
    } else {
        entries.saturating_mul(4).div_ceil(3).checked_next_power_of_two().unwrap_or(usize::MAX).max(MIN_SLOTS)
    }
}

/// Open-addressing hash map (linear probing, backward-shift deletion, load
/// factor 3/4) whose table is charged to a [`Budget`]. Slots are indexed by
/// the *high* bits of the hash, which is where a multiplicative hash is good.
///
/// Methods that can grow the table are `async` and have `try_*` forms.
pub struct AHashMap<K, V, S = FxBuildHasher> {
    slots: Vec<Option<(K, V)>>,
    len: usize,
    /// `64 - log2(slots.len())`; unused while the table is empty.
    shift: u32,
    hasher: S,
    meter: Meter, // last: drops after `slots`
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
    const SLOT: usize = size_of::<Option<(K, V)>>();

    /// A map with your own hasher, charging the global budget.
    pub fn with_hasher(hasher: S) -> Self {
        Self::with_hasher_in(crate::global(), hasher)
    }

    pub fn with_hasher_in(budget: &'static Budget, hasher: S) -> Self {
        AHashMap { slots: Vec::new(), len: 0, shift: 64, hasher, meter: Meter::new(budget) }
    }

    pub fn hasher(&self) -> &S {
        &self.hasher
    }
    pub fn budget(&self) -> &'static Budget {
        self.meter.budget()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// Entries that fit before the table next grows.
    pub fn capacity(&self) -> usize {
        self.slots.len() / 4 * 3
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter { inner: self.slots.iter(), left: self.len }
    }
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut { inner: self.slots.iter_mut(), left: self.len }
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
        self.slots.iter_mut().for_each(|s| *s = None);
        self.len = 0;
    }

    /// Drop all entries and return the table's memory to the budget.
    pub fn clear_and_shrink(&mut self) {
        self.slots = Vec::new();
        self.len = 0;
        self.shift = 64;
        self.meter.settle(0);
    }

    /// Remove and yield every entry, keeping the (now empty) table. The
    /// table is emptied up front, so leaking the iterator is safe.
    pub fn drain(&mut self) -> Drain<'_, K, V> {
        let n = self.slots.len();
        let mut fresh = Vec::with_capacity(n);
        fresh.resize_with(n, || None);
        let old = std::mem::replace(&mut self.slots, fresh);
        let left = std::mem::take(&mut self.len);
        Drain { inner: old.into_iter(), left, _lt: PhantomData }
    }

    /// Fresh empty table of `new_len` slots, entries moved by `place`.
    fn fresh_table(new_len: usize) -> Vec<Option<(K, V)>> {
        let mut fresh = Vec::with_capacity(new_len);
        fresh.resize_with(new_len, || None);
        fresh
    }
}

// --- lookups and updates ---------------------------------------------------

impl<K: Hash + Eq, V, S: BuildHasher> AHashMap<K, V, S> {
    #[inline]
    fn ideal<Q: Hash + ?Sized>(&self, k: &Q) -> usize {
        (self.hasher.hash_one(k) >> self.shift) as usize
    }

    fn find<Q>(&self, k: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.len == 0 {
            return None;
        }
        let mask = self.slots.len() - 1;
        let mut i = self.ideal(k);
        loop {
            match &self.slots[i] {
                None => return None,
                Some((sk, _)) if sk.borrow() == k => return Some(i),
                _ => i = (i + 1) & mask,
            }
        }
    }

    pub fn get<Q>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(k).map(|i| &self.slots[i].as_ref().unwrap().1)
    }
    pub fn get_key_value<Q>(&self, k: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(k).map(|i| {
            let (k, v) = self.slots[i].as_ref().unwrap();
            (k, v)
        })
    }
    pub fn get_mut<Q>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(k).map(|i| &mut self.slots[i].as_mut().unwrap().1)
    }
    pub fn contains_key<Q>(&self, k: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(k).is_some()
    }

    fn needs_grow(&self) -> bool {
        (self.len + 1) * 4 > self.slots.len() * 3
    }
    fn next_len(&self) -> usize {
        (self.slots.len() * 2).max(MIN_SLOTS)
    }

    /// Place a key known to be absent, with room guaranteed. Returns its slot.
    fn place(&mut self, k: K, v: V) -> usize {
        let mask = self.slots.len() - 1;
        let mut i = self.ideal(&k);
        while self.slots[i].is_some() {
            i = (i + 1) & mask;
        }
        self.slots[i] = Some((k, v));
        self.len += 1;
        i
    }

    /// Move every entry into a table of `new_len` slots (a power of two that
    /// holds them), and bring the charge to the new size. Memory for a larger
    /// table must already be charged by the caller.
    fn rebuild(&mut self, new_len: usize) {
        debug_assert!(new_len.is_power_of_two() && new_len >= MIN_SLOTS && self.len * 4 <= new_len * 3);
        let old = std::mem::replace(&mut self.slots, Self::fresh_table(new_len));
        self.shift = 64 - new_len.trailing_zeros();
        self.len = 0;
        for (k, v) in old.into_iter().flatten() {
            self.place(k, v);
        }
        // The old table is freed by now: charge exactly the new one.
        self.meter.settle(new_len * Self::SLOT);
    }

    /// Rehashing holds the old and new tables at once, so the accurate charge
    /// is the whole new table on top of the old. If that does not fit, charge
    /// only the growth and wait for that: the final size is what the caller
    /// asked for, and insisting on the transient peak could make a table
    /// deadlock against itself. The peak is then under-counted by the old
    /// table's size for the duration of the rehash.
    async fn grow_slots(&mut self, new_len: usize) -> Result<(), OverBudget> {
        let full = new_len.saturating_mul(Self::SLOT);
        if self.meter.try_charge(full).is_err() {
            let net = full.saturating_sub(self.meter.charged());
            self.meter.charge(net).await?;
        }
        self.rebuild(new_len);
        Ok(())
    }

    fn try_grow_slots(&mut self, new_len: usize) -> Result<(), OverBudget> {
        let full = new_len.saturating_mul(Self::SLOT);
        if self.meter.try_charge(full).is_err() {
            let net = full.saturating_sub(self.meter.charged());
            self.meter.try_charge(net)?;
        }
        self.rebuild(new_len);
        Ok(())
    }

    /// Make room for `additional` more entries without growing again.
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        let want = slots_for(self.len.saturating_add(additional));
        if want > self.slots.len() {
            self.grow_slots(want).await?;
        }
        Ok(())
    }

    /// Never suspends.
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        let want = slots_for(self.len.saturating_add(additional));
        if want > self.slots.len() {
            self.try_grow_slots(want)?;
        }
        Ok(())
    }

    /// Shrink the table to fit the entries, returning memory to the budget.
    pub fn shrink_to_fit(&mut self) {
        self.shrink_to(0);
    }

    /// Shrink the table, keeping room for at least `min_capacity` entries.
    pub fn shrink_to(&mut self, min_capacity: usize) {
        let want = slots_for(self.len.max(min_capacity));
        if want == 0 {
            self.clear_and_shrink();
        } else if want < self.slots.len() {
            self.rebuild(want);
        }
    }

    /// Insert, growing the table if needed (suspends while the budget is
    /// full). Replacing an existing key never grows. On failure the pair is
    /// handed back.
    pub async fn insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if let Some(i) = self.find(&k) {
            let slot = &mut self.slots[i].as_mut().unwrap().1;
            return Ok(Some(std::mem::replace(slot, v)));
        }
        if self.needs_grow() && self.grow_slots(self.next_len()).await.is_err() {
            return Err(OverBudget((k, v)));
        }
        self.place(k, v);
        Ok(None)
    }

    /// Never suspends.
    pub fn try_insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if let Some(i) = self.find(&k) {
            let slot = &mut self.slots[i].as_mut().unwrap().1;
            return Ok(Some(std::mem::replace(slot, v)));
        }
        if self.needs_grow() && self.try_grow_slots(self.next_len()).is_err() {
            return Err(OverBudget((k, v)));
        }
        self.place(k, v);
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

    /// Remove the entry in slot `hole`, shifting later entries of its probe
    /// run back so lookups stay correct.
    fn remove_index(&mut self, mut hole: usize) -> (K, V) {
        let kv = self.slots[hole].take().unwrap();
        self.len -= 1;
        let mask = self.slots.len() - 1;
        let mut j = hole;
        loop {
            j = (j + 1) & mask;
            let Some((sk, _)) = &self.slots[j] else { break };
            let ideal = self.ideal(sk);
            // Move back if the hole lies on the path from its ideal slot.
            if (j.wrapping_sub(ideal) & mask) >= (j.wrapping_sub(hole) & mask) {
                self.slots[hole] = self.slots[j].take();
                hole = j;
            }
        }
        kv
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
        Some(self.remove_index(i))
    }

    /// Keep only the entries for which `f` returns true. Rebuilds into a
    /// fresh table of the same size (uncharged transient), so `f` sees each
    /// entry exactly once.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut f: F) {
        if self.len == 0 {
            return;
        }
        let n = self.slots.len();
        let old = std::mem::replace(&mut self.slots, Self::fresh_table(n));
        self.len = 0;
        for (k, mut v) in old.into_iter().flatten() {
            if f(&k, &mut v) {
                self.place(k, v);
            }
        }
    }

    /// Look a key up for in-place update or insertion.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        match self.find(&key) {
            Some(idx) => Entry::Occupied(OccupiedEntry { map: self, idx }),
            None => Entry::Vacant(VacantEntry { map: self, key }),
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
        meter.try_charge(self.slots.len() * Self::SLOT)?;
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
        meter.charge(self.slots.len() * Self::SLOT).await?;
        Ok(self.clone_with(meter))
    }

    fn clone_with(&self, meter: Meter) -> Self
    where
        K: Clone,
        V: Clone,
        S: Clone,
    {
        AHashMap {
            slots: self.slots.clone(),
            len: self.len,
            shift: self.shift,
            hasher: self.hasher.clone(),
            meter,
        }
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
        &self.map.slots[self.idx].as_ref().unwrap().0
    }
    pub fn get(&self) -> &V {
        &self.map.slots[self.idx].as_ref().unwrap().1
    }
    pub fn get_mut(&mut self) -> &mut V {
        &mut self.map.slots[self.idx].as_mut().unwrap().1
    }
    pub fn into_mut(self) -> &'a mut V {
        &mut self.map.slots[self.idx].as_mut().unwrap().1
    }
    /// Replace the value, returning the old one.
    pub fn insert(&mut self, v: V) -> V {
        std::mem::replace(self.get_mut(), v)
    }
    pub fn remove(self) -> V {
        self.remove_entry().1
    }
    pub fn remove_entry(self) -> (K, V) {
        self.map.remove_index(self.idx)
    }
}

/// A vacant entry whose room in the table is secured: `place` cannot fail.
struct Placed<'a, K, V, S> {
    map: &'a mut AHashMap<K, V, S>,
    key: K,
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> Placed<'a, K, V, S> {
    fn key(&self) -> &K {
        &self.key
    }
    fn place(self, v: V) -> &'a mut V {
        let i = self.map.place(self.key, v);
        &mut self.map.slots[i].as_mut().unwrap().1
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
        let VacantEntry { map, key } = self;
        if map.needs_grow() && map.grow_slots(map.next_len()).await.is_err() {
            return Err(OverBudget(key));
        }
        Ok(Placed { map, key })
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
        let VacantEntry { map, key } = self;
        if map.needs_grow() && map.try_grow_slots(map.next_len()).is_err() {
            return Err(OverBudget((key, v)));
        }
        Ok(Placed { map, key }.place(v))
    }
}

// --- iterators -------------------------------------------------------------

pub struct Iter<'a, K, V> {
    inner: std::slice::Iter<'a, Option<(K, V)>>,
    left: usize,
}
impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        for s in self.inner.by_ref() {
            if let Some((k, v)) = s {
                self.left -= 1;
                return Some((k, v));
            }
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}
impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}
impl<K, V> FusedIterator for Iter<'_, K, V> {}
impl<K, V> Clone for Iter<'_, K, V> {
    fn clone(&self) -> Self {
        Iter { inner: self.inner.clone(), left: self.left }
    }
}

pub struct IterMut<'a, K, V> {
    inner: std::slice::IterMut<'a, Option<(K, V)>>,
    left: usize,
}
impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);
    fn next(&mut self) -> Option<Self::Item> {
        for s in self.inner.by_ref() {
            if let Some((k, v)) = s {
                self.left -= 1;
                return Some((&*k, v));
            }
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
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
    inner: std::vec::IntoIter<Option<(K, V)>>,
    left: usize,
    _meter: Meter, // last: the table is freed first
}
impl<K, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<(K, V)> {
        for s in self.inner.by_ref() {
            if let Some(kv) = s {
                self.left -= 1;
                return Some(kv);
            }
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}
impl<K, V> ExactSizeIterator for IntoIter<K, V> {}
impl<K, V> FusedIterator for IntoIter<K, V> {}

/// Iterator returned by [`AHashMap::drain`].
pub struct Drain<'a, K, V> {
    inner: std::vec::IntoIter<Option<(K, V)>>,
    left: usize,
    _lt: PhantomData<&'a mut ()>,
}
impl<K, V> Iterator for Drain<'_, K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<(K, V)> {
        for s in self.inner.by_ref() {
            if let Some(kv) = s {
                self.left -= 1;
                return Some(kv);
            }
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}
impl<K, V> ExactSizeIterator for Drain<'_, K, V> {}
impl<K, V> FusedIterator for Drain<'_, K, V> {}

impl<K, V, S> IntoIterator for AHashMap<K, V, S> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;
    fn into_iter(self) -> IntoIter<K, V> {
        let AHashMap { slots, len, meter, .. } = self;
        IntoIter { inner: slots.into_iter(), left: len, _meter: meter }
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
        self.len == other.len && self.iter().all(|(k, v)| other.get(k).is_some_and(|ov| v == ov))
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
