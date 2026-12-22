//! Randomised model tests: every container is driven with random operations
//! next to its `std` counterpart, and the budget's byte count is checked
//! against what the container should hold after every step.

mod common;
use alloc_async::{
    ABTreeMap, ABTreeSet, AHashMap, AHashSet, AString, AVec, AVecDeque, FxHasher, OverBudget,
    btree_map::Entry as BEntry, hash_map::Entry,
};
use common::{Rng, block_on, budget};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, Hasher};
use std::mem::size_of;
use std::rc::Rc;

fn sorted<K: Ord + Clone, V: Clone>(it: impl Iterator<Item = (K, V)>) -> Vec<(K, V)> {
    let mut v: Vec<_> = it.collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// Counts live instances, to catch leaks and double drops.
#[derive(Debug)]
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

// --- AVec ------------------------------------------------------------------

#[test]
fn vec_model() {
    for seed in 1..=60u64 {
        let b = budget(1 << 20);
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed * 0x9E37_79B9 | 1);
        let mut v = AVec::<Tracked>::new_in(b);
        let mut m: Vec<u32> = Vec::new();
        for step in 0..400u32 {
            let x = step;
            match rng.below(12) {
                0 | 1 | 2 => {
                    block_on(v.push(Tracked::new(x, &live))).unwrap();
                    m.push(x);
                }
                3 => assert_eq!(v.pop().map(|t| t.0), m.pop()),
                4 if !m.is_empty() => {
                    let i = rng.below(m.len());
                    assert_eq!(v.remove(i).0, m.remove(i));
                }
                5 if !m.is_empty() => {
                    let i = rng.below(m.len());
                    assert_eq!(v.swap_remove(i).0, m.swap_remove(i));
                }
                6 => {
                    let i = rng.below(m.len() + 1);
                    block_on(v.insert(i, Tracked::new(x, &live))).unwrap();
                    m.insert(i, x);
                }
                7 => {
                    let n = rng.below(m.len() + 1);
                    v.truncate(n);
                    m.truncate(n);
                }
                8 => {
                    let n = rng.below(40);
                    let new_len = m.len() + n;
                    block_on(v.resize(new_len, Tracked::new(x, &live))).unwrap();
                    m.resize(new_len, x);
                }
                9 => {
                    let extra: Vec<Tracked> = (0..rng.below(20) as u32).map(|i| Tracked::new(i, &live)).collect();
                    m.extend(extra.iter().map(|t| t.0));
                    block_on(v.extend(extra)).unwrap();
                }
                10 => {
                    v.shrink_to_fit();
                    assert_eq!(v.capacity(), m.len());
                }
                _ => {
                    let n = rng.below(50);
                    block_on(v.reserve(n)).unwrap();
                    assert!(v.capacity() >= m.len() + n);
                }
            }
            assert_eq!(v.iter().map(|t| t.0).collect::<Vec<_>>(), m, "seed {seed} step {step}");
            assert_eq!(b.used(), v.capacity() * size_of::<Tracked>(), "seed {seed} step {step}");
            assert_eq!(live.get() as usize, m.len());
        }
        drop(v);
        assert_eq!((b.used(), live.get()), (0, 0));
    }
}

#[test]
fn vec_tight_budget_failures_are_clean() {
    for seed in 1..=60u64 {
        let b = budget(8 * 40);
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed * 7 + 1);
        let mut v = AVec::<Tracked>::new_in(b);
        let mut pushed = 0;
        for i in 0..300u32 {
            if rng.below(4) == 0 {
                v.pop();
                if rng.below(3) == 0 {
                    v.shrink_to_fit();
                }
            } else {
                let before = v.len();
                match v.try_push(Tracked::new(i, &live)) {
                    Ok(()) => pushed += 1,
                    Err(OverBudget(back)) => {
                        assert_eq!(back.0, i, "the item comes back");
                        assert_eq!(v.len(), before, "a failed push changes nothing");
                    }
                }
            }
            assert!(b.used() <= b.limit());
            assert_eq!(b.used(), v.capacity() * size_of::<Tracked>());
        }
        assert!(pushed > 0);
        drop(v);
        assert_eq!((b.used(), live.get()), (0, 0), "no leak, no double drop");
    }
}

