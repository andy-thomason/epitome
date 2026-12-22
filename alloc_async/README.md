# alloc_async

Containers whose growth is protected by a shared memory budget.

Any method that can **extend** memory is `async`. It reserves the bytes first,
and if the budget is full it returns `Poll::Pending` until another container
frees some. Methods that only read or shrink are ordinary functions.

A `Budget` is an atomic count of bytes in use plus a limit. There is no runtime
dependency; the futures use only `core::task`, so they run on any executor.

Everything below is from `examples/budget_tour.rs`; run it yourself with

```
cargo run -p alloc_async --example budget_tour
```

## Setting up a budget

```rust
use alloc_async::{AVec, Budget};

// 1. The built-in process-wide budget behind every `new()`. Unlimited until you set a limit:
alloc_async::global().set_from_rss(50)?;      // half of physical RAM (Linux)
alloc_async::global().set_limit(1 << 30);     // or an explicit number of bytes
let v = AVec::<u64>::new();

// 2. Budgets of your own, as statics, for separate subsystems:
static CACHE: Budget = Budget::new(64 << 20);
let c = AVec::<u64>::new_in(&CACHE);
```

## Using the containers

```rust
static ROOMY: Budget = Budget::new(1 << 20);

let mut v = AVec::<u64>::new_in(&ROOMY);
v.push(1).await?;
v.extend_from_slice(&[2, 3, 4]).await?;

let mut q = AVecDeque::<u8>::new_in(&ROOMY);
q.push_back(2).await?;
q.push_front(1).await?;

let mut s = AString::new_in(&ROOMY);
s.push_str("héllo").await?;

let mut m = AHashMap::<&str, u32>::new_in(&ROOMY);
m.insert("one", 1).await?;
m.get("one");                                  // synchronous: Some(&1)

let mut t = ABTreeMap::<u32, &str>::new_in(&ROOMY);
t.insert(3, "c").await?;
t.first_key_value();                           // synchronous
```

```
vec      [1, 2, 3, 4]  capacity 4  used 32 bytes
deque    [1, 2]
string   "héllo!"  (7 bytes)
hashmap  one=Some(1) three=None  len 2
btree    [(1, "a"), (2, "b"), (3, "c")]  first Some((1, "a"))
total used 320 bytes
after drop 0 bytes
```

Dropping a container gives all its bytes back.

| Type | Wraps | Async (can grow) | Sync |
|---|---|---|---|
| `AVec<T>` | `Vec` | `push`, `insert`, `reserve`, `extend_from_slice`, `resize`, `extend` | `pop`, `remove`, `truncate`, `clear`, `shrink_to_fit`, slice access |
| `AVecDeque<T>` | `VecDeque` | `push_back`, `push_front`, `reserve`, `extend` | `pop_*`, `front`, `back`, `get`, `iter`, `clear`, `shrink_to_fit` |
| `AString` | `String` | `push_str`, `push`, `reserve` | `pop`, `truncate`, `clear`, `shrink_to_fit`, `as_str` |
| `AHashMap<K, V, S>` | our own table | `insert`, `entry(..).or_insert*`, `reserve`, `extend`, `from_iter`, `with_capacity`, `clone_async` | `get*`, `remove*`, `retain`, `drain`, `iter*`, `keys`, `values*`, `shrink_to_fit`, `clear*`, `try_clone` |
| `AHashSet<T, S>` | `AHashMap<T, ()>` | `insert`, `replace`, `reserve`, `extend`, `from_iter` | `contains`, `remove`, `take`, `retain`, `drain`, `union`/`intersection`/`difference`/`symmetric_difference`, `is_subset`/`is_superset`/`is_disjoint` |
| `ABTreeMap<K, V>` | `BTreeMap` | `insert`, `entry(..).or_insert*`, `extend`, `append`, `from_iter`, `clone_async` | `get*`, `range*`, `remove*`, `pop_*`, `first/last_entry`, `retain`, `split_off`, `iter*`, `try_clone` |
| `ABTreeSet<T>` | `BTreeSet` | `insert`, `replace`, `extend`, `append`, `from_iter` | `contains`, `remove`, `take`, `pop_*`, `range`, `retain`, `split_off`, set algebra |

Every growing method has a `try_*` form that never suspends (`try_insert`,
`try_reserve`, `try_clone`, `Entry::try_or_insert`, ...). The entry API's
`or_insert_with` and `or_default` only run your closure *after* the memory is
secured, so it is never called for an insert that fails. `Clone` is not
implemented (it allocates); use `try_clone()` or `clone_async().await`.

