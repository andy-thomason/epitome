#![allow(dead_code)]
use alloc_async::Budget;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

/// Each test gets its own leaked budget; real code would use a `static`.
pub fn budget(limit: usize) -> &'static Budget {
    Box::leak(Box::new(Budget::new(limit)))
}

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

struct Flag(AtomicBool);
impl Wake for Flag {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// A deterministic single-threaded scheduler. `run` polls every task that
/// has been woken until none is runnable. Tasks still unfinished then are
/// deadlocked: nothing is left that could wake them.
#[derive(Default)]
pub struct Sim {
    tasks: Vec<Option<Pin<Box<dyn Future<Output = ()>>>>>,
    flags: Vec<Arc<Flag>>,
}

impl Sim {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn spawn(&mut self, f: impl Future<Output = ()> + 'static) {
        self.tasks.push(Some(Box::pin(f)));
        self.flags.push(Arc::new(Flag(AtomicBool::new(true))));
    }
    /// Returns the number of tasks that cannot make progress.
    pub fn run(&mut self) -> usize {
        loop {
            let mut progressed = false;
            for i in 0..self.tasks.len() {
                if self.tasks[i].is_some() && self.flags[i].0.swap(false, Ordering::SeqCst) {
                    let w = Waker::from(self.flags[i].clone());
                    let mut cx = Context::from_waker(&w);
                    if self.tasks[i].as_mut().unwrap().as_mut().poll(&mut cx).is_ready() {
                        self.tasks[i] = None;
                    }
                    progressed = true;
                }
            }
            if !progressed {
                return self.tasks.iter().filter(|t| t.is_some()).count();
            }
        }
    }
}

pub fn block_on<F: Future>(f: F) -> F::Output {
    struct Noop;
    impl Wake for Noop {
        fn wake(self: Arc<Self>) {}
    }
    let w = Waker::from(Arc::new(Noop));
    let mut cx = Context::from_waker(&w);
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("unexpected Pending"),
    }
}

/// Return `Pending` once (waking itself) so other tasks get a turn while this
/// one keeps what it holds.
pub fn yield_now() -> impl Future<Output = ()> {
    struct Yield(bool);
    impl Future for Yield {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.0 {
                Poll::Ready(())
            } else {
                self.0 = true;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }
    Yield(false)
}

/// A thread-parking `block_on` for real multi-threaded tests. It trusts the
/// waker completely (no timeout), so a lost wake-up shows up as a hang.
pub fn park_on<F: Future>(f: F) -> F::Output {
    struct Unparker(std::thread::Thread, AtomicBool);
    impl Wake for Unparker {
        fn wake(self: Arc<Self>) {
            self.1.store(true, Ordering::SeqCst);
            self.0.unpark();
        }
    }
    let p = Arc::new(Unparker(std::thread::current(), AtomicBool::new(false)));
    let w = Waker::from(p.clone());
    let mut cx = Context::from_waker(&w);
    let mut f = std::pin::pin!(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        while !p.1.swap(false, Ordering::SeqCst) {
            std::thread::park();
        }
    }
}