#[test]
fn vec_zero_sized_elements_cost_nothing() {
    let b = budget(0);
    let mut v = AVec::<()>::new_in(b);
    for _ in 0..1000 {
        block_on(v.push(())).unwrap();
    }
    assert_eq!((v.len(), b.used()), (1000, 0));
}

// --- AVecDeque -------------------------------------------------------------

#[test]
fn deque_model() {
    for seed in 1..=60u64 {
        let b = budget(1 << 20);
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed * 0x2545_F491 | 1);
        let mut d = AVecDeque::<Tracked>::new_in(b);
        let mut m: VecDeque<u32> = VecDeque::new();
        for step in 0..400u32 {
            match rng.below(9) {
                0 | 1 => {
                    block_on(d.push_back(Tracked::new(step, &live))).unwrap();
                    m.push_back(step);
                }
                2 | 3 => {
                    block_on(d.push_front(Tracked::new(step, &live))).unwrap();
                    m.push_front(step);
                }
                4 => assert_eq!(d.pop_front().map(|t| t.0), m.pop_front()),
                5 => assert_eq!(d.pop_back().map(|t| t.0), m.pop_back()),
                6 => {
                    let n = rng.below(m.len() + 1);
                    d.truncate(n);
                    m.truncate(n);
                }
                7 => {
                    d.shrink_to_fit();
                    assert_eq!(d.capacity(), m.len());
                }
                _ => {
                    let n = rng.below(30);
                    block_on(d.reserve(n)).unwrap();
                    assert!(d.capacity() >= m.len() + n);
                }
            }
            assert_eq!(d.iter().map(|t| t.0).collect::<Vec<_>>(), m.iter().copied().collect::<Vec<_>>());
            assert_eq!(d.front().map(|t| t.0), m.front().copied());
            assert_eq!(d.back().map(|t| t.0), m.back().copied());
            assert_eq!(b.used(), d.capacity() * size_of::<Tracked>());
        }
        drop(d);
        assert_eq!((b.used(), live.get()), (0, 0));
    }
}

// --- AString ---------------------------------------------------------------

#[test]
fn string_model() {
    let pieces = ["a", "héllo", "日本語", "🦀", "", "xyz"];
    for seed in 1..=60u64 {
        let b = budget(1 << 20);
        let mut rng = Rng(seed * 31 + 7);
        let mut s = AString::new_in(b);
        let mut m = String::new();
        for _ in 0..300 {
            match rng.below(7) {
                0 | 1 | 2 => {
                    let p = pieces[rng.below(pieces.len())];
                    block_on(s.push_str(p)).unwrap();
                    m.push_str(p);
                }
                3 => {
                    let c = ['x', 'é', '日', '🦀'][rng.below(4)];
                    block_on(s.push(c)).unwrap();
                    m.push(c);
                }
                4 => assert_eq!(s.pop(), m.pop()),
                5 => {
                    let mut n = rng.below(m.len() + 1);
                    while !m.is_char_boundary(n) {
                        n -= 1;
                    }
                    s.truncate(n);
                    m.truncate(n);
                }
                _ => {
                    s.shrink_to_fit();
                    assert_eq!(s.capacity(), m.capacity().min(s.capacity()));
                }
            }
            assert_eq!(&*s, m.as_str());
            assert_eq!(b.used(), s.capacity());
        }
        drop(s);
        assert_eq!(b.used(), 0);
    }
}

// --- AHashMap --------------------------------------------------------------

/// Bytes of a table of `n` buckets: the buckets (padded to the group
/// alignment), a control byte each, and one trailing control group.
fn table_bytes<K, V>(n: usize) -> usize {
    let group = if cfg!(target_arch = "x86_64") { 16 } else { 8 };
    let align = align_of::<(K, V)>().max(group);
    (n * size_of::<(K, V)>()).next_multiple_of(align) + n + group
}

fn check_map_charge<K, V, S>(m: &AHashMap<K, V, S>, used: usize) {
    let n = m.buckets();
    let expect = if n == 0 { 0 } else { table_bytes::<K, V>(n) };
    assert_eq!(used, expect, "the table's bytes are what the budget holds");
    assert_eq!(m.table_bytes(), expect);
    assert_eq!(AHashMap::<K, V, S>::table_bytes_for(n), expect);
}