`AHashMap` wraps `std`'s `HashMap`, which is `hashbrown` (a control-byte table at 7/8
load, probed a SIMD group at a time), with an Fx hash and no `RandomState`. It is fast
but not resistant to collision attacks: use it for trusted keys. The hash's low bits
pick the bucket and its top seven bits are the tag, so a custom hasher needs
well-mixed bits at both ends (`FxHasher::finish` rotates the multiply's good high
bits down for this).

`std` does not report how many buckets it holds or what it allocated, so the budget
is charged an estimate rebuilt from the map's capacity: the buckets (padded to the
control bytes' alignment), one control byte per bucket and one trailing group of 16
(8 off x86_64). `AHashMap::table_bytes_for(buckets)` gives it, and
`tests/table_size.rs` checks it against the sizes the allocator is really asked for.
The growth is charged *before* `std` allocates, which is why `entry` does not use
`std`'s entry (that allocates while it is being made).

## What happens when you exceed the budget

There are five outcomes, depending on how you call:

| You call | Budget is full | The request is bigger than the whole limit |
|---|---|---|
| `try_push`, `try_insert`, ... | `Err(OverBudget(item))` at once | `Err(OverBudget(item))` |
| `push(..).await`, `insert(..).await`, ... | **suspends** until memory is freed | `Err(OverBudget(item))` at once |

Nothing is ever allocated past the limit by these calls, and a failed call leaves
the container unchanged.

### `try_*`: fail fast and get your item back

```rust
static TIGHT: Budget = Budget::new(64);

let mut v = AVec::<u64>::new_in(&TIGHT);
let mut pushed = 0;
let rejected = loop {
    match v.try_push(pushed) {
        Ok(()) => pushed += 1,
        Err(OverBudget(item)) => break item,   // the item is handed back
    }
};
```

```
pushed 8 items; item 8 came back; len 8  used 64/64
```

### `.await`: wait for memory

`push` suspends rather than failing. Whoever frees memory wakes it:

```rust
let mut hog = AVec::<u8>::new_in(&WAIT);          // budget 64
hog.reserve(60).await?;

let mut v = AVec::<u64>::new_in(&WAIT);
let push = v.push(7);                             // needs 8 bytes; only 4 are free
// polled: Poll::Pending, registered as a waiter
drop(hog);                                        // frees 60 bytes and wakes the waiter
// polled again: Poll::Ready(Ok(()))
```

```
hog holds 60 of 64 bytes
push(7) -> Pending   waiting: 1 task, 8 bytes
hog dropped: waker called 1 time(s)
push(7) -> Ready(true)
vec = [7], used 8
```

Waiting is **cancel-safe**: bytes are taken only when the call completes, and
dropping a pending future removes it from the queue. Wake-up is wake-all with no
fairness, so a large request can be starved by smaller ones.

### A request bigger than the whole limit

Waiting could never help, so it fails immediately:

```
reserve(100) of u64 = 800 bytes  -> Err(OverBudget)
push_str of 100 bytes            -> Err(OverBudget)
```

### Memory is counted by capacity

Counting follows what is actually held, so `pop` and `remove` free **nothing**;
`shrink_to_fit`, `clear_and_shrink` and drop do. A producer/consumer pair that
only pops will not unblock a waiting producer until the consumer shrinks or
drops. `ABTreeMap` is the exception: `std`'s nodes are private, so it charges an
estimate, `size_of::<K>() + size_of::<V>() + ENTRY_OVERHEAD` per entry, refunded
exactly on removal. Heap data owned by elements (the bytes of a `String` stored in
an `AVec`) is not counted unless it lives in its own `A*` container.

## Deadlocks and `break_deadlock`

Tasks that **hold** memory while **waiting** for more can deadlock, and the
budget cannot tell on its own. Two tasks each holding half and wanting the other
half is enough, and so is one task waiting on memory it holds itself. In the
tests, a budget at half the worst-case demand deadlocked about half of the
random workloads.

```
a: Pending   b: Pending   used 32/32
waiting 2 tasks; nothing will ever wake them
```

`break_deadlock()` lets the **oldest** waiter take its bytes even though they
exceed the limit, and wakes it. This is a *temporary overdraft*: while `used` is
over the limit no new request succeeds, so the budget drains back as memory is
released.

```
break_deadlock() -> Some(16)   (the oldest waiter is granted its bytes)
a: Ready(true)   used 48/32   overdrawn by 16
b is still waiting: 1 task
a dropped: used 16, overdrawn 0; b can now be served
b.reserve(32) -> Ok(())
```

The crate has no watchdog of its own. Call `break_deadlock()` from your
executor's idle hook, or from a thread that watches for no progress:

```rust
std::thread::spawn(|| {
    let b = alloc_async::global();
    let mut last = (0, 0);
    loop {
        std::thread::sleep(Duration::from_millis(50));
        let now = (b.waiting(), b.used());
        if now.0 > 0 && now == last {          // someone waits and nothing has moved
            b.break_deadlock();
        }
        last = now;
    }
});
```

