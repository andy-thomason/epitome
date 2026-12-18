//! A function item as a `Box<dyn Fn>` (its vtable calls it), boxes
//! coerced in `match` and `if` arms, `[x; _]` taking its length from
//! the type, `s[..n].try_into()` borrowing the slice, and a `HashMap`
//! (hashbrown's allocator is `core`'s).

use std::collections::HashMap;

fn shout(x: &u32) {
    println!("shout {x}");
}

fn double(x: u32) -> u32 {
    x * 2
}

enum Hook {
    Default,
    Custom(Box<dyn Fn(&u32) + Send + Sync + 'static>),
}

impl Hook {
    fn into_box(self) -> Box<dyn Fn(&u32) + Send + Sync + 'static> {
        match self {
            Hook::Default => Box::new(shout),
            Hook::Custom(hook) => hook,
        }
    }
}

fn pick(b: bool, g: Box<dyn Fn(u32) -> u32>) -> Box<dyn Fn(u32) -> u32> {
    if b { Box::new(double) } else { g }
}

struct Raw {
    tag: u32,
    slots: [*const (); 3],
}

fn main() {
    let f: Box<dyn Fn(&u32)> = Box::new(shout);
    f(&1);
    Hook::Default.into_box()(&2);
    Hook::Custom(Box::new(|x| println!("custom {x}"))).into_box()(&3);
    println!("{} {}", pick(true, Box::new(|x| x + 1))(10), pick(false, Box::new(|x| x + 1))(10));
    let calls: Vec<(&str, Box<dyn FnMut() -> u32>)> = vec![("a", Box::new(|| 1)), ("b", Box::new(|| 2))];
    for (n, mut c) in calls {
        println!("{n} {}", c());
    }

    let r = Raw { tag: 7, slots: [core::ptr::null(); _] };
    println!("{} {}", r.tag, r.slots.len());

    let buf = std::hint::black_box([1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
    let a = u64::from_ne_bytes(buf[..8].try_into().unwrap());
    let b = u64::from_ne_bytes(buf[8..].try_into().unwrap());
    println!("{a:x} {b:x}");

    let mut m: HashMap<&str, u32> = HashMap::new();
    for (i, w) in ["one", "two", "three", "two"].into_iter().enumerate() {
        *m.entry(w).or_insert(0) += i as u32;
    }
    let mut v: Vec<_> = m.iter().collect();
    v.sort();
    println!("{v:?} {:?}", m.get("three"));
}