#[test]
fn hashmap_model() {
    for seed in 1..=60u64 {
        let b = budget(1 << 24);
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut m = AHashMap::<u32, Tracked>::new_in(b);
        let mut model: HashMap<u32, u32> = HashMap::new();
        // Small key space forces collisions and lots of removals.
        let space = if seed % 2 == 0 { 40 } else { 400 };
        for step in 0..600u32 {
            let k = rng.below(space) as u32;
            match rng.below(14) {
                0..=3 => {
                    let old = block_on(m.insert(k, Tracked::new(step, &live))).unwrap();
                    assert_eq!(old.map(|t| t.0), model.insert(k, step));
                }
                4 | 5 => assert_eq!(m.remove(&k).map(|t| t.0), model.remove(&k)),
                6 => assert_eq!(m.get(&k).map(|t| t.0), model.get(&k).copied()),
                7 => {
                    let got = block_on(m.entry(k).or_insert(Tracked::new(step, &live))).unwrap().0;
                    assert_eq!(got, *model.entry(k).or_insert(step));
                }
                8 => {
                    block_on(m.entry(k).and_modify(|t| t.0 += 1000).or_insert_with(|| Tracked::new(step, &live)))
                        .unwrap();
                    model.entry(k).and_modify(|v| *v += 1000).or_insert(step);
                }
                9 => {
                    if let Some(t) = m.get_mut(&k) {
                        t.0 += 1;
                        *model.get_mut(&k).unwrap() += 1;
                    }
                }
                10 => {
                    let cut = rng.below(3) as u32;
                    m.retain(|k, t| (*k + t.0) % 3 != cut);
                    model.retain(|k, v| (*k + *v) % 3 != cut);
                }
                11 => {
                    m.shrink_to_fit();
                    assert!(m.capacity() >= m.len());
                }
                12 => {
                    let n = rng.below(60);
                    block_on(m.reserve(n)).unwrap();
                    assert!(m.capacity() >= m.len() + n);
                }
                _ => {
                    if let Some(t) = m.remove_entry(&k) {
                        assert_eq!(Some(t.1.0), model.remove(&t.0));
                    }
                }
            }
            assert_eq!(m.len(), model.len(), "seed {seed} step {step}");
            check_map_charge(&m, b.used());
        }
        assert_eq!(sorted(m.iter().map(|(k, t)| (*k, t.0))), sorted(model.iter().map(|(k, v)| (*k, *v))));
        for (k, v) in &model {
            assert_eq!(m.get(k).map(|t| t.0), Some(*v));
            assert_eq!(m[k].0, *v);
        }
        assert_eq!(m.keys().len(), model.len());
        assert_eq!(m.values().count(), model.len());
        m.values_mut().for_each(|t| t.0 += 1);
        for (_, t) in m.iter_mut() {
            t.0 += 1;
        }
        assert_eq!(sorted(m.iter().map(|(k, t)| (*k, t.0))), sorted(model.iter().map(|(k, v)| (*k, *v + 2))));
        drop(m);
        assert_eq!((b.used(), live.get()), (0, 0), "seed {seed}");
    }
}

/// A hasher that sends every key to one slot, to test long probe chains,
/// removal shifting, and wrap-around at the end of the table.
#[derive(Clone, Default)]
struct Collide<const H: u64>;
impl<const H: u64> BuildHasher for Collide<H> {
    type Hasher = ConstHasher;
    fn build_hasher(&self) -> ConstHasher {
        ConstHasher(H)
    }
}
struct ConstHasher(u64);
impl Hasher for ConstHasher {
    fn write(&mut self, _: &[u8]) {}
    fn finish(&self) -> u64 {
        self.0
    }
}

fn collide_model<S: BuildHasher + Default + Clone>() {
    for seed in 1..=40u64 {
        let b = budget(1 << 22);
        let mut rng = Rng(seed * 77 + 1);
        let mut m = AHashMap::<u32, u32, S>::with_hasher_in(b, S::default());
        let mut model = HashMap::new();
        for step in 0..300u32 {
            let k = rng.below(70) as u32;
            if rng.below(3) == 0 {
                assert_eq!(m.remove(&k), model.remove(&k), "seed {seed} step {step}");
            } else {
                assert_eq!(block_on(m.insert(k, step)).unwrap(), model.insert(k, step));
            }
            assert_eq!(m.len(), model.len());
        }
        for k in 0..70 {
            assert_eq!(m.get(&k), model.get(&k), "seed {seed} key {k}");
        }
    }
}

