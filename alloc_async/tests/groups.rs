//! The control-byte table under every probe implementation this CPU can run
//! (AVX512BW mask-register groups and the SSE2 fallback), against std's
//! `HashMap` as a model, with hashers built to make probing as hard as possible.

mod common;
use alloc_async::{AHashMap, GroupKind};
use common::{Rng, block_on, budget};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

/// `hash = (key & mask) * K`: with a small mask many keys share a hash, so
/// they share a tag, a start slot and the whole probe sequence.
#[derive(Clone, Copy)]
struct Masked(u64);
struct MaskedHasher(u64, u64);
impl BuildHasher for Masked {
    type Hasher = MaskedHasher;
    fn build_hasher(&self) -> MaskedHasher {
        MaskedHasher(0, self.0)
    }
}
impl Hasher for MaskedHasher {
    fn write(&mut self, _: &[u8]) {
        unreachable!()
    }
    fn write_u32(&mut self, x: u32) {
        self.write_u64(x as u64)
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (x & self.1).wrapping_mul(0xf135_7aea_2e62_a9c5);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

/// A hash that is a constant, at the two extremes of the tag and index bits.
#[derive(Clone, Copy)]
struct Constant(u64);
struct ConstantHasher(u64);
impl BuildHasher for Constant {
    type Hasher = ConstantHasher;
    fn build_hasher(&self) -> ConstantHasher {
        ConstantHasher(self.0)
    }
}
impl Hasher for ConstantHasher {
    fn write(&mut self, _: &[u8]) {}
    fn finish(&self) -> u64 {
        self.0
    }
}

struct Tracked(u32, Rc<Cell<isize>>);
impl Tracked {
    fn new(v: u32, c: &Rc<Cell<isize>>) -> Self {
        c.set(c.get() + 1);
        Tracked(v, c.clone())
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        Tracked::new(self.0, &self.1)
    }
}
impl Drop for Tracked {
    fn drop(&mut self) {
        self.1.set(self.1.get() - 1);
    }
}

fn bytes<K, V>(buckets: usize) -> usize {
    AHashMap::<K, V>::table_bytes_for(buckets)
}

/// Every invariant the table promises, checked against the model.
fn check<S: BuildHasher>(m: &AHashMap<u32, Tracked, S>, model: &HashMap<u32, u32>, used: usize, live: &Cell<isize>) {
    assert_eq!(m.len(), model.len());
    assert_eq!(live.get() as usize, model.len(), "every element is alive exactly once");
    assert!(m.capacity() >= m.len());
    assert!(m.buckets() == 0 || m.buckets().is_power_of_two());
    assert_eq!(used, if m.buckets() == 0 { 0 } else { bytes::<u32, Tracked>(m.buckets()) });
    for (k, v) in model {
        assert_eq!(m.get(k).map(|t| t.0), Some(*v), "key {k} lost");
    }
    let it = m.iter();
    assert_eq!(it.len(), model.len());
    let seen: HashMap<u32, u32> = it.map(|(k, v)| (*k, v.0)).collect();
    assert_eq!(&seen, model, "iteration visits every entry once");
}

fn churn<S: BuildHasher + Clone>(kind: GroupKind, hasher: S, key_space: usize, steps: u32, seeds: u64) {
    for seed in 1..=seeds {
        let b = budget(1 << 26);
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut m = AHashMap::<u32, Tracked, S>::with_hasher_in_with_group(b, hasher.clone(), kind);
        let mut model: HashMap<u32, u32> = HashMap::new();
        for step in 0..steps {
            let k = rng.below(key_space) as u32;
            match rng.below(12) {
                0..=4 => {
                    let old = block_on(m.insert(k, Tracked::new(step, &live))).unwrap();
                    assert_eq!(old.map(|t| t.0), model.insert(k, step));
                }
                5..=7 => assert_eq!(m.remove(&k).map(|t| t.0), model.remove(&k)),
                8 => {
                    let v = block_on(m.entry(k).or_insert_with(|| Tracked::new(step, &live))).unwrap();
                    assert_eq!(v.0, *model.entry(k).or_insert(step));
                }
                9 => {
                    // Wipe a stretch of the key space: lots of tombstones.
                    let cut = rng.below(key_space) as u32;
                    m.retain(|k, _| *k % 5 != cut % 5);
                    model.retain(|k, _| *k % 5 != cut % 5);
                }
                10 => {
                    if rng.below(8) == 0 {
                        m.shrink_to_fit();
                    } else {
                        block_on(m.reserve(rng.below(20))).unwrap();
                    }
                }
                _ => assert_eq!(m.get(&k).map(|t| t.0), model.get(&k).copied()),
            }
            if step % 16 == 0 || key_space <= 30 {
                check(&m, &model, b.used(), &live);
            }
        }
        check(&m, &model, b.used(), &live);
        m.clear();
        model.clear();
        check(&m, &model, b.used(), &live);
        drop(m);
        assert_eq!((b.used(), live.get()), (0, 0), "seed {seed}");
    }
}

#[test]
fn every_kind_matches_the_model_with_a_good_hash() {
    for kind in GroupKind::supported() {
        for space in [3, 7, 30, 200, 3000] {
            churn(kind, alloc_async::FxBuildHasher::default(), space, 600, 12);
        }
    }
}

#[test]
fn every_kind_survives_colliding_hashes() {
    for kind in GroupKind::supported() {
        // 1, 2 or 4 distinct hashes for the whole key space: every probe
        // sequence is shared, tags collide, runs are long.
        for mask in [0u64, 1, 3] {
            for space in [5, 40, 150] {
                churn(kind, Masked(mask), space, 500, 6);
            }
        }
    }
}

#[test]
fn every_kind_survives_extreme_constant_hashes() {
    for kind in GroupKind::supported() {
        for h in [0u64, u64::MAX, 1 << 63, 0x7f << 57, 0x80 << 56] {
            churn(kind, Constant(h), 60, 400, 4);
        }
    }
}

/// Sizes straddling every group width: the smallest tables are shorter than
/// one group, so the periodic control bytes are what make probing correct.
#[test]
fn every_kind_fills_to_capacity_at_every_size() {
    for kind in GroupKind::supported() {
        for n in 0..300u32 {
            let b = budget(1 << 24);
            let live = Rc::new(Cell::new(0));
            let mut m = AHashMap::<u32, Tracked>::new_in_with_group(b, kind);
            let mut model = HashMap::new();
            for k in 0..n {
                block_on(m.insert(k * 7, Tracked::new(k, &live))).unwrap();
                model.insert(k * 7, k);
            }
            check(&m, &model, b.used(), &live);
            for k in 0..n + 20 {
                assert_eq!(m.contains_key(&(k * 7)), k < n);
                assert!(!m.contains_key(&(k * 7 + 1)));
            }
            // Remove everything, from both ends inward.
            for k in (0..n).filter(|k| k % 2 == 0).chain((0..n).filter(|k| k % 2 == 1).rev()) {
                assert_eq!(m.remove(&(k * 7)).map(|t| t.0), Some(k));
                model.remove(&(k * 7));
            }
            check(&m, &model, b.used(), &live);
        }
    }
}

/// Removing and reinserting forever must not exhaust the table with tombstones.
#[test]
fn every_kind_reuses_tombstones() {
    for kind in GroupKind::supported() {
        let b = budget(1 << 20);
        let mut m = AHashMap::<u32, u32>::new_in_with_group(b, kind);
        for k in 0..10 {
            block_on(m.insert(k, k)).unwrap();
        }
        let buckets = m.buckets();
        for round in 0..20_000u32 {
            let k = 10 + round;
            block_on(m.insert(k, k)).unwrap();
            assert_eq!(m.remove(&k), Some(k));
        }
        assert_eq!(m.len(), 10);
        assert!(m.buckets() <= buckets * 2, "{} buckets after churn on {} entries", m.buckets(), m.len());
        for k in 0..10 {
            assert_eq!(m.get(&k), Some(&k));
        }
    }
}

#[test]
fn every_kind_drain_clone_and_into_iter() {
    for kind in GroupKind::supported() {
        let b = budget(1 << 24);
        let live = Rc::new(Cell::new(0));
        let mut m = AHashMap::<u32, Tracked>::new_in_with_group(b, kind);
        for k in 0..500 {
            block_on(m.insert(k, Tracked::new(k * 2, &live))).unwrap();
        }
        for k in (0..500).step_by(3) {
            m.remove(&k);
        }
        let n = m.len();
        let held = b.used();
        let c = m.try_clone().unwrap();
        assert_eq!(c.len(), n);
        assert_eq!(live.get() as usize, 2 * n);
        assert_eq!(b.used(), 2 * held);
        for (k, v) in &m {
            assert_eq!(c.get(k).map(|t| t.0), Some(v.0), "clone lost {k}");
        }
        // A partly consumed drain drops the rest, and the map is reusable.
        let mut d = m.drain();
        assert_eq!(d.len(), n);
        let first = d.next().unwrap();
        drop(first);
        drop(d);
        assert_eq!(m.len(), 0);
        assert_eq!(live.get() as usize, n, "only the clone's elements are left");
        assert_eq!(b.used(), 2 * held, "drain keeps the table and its charge");
        for k in 0..100 {
            block_on(m.insert(k, Tracked::new(k, &live))).unwrap();
        }
        assert_eq!(m.len(), 100);
        assert_eq!(live.get() as usize, n + 100);

        // A leaked drain leaves a valid empty map (and leaks the elements).
        let mut d = m.drain();
        d.next();
        std::mem::forget(d);
        assert_eq!(m.len(), 0);
        assert!(m.get(&5).is_none());
        block_on(m.insert(5, Tracked::new(5, &live))).unwrap();
        assert_eq!(m.get(&5).map(|t| t.0), Some(5));
        drop(m);

        // A partly consumed owning iterator drops the rest and gives the bytes back.
        let before = live.get();
        let mut it = c.into_iter();
        let one = it.next().unwrap();
        assert_eq!(it.len(), n - 1);
        drop(it);
        assert_eq!(live.get(), before - n as isize + 1, "all but the one taken are dropped");
        drop(one);
        assert_eq!(b.used(), 0);
    }
}

/// A hasher that panics on its Nth call: the table must stay memory-safe
/// (no double drops, no use of moved elements) whatever happens.
#[derive(Clone)]
struct Bomb(Rc<Cell<i64>>);
struct BombHasher(Rc<Cell<i64>>, u64);
impl BuildHasher for Bomb {
    type Hasher = BombHasher;
    fn build_hasher(&self) -> BombHasher {
        BombHasher(self.0.clone(), 0)
    }
}
impl Hasher for BombHasher {
    fn write(&mut self, _: &[u8]) {}
    fn write_u32(&mut self, x: u32) {
        let left = self.0.get() - 1;
        self.0.set(left);
        if left == 0 {
            panic!("hasher bomb");
        }
        self.1 = (x as u64).wrapping_mul(0xf135_7aea_2e62_a9c5);
    }
    fn finish(&self) -> u64 {
        self.1
    }
}

#[test]
fn every_kind_is_memory_safe_when_the_hasher_panics() {
    for kind in GroupKind::supported() {
        for fuse in 1..140i64 {
            let b = budget(1 << 24);
            let live = Rc::new(Cell::new(0));
            let counter = Rc::new(Cell::new(i64::MAX));
            let mut m = AHashMap::<u32, Tracked, Bomb>::with_hasher_in_with_group(b, Bomb(counter.clone()), kind);
            counter.set(fuse);
            let r = catch_unwind(AssertUnwindSafe(|| {
                for k in 0..100u32 {
                    block_on(m.insert(k, Tracked::new(k, &live))).ok();
                }
            }));
            assert!(r.is_err() || fuse > 100, "fuse {fuse}");
            counter.set(i64::MAX);
            // Whatever survived is consistent: iteration, lookup and drop all agree.
            let mut seen = 0;
            for (k, v) in m.iter() {
                assert_eq!(*k, v.0);
                seen += 1;
            }
            assert_eq!(seen, m.len());
            assert!(live.get() as usize >= m.len());
            drop(m);
            assert_eq!(live.get(), 0, "fuse {fuse}: no element leaked or dropped twice");
            assert_eq!(b.used(), 0);
        }
    }
}

/// Both implementations store the same map, so they must give the same answers.
#[test]
fn kinds_agree_with_each_other() {
    let kinds = GroupKind::supported();
    let b = budget(1 << 26);
    let mut maps: Vec<_> = kinds.iter().map(|&k| AHashMap::<u64, u64>::new_in_with_group(b, k)).collect();
    let mut rng = Rng(0xfeed_beef);
    for _ in 0..50_000 {
        let k = rng.next() % 4000;
        let op = rng.below(4);
        let results: Vec<_> = maps
            .iter_mut()
            .map(|m| match op {
                0 | 1 => block_on(m.insert(k, k * 3)).unwrap(),
                2 => m.remove(&k),
                _ => m.get(&k).copied(),
            })
            .collect();
        assert!(results.windows(2).all(|w| w[0] == w[1]), "op {op} key {k}: {results:?}");
    }
    let sets: Vec<HashSet<(u64, u64)>> = maps.iter().map(|m| m.iter().map(|(a, b)| (*a, *b)).collect()).collect();
    assert!(sets.windows(2).all(|w| w[0] == w[1]));
    println!("kinds under test: {kinds:?}");
}

/// `get_each` answers exactly what `get` answers, in order, for hits, misses
/// and tombstoned keys, on tables small and large (wrapping loads included).
#[test]
fn get_each_matches_get_for_every_kind() {
    for kind in GroupKind::supported() {
        for &(n, space) in &[(0usize, 10u64), (3, 20), (60, 100), (700, 2000), (5000, 20000)] {
            let b = budget(usize::MAX);
            let mut m = AHashMap::<u64, u64>::new_in_with_group(b, kind);
            let mut rng = Rng((n as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            for _ in 0..n {
                let k = rng.next() % space;
                block_on(m.insert(k, k * 3 + 1)).unwrap();
            }
            for _ in 0..n / 3 {
                m.remove(&(rng.next() % space));
            }
            let keys: Vec<u64> = (0..space + 5).collect();
            let mut got = Vec::new();
            m.get_each(keys.iter(), |k, v| got.push((*k, v.copied())));
            let want: Vec<_> = keys.iter().map(|k| (*k, m.get(k).copied())).collect();
            assert_eq!(got, want, "{kind:?} n {n}");
        }
    }
}
