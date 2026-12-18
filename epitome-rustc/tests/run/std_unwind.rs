//! Panics unwind: drops run on the way out, `catch_unwind` catches the
//! payload, `resume_unwind` goes on, a thread's panic is its `join`'s
//! error, and a lock is poisoned. The last panic is not caught: the
//! process exits with 101 after `main`'s locals are dropped.

use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        println!("  drop {}", self.0);
    }
}

fn boom(what: &str) -> u32 {
    let _g = D("boom's guard");
    if what.len() > 0 {
        panic!("boom: {what}");
    }
    7
}

fn nested(n: u32) -> u32 {
    let _d = D("nested");
    if n == 0 { boom("deep") } else { nested(n - 1) + 1 }
}

fn payload_text(e: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        format!("&str {s}")
    } else if let Some(s) = e.downcast_ref::<String>() {
        format!("String {s}")
    } else if let Some(n) = e.downcast_ref::<i32>() {
        format!("i32 {n}")
    } else {
        "something else".to_string()
    }
}

struct Pair {
    a: D,
    b: D,
}

fn main() {
    panic::set_hook(Box::new(|info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "?".to_string()
        };
        println!("hook: {msg}");
    }));

    println!("1. drops on the way out");
    let r = panic::catch_unwind(|| {
        let _a = D("a");
        let _b = D("b");
        nested(2)
    });
    println!("  caught {}", r.is_err());

    println!("2. the payload");
    let r = panic::catch_unwind(|| panic!("plain"));
    println!("  {}", payload_text(&r.unwrap_err()));
    // (A literal argument is folded into the string by rustc, which makes the
    // payload a `&str`; a value only known at run time makes a `String`.)
    let five = std::hint::black_box(5);
    let r = panic::catch_unwind(|| panic!("formatted {}", five));
    println!("  {}", payload_text(&r.unwrap_err()));
    let r = panic::catch_unwind(|| panic::panic_any(42i32));
    println!("  {}", payload_text(&r.unwrap_err()));

    println!("3. resume_unwind");
    let r = panic::catch_unwind(|| {
        let _o = D("outer");
        let inner = panic::catch_unwind(|| {
            let _i = D("inner");
            boom("first")
        });
        println!("  inner caught");
        panic::resume_unwind(inner.unwrap_err());
    });
    println!("  outer caught {}", payload_text(&r.unwrap_err()));

    println!("4. values and fields");
    let r = panic::catch_unwind(|| {
        let v = vec![D("v0"), D("v1"), D("v2")];
        let _p = Pair { a: D("pa"), b: D("pb") };
        let t = (D("t0"), D("t1"));
        let o = Some(D("some"));
        let bx = Box::new(D("boxed"));
        let rc = Rc::new(D("rc"));
        let _rc2 = rc.clone();
        drop(t);
        if v.len() == 3 {
            boom("values");
        }
        drop((o, bx));
    });
    println!("  caught {}", r.is_err());

    println!("5. moved values are dropped once");
    let r = panic::catch_unwind(|| {
        let a = D("moved away");
        let keep = D("kept");
        let eat = |d: D| {
            println!("  eating {}", d.0);
        };
        eat(a);
        let _k = keep;
        boom("after the move");
    });
    println!("  caught {}", r.is_err());

    println!("6. loops, iterators and closures");
    let r = panic::catch_unwind(|| {
        let mut seen = Vec::new();
        for i in 0..5 {
            let _it = D("iteration");
            seen.push(i);
            if i == 2 {
                panic!("at {i}");
            }
        }
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));
    let r = panic::catch_unwind(|| {
        let items: Vec<String> = (0..4)
            .map(|i| {
                if i == 3 {
                    panic!("map {i}");
                }
                format!("item {i}")
            })
            .collect();
        items.len()
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));

    println!("7. std's own panics");
    let v = vec![1, 2, 3];
    let i = std::hint::black_box(9);
    let r = panic::catch_unwind(AssertUnwindSafe(|| v[i]));
    println!("  index: {}", r.is_err());
    let z = std::hint::black_box(0u32);
    let r = panic::catch_unwind(|| 10 / z);
    println!("  divide: {}", r.is_err());
    let none: Option<u32> = std::hint::black_box(None);
    let r = panic::catch_unwind(|| none.unwrap());
    println!("  unwrap: {}", r.is_err());
    let cell = RefCell::new(1);
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _a = cell.borrow_mut();
        let _b = cell.borrow_mut();
    }));
    println!("  refcell: {} (usable again: {})", r.is_err(), cell.try_borrow_mut().is_ok());
    let map: HashMap<u32, u32> = HashMap::new();
    let r = panic::catch_unwind(AssertUnwindSafe(|| map[&3]));
    println!("  map index: {}", r.is_err());

    println!("8. threads and locks");
    let h = std::thread::spawn(|| {
        let _t = D("in the thread");
        boom("thread")
    });
    println!("  join: {}", h.join().is_err());
    let m = Arc::new(Mutex::new(5));
    let m2 = m.clone();
    let _ = std::thread::spawn(move || {
        let _g = m2.lock().unwrap();
        panic!("holding the lock");
    })
    .join();
    println!("  poisoned: {}", m.is_poisoned());
    println!("  value through the poison: {}", *m.lock().unwrap_or_else(|e| e.into_inner()));

    println!("9. a panic in a drop, outside unwinding");
    struct Bad;
    impl Drop for Bad {
        fn drop(&mut self) {
            panic!("bad drop");
        }
    }
    let r = panic::catch_unwind(|| {
        let _x = D("before bad");
        let _b = Bad;
        let _y = D("after bad");
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));

    println!("9b. a drop that panics: the rest is still dropped");
    struct Loud(&'static str, bool);
    impl Drop for Loud {
        fn drop(&mut self) {
            println!("  drop {}", self.0);
            if self.1 {
                panic!("{} panicked", self.0);
            }
        }
    }
    struct Holder {
        first: Loud,
        second: Loud,
        third: Loud,
    }
    let r = panic::catch_unwind(|| {
        let _h = Holder { first: Loud("first", false), second: Loud("second", true), third: Loud("third", false) };
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));
    let r = panic::catch_unwind(|| {
        let _t = (Loud("t0", true), Loud("t1", false), Loud("t2", false));
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));
    let r = panic::catch_unwind(|| {
        let _v = vec![Loud("e0", false), Loud("e1", true), Loud("e2", false), Loud("e3", false)];
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));
    let r = panic::catch_unwind(|| {
        let _b: Box<[Loud]> = vec![Loud("b0", true), Loud("b1", false)].into_boxed_slice();
        let _o = Some(Loud("opt", false));
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));
    enum E {
        One(Loud, Loud),
        Two,
    }
    let r = panic::catch_unwind(|| {
        let _e = E::One(Loud("e.0", true), Loud("e.1", false));
        let _two = E::Two;
    });
    println!("  caught {}", payload_text(&r.unwrap_err()));

    println!("10. not caught");
    let _main_guard = D("main's guard");
    let _ = panic::take_hook();
    nested(1);
    println!("not reached");
}
