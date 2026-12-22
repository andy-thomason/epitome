use crate::budget::{Budget, OverBudget};
use std::borrow::Borrow;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::mem::size_of;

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

type Build = BuildHasherDefault<FxHasher>;

const MIN_SLOTS: usize = 8;

/// Open-addressing hash map (linear probing, backward-shift deletion, load
/// factor 3/4) whose table is charged to a [`Budget`]. Slots are indexed by
/// the *high* bits of the hash, which is where a multiplicative hash is good.
pub struct AHashMap<K, V> {
    slots: Vec<Option<(K, V)>>,
    len: usize,
    /// `64 - log2(slots.len())`; unused while the table is empty.
    shift: u32,
    budget: &'static Budget,
    charged: usize,
}

impl<K, V> AHashMap<K, V> {
    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }

    /// Charge a specific budget.
    pub fn new_in(budget: &'static Budget) -> Self {
        AHashMap { slots: Vec::new(), len: 0, shift: 64, budget, charged: 0 }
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
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().filter_map(|s| s.as_ref().map(|(k, v)| (k, v)))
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
        self.budget.release(std::mem::take(&mut self.charged));
    }
}

impl<K: Hash + Eq, V> AHashMap<K, V> {
    #[inline]
    fn ideal<Q: Hash + ?Sized>(&self, k: &Q) -> usize {
        (Build::default().hash_one(k) >> self.shift) as usize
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

    /// Place a key known to be absent, with room guaranteed.
    fn place(&mut self, k: K, v: V) {
        let mask = self.slots.len() - 1;
        let mut i = self.ideal(&k);
        while self.slots[i].is_some() {
            i = (i + 1) & mask;
        }
        self.slots[i] = Some((k, v));
        self.len += 1;
    }

    /// Swap in a table of `new_len` slots whose memory is already acquired.
    /// `full` is true if the whole new table was charged on top of the old
    /// one (so the old charge must now be released), false if only the
    /// difference was.
    fn rebuild(&mut self, new_len: usize, full: bool) {
        let mut fresh = Vec::with_capacity(new_len);
        fresh.resize_with(new_len, || None);
        let old = std::mem::replace(&mut self.slots, fresh);
        self.shift = 64 - new_len.trailing_zeros();
        self.len = 0;
        for (k, v) in old.into_iter().flatten() {
            self.place(k, v);
        }
        // The old table is freed by now.
        let new_charged = new_len * size_of::<Option<(K, V)>>();
        let old_charged = std::mem::replace(&mut self.charged, new_charged);
        if full {
            self.budget.release(old_charged);
        }
    }

    fn next_len(&self) -> usize {
        (self.slots.len() * 2).max(MIN_SLOTS)
    }

    /// Bytes to charge for a table of `new_len` slots, and the cheaper
    /// "net" charge (just the growth) to fall back on.
    fn rehash_cost(&self, new_len: usize) -> (usize, usize) {
        let full = new_len * size_of::<Option<(K, V)>>();
        (full, full - self.charged)
    }

    /// Rehashing holds the old and new tables at once, so the accurate charge
    /// is the whole new table on top of the old. If that does not fit, charge
    /// only the growth and wait for that: the final size is what the caller
    /// asked for, and insisting on the transient peak could make a table
    /// deadlock against itself. The peak is then under-counted by the old
    /// table's size for the duration of the rehash.
    async fn grow(&mut self) -> Result<(), OverBudget> {
        let new_len = self.next_len();
        let (full, net) = self.rehash_cost(new_len);
        let whole = self.budget.try_acquire(full).is_ok();
        if !whole {
            self.budget.acquire(net).await?;
        }
        self.rebuild(new_len, whole);
        Ok(())
    }

    /// Insert, growing the table if needed (suspends while the budget is
    /// full). Replacing an existing key never grows. On failure the pair is
    /// handed back.
    pub async fn insert(&mut self, k: K, v: V) -> Result<Option<V>, OverBudget<(K, V)>> {
        if let Some(i) = self.find(&k) {
            let slot = &mut self.slots[i].as_mut().unwrap().1;
            return Ok(Some(std::mem::replace(slot, v)));
        }
        if self.needs_grow() && self.grow().await.is_err() {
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
        if self.needs_grow() {
            let new_len = self.next_len();
            let (full, net) = self.rehash_cost(new_len);
            let whole = self.budget.try_acquire(full).is_ok();
            if !whole && self.budget.try_acquire(net).is_err() {
                return Err(OverBudget((k, v)));
            }
            self.rebuild(new_len, whole);
        }
        self.place(k, v);
        Ok(None)
    }

    /// Remove a key. The table does not shrink; see `clear_and_shrink`.
    pub fn remove<Q>(&mut self, k: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut hole = self.find(k)?;
        let (_, v) = self.slots[hole].take().unwrap();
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
        Some(v)
    }
}

impl<K, V> Drop for AHashMap<K, V> {
    fn drop(&mut self) {
        self.slots = Vec::new();
        self.budget.release(std::mem::take(&mut self.charged));
    }
}
