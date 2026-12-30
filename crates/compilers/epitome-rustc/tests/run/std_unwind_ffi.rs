//! `extern "C-unwind"` lets a panic through; `extern "C"` does not: its
//! panic aborts ("panic in a function that cannot unwind").

use std::panic;

extern "C-unwind" fn through(n: u32) -> u32 {
    if n > 0 {
        panic!("through {n}");
    }
    1
}

extern "C" fn blocked(n: u32) -> u32 {
    if n > 0 {
        panic!("blocked {n}");
    }
    2
}

struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    println!("{} {}", through(0), blocked(0));
    let r = panic::catch_unwind(|| {
        let _d = D("caller of through");
        through(3)
    });
    println!("caught: {}", r.is_err());
    let _m = D("main");
    blocked(std::hint::black_box(1));
    println!("not reached");
}
