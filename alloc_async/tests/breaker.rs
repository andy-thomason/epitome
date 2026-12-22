//! `Budget::break_deadlock`: temporarily exceeding the budget to free a stuck
//! waiter.

mod common;
use alloc_async::{AVec, OverBudget};
use common::{Rng, Sim, budget, park_on, yield_now};
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

#[derive(Default)]
struct Count(AtomicUsize);
impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}
fn waker() -> (Waker, Arc<Count>) {
    let c = Arc::new(Count::default());
    (Waker::from(c.clone()), c)
}

#[test]
fn nothing_to_break_when_nobody_waits() {
    let b = budget(16);
    assert_eq!(b.break_deadlock(), None);
    assert_eq!(b.waiting(), 0);
    assert_eq!(b.waiting_bytes(), 0);
}

#[test]
fn single_task_self_deadlock_is_broken_and_overdraws() {
    let b = budget(16);
    let mut v = AVec::<u64>::new_in(b);
    block_on(v.push(1));
    block_on(v.push(2)); // 16 of 16 bytes
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(v.push(3)); // needs 8 more: stuck on its own memory
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        assert_eq!((b.waiting(), b.waiting_bytes()), (1, 8));
        assert_eq!(b.break_deadlock(), Some(8));
        assert_eq!(b.waiting(), 0, "granted waiters are no longer stuck");
        assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(()))));
    }
    assert_eq!(&v[..], &[1, 2, 3]);
    assert_eq!(b.used(), 24);
    assert_eq!(b.overdrawn(), 8);
    assert_eq!(b.available(), 0);
    assert_eq!(b.break_deadlock(), None);
    drop(v);
    assert_eq!((b.used(), b.overdrawn()), (0, 0));
}

fn block_on<T>(f: impl Future<Output = Result<(), OverBudget<T>>>) {
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    match pin!(f).as_mut().poll(&mut cx) {
        Poll::Ready(Ok(())) => {}
        _ => panic!("expected an immediate Ok"),
    }
}

#[test]
fn while_overdrawn_new_requests_wait_until_it_drains() {
    let b = budget(16);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(16));
    let mut a = AVec::<u8>::new_in(b);
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(a.reserve(8));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        b.break_deadlock().unwrap();
        assert!(fut.as_mut().poll(&mut cx).is_ready());
    }
    assert_eq!(b.overdrawn(), 8);
    // Someone else asking now must wait, even for a single byte.
    let mut c = AVec::<u8>::new_in(b);
    assert!(c.reserve(1).is_ready_or_pending(&mut cx).is_pending());
    drop(hog); // 24 -> 8 used, back under the limit
    assert_eq!(b.overdrawn(), 0);
    block_on(c.reserve(1));
    assert_eq!(b.used(), 8 + 1);
}

trait Peek: Future + Sized {
    fn is_ready_or_pending(self, cx: &mut Context<'_>) -> Poll<()> {
        let mut f = Box::pin(self);
        f.as_mut().poll(cx).map(|_| ())
    }
}
impl<F: Future> Peek for F {}

#[test]
fn oldest_waiter_is_granted_first() {
    let b = budget(8);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(8));
    let mut x = AVec::<u8>::new_in(b);
    let mut y = AVec::<u8>::new_in(b);
    let (wx, cx_count) = waker();
    let (wy, cy_count) = waker();
    let (mut cx, mut cy) = (Context::from_waker(&wx), Context::from_waker(&wy));
    let mut fx = pin!(x.reserve(3));
    let mut fy = pin!(y.reserve(5));
    assert!(fx.as_mut().poll(&mut cx).is_pending());
    assert!(fy.as_mut().poll(&mut cy).is_pending());
    assert_eq!((b.waiting(), b.waiting_bytes()), (2, 8));
    let (x0, y0) = (cx_count.0.load(Ordering::SeqCst), cy_count.0.load(Ordering::SeqCst));
    assert_eq!(b.break_deadlock(), Some(3), "x asked first");
    assert_eq!(cx_count.0.load(Ordering::SeqCst), x0 + 1);
    assert_eq!(cy_count.0.load(Ordering::SeqCst), y0);
    assert!(fx.as_mut().poll(&mut cx).is_ready());
    assert_eq!(b.waiting(), 1);
    assert_eq!(b.break_deadlock(), Some(5));
    assert!(fy.as_mut().poll(&mut cy).is_ready());
    assert_eq!(b.waiting(), 0);
    drop((fx, fy));
    assert_eq!(b.used(), 16);
}

#[test]
fn granted_but_dropped_waiter_leaks_nothing() {
    let b = budget(8);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(8));
    let mut a = AVec::<u8>::new_in(b);
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(a.reserve(4));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        assert_eq!(b.break_deadlock(), Some(4));
    } // dropped before it took the grant
    assert_eq!((b.used(), b.waiting(), b.overdrawn()), (8, 0, 0));
    assert_eq!(b.break_deadlock(), None);
}

#[test]
fn cancelled_waiter_is_not_counted() {
    let b = budget(8);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(8));
    let mut a = AVec::<u8>::new_in(b);
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(a.reserve(1));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        assert_eq!(b.waiting(), 1);
    }
    assert_eq!(b.waiting(), 0);
}

#[test]
fn repolling_with_a_new_waker_wakes_only_the_new_one() {
    let b = budget(8);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(8));
    let mut a = AVec::<u8>::new_in(b);
    let (w1, c1) = waker();
    let (w2, c2) = waker();
    let mut fut = pin!(a.reserve(1));
    assert!(fut.as_mut().poll(&mut Context::from_waker(&w1)).is_pending());
    assert!(fut.as_mut().poll(&mut Context::from_waker(&w2)).is_pending());
    assert_eq!(b.waiting(), 1, "still one waiter, not two");
    drop(hog);
    assert_eq!((c1.0.load(Ordering::SeqCst), c2.0.load(Ordering::SeqCst)), (0, 1));
}

