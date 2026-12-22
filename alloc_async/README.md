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
| `AHashMap<K, V>` | our own table | `insert` | `get`, `get_mut`, `remove`, `iter`, `clear`, `clear_and_shrink` |
| `ABTreeMap<K, V>` | `BTreeMap` | `insert`, `extend` | `get`, `range`, `remove`, `pop_first`, `pop_last`, `clear` |

`AHashMap` is an open-addressing table with a multiply-and-rotate Fx hash and no
`RandomState`. It is fast but not resistant to collision attacks: use it for
trusted keys.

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
- No entry API and no sets yet. Not `no_std`: the waiter list uses `std::sync::Mutex`.
- `ABTreeMap` accounting is an estimate; the others are exact (hash tables
  under-count by the old table's size while rehashing if the full peak does not fit).
- `set_from_rss` reads `/proc` and cgroup files, so it works on Linux only.

## Tests

```
cargo test -p alloc_async
```

`tests/deadlock.rs` forces deadlocks with a deterministic scheduler and prints how
often they occur. `tests/breaker.rs` covers `break_deadlock`, including real
threads with a watchdog.
