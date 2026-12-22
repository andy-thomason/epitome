use alloc_async::{AHashMap, AVec, Budget, OverBudget};
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

#[derive(Default)]
struct Count(AtomicUsize);
impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}
/// Each test gets its own leaked budget; real code would use a `static`.
fn budget(limit: usize) -> &'static Budget {
    Box::leak(Box::new(Budget::new(limit)))
}
fn waker() -> (Waker, Arc<Count>) {
    let c = Arc::new(Count::default());
    (Waker::from(c.clone()), c)
}
fn block_on<F: Future>(f: F) -> F::Output {
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    let mut f = pin!(f);
    match f.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("unexpected Pending"),
    }
}

#[test]
fn vec_charges_capacity_and_releases_on_drop() {
    let b = budget(1 << 20);
    let mut v = AVec::<u64>::new_in(b);
    block_on(v.push(1)).unwrap();
    assert_eq!(b.used(), v.capacity() * 8);
    block_on(v.extend_from_slice(&[2, 3, 4, 5, 6])).unwrap();
    assert_eq!(&v[..], &[1, 2, 3, 4, 5, 6]);
    assert_eq!(b.used(), v.capacity() * 8);
    v.clear();
    v.shrink_to_fit();
    assert_eq!(b.used(), 0);
    block_on(v.push(9)).unwrap();
    drop(v);
    assert_eq!(b.used(), 0);
}

#[test]
fn push_pends_until_memory_is_freed() {
    let b = budget(64);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(60)).unwrap();
    let mut v = AVec::<u64>::new_in(b);
    let (w, count) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(v.push(7));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        assert_eq!(count.0.load(Ordering::SeqCst), 0);
        drop(hog); // frees 60 bytes and wakes the waiter
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
        assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(()))));
    }
    assert_eq!(&v[..], &[7]);
}

#[test]
fn cancelled_push_leaks_nothing() {
    let b = budget(16);
    let mut hog = AVec::<u8>::new_in(b);
    block_on(hog.reserve(16)).unwrap();
    let mut v = AVec::<u8>::new_in(b);
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(v.reserve(8));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
    } // dropped while pending
    assert_eq!(b.used(), 16);
    drop(hog);
    assert_eq!(b.used(), 0);
}

#[test]
fn exact_fit_beats_amortised_growth() {
    let b = budget(16);
    let mut v = AVec::<u64>::new_in(b); // doubling would want 32 bytes
    block_on(v.push(1)).unwrap();
    block_on(v.push(2)).unwrap();
    assert_eq!(b.used(), 16);
    // A third element needs 8 more bytes and none are free: it waits.
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    let mut fut = pin!(v.push(3));
    assert!(fut.as_mut().poll(&mut cx).is_pending());
}

#[test]
fn request_larger_than_limit_fails() {
    let b = budget(16);
    let mut v = AVec::<u64>::new_in(b);
    assert_eq!(block_on(v.reserve(3)), Err(OverBudget(())));
}

#[test]
fn try_push_hands_item_back() {
    let b = budget(32);
    let mut v = AVec::<u64>::new_in(b);
    for i in 0..4 {
        v.try_push(i).unwrap();
    }
    assert_eq!(v.try_push(99), Err(OverBudget(99)));
    assert_eq!(v.len(), 4);
}

#[test]
fn hashmap_basic_and_growth() {
    let b = budget(1 << 24);
    let mut m = AHashMap::<u64, u64>::new_in(b);
    for i in 0..1000 {
        assert_eq!(block_on(m.insert(i, i * 2)).unwrap(), None);
    }
    assert_eq!(m.len(), 1000);
    for i in 0..1000 {
        assert_eq!(m.get(&i), Some(&(i * 2)));
    }
    assert_eq!(block_on(m.insert(5, 0)).unwrap(), Some(10));
    for i in (0..1000).step_by(2) {
        assert!(m.remove(&i).is_some());
    }
    assert_eq!(m.len(), 500);
    for i in 0..1000 {
        assert_eq!(m.contains_key(&i), i % 2 == 1, "key {i}");
    }
    assert_eq!(m.iter().count(), 500);
    let used = b.used();
    assert!(used > 0);
    drop(m);
    assert_eq!(b.used(), 0);
}