#[test]
fn hashmap_all_keys_collide_at_the_start() {
    collide_model::<Collide<0>>();
}
#[test]
fn hashmap_all_keys_collide_at_the_end_of_the_table() {
    collide_model::<Collide<{ u64::MAX }>>();
}

#[test]
fn hashmap_custom_hasher_and_default() {
    let b = budget(1 << 16);
    let mut m = AHashMap::<u8, u8, std::hash::BuildHasherDefault<FxHasher>>::with_hasher_in(b, Default::default());
    block_on(m.insert(1, 2)).unwrap();
    assert_eq!(m.get(&1), Some(&2));
    let d: AHashMap<u8, u8> = AHashMap::default();
    assert!(d.is_empty());
}

#[test]
fn hashmap_entry_api() {
    let b = budget(1 << 16);
    let mut m = AHashMap::<String, u32>::new_in(b);
    // Counting words, the classic use.
    for w in "a b a c b a".split(' ') {
        *block_on(m.entry(w.to_string()).or_default()).unwrap() += 1;
    }
    assert_eq!((m["a"], m["b"], m["c"]), (3, 2, 1));
    match m.entry("a".into()) {
        Entry::Occupied(mut e) => {
            assert_eq!((e.key().as_str(), *e.get()), ("a", 3));
            assert_eq!(e.insert(10), 3);
            *e.get_mut() += 1;
            assert_eq!(e.remove(), 11);
        }
        Entry::Vacant(_) => panic!("a is there"),
    }
    assert!(!m.contains_key("a"));
    match m.entry("z".into()) {
        Entry::Vacant(e) => {
            assert_eq!(e.key(), "z");
            assert_eq!(e.into_key(), "z");
        }
        Entry::Occupied(_) => panic!(),
    }
    assert_eq!(m.len(), 2);
    assert_eq!(*block_on(m.entry("k".into()).or_insert_with_key(|k| k.len() as u32)).unwrap(), 1);
    assert_eq!(m.entry("q".into()).key(), "q");
}

#[test]
fn hashmap_entry_failure_hands_back_and_skips_the_closure() {
    let b = budget(table_bytes::<u32, u32>(8)); // exactly one 8-bucket table
    let mut m = AHashMap::<u32, u32>::new_in(b);
    for k in 0..7 {
        block_on(m.entry(k).or_insert(k)).unwrap();
    }
    // The table is full and cannot grow: try_ fails at once...
    match m.entry(99) {
        Entry::Vacant(e) => assert_eq!(e.try_insert(5), Err(OverBudget((99, 5)))),
        Entry::Occupied(_) => panic!(),
    }
    assert_eq!(m.entry(98).try_or_insert(1), Err(OverBudget((98, 1))));
    assert_eq!(m.len(), 7);
    // ...and an occupied entry still works.
    assert_eq!(m.entry(3).try_or_insert(0), Ok(&mut 3));
    // The async path with an impossible table (> limit) errors without calling f.
    let tiny = budget(table_bytes::<u32, u32>(4) - 1);
    let mut t = AHashMap::<u32, u32>::new_in(tiny);
    let called = Cell::new(false);
    let r = block_on(t.entry(1).or_insert_with(|| {
        called.set(true);
        7
    }));
    assert_eq!(r, Err(OverBudget(1)));
    assert!(!called.get(), "the value is not built when the memory is refused");
}

#[test]
fn hashmap_drain_clear_and_into_iter() {
    let b = budget(1 << 16);
    let live = Rc::new(Cell::new(0));
    let mut m = AHashMap::<u32, Tracked>::new_in(b);
    for k in 0..20 {
        block_on(m.insert(k, Tracked::new(k, &live))).unwrap();
    }
    let charge = b.used();
    let mut it = m.drain();
    assert_eq!(it.len(), 20);
    let first = it.next().unwrap();
    drop(it); // dropping a part-used drain drops the rest
    drop(first);
    assert_eq!((m.len(), live.get(), b.used()), (0, 0, charge), "drain keeps the table");
    block_on(m.insert(1, Tracked::new(1, &live))).unwrap();
    // A leaked drain leaves a valid, empty map.
    std::mem::forget(m.drain());
    assert_eq!(m.len(), 0);
    block_on(m.insert(2, Tracked::new(2, &live))).unwrap();
    assert_eq!(m.len(), 1);
    live.set(live.get() - 1); // the forgotten one is leaked, not double counted
    // into_iter keeps the charge until the iterator is dropped.
    let mut it = m.into_iter();
    assert!(b.used() > 0);
    assert!(it.next().is_some());
    drop(it);
    assert_eq!((b.used(), live.get()), (0, 0));
}

