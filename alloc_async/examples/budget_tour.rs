//! A tour of alloc_async: normal use, then every way of exceeding the budget.
//! Run with `cargo run -p alloc_async --example budget_tour`.

use alloc_async::{ABTreeMap, AHashMap, AString, AVec, AVecDeque, Budget, OverBudget};
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

// --- a tiny executor, so the example needs no dependencies -----------------

struct Wakes(AtomicUsize);
impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Poll a future that is expected to finish at once.
fn block_on<F: Future>(f: F) -> F::Output {
    let w = Waker::from(Arc::new(Wakes(AtomicUsize::new(0))));
    match pin!(f).as_mut().poll(&mut Context::from_waker(&w)) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("would have to wait"),
    }
}

// --- budgets are statics ---------------------------------------------------

static ROOMY: Budget = Budget::new(1 << 20);
static TIGHT: Budget = Budget::new(64);
static WAIT: Budget = Budget::new(64);
static STUCK: Budget = Budget::new(32);

fn main() {
    println!("== 1. Using the containers (budget {} bytes) ==", ROOMY.limit());
    block_on(async {
        let mut v = AVec::<u64>::new_in(&ROOMY);
        v.push(1).await.unwrap();
        v.extend_from_slice(&[2, 3, 4]).await.unwrap();
        println!("vec      {:?}  capacity {}  used {} bytes", &v[..], v.capacity(), ROOMY.used());

        let mut q = AVecDeque::<u8>::new_in(&ROOMY);
        q.push_back(2).await.unwrap();
        q.push_front(1).await.unwrap();
        println!("deque    {:?}", q.iter().collect::<Vec<_>>());

        let mut s = AString::new_in(&ROOMY);
        s.push_str("héllo").await.unwrap();
        s.push('!').await.unwrap();
        println!("string   {s:?}  ({} bytes)", s.len());

        let mut m = AHashMap::<&str, u32>::new_in(&ROOMY);
        m.insert("one", 1).await.unwrap();
        m.insert("two", 2).await.unwrap();
        println!("hashmap  one={:?} three={:?}  len {}", m.get("one"), m.get("three"), m.len());

        let mut t = ABTreeMap::<u32, &str>::new_in(&ROOMY);
        t.insert(3, "c").await.unwrap();
        t.insert(1, "a").await.unwrap();
        t.insert(2, "b").await.unwrap();
        println!("btree    {:?}  first {:?}", t.iter().collect::<Vec<_>>(), t.first_key_value());

        println!("total used {} bytes", ROOMY.used());
        drop((v, q, s, m, t));
        println!("after drop {} bytes", ROOMY.used());
    });

    println!("\n== 2. try_*: never waits, hands your item back (budget {}) ==", TIGHT.limit());
    {
        let mut v = AVec::<u64>::new_in(&TIGHT);
        let mut pushed = 0;
        let rejected = loop {
            match v.try_push(pushed) {
                Ok(()) => pushed += 1,
                Err(OverBudget(item)) => break item,
            }
        };
        println!("pushed {pushed} items; item {rejected} came back; len {}  used {}/{}", v.len(), TIGHT.used(), TIGHT.limit());
    }

    println!("\n== 3. async: suspends (Poll::Pending) until memory is freed (budget {}) ==", WAIT.limit());
    {
        let mut hog = AVec::<u8>::new_in(&WAIT);
        block_on(hog.reserve(60)).unwrap();
        println!("hog holds {} of {} bytes", WAIT.used(), WAIT.limit());

        let mut v = AVec::<u64>::new_in(&WAIT);
        let wakes = Arc::new(Wakes(AtomicUsize::new(0)));
        let waker = Waker::from(wakes.clone());
        let mut cx = Context::from_waker(&waker);
        {
            let mut push = pin!(v.push(7));
            println!("push(7) -> {:?}   waiting: {} task, {} bytes", push.as_mut().poll(&mut cx).map(|_| ()), WAIT.waiting(), WAIT.waiting_bytes());
            drop(hog); // frees 60 bytes and wakes the waiter
            println!("hog dropped: waker called {} time(s)", wakes.0.load(Ordering::SeqCst));
            println!("push(7) -> {:?}", push.as_mut().poll(&mut cx).map(|r| r.is_ok()));
        }
        println!("vec = {:?}, used {}", &v[..], WAIT.used());
    }

    println!("\n== 4. a request bigger than the whole budget fails at once ==");
    {
        let mut v = AVec::<u64>::new_in(&WAIT);
        println!("reserve(100) of u64 = 800 bytes  -> {:?}", block_on(v.reserve(100)));
        let item = block_on(AString::new_in(&WAIT).push_str(&"x".repeat(100)));
        println!("push_str of 100 bytes            -> {item:?}");
    }

    println!("\n== 5. a deadlock, and breaking it (budget {}) ==", STUCK.limit());
    {
        // Each of two tasks holds half the budget and wants the other half too.
        let mut a = AVec::<u8>::new_in(&STUCK);
        let mut b = AVec::<u8>::new_in(&STUCK);
        block_on(a.reserve(16)).unwrap();
        block_on(b.reserve(16)).unwrap();
        let w = Waker::from(Arc::new(Wakes(AtomicUsize::new(0))));
        let mut cx = Context::from_waker(&w);
        {
            let mut fa = pin!(a.reserve(32));
            let mut fb = pin!(b.reserve(32));
            println!("a: {:?}   b: {:?}   used {}/{}", fa.as_mut().poll(&mut cx).map(|_| ()), fb.as_mut().poll(&mut cx).map(|_| ()), STUCK.used(), STUCK.limit());
            println!("waiting {} tasks; nothing will ever wake them", STUCK.waiting());
            println!("break_deadlock() -> {:?}   (the oldest waiter is granted its bytes)", STUCK.break_deadlock());
            println!("a: {:?}   used {}/{}   overdrawn by {}", fa.as_mut().poll(&mut cx).map(|r| r.is_ok()), STUCK.used(), STUCK.limit(), STUCK.overdrawn());
            println!("b is still waiting: {} task", STUCK.waiting());
        }
        drop(a);
        println!("a dropped: used {}, overdrawn {}; b can now be served", STUCK.used(), STUCK.overdrawn());
        println!("b.reserve(32) -> {:?}", block_on(b.reserve(32)));
    }

    println!("\n== 6. raising the limit also frees waiters ==");
    {
        let mut v = AVec::<u64>::new_in(&TIGHT);
        let mut n = 0;
        while v.try_push(n).is_ok() {
            n += 1;
        }
        let w = Waker::from(Arc::new(Wakes(AtomicUsize::new(0))));
        let mut cx = Context::from_waker(&w);
        let mut push = pin!(v.push(99));
        println!("full at {n} items; push(99) -> {:?}", push.as_mut().poll(&mut cx).map(|_| ()));
        TIGHT.set_limit(256);
        println!("set_limit(256); push(99) -> {:?}", push.as_mut().poll(&mut cx).map(|r| r.is_ok()));
    }
}
