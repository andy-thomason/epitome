use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::mem::size_of;
use std::ops::RangeBounds;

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
    pub fn len(&self) -> usize {
        self.m.len()
    }
    pub fn is_empty(&self) -> bool {
        self.m.is_empty()
    }
    pub fn iter(&self) -> std::collections::btree_map::Iter<'_, K, V> {
        self.m.iter()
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
    pub fn range<Q, R>(&self, r: R) -> std::collections::btree_map::Range<'_, K, V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        R: RangeBounds<Q>,
    {
        self.m.range(r)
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

    /// Removing frees the entry's charge at once (the allocator may keep the
    /// node until it empties; the estimate follows entries, not nodes).
    pub fn remove<Q>(&mut self, k: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let v = self.m.remove(k)?;
        self.meter.refund(Self::entry_cost());
        Some(v)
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
}