#[test]
fn hashmap_clear_and_shrink_return_memory() {
    let b = budget(1 << 20);
    let mut m = AHashMap::<u64, u64>::new_in(b);
    for k in 0..1000 {
        block_on(m.insert(k, k)).unwrap();
    }
    let big = b.used();
    for k in 0..990 {
        m.remove(&k);
    }
    assert_eq!(b.used(), big, "removing frees nothing by itself");
    m.shrink_to_fit();
    assert!(b.used() < big / 8, "shrunk from {big} to {}", b.used());
    for k in 990..1000 {
        assert_eq!(m.get(&k), Some(&k));
    }
    m.clear();
    assert!(b.used() > 0);
    m.clear_and_shrink();
    assert_eq!(b.used(), 0);
    block_on(m.insert(1, 1)).unwrap();
    assert_eq!(m.get(&1), Some(&1));
}

#[test]
fn hashmap_capacity_and_reserve() {
    let b = budget(1 << 20);
    let m = block_on(AHashMap::<u32, u32>::with_capacity_in(b, 100)).unwrap();
    let cap = m.capacity();
    assert!(cap >= 100);
    let mut m = m;
    for k in 0..100 {
        block_on(m.insert(k, k)).unwrap();
    }
    assert_eq!(m.capacity(), cap, "no growth within the reserved capacity");
    let t = budget(table_bytes::<u32, u32>(8));
    let mut small = AHashMap::<u32, u32>::new_in(t);
    assert!(small.try_reserve(1000).is_err());
    assert_eq!(small.capacity(), 0);
    assert!(small.try_reserve(5).is_ok());
}

#[test]
fn hashmap_extend_from_iter_and_clone() {
    let b = budget(1 << 20);
    let m = block_on(AHashMap::from_iter_in(b, (0..50u32).map(|k| (k, k * 2)))).unwrap();
    assert_eq!(m.len(), 50);
    let c = m.try_clone().unwrap();
    assert_eq!(c, m);
    assert_eq!(b.used(), 2 * table_bytes::<u32, u32>(m.buckets()));
    let mut d = block_on(m.clone_async()).unwrap();
    assert_eq!(d, m);
    block_on(d.insert(0, 999)).unwrap();
    assert_ne!(d, m);
    drop((c, d));
    assert_eq!(b.used(), table_bytes::<u32, u32>(m.buckets()));
    // Not enough room for a copy: try_clone fails and leaves nothing behind.
    let t = budget(table_bytes::<u32, u32>(8) * 3 / 2); // the table fits, a copy of it does not
    let mut small = AHashMap::<u32, u32>::new_in(t);
    for k in 0..6 {
        block_on(small.insert(k, k)).unwrap();
    }
    let before = t.used();
    assert!(small.try_clone().is_err());
    assert_eq!(t.used(), before);
    assert_eq!(format!("{:?}", AHashMap::<u8, u8>::new_in(t)), "{}");
}

#[test]
fn hashmap_failed_insert_leaves_the_map_unchanged() {
    for seed in 1..=40u64 {
        let b = budget(table_bytes::<u32, Tracked>(16));
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed * 13 + 5);
        let mut m = AHashMap::<u32, Tracked>::new_in(b);
        let mut model = HashMap::new();
        for step in 0..400u32 {
            let k = rng.below(60) as u32;
            if rng.below(3) == 0 {
                assert_eq!(m.remove(&k).map(|t| t.0), model.remove(&k));
            } else {
                match m.try_insert(k, Tracked::new(step, &live)) {
                    Ok(old) => assert_eq!(old.map(|t| t.0), model.insert(k, step)),
                    Err(OverBudget((bk, bv))) => assert_eq!((bk, bv.0), (k, step)),
                }
            }
            assert_eq!(m.len(), model.len());
            assert!(b.used() <= b.limit());
            for (k, v) in &model {
                assert_eq!(m.get(k).map(|t| t.0), Some(*v));
            }
        }
        drop(m);
        assert_eq!((b.used(), live.get()), (0, 0));
    }
}

// --- AHashSet --------------------------------------------------------------

