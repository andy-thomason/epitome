//! AHashMap against std's HashMap.
//! Run with `cargo run --release -p alloc_async --example bench_hashmap`.
//!
//! Five contenders:
//!   std/SipHash  std::collections::HashMap with its default RandomState
//!   std/Fx       std HashMap with our Fx hasher (isolates the hash from the table)
//!   A/avx512     AHashMap probing 64 control bytes at a time (AVX512BW, mask registers)
//!   A/sse2       AHashMap probing 8 control bytes at a time in a u64 (any CPU)
//!   A/async      AHashMap::insert polled directly (what an executor would do), best probe for this CPU
//! The budget is unlimited, so nothing waits: this measures overhead only.

use alloc_async::{AHashMap, Budget, FxBuildHasher, GroupKind};
use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::hint::black_box;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::Instant;

static BUDGET: Budget = Budget::new(usize::MAX);

trait Bench<K> {
    const NAME: &'static str;
    fn new(cap: usize) -> Self;
    fn insert(&mut self, k: K, v: u64);
    fn get(&self, k: &K) -> Option<u64>;
    fn remove(&mut self, k: &K) -> bool;
    fn sum(&self) -> u64;
}

struct StdSip<K>(HashMap<K, u64>);
struct StdFx<K>(HashMap<K, u64, FxBuildHasher>);
struct AAvx<K>(AHashMap<K, u64>);
struct ASse2<K>(AHashMap<K, u64>);
struct AAsync<K>(AHashMap<K, u64>);

macro_rules! std_impl {
    ($t:ident, $name:expr, $new:expr) => {
        impl<K: Hash + Eq> Bench<K> for $t<K> {
            const NAME: &'static str = $name;
            fn new(cap: usize) -> Self {
                $t($new(cap))
            }
            fn insert(&mut self, k: K, v: u64) {
                self.0.insert(k, v);
            }
            fn get(&self, k: &K) -> Option<u64> {
                self.0.get(k).copied()
            }
            fn remove(&mut self, k: &K) -> bool {
                self.0.remove(k).is_some()
            }
            fn sum(&self) -> u64 {
                self.0.values().fold(0u64, |a, v| a.wrapping_add(*v))
            }
        }
    };
}
std_impl!(StdSip, "std/SipHash", |cap| if cap == 0 { HashMap::new() } else { HashMap::with_capacity(cap) });
std_impl!(StdFx, "std/Fx", |cap| HashMap::with_capacity_and_hasher(cap, FxBuildHasher::default()));

macro_rules! a_impl {
    ($t:ident, $name:expr, $kind:expr, |$m:ident, $k:ident, $v:ident| $ins:expr) => {
        impl<K: Hash + Eq> Bench<K> for $t<K> {
            const NAME: &'static str = $name;
            fn new(cap: usize) -> Self {
                let mut m = AHashMap::new_in_with_group(&BUDGET, $kind);
                if cap > 0 {
                    m.try_reserve(cap).unwrap();
                }
                $t(m)
            }
            #[inline]
            fn insert(&mut self, $k: K, $v: u64) {
                let $m = &mut self.0;
                $ins
            }
            fn get(&self, k: &K) -> Option<u64> {
                self.0.get(k).copied()
            }
            fn remove(&mut self, k: &K) -> bool {
                self.0.remove(k).is_some()
            }
            fn sum(&self) -> u64 {
                self.0.values().fold(0u64, |a, v| a.wrapping_add(*v))
            }
        }
    };
}
a_impl!(AAvx, "A/avx512", GroupKind::detect(), |m, k, v| {
    m.try_insert(k, v).ok().unwrap();
});
a_impl!(ASse2, "A/sse2", GroupKind::Sse2, |m, k, v| {
    m.try_insert(k, v).ok().unwrap();
});
a_impl!(AAsync, "A/async", GroupKind::detect(), |m, k, v| {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = pin!(m.insert(k, v));
    match f.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(_)) => {}
        _ => unreachable!("the budget is unlimited"),
    }
});

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

const PHASES: [&str; 6] = ["insert (grow)", "insert (reserved)", "lookup hit", "lookup miss", "iterate", "remove all"];

