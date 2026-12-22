//! Try to force deadlocks. A task that is `Pending` when the scheduler has
//! nothing left to run can never be woken: that is a deadlock, and these tests
//! record where it can happen.

mod common;
use alloc_async::{ABTreeMap, AHashMap, AString, AVec, AVecDeque};
use common::{Rng, Sim, budget, yield_now};

/// One task that needs more than is free, with nothing else to free it.
#[test]
fn self_deadlock_single_task() {
    let b = budget(16);
    let mut sim = Sim::new();
    sim.spawn(async move {
        let mut v = AVec::<u64>::new_in(b);
        for i in 0..3 {
            v.push(i).await.unwrap(); // third push needs 8 bytes more; none free
        }
    });
    assert_eq!(sim.run(), 1, "a task waiting on memory only it holds is stuck");
    assert_eq!(b.used(), 16);
}

/// Classic hold-and-wait: each holds half, each wants the other half.
#[test]
fn two_tasks_hold_and_wait() {
    let b = budget(16);
    let mut sim = Sim::new();
    for _ in 0..2 {
        sim.spawn(async move {
            let mut v = AVec::<u8>::new_in(b);
            v.reserve(8).await.unwrap();
            yield_now().await; // let the others take their share too
            v.reserve(16).await.unwrap(); // wants 8 more; the other holds them
        });
    }
    assert_eq!(sim.run(), 2);
    assert_eq!(b.used(), 16);
}

/// The same pattern with a ring of tasks and uneven demands.
#[test]
fn ring_of_five() {
    let b = budget(50);
    let mut sim = Sim::new();
    for _ in 0..5 {
        sim.spawn(async move {
            let mut v = AVec::<u8>::new_in(b);
            v.reserve(10).await.unwrap();
            yield_now().await;
            v.reserve(20).await.unwrap();
        });
    }
    assert_eq!(sim.run(), 5);
}

/// With room for everyone's peak, no deadlock.
#[test]
fn control_enough_budget_completes() {
    let b = budget(5 * 20);
    let mut sim = Sim::new();
    for _ in 0..5 {
        sim.spawn(async move {
            let mut v = AVec::<u8>::new_in(b);
            v.reserve(10).await.unwrap();
            yield_now().await;
            v.reserve(20).await.unwrap();
        });
    }
    assert_eq!(sim.run(), 0);
    assert_eq!(b.used(), 0);
}

/// Not a deadlock when someone who holds memory is making progress.
#[test]
fn control_waiter_resumes_when_holder_finishes() {
    let b = budget(16);
    let mut sim = Sim::new();
    sim.spawn(async move {
        let mut v = AVec::<u8>::new_in(b);
        v.reserve(16).await.unwrap();
        // finishes: drops v
    });
    sim.spawn(async move {
        let mut v = AVec::<u8>::new_in(b);
        v.reserve(16).await.unwrap(); // pends, then runs after the first drops
    });
    assert_eq!(sim.run(), 0);
}

/// Rehashing holds the old and new tables together. If the whole new table
/// cannot be charged on top of the old, only the growth is charged, so a table
/// whose final size fits no longer deadlocks against itself.
#[test]
fn hashmap_rehash_does_not_self_deadlock() {
    let tb = AHashMap::<u64, u64>::table_bytes_for;
    let b = budget(tb(16)); // room for the 16-bucket table alone
    let mut sim = Sim::new();
    sim.spawn(async move {
        let mut m = AHashMap::<u64, u64>::new_in(b);
        for i in 0..8 {
            m.insert(i, i).await.unwrap(); // 8th insert grows 8 -> 16 buckets
        }
        assert_eq!(b.used(), tb(16));
    });
    assert_eq!(sim.run(), 0);
    assert_eq!(b.used(), 0);
}

/// When the table's final size really does not fit, it still waits (for the
/// growth), because another task may free memory.
#[test]
fn hashmap_growth_that_cannot_fit_still_waits() {
    let tb = AHashMap::<u64, u64>::table_bytes_for;
    let b = budget(tb(8) * 3 / 2); // the 16-bucket table cannot ever fit
    let mut sim = Sim::new();
    sim.spawn(async move {
        let mut m = AHashMap::<u64, u64>::new_in(b);
        for i in 0..8 {
            m.insert(i, i).await.unwrap(); // needs 16 buckets; only 12 fit
        }
    });
    assert_eq!(sim.run(), 1);
    assert_eq!(b.used(), tb(8));
}