#[test]
fn hashmap_string_keys_borrowed_lookup() {
    let b = budget(1 << 20);
    let mut m = AHashMap::<String, i32>::new_in(b);
    block_on(m.insert("a".into(), 1)).unwrap();
    assert_eq!(m.get("a"), Some(&1));
    assert_eq!(m.remove("a"), Some(1));
    assert_eq!(m.get("a"), None);
}

#[test]
fn hashmap_insert_pends_when_table_cannot_grow() {
    let b = budget(AHashMap::<u64, u64>::table_bytes_for(8));
    let mut m = AHashMap::<u64, u64>::new_in(b);
    for i in 0..7 {
        block_on(m.insert(i, i)).unwrap(); // 8 buckets hold 7
    }
    assert!(m.try_insert(7, 7).is_err()); // growing needs a bigger table; none free
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(m.insert(7, 7));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
    }
    assert_eq!(m.len(), 7);
    // A table larger than the whole budget is refused outright, not awaited.
    let tiny = budget(AHashMap::<u64, u64>::table_bytes_for(4) - 1);
    let mut m2 = AHashMap::<u64, u64>::new_in(tiny);
    assert_eq!(block_on(m2.insert(1, 1)), Err(OverBudget((1, 1))));
}

#[test]
fn deque_both_ends_and_release() {
    let b = budget(1 << 20);
    let mut d = alloc_async::AVecDeque::<u32>::new_in(b);
    block_on(d.push_back(2)).unwrap();
    block_on(d.push_front(1)).unwrap();
    block_on(d.extend([3, 4, 5, 6])).unwrap();
    assert_eq!(d.iter().copied().collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6]);
    assert_eq!(b.used(), d.capacity() * 4);
    assert_eq!(d.pop_front(), Some(1));
    d.clear();
    d.shrink_to_fit();
    assert_eq!(b.used(), 0);
    block_on(d.push_back(1)).unwrap();
    drop(d);
    assert_eq!(b.used(), 0);
}

#[test]
fn deque_try_push_and_pending() {
    let b = budget(16);
    let mut d = alloc_async::AVecDeque::<u32>::new_in(b);
    for i in 0..4 {
        d.try_push_back(i).unwrap();
    }
    assert_eq!(d.try_push_front(9), Err(OverBudget(9)));
    let (w, _) = waker();
    let mut cx = Context::from_waker(&w);
    let mut fut = pin!(d.push_back(9));
    assert!(fut.as_mut().poll(&mut cx).is_pending());
}

#[test]
fn string_push_and_budget() {
    let b = budget(1 << 10);
    let mut s = alloc_async::AString::new_in(b);
    block_on(s.push_str("héllo")).unwrap();
    block_on(s.push('!')).unwrap();
    assert_eq!(&*s, "héllo!");
    assert_eq!(s.len(), 7);
    assert_eq!(b.used(), s.capacity());
    assert!(s.try_push_str(&"x".repeat(2000)).is_err());
    assert_eq!(block_on(s.push_str(&"x".repeat(2000))), Err(OverBudget(())));
    assert_eq!(s.pop(), Some('!'));
    drop(s);
    assert_eq!(b.used(), 0);
}