#[test]
fn hashset_model_and_algebra() {
    for seed in 1..=40u64 {
        let b = budget(1 << 22);
        let mut rng = Rng(seed * 101 + 3);
        let (mut a, mut c) = (AHashSet::<u32>::new_in(b), AHashSet::<u32>::new_in(b));
        let (mut ma, mut mc) = (HashSet::new(), HashSet::new());
        for _ in 0..200 {
            let k = rng.below(50) as u32;
            match rng.below(6) {
                0 | 1 => assert_eq!(block_on(a.insert(k)).unwrap(), ma.insert(k)),
                2 => assert_eq!(block_on(c.insert(k)).unwrap(), mc.insert(k)),
                3 => assert_eq!(a.remove(&k), ma.remove(&k)),
                4 => assert_eq!(c.take(&k), mc.take(&k)),
                _ => {
                    assert_eq!(block_on(a.replace(k)).unwrap(), ma.replace(k));
                }
            }
            assert_eq!(a.len(), ma.len());
        }
        let s = |it: Vec<&u32>| -> Vec<u32> {
            let mut v: Vec<u32> = it.into_iter().copied().collect();
            v.sort();
            v
        };
        let ms = |it: Vec<&u32>| s(it);
        assert_eq!(s(a.union(&c).collect()), ms(ma.union(&mc).collect()));
        assert_eq!(s(a.intersection(&c).collect()), ms(ma.intersection(&mc).collect()));
        assert_eq!(s(a.difference(&c).collect()), ms(ma.difference(&mc).collect()));
        assert_eq!(s(a.symmetric_difference(&c).collect()), ms(ma.symmetric_difference(&mc).collect()));
        assert_eq!(a.is_subset(&c), ma.is_subset(&mc));
        assert_eq!(a.is_superset(&c), ma.is_superset(&mc));
        assert_eq!(a.is_disjoint(&c), ma.is_disjoint(&mc));
        a.retain(|v| v % 2 == 0);
        ma.retain(|v| v % 2 == 0);
        assert_eq!(s(a.iter().collect()), s(ma.iter().collect()));
        let drained: Vec<u32> = a.drain().collect();
        assert_eq!(drained.len(), ma.len());
        assert!(a.is_empty());
        drop((a, c));
        assert_eq!(b.used(), 0);
    }
}

#[test]
fn hashset_misc() {
    let b = budget(1 << 16);
    let s = block_on(AHashSet::from_iter_in(b, ["x", "y", "x"])).unwrap();
    assert_eq!((s.len(), s.contains("x"), s.get("y")), (2, true, Some(&"y")));
    assert!(s.try_clone().unwrap() == s);
    assert_eq!(s.clone().len_hint(), 2);
    let mut v: Vec<_> = s.into_iter().collect();
    v.sort();
    assert_eq!(v, ["x", "y"]);
    assert_eq!(b.used(), 0);
    let mut t = AHashSet::<u8>::new_in(budget(0));
    assert_eq!(t.try_insert(1), Err(OverBudget(1)));
    assert_eq!(block_on(t.insert(1)), Err(OverBudget(1)));
}
trait LenHint {
    fn len_hint(&self) -> usize;
}
impl<T> LenHint for AHashSet<T> {
    fn len_hint(&self) -> usize {
        self.len()
    }
}
// `Clone` is deliberately not implemented (it allocates); this stands in for one.
trait CloneLike: Sized {
    fn clone(&self) -> Self;
}
impl<T: std::hash::Hash + Eq + Clone> CloneLike for AHashSet<T> {
    fn clone(&self) -> Self {
        self.try_clone().unwrap()
    }
}

// --- ABTreeMap / ABTreeSet -------------------------------------------------

