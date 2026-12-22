//! The byte charge is an estimate rebuilt from `std`'s capacity. This checks
//! it against what the allocator is really asked for, for several element
//! sizes and alignments, through growth, tombstoned rehashes and shrinking.

mod common;
use alloc_async::AHashMap;
use common::budget;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Spy;

thread_local! {
    /// Sizes of the allocations this thread makes while armed.
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static LAST: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

unsafe impl GlobalAlloc for Spy {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ARMED.try_with(|a| a.get()).unwrap_or(false) {
            let _ = LAST.try_with(|c| c.set((l.size(), l.align())));
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static SPY: Spy = Spy;

/// Insert and remove until the map's charge changes; every change must equal
/// the size of the allocation `std` just made.
fn check<K: Copy + std::hash::Hash + Eq + From<u32>, V: Copy + Default>() {
    let b = budget(usize::MAX);
    let mut m = AHashMap::<K, V>::new_in(b);
    // Warm the thread-locals so arming them allocates nothing.
    LAST.with(|c| c.set((0, 0)));
    let mut seen = 0;
    for i in 0..3000u32 {
        ARMED.with(|a| a.set(true));
        m.try_insert(K::from(i), V::default()).unwrap();
        ARMED.with(|a| a.set(false));
        let (size, _align) = LAST.with(|c| c.replace((0, 0)));
        if size != 0 {
            seen += 1;
            assert_eq!(m.table_bytes(), size, "after {} inserts: charged {} but allocated {size}", i + 1, m.table_bytes());
            assert_eq!(b.used(), size);
        }
        if i % 7 == 3 {
            m.remove(&K::from(i / 2));
        }
    }
    assert!(seen >= 8, "grew {seen} times");
    // Tombstones then rehash in place or grow: charge always matches.
    for round in 0..40u32 {
        for i in 0..200u32 {
            let k = K::from(100_000 + round * 1000 + i);
            ARMED.with(|a| a.set(true));
            m.try_insert(k, V::default()).unwrap();
            ARMED.with(|a| a.set(false));
            let (size, _) = LAST.with(|c| c.replace((0, 0)));
            if size != 0 {
                assert_eq!(m.table_bytes(), size);
            }
        }
        for i in 0..200u32 {
            m.remove(&K::from(100_000 + round * 1000 + i));
        }
        assert_eq!(b.used(), m.table_bytes());
    }
    // Shrinking allocates a smaller table.
    let before = m.table_bytes();
    ARMED.with(|a| a.set(true));
    m.shrink_to_fit();
    ARMED.with(|a| a.set(false));
    let (size, _) = LAST.with(|c| c.replace((0, 0)));
    if size != 0 {
        assert!(m.table_bytes() < before);
        assert_eq!(m.table_bytes(), size, "after shrink");
    }
    assert_eq!(b.used(), m.table_bytes());
}

#[test]
fn the_charge_matches_the_allocation() {
    check::<u32, u32>();
    check::<u64, u8>();
    check::<u32, [u8; 3]>();
    check::<u64, [u64; 5]>();
    check::<u32, ()>();
    #[derive(Clone, Copy)]
    #[repr(align(64))]
    struct Wide(#[allow(dead_code)] [u8; 64]);
    impl Default for Wide {
        fn default() -> Self {
            Wide([0; 64])
        }
    }
    check::<u64, Wide>();
}