#[test]
fn btree_ordered_and_balanced() {
    let cost = alloc_async::ABTreeMap::<u32, u32>::entry_cost();
    let b = budget(cost * 100);
    let mut t = alloc_async::ABTreeMap::<u32, u32>::new_in(b);
    for i in (0..50).rev() {
        assert_eq!(block_on(t.insert(i, i * 10)).unwrap(), None);
    }
    assert_eq!(b.used(), cost * 50);
    assert_eq!(block_on(t.insert(7, 0)).unwrap(), Some(70)); // replace: free
    assert_eq!(b.used(), cost * 50);
    assert_eq!(t.first_key_value(), Some((&0, &0)));
    assert_eq!(t.range(10..13).map(|(k, _)| *k).collect::<Vec<_>>(), [10, 11, 12]);
    assert_eq!(t.remove(&3), Some(30));
    assert_eq!(t.pop_first(), Some((0, 0)));
    assert_eq!(b.used(), cost * 48);
    t.clear();
    assert_eq!(b.used(), 0);
    block_on(t.insert(1, 1)).unwrap();
    drop(t);
    assert_eq!(b.used(), 0);
}

#[test]
fn btree_insert_pends_then_proceeds() {
    let cost = alloc_async::ABTreeMap::<u32, u32>::entry_cost();
    let b = budget(cost * 2);
    let mut other = alloc_async::ABTreeMap::<u32, u32>::new_in(b);
    other.try_insert(1, 1).unwrap();
    other.try_insert(2, 2).unwrap();
    let mut t = alloc_async::ABTreeMap::<u32, u32>::new_in(b);
    assert_eq!(t.try_insert(3, 3), Err(OverBudget((3, 3))));
    let (w, count) = waker();
    let mut cx = Context::from_waker(&w);
    {
        let mut fut = pin!(t.insert(3, 3));
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        assert_eq!(other.pop_first(), Some((1, 1))); // frees an entry's cost
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
        assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(None))));
    }
    assert_eq!(t.len(), 1);
}

static GLOBAL: Budget = Budget::new(1 << 16);

#[test]
fn works_as_a_static() {
    let mut v = AVec::<u64>::new_in(&GLOBAL);
    block_on(v.push(1)).unwrap();
    assert_eq!(GLOBAL.used(), v.capacity() * 8);
    drop(v);
    assert_eq!(GLOBAL.used(), 0);
}

#[test]
fn raising_the_limit_wakes_waiters() {
    let b = budget(8);
    let mut v = AVec::<u64>::new_in(b);
    block_on(v.push(1)).unwrap();
    let (w, count) = waker();
    let mut cx = Context::from_waker(&w);
    let mut fut = pin!(v.push(2));
    assert!(fut.as_mut().poll(&mut cx).is_pending());
    b.set_limit(64);
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(()))));
}

#[test]
fn new_uses_the_global_budget() {
    // The only test touching the global budget, so its counts are ours alone.
    let g = alloc_async::global();
    assert_eq!(g.used(), 0);
    let mut v = AVec::<u64>::new();
    block_on(v.push(1)).unwrap();
    let mut m = AHashMap::<u8, u8>::new();
    block_on(m.insert(1, 1)).unwrap();
    assert!(g.used() >= v.capacity() * 8);
    drop((v, m));
    assert_eq!(g.used(), 0);
}

#[test]
fn set_from_rss_takes_a_percentage_of_memory() {
    let total = alloc_async::physical_memory().unwrap();
    let b = budget(1);
    let half = b.set_from_rss(50).unwrap();
    assert_eq!(b.limit(), half);
    assert_eq!(half, total / 2);
    assert_eq!(b.set_from_rss(100).unwrap(), total);
    assert!(b.set_from_rss(25).unwrap() < half);
    // Out-of-range percentages are rejected and leave the limit alone.
    let before = b.limit();
    assert_eq!(b.set_from_rss(0).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(b.set_from_rss(101).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(b.limit(), before);
}

#[test]
fn set_from_rss_wakes_waiters() {
    let b = budget(8);
    let mut v = AVec::<u64>::new_in(b);
    block_on(v.push(1)).unwrap();
    let (w, count) = waker();
    let mut cx = Context::from_waker(&w);
    let mut fut = pin!(v.push(2));
    assert!(fut.as_mut().poll(&mut cx).is_pending());
    b.set_from_rss(1).unwrap(); // 1% of RAM is far more than 8 bytes
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(()))));
}