#[test]
fn btreemap_model() {
    for seed in 1..=60u64 {
        let b = budget(1 << 22);
        let live = Rc::new(Cell::new(0));
        let mut rng = Rng(seed * 0x1234_5679 | 1);
        let mut m = ABTreeMap::<u32, Tracked>::new_in(b);
        let mut model: BTreeMap<u32, u32> = BTreeMap::new();
        let cost = ABTreeMap::<u32, Tracked>::entry_cost();
        for step in 0..500u32 {
            let k = rng.below(80) as u32;
            match rng.below(13) {
                0..=3 => {
                    let old = block_on(m.insert(k, Tracked::new(step, &live))).unwrap();
                    assert_eq!(old.map(|t| t.0), model.insert(k, step));
                }
                4 => assert_eq!(m.remove(&k).map(|t| t.0), model.remove(&k)),
                5 => assert_eq!(m.pop_first().map(|(k, t)| (k, t.0)), model.pop_first()),
                6 => assert_eq!(m.pop_last().map(|(k, t)| (k, t.0)), model.pop_last()),
                7 => {
                    let got = block_on(m.entry(k).or_insert(Tracked::new(step, &live))).unwrap().0;
                    assert_eq!(got, *model.entry(k).or_insert(step));
                }
                8 => {
                    block_on(m.entry(k).and_modify(|t| t.0 += 1).or_insert_with(|| Tracked::new(step, &live))).unwrap();
                    model.entry(k).and_modify(|v| *v += 1).or_insert(step);
                }
                9 => {
                    let cut = rng.below(3) as u32;
                    m.retain(|k, t| (*k + t.0) % 3 != cut);
                    model.retain(|k, v| (*k + *v) % 3 != cut);
                }
                10 => {
                    let (lo, hi) = (rng.below(80) as u32, rng.below(80) as u32);
                    let (lo, hi) = (lo.min(hi), lo.max(hi));
                    assert_eq!(
                        m.range(lo..=hi).map(|(k, t)| (*k, t.0)).collect::<Vec<_>>(),
                        model.range(lo..=hi).map(|(k, v)| (*k, *v)).collect::<Vec<_>>()
                    );
                    m.range_mut(lo..hi).for_each(|(_, t)| t.0 += 5);
                    model.range_mut(lo..hi).for_each(|(_, v)| *v += 5);
                }
                11 => {
                    if let Some(e) = m.first_entry() {
                        let (k, t) = e.remove_entry();
                        assert_eq!(Some((k, t.0)), model.pop_first());
                    }
                }
                _ => {
                    if let Some(e) = m.last_entry() {
                        assert_eq!(Some((*e.key(), e.get().0)), model.last_key_value().map(|(k, v)| (*k, *v)));
                    }
                }
            }
            assert_eq!(m.len(), model.len());
            assert_eq!(b.used(), m.len() * cost, "seed {seed} step {step}");
        }
        assert_eq!(m.iter().map(|(k, t)| (*k, t.0)).collect::<Vec<_>>(), model.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>());
        assert_eq!(m.first_key_value().map(|(k, _)| *k), model.first_key_value().map(|(k, _)| *k));
        drop(m);
        assert_eq!((b.used(), live.get()), (0, 0), "seed {seed}");
    }
}

#[test]
fn btreemap_append_split_off_and_clone() {
    let b = budget(1 << 20);
    let cost = ABTreeMap::<u32, u32>::entry_cost();
    let mut a = block_on(ABTreeMap::from_iter_in(b, (0..10u32).map(|k| (k, k)))).unwrap();
    let mut c = block_on(ABTreeMap::from_iter_in(b, (5..15u32).map(|k| (k, k + 100)))).unwrap();
    assert_eq!(b.used(), 20 * cost);
    let tail = a.split_off(&7);
    assert_eq!((a.len(), tail.len()), (7, 3));
    assert_eq!(b.used(), 20 * cost, "the charge moves with the entries");
    let mut tail = tail;
    block_on(a.append(&mut tail)).unwrap();
    assert!(tail.is_empty());
    block_on(a.append(&mut c)).unwrap();
    assert_eq!((a.len(), c.len()), (15, 0));
    assert_eq!(a[&5], 105, "append overwrites");
    assert_eq!(b.used(), 15 * cost);
    let copy = a.try_clone().unwrap();
    assert_eq!(copy, a);
    assert_eq!(b.used(), 30 * cost);
    assert_eq!(a.cmp(&copy), std::cmp::Ordering::Equal);
    drop(copy);
    let keys: Vec<_> = a.into_keys().collect();
    assert_eq!(keys, (0..15).collect::<Vec<_>>());
    assert_eq!(b.used(), 0);
}

