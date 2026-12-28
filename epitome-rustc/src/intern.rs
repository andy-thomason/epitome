//! Interning: values stored once, named by a `u32`.
//!
//! Equal values get the same id, so comparing two ids compares the
//! values. The table is split into shards by hash, so that threads adding
//! values rarely wait for each other; an id's low bits say which shard
//! holds it. A value, once added, stays where it is: each shard keeps them
//! in chunks, each twice the size of the last, so reading one takes no
//! lock and lends it, without copying.

use crate::hash::{FastBuild, FastMap};
use std::hash::{BuildHasher, Hash};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

const SHARD_BITS: u32 = 4;
const SHARDS: usize = 1 << SHARD_BITS;
/// The first chunk holds `1 << FIRST_BITS` values.
const FIRST_BITS: u32 = 8;
const CHUNKS: usize = (32 - SHARD_BITS - FIRST_BITS) as usize;

struct Shard<T> {
    map: Mutex<FastMap<T, u32>>,
    chunks: [OnceLock<Box<[OnceLock<T>]>>; CHUNKS],
    len: AtomicU32,
}

/// Which chunk a shard's `i`th value is in, and where in it.
fn place(i: u32) -> (usize, usize) {
    let n = i + (1 << FIRST_BITS);
    let top = n.ilog2();
    ((top - FIRST_BITS) as usize, (n - (1 << top)) as usize)
}

pub struct Interner<T> {
    shards: Vec<Shard<T>>,
}

impl<T: Clone + Eq + Hash> Default for Interner<T> {
    fn default() -> Self {
        Interner {
            shards: (0..SHARDS)
                .map(|_| Shard { map: Mutex::new(FastMap::default()), chunks: [const { OnceLock::new() }; CHUNKS], len: AtomicU32::new(0) })
                .collect(),
        }
    }
}

impl<T: Clone + Eq + Hash> Interner<T> {
    /// The id of `value`, adding it if it is new.
    pub fn intern(&self, value: T) -> u32 {
        let h = FastBuild::default().hash_one(&value);
        let s = (h as usize) & (SHARDS - 1);
        let shard = &self.shards[s];
        let mut map = shard.map.lock().unwrap();
        if let Some(&id) = map.get(&value) {
            return id;
        }
        // Only the map's holder adds, so the length is steady here.
        let i = shard.len.load(Ordering::Relaxed);
        let (c, at) = place(i);
        let chunk = shard.chunks[c].get_or_init(|| (0..1usize << (FIRST_BITS as usize + c)).map(|_| OnceLock::new()).collect());
        let fresh = chunk[at].set(value.clone()).is_ok();
        debug_assert!(fresh);
        shard.len.store(i + 1, Ordering::Release);
        let id = (i << SHARD_BITS) | s as u32;
        map.insert(value, id);
        id
    }

    /// The value with id `id`.
    pub fn get(&self, id: u32) -> &T {
        let shard = &self.shards[(id as usize) & (SHARDS - 1)];
        let (c, at) = place(id >> SHARD_BITS);
        shard.chunks[c].get().and_then(|chunk| chunk[at].get()).expect("an id from this table")
    }

    /// The id of every value stored.
    pub fn ids(&self) -> Vec<u32> {
        let shards = self.shards.iter().enumerate();
        shards.flat_map(|(s, x)| (0..x.len.load(Ordering::Acquire)).map(move |i| i << SHARD_BITS | s as u32)).collect()
    }

    /// How many values are stored.
    pub fn len(&self) -> usize {
        self.shards.iter().map(|s| s.len.load(Ordering::Acquire) as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_value_same_id() {
        let i: Interner<(u32, u32)> = Interner::default();
        let a = i.intern((1, 2));
        let b = i.intern((3, 4));
        assert_ne!(a, b);
        assert_eq!(i.intern((1, 2)), a);
        assert_eq!(*i.get(b), (3, 4));
        // From many threads at once.
        let ids: Vec<u32> = std::thread::scope(|s| {
            let hs: Vec<_> =
                (0..8).map(|_| s.spawn(|| (0..1000u32).map(|k| i.intern((k, k))).collect::<Vec<_>>())).collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        for (n, &id) in ids.iter().enumerate() {
            assert_eq!(*i.get(id), ((n % 1000) as u32, (n % 1000) as u32));
        }
        assert_eq!(i.len(), 1002);
    }
}
