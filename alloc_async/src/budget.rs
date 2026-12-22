use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

/// The request cannot be satisfied. Carries back whatever the caller handed
/// in (the item to push, say) so nothing is lost.
///
/// From the `async` methods this means the request is larger than the whole
/// budget, so waiting could never help; from `try_*` it means "full now".
#[derive(PartialEq, Eq)]
pub struct OverBudget<T = ()>(pub T);

impl<T> fmt::Debug for OverBudget<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OverBudget")
    }
}
impl<T> fmt::Display for OverBudget<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("memory budget exhausted")
    }
}
impl<T> std::error::Error for OverBudget<T> {}

struct Inner {
    used: AtomicUsize,
    limit: usize,
    next_id: AtomicUsize,
    waiters: Mutex<Vec<(usize, Waker)>>,
}

/// A shared byte budget. Cloning shares the same counter.
#[derive(Clone)]
pub struct Budget(Arc<Inner>);

impl Budget {
    pub fn new(limit: usize) -> Self {
        Budget(Arc::new(Inner {
            used: AtomicUsize::new(0),
            limit,
            next_id: AtomicUsize::new(0),
            waiters: Mutex::new(Vec::new()),
        }))
    }

    pub fn used(&self) -> usize {
        self.0.used.load(Ordering::Acquire)
    }
    pub fn limit(&self) -> usize {
        self.0.limit
    }
    pub fn available(&self) -> usize {
        self.limit().saturating_sub(self.used())
    }

    /// Reserve `n` bytes if they fit now.
    pub fn try_acquire(&self, n: usize) -> Result<(), OverBudget> {
        let mut cur = self.0.used.load(Ordering::Relaxed);
        loop {
            match cur.checked_add(n) {
                Some(new) if new <= self.0.limit => {
                    match self.0.used.compare_exchange_weak(
                        cur,
                        new,
                        Ordering::AcqRel,
                        Ordering::Relaxed,
                    ) {
                        Ok(_) => return Ok(()),
                        Err(c) => cur = c,
                    }
                }
                _ => return Err(OverBudget(())),
            }
        }
    }

    /// Reserve `n` bytes, suspending until they fit. Fails at once if `n`
    /// exceeds the whole limit. Cancel-safe: bytes are taken only on `Ready`.
    pub fn acquire(&self, n: usize) -> Acquire<'_> {
        Acquire { budget: self, n, id: None }
    }

    /// Count bytes the allocator gave us beyond what was asked for, even if
    /// that overshoots the limit (the memory is already there).
    pub(crate) fn force_acquire(&self, n: usize) {
        self.0.used.fetch_add(n, Ordering::AcqRel);
    }

    /// Return `n` bytes and wake every waiter to retry.
    pub fn release(&self, n: usize) {
        if n == 0 {
            return;
        }
        let prev = self.0.used.fetch_sub(n, Ordering::AcqRel);
        debug_assert!(prev >= n, "released more than was acquired");
        let wakers: Vec<Waker> =
            self.0.waiters.lock().unwrap().drain(..).map(|(_, w)| w).collect();
        for w in wakers {
            w.wake();
        }
    }
}

/// Future returned by [`Budget::acquire`].
pub struct Acquire<'a> {
    budget: &'a Budget,
    n: usize,
    id: Option<usize>,
}

impl Acquire<'_> {
    fn unregister(&mut self) {
        if let Some(id) = self.id.take() {
            self.budget.0.waiters.lock().unwrap().retain(|(i, _)| *i != id);
        }
    }
}

impl Future for Acquire<'_> {
    type Output = Result<(), OverBudget>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self;
        if this.n > this.budget.0.limit {
            this.unregister();
            return Poll::Ready(Err(OverBudget(())));
        }
        if this.budget.try_acquire(this.n).is_ok() {
            this.unregister();
            return Poll::Ready(Ok(()));
        }
        {
            let id = *this
                .id
                .get_or_insert_with(|| this.budget.0.next_id.fetch_add(1, Ordering::Relaxed));
            let mut w = this.budget.0.waiters.lock().unwrap();
            match w.iter_mut().find(|(i, _)| *i == id) {
                Some(slot) => slot.1 = cx.waker().clone(),
                None => w.push((id, cx.waker().clone())),
            }
        }
        // A release may have landed between the failed attempt and the
        // registration; look again so its wake-up cannot be missed.
        if this.budget.try_acquire(this.n).is_ok() {
            this.unregister();
            return Poll::Ready(Ok(()));
        }
        Poll::Pending
    }
}

impl Drop for Acquire<'_> {
    fn drop(&mut self) {
        self.unregister();
    }
}