/// A producer that fills a queue and a consumer that needs scratch memory.
#[test]
fn producer_consumer_scratch() {
    let b = budget(64);
    let mut sim = Sim::new();
    sim.spawn(async move {
        let mut q = AVecDeque::<u8>::new_in(b);
        for i in 0..200u32 {
            q.push_back(i as u8).await.unwrap();
        }
    });
    sim.spawn(async move {
        let mut scratch = AVec::<u8>::new_in(b);
        scratch.reserve(32).await.unwrap();
    });
    assert_eq!(sim.run(), 2, "queue is full and the consumer's scratch cannot be allocated");
}

/// Four different containers, each holding some and wanting more.
#[test]
fn mixed_containers() {
    let b = budget(256);
    let mut sim = Sim::new();
    sim.spawn(async move {
        let mut v = AVec::<u8>::new_in(b);
        v.reserve(64).await.unwrap();
        yield_now().await;
        v.reserve(128).await.unwrap();
    });
    sim.spawn(async move {
        let mut s = AString::new_in(b);
        s.reserve(64).await.unwrap();
        yield_now().await;
        s.reserve(128).await.unwrap();
    });
    sim.spawn(async move {
        let mut t = ABTreeMap::<u64, u64>::new_in(b);
        for i in 0..1000 {
            t.insert(i, i).await.unwrap();
            if i % 4 == 0 {
                yield_now().await;
            }
        }
    });
    sim.spawn(async move {
        let mut d = AVecDeque::<u8>::new_in(b);
        d.reserve(64).await.unwrap();
        yield_now().await;
        d.reserve(200).await.unwrap();
    });
    let stuck = sim.run();
    println!("mixed_containers: {stuck} of 4 stuck, used {} / 256", b.used());
    assert!(stuck >= 3);
}

/// Raising the limit (a temporary overdraft) unblocks every scenario above.
#[test]
fn raising_the_limit_breaks_a_deadlock() {
    let b = budget(16);
    let mut sim = Sim::new();
    for _ in 0..2 {
        sim.spawn(async move {
            let mut v = AVec::<u8>::new_in(b);
            v.reserve(8).await.unwrap();
            yield_now().await; // let the others take their share too
            v.reserve(16).await.unwrap();
        });
    }
    assert_eq!(sim.run(), 2);
    b.set_limit(64);
    assert_eq!(sim.run(), 0, "both tasks finish once there is headroom");
    assert_eq!(b.used(), 0);
    b.set_limit(16); // lowering again is harmless
}

/// Random hold-and-wait workloads: how often does a deadlock occur as the
/// budget tightens? Prints a table (`cargo test -- --nocapture`).
#[test]
fn deadlock_rate_vs_budget() {
    const WORKERS: usize = 4;
    const STEPS: usize = 3;
    const MAX_UNITS: usize = 3;
    const UNIT: usize = 8;
    const SEEDS: u64 = 300;
    let peak = WORKERS * STEPS * MAX_UNITS * UNIT;
    let mut rates = Vec::new();
    println!("budget(units) deadlocked/{SEEDS}   (worst-case demand {} units)", peak / UNIT);
    for units in [6, 9, 12, 18, 24, 36] {
        let mut deadlocked = 0;
        for seed in 1..=SEEDS {
            let b = budget(units * UNIT);
            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let mut sim = Sim::new();
            for _ in 0..WORKERS {
                let mut r = Rng(rng.next() | 1);
                sim.spawn(async move {
                    for _ in 0..4 {
                        let mut held = Vec::new();
                        for _ in 0..STEPS {
                            let n = UNIT * (1 + r.below(MAX_UNITS));
                            let mut v = AVec::<u8>::new_in(b);
                            v.reserve(n).await.unwrap(); // holds earlier chunks while waiting
                            held.push(v);
                            yield_now().await; // hold it while others run
                        }
                    }
                });
            }
            if sim.run() > 0 {
                deadlocked += 1;
            }
        }
        println!("{units:>13} {deadlocked:>11}");
        rates.push((units, deadlocked));
    }
    assert!(rates[0].1 > 0, "a very tight budget should deadlock");
    assert_eq!(rates.last().unwrap().1, 0, "budget >= worst case never deadlocks");
}