/// Break every deadlock the scheduler finds; everything must then finish and
/// the budget must drain back to zero.
fn run_with_breaker(sim: &mut Sim, b: &'static alloc_async::Budget) -> usize {
    let mut breaks = 0;
    while sim.run() > 0 {
        b.break_deadlock().expect("tasks are stuck, so someone must be waiting");
        breaks += 1;
        assert!(breaks < 1000, "breaking is not making progress");
    }
    breaks
}

#[test]
fn mutual_deadlock_is_broken() {
    let b = budget(16);
    let mut sim = Sim::new();
    for _ in 0..2 {
        sim.spawn(async move {
            let mut v = AVec::<u8>::new_in(b);
            v.reserve(8).await.unwrap();
            yield_now().await;
            v.reserve(16).await.unwrap();
        });
    }
    let breaks = run_with_breaker(&mut sim, b);
    assert!((1..=2).contains(&breaks), "{breaks} breaks");
    assert_eq!((b.used(), b.overdrawn(), b.waiting()), (0, 0, 0));
}

#[test]
fn ring_deadlock_is_broken() {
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
    let breaks = run_with_breaker(&mut sim, b);
    assert!(breaks >= 1);
    assert_eq!(b.used(), 0);
}

#[test]
fn every_random_workload_finishes_with_the_breaker() {
    const UNIT: usize = 8;
    for units in [6, 9, 12, 18, 24] {
        let (mut total_breaks, mut seeds_broken) = (0, 0);
        for seed in 1..=200u64 {
            let b = budget(units * UNIT);
            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let mut sim = Sim::new();
            for _ in 0..4 {
                let mut r = Rng(rng.next() | 1);
                sim.spawn(async move {
                    for _ in 0..4 {
                        let mut held = Vec::new();
                        for _ in 0..3 {
                            let mut v = AVec::<u8>::new_in(b);
                            v.reserve(UNIT * (1 + r.below(3))).await.unwrap();
                            held.push(v);
                            yield_now().await;
                        }
                    }
                });
            }
            let breaks = run_with_breaker(&mut sim, b);
            total_breaks += breaks;
            seeds_broken += (breaks > 0) as usize;
            assert_eq!((b.used(), b.overdrawn(), b.waiting()), (0, 0, 0), "units {units} seed {seed}");
        }
        println!("{units:>3} units: {seeds_broken:>3}/200 workloads needed breaking, {total_breaks} breaks in all");
    }
}

/// Real threads, real parking, a watchdog thread. Every worker takes a chunk,
/// waits at a barrier so all are holding, then asks for more.
#[test]
fn threads_deadlock_and_a_watchdog_breaks_it() {
    const N: usize = 6;
    let b = budget(N * 8); // exactly everyone's first chunk
    let barrier = Arc::new(Barrier::new(N));
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for i in 0..N {
        let (barrier, tx) = (barrier.clone(), tx.clone());
        handles.push(std::thread::spawn(move || {
            park_on(async move {
                let mut v = AVec::<u8>::new_in(b);
                v.reserve(8).await.unwrap();
                barrier.wait();
                v.reserve(16).await.unwrap(); // deadlock: nothing is free
            });
            tx.send(i).unwrap();
        }));
    }
    drop(tx);
    let watchdog_stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop = watchdog_stop.clone();
    let breaks = std::thread::spawn(move || {
        let mut breaks = 0;
        let mut last = (usize::MAX, usize::MAX);
        while !stop.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(20));
            let now = (b.waiting(), b.used());
            // Stuck: someone waits and nothing has changed for a whole tick.
            if now.0 > 0 && now == last && b.break_deadlock().is_some() {
                breaks += 1;
            }
            last = now;
        }
        breaks
    });
    let mut done = 0;
    while done < N {
        rx.recv_timeout(Duration::from_secs(20)).expect("workers hung: deadlock was not broken");
        done += 1;
    }
    watchdog_stop.store(true, Ordering::SeqCst);
    let breaks = breaks.join().unwrap();
    for h in handles {
        h.join().unwrap();
    }
    println!("threads: {breaks} deadlock breaks for {N} workers");
    assert!(breaks >= 1);
    assert_eq!((b.used(), b.overdrawn(), b.waiting()), (0, 0, 0));
}

/// No deadlock, no breaker: heavy contention with workers that hold nothing
/// while waiting must finish on its own and never overdraw.
#[test]
fn threads_without_hold_and_wait_never_need_the_breaker() {
    let b = budget(64);
    let max_seen = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..8)
        .map(|t| {
            let max_seen = max_seen.clone();
            std::thread::spawn(move || {
                let mut r = Rng(t as u64 * 7919 + 1);
                for _ in 0..300 {
                    park_on(async {
                        let mut v = AVec::<u8>::new_in(b);
                        v.reserve(8 * (1 + r.below(3))).await.unwrap();
                        max_seen.fetch_max(b.used(), Ordering::SeqCst);
                        std::thread::yield_now();
                    });
                }
            })
        })
        .collect();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for h in handles {
            h.join().unwrap();
        }
        tx.send(()).unwrap();
    });
    rx.recv_timeout(Duration::from_secs(30)).expect("workers hung");
    assert!(max_seen.load(Ordering::SeqCst) <= 64, "budget exceeded without a breaker");
    assert_eq!((b.used(), b.waiting()), (0, 0));
}