#[test]
fn btreemap_entry_failure() {
    let cost = ABTreeMap::<u32, u32>::entry_cost();
    let b = budget(2 * cost);
    let mut m = ABTreeMap::<u32, u32>::new_in(b);
    block_on(m.entry(1).or_insert(1)).unwrap();
    block_on(m.entry(2).or_insert(2)).unwrap();
    match m.entry(3) {
        BEntry::Vacant(e) => assert_eq!(e.try_insert(3), Err(OverBudget((3, 3)))),
        BEntry::Occupied(_) => panic!(),
    }
    assert_eq!(m.entry(4).try_or_insert(4), Err(OverBudget((4, 4))));
    assert_eq!(m.len(), 2);
    match m.entry(1) {
        BEntry::Occupied(e) => assert_eq!(e.remove(), 1),
        BEntry::Vacant(_) => panic!(),
    }
    assert_eq!(b.used(), cost);
    assert_eq!(*m.entry(3).try_or_insert(3).unwrap(), 3);
}

#[test]
fn btreeset_model() {
    for seed in 1..=40u64 {
        let b = budget(1 << 22);
        let mut rng = Rng(seed * 997 + 11);
        let cost = ABTreeSet::<u32>::entry_cost();
        let (mut a, mut c) = (ABTreeSet::<u32>::new_in(b), ABTreeSet::<u32>::new_in(b));
        let (mut ma, mut mc) = (BTreeSet::new(), BTreeSet::new());
        for _ in 0..200 {
            let k = rng.below(60) as u32;
            match rng.below(8) {
                0 | 1 => assert_eq!(block_on(a.insert(k)).unwrap(), ma.insert(k)),
                2 => assert_eq!(block_on(c.insert(k)).unwrap(), mc.insert(k)),
                3 => assert_eq!(a.remove(&k), ma.remove(&k)),
                4 => assert_eq!(c.take(&k), mc.take(&k)),
                5 => assert_eq!(a.pop_first(), ma.pop_first()),
                6 => assert_eq!(a.pop_last(), ma.pop_last()),
                _ => assert_eq!(block_on(c.replace(k)).unwrap(), mc.replace(k)),
            }
            assert_eq!(b.used(), (a.len() + c.len()) * cost);
        }
        assert_eq!(a.union(&c).collect::<Vec<_>>(), ma.union(&mc).collect::<Vec<_>>());
        assert_eq!(a.intersection(&c).collect::<Vec<_>>(), ma.intersection(&mc).collect::<Vec<_>>());
        assert_eq!(a.difference(&c).collect::<Vec<_>>(), ma.difference(&mc).collect::<Vec<_>>());
        assert_eq!(a.symmetric_difference(&c).collect::<Vec<_>>(), ma.symmetric_difference(&mc).collect::<Vec<_>>());
        assert_eq!((a.is_subset(&c), a.is_disjoint(&c)), (ma.is_subset(&mc), ma.is_disjoint(&mc)));
        assert_eq!(a.range(10..40).collect::<Vec<_>>(), ma.range(10..40).collect::<Vec<_>>());
        let tail = a.split_off(&30);
        let mtail = ma.split_off(&30);
        assert_eq!(tail.iter().collect::<Vec<_>>(), mtail.iter().collect::<Vec<_>>());
        assert_eq!(b.used(), (a.len() + tail.len() + c.len()) * cost);
        a.retain(|v| v % 2 == 0);
        ma.retain(|v| v % 2 == 0);
        assert_eq!(a.iter().collect::<Vec<_>>(), ma.iter().collect::<Vec<_>>());
        assert_eq!((a.first(), a.last()), (ma.first(), ma.last()));
        drop((a, c, tail));
        assert_eq!(b.used(), 0);
    }
}

#[test]
fn btreeset_failure_and_iteration() {
    let cost = ABTreeSet::<u64>::entry_cost();
    let b = budget(3 * cost);
    let mut s = block_on(ABTreeSet::from_iter_in(b, [3u64, 1, 2])).unwrap();
    assert_eq!(s.try_insert(9), Err(OverBudget(9)));
    assert_eq!(block_on(s.insert(2)), Ok(false), "a present value costs nothing");
    assert_eq!(s.clone_async_is_refused(), true);
    assert_eq!(format!("{s:?}"), "{1, 2, 3}");
    let mut it = s.into_iter();
    assert_eq!(it.next_back(), Some(3));
    assert!(b.used() > 0, "the iterator still holds the memory");
    drop(it);
    assert_eq!(b.used(), 0);
}
trait Refused {
    fn clone_async_is_refused(&self) -> bool;
}
impl Refused for ABTreeSet<u64> {
    fn clone_async_is_refused(&self) -> bool {
        self.try_clone().is_err()
    }
}