/// Minimum over `reps` of each phase, in ns per element.
fn run<K: Clone, M: Bench<K>>(keys: &[K], miss: &[K], order: &[usize], reps: usize) -> [f64; 6] {
    let n = keys.len();
    let mut best = [f64::MAX; 6];
    let mut note = |i: usize, t: Instant| best[i] = best[i].min(t.elapsed().as_nanos() as f64 / n as f64);
    for _ in 0..reps {
        let t = Instant::now();
        let mut m = M::new(0);
        for (i, k) in keys.iter().enumerate() {
            m.insert(k.clone(), i as u64);
        }
        note(0, t);

        let t = Instant::now();
        let mut hit = 0u64;
        for &i in order {
            hit = hit.wrapping_add(m.get(&keys[i]).unwrap());
        }
        black_box(hit);
        note(2, t);

        let t = Instant::now();
        let mut found = 0;
        for k in miss {
            found += m.get(k).is_some() as usize;
        }
        black_box(found);
        note(3, t);

        let t = Instant::now();
        black_box(m.sum());
        note(4, t);

        let t = Instant::now();
        for &i in order {
            assert!(m.remove(&keys[i]));
        }
        note(5, t);
        drop(m);

        let t = Instant::now();
        let mut m = M::new(n);
        for (i, k) in keys.iter().enumerate() {
            m.insert(k.clone(), i as u64);
        }
        note(1, t);
        black_box(&m);
    }
    best
}

fn compare<K: Clone + Hash + Eq>(label: &str, keys: Vec<K>, miss: Vec<K>, reps: usize) {
    let n = keys.len();
    let mut rng = Rng(12345);
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        order.swap(i, (rng.next() % (i as u64 + 1)) as usize);
    }
    let r = [
        run::<K, StdSip<K>>(&keys, &miss, &order, reps),
        run::<K, StdFx<K>>(&keys, &miss, &order, reps),
        run::<K, AAvx<K>>(&keys, &miss, &order, reps),
        run::<K, ASse2<K>>(&keys, &miss, &order, reps),
        run::<K, AAsync<K>>(&keys, &miss, &order, reps),
    ];
    println!("\n### {label}, N = {n}   (ns per element, best of {reps})");
    println!("| phase | std/SipHash | std/Fx | A/avx512 | A/sse2 | A/async | avx512 vs SipHash | avx512 vs std/Fx | sse2 vs std/Fx |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|");
    for (p, name) in PHASES.iter().enumerate() {
        println!(
            "| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.2}x | {:.2}x | {:.2}x |",
            r[0][p],
            r[1][p],
            r[2][p],
            r[3][p],
            r[4][p],
            r[0][p] / r[2][p],
            r[1][p] / r[2][p],
            r[1][p] / r[3][p]
        );
    }
}

fn main() {
    let kind = GroupKind::detect();
    println!("this CPU runs: {:?}; \"A/avx512\" below uses {kind:?}", GroupKind::supported());
    if kind == GroupKind::Sse2 {
        println!("(no AVX512BW here: the A/avx512 column is the SSE2 probe too)");
    }
    println!("(speedup > 1.00x means AHashMap is faster)");
    for &n in &[1_000usize, 100_000, 1_000_000] {
        let reps = (4_000_000 / n).clamp(3, 40);
        let seq: Vec<u64> = (0..n as u64).collect();
        let seq_miss: Vec<u64> = (n as u64..2 * n as u64).collect();
        compare("u64 sequential keys", seq, seq_miss, reps);

        let mut rng = Rng(777);
        let rand: Vec<u64> = (0..n).map(|_| rng.next()).collect();
        let rand_miss: Vec<u64> = (0..n).map(|_| rng.next()).collect();
        compare("u64 random keys", rand, rand_miss, reps);

        let strs: Vec<String> = (0..n).map(|i| format!("key_{i:08}")).collect();
        let str_miss: Vec<String> = (0..n).map(|i| format!("miss_{i:08}")).collect();
        compare("String keys", strs, str_miss, reps.min(10));
    }
}