Inspection: `waiting()`, `waiting_bytes()`, `overdrawn()`, `used()`, `limit()`,
`available()`.

Breaking is a **last resort**. With a badly undersized budget the system spends
its time overdrawn: at 6 units against a 36-unit worst case, every workload in the
tests needed about 34 breaks. Size the budget near the worst-case peak.

### Raising the limit also frees waiters

`set_limit` and `set_from_rss` wake everyone, which is the manual alternative:

```
full at 8 items; push(99) -> Pending
set_limit(256); push(99) -> Ready(true)
```

Lowering the limit never takes back memory already held; it only makes new
requests harder.

## Budget reference

| | |
|---|---|
| `Budget::new(limit)` | `const fn`, for `static` budgets |
| `alloc_async::global()` | the budget behind every `new()` |
| `set_limit(n)` | change the limit; wakes waiters |
| `set_from_rss(percent)` | limit = `percent`% of physical memory, or the cgroup limit if lower; 1..=100, Linux only |
| `try_acquire(n)`, `acquire(n)`, `release(n)` | direct use |

## Limits

- Wake-up is wake-all, with no fairness.
- Not `no_std`: the waiter list uses `std::sync::Mutex`, and `AHashMap` is `std`'s
  `HashMap` (a `no_std` map would need the `hashbrown` crate).
- `AHashMap`'s byte count is an estimate of `std`'s allocation (see above), exact for
  today's `std` on x86_64 and possibly a few bytes off where hashbrown's group is 8 wide.
  A `std` that changed its table layout would need the estimate updated.
- `entry` looks the key up again when it needs the slot (two lookups), because `std`'s
  own entry allocates before the budget has been asked.
- No `get_disjoint_mut`, no `HashMap::raw_entry`-style APIs.
- `ABTreeMap` accounting is an estimate; the others are exact (hash tables
  under-count by the old table's size while rehashing if the full peak does not fit).
- `set_from_rss` reads `/proc` and cgroup files, so it works on Linux only.

## Performance

`cargo run --release -p alloc_async --example bench_hashmap` compares `AHashMap`
with `std`'s `HashMap`, once with its default SipHash and once with our Fx hash
(to separate the hash from the table). `AHashMap` *is* `std`'s table, so the
`A/try` column against `std/Fx` is the cost of the budget accounting and nothing
else. The budget is unlimited, so nothing waits. Best-of-N, ns per element, on an
AMD Ryzen 9 9955HX (Zen 5) shared with other jobs, so treat differences under about
20% as noise.

| u64 random keys, N = 1M | std SipHash | std Fx | `AHashMap` `try_insert` |
|---|---:|---:|---:|
| insert (grow) | 38 | 22 | 25 |
| insert (reserved) | 26 | 14 | 18 |
| lookup hit | 52 | 15 | 15 |
| lookup miss | 11 | 3.3 | 3.1 |
| remove all | 48 | 26 | 23 |

- Lookups, misses, removes and iteration are at parity with `std`+Fx (0.95 to 1.1x).
- Inserts cost 10 to 25% more than `std`+Fx: each insert asks whether the table is
  full, and growth is charged first. Growth itself is one atomic add per table
  rebuild. `insert` polled as a future is within a few ns of `try_insert`.
- Against the default `HashMap` (SipHash) `AHashMap` is about 3.5x faster on integer
  lookups and 1.5 to 2x on inserts and removes. On `String` keys, where hashing and
  comparing the key dominate, it is within 5% of `std`+Fx.
- An earlier version of this crate had its own control-byte table with an AVX512BW
  probe (mask registers), an SSE2 probe and a SWAR fallback. It matched `std`+Fx on
  instruction count after tuning but stayed 10 to 25% slower, and the AVX512 probe
  only paid for itself when lookups were batched or the build enabled the feature.
  Wrapping `std` is simpler and faster.

## Tests

```
cargo test -p alloc_async
```

`tests/deadlock.rs` forces deadlocks with a deterministic scheduler and prints how
often they occur. `tests/breaker.rs` covers `break_deadlock`, including real
threads with a watchdog. `tests/hashmap_model.rs` runs the map against `std`'s `HashMap` with colliding and
constant hashers, tombstone churn, leaked `drain`, partial `into_iter` and a hasher
that panics mid-rehash, checking the budget charge and every element's drop count.
`tests/table_size.rs` compares the charge with what the allocator is asked for, for
several element sizes and alignments. The suite passes under AddressSanitizer on nightly
(`RUSTFLAGS=-Zsanitizer=address cargo +nightly test --target x86_64-unknown-linux-gnu`;
the test helper's deliberately leaked budgets show up as leak reports).
