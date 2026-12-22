use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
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

/// The process-wide budget used by `new()`. Unlimited until you call
/// [`Budget::set_limit`] on it, e.g. `alloc_async::global().set_limit(1 << 30)`.
static GLOBAL: Budget = Budget::new(usize::MAX);

pub fn global() -> &'static Budget {
    &GLOBAL
}

/// A shared byte budget. The global one is built in; make others as statics
/// and pass them to the `new_in` constructors:
///
/// ```
/// use alloc_async::{AVec, Budget};
/// static CACHE: Budget = Budget::new(1 << 20);
/// let v = AVec::<u8>::new_in(&CACHE);
/// let w = AVec::<u8>::new(); // global budget
/// ```
pub struct Budget {
    used: AtomicUsize,
    limit: AtomicUsize,
    next_id: AtomicUsize,
    waiters: Mutex<Vec<Waiter>>,
}

/// A suspended `acquire`. Entries stay until the future completes or is
/// dropped, oldest first, so a watchdog can see who is stuck.
struct Waiter {
    id: usize,
    n: usize,
    waker: Waker,
    /// Set by `break_deadlock`: the next poll takes the bytes regardless of
    /// the limit.
    granted: bool,
}

impl Budget {
    pub const fn new(limit: usize) -> Self {
        Budget {
            used: AtomicUsize::new(0),
            limit: AtomicUsize::new(limit),
            next_id: AtomicUsize::new(0),
            waiters: Mutex::new(Vec::new()),
        }
    }

    pub fn used(&self) -> usize {
        self.used.load(Ordering::Acquire)
    }
    pub fn limit(&self) -> usize {
        self.limit.load(Ordering::Acquire)
    }
    /// Change the limit. Raising it wakes waiters; lowering it never takes
    /// back memory already held, it only makes new requests harder.
    pub fn set_limit(&self, limit: usize) {
        self.limit.store(limit, Ordering::Release);
        self.wake_all();
    }
    /// Set the limit to `percent`% of the machine's physical memory (or the
    /// container's cgroup limit, if lower) and return it in bytes.
    /// `percent` must be 1..=100. Like [`set_limit`](Self::set_limit), this
    /// wakes waiters. Linux only; elsewhere it returns `Unsupported`.
    ///
    /// ```no_run
    /// alloc_async::global().set_from_rss(50).unwrap(); // half of RAM
    /// ```
    pub fn set_from_rss(&self, percent: u32) -> std::io::Result<usize> {
        if percent == 0 || percent > 100 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "percent must be in 1..=100"));
        }
        let limit = crate::sysmem::percent_of(crate::sysmem::physical_memory()?, percent);
        self.set_limit(limit);
        Ok(limit)
    }

    pub fn available(&self) -> usize {
        self.limit().saturating_sub(self.used())
    }

    /// Reserve `n` bytes if they fit now.
    pub fn try_acquire(&self, n: usize) -> Result<(), OverBudget> {
        let mut cur = self.used.load(Ordering::Relaxed);
        loop {
            match cur.checked_add(n) {
                Some(new) if new <= self.limit() => {
                    match self.used.compare_exchange_weak(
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
        self.used.fetch_add(n, Ordering::AcqRel);
    }

    /// Return `n` bytes and wake every waiter to retry.
    pub fn release(&self, n: usize) {
        if n == 0 {
            return;
        }
        let prev = self.used.fetch_sub(n, Ordering::AcqRel);
        debug_assert!(prev >= n, "released more than was acquired");
        self.wake_all();
    }

    fn wake_all(&self) {
        let wakers: Vec<Waker> = self.waiters.lock().unwrap().iter().map(|w| w.waker.clone()).collect();
        for w in wakers {
            w.wake();
        }
    }

    /// Number of `acquire` calls suspended and not yet granted an overdraft.
    pub fn waiting(&self) -> usize {
        self.waiters.lock().unwrap().iter().filter(|w| !w.granted).count()
    }

    /// Total bytes those waiters are asking for.
    pub fn waiting_bytes(&self) -> usize {
        self.waiters.lock().unwrap().iter().filter(|w| !w.granted).fold(0, |a, w| a.saturating_add(w.n))
    }

    /// How far `used` is above the limit, after overdrafts or a lowered limit.
    pub fn overdrawn(&self) -> usize {
        self.used().saturating_sub(self.limit())
    }

    /// Break a deadlock: let the *oldest* waiter take its bytes even though
    /// they exceed the limit, and wake it. Returns the bytes it will take
    /// (the overdraft), or `None` if nobody is waiting.
    ///
    /// Call it from a watchdog or an executor's idle hook when every task is
    /// suspended (`waiting()` equals the number of tasks and `used()` has
    /// stopped changing). The overdraft is temporary: while `used` is above
    /// the limit no new request succeeds, so the budget drains back as
    /// memory is released. One waiter is freed per call; call again if the
    /// system is still stuck.
    pub fn break_deadlock(&self) -> Option<usize> {
        let (n, waker) = {
            let mut w = self.waiters.lock().unwrap();
            let x = w.iter_mut().find(|x| !x.granted)?;
            x.granted = true;
            (x.n, x.waker.clone())
        };
        waker.wake();
        Some(n)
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
            self.budget.waiters.lock().unwrap().retain(|w| w.id != id);
        }
    }

    /// If `break_deadlock` granted this waiter, take its bytes over the limit.
    fn take_grant(&mut self) -> bool {
        let Some(id) = self.id else { return false };
        let mut w = self.budget.waiters.lock().unwrap();
        match w.iter().position(|x| x.id == id && x.granted) {
            Some(i) => {
                w.remove(i);
                drop(w);
                self.id = None;
                self.budget.force_acquire(self.n);
                true
            }
            None => false,
        }
    }
}

impl Future for Acquire<'_> {
    type Output = Result<(), OverBudget>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self;
        if this.n > this.budget.limit() {
            this.unregister();
            return Poll::Ready(Err(OverBudget(())));
        }
        if this.take_grant() {
            return Poll::Ready(Ok(()));
        }
        if this.budget.try_acquire(this.n).is_ok() {
            this.unregister();
            return Poll::Ready(Ok(()));
        }
        {
            let id = *this.id.get_or_insert_with(|| this.budget.next_id.fetch_add(1, Ordering::Relaxed));
            let mut w = this.budget.waiters.lock().unwrap();
            match w.iter_mut().find(|x| x.id == id) {
                Some(x) if x.granted => {
                    // Granted between the check above and now.
                    w.retain(|x| x.id != id);
                    drop(w);
                    this.id = None;
                    this.budget.force_acquire(this.n);
                    return Poll::Ready(Ok(()));
                }
                Some(x) => x.waker = cx.waker().clone(),
                None => w.push(Waiter { id, n: this.n, waker: cx.waker().clone(), granted: false }),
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
