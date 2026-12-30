//! `Cell<&i32>` unsizes to `Cell<&dyn Debug>`: these wrappers unsize the
//! pointer they hold.

use std::cell::{Cell, RefCell, UnsafeCell};
use std::fmt::Debug;
fn main() {
    let x = 5;
    let c: Cell<&dyn Debug> = Cell::new(&x) as Cell<&i32>;
    let r: RefCell<&dyn Debug> = RefCell::new(&x);
    let a: Cell<&[u8]> = { let a: Cell<&[u8; 2]> = Cell::new(&[1, 2]); a };
    let u: UnsafeCell<Box<dyn Debug>> = UnsafeCell::new(Box::new(9u8)) as UnsafeCell<Box<u8>>;
    let w: Cell<Box<dyn Debug>> = { let b: Cell<Box<u16>> = Cell::new(Box::new(3)); b };
    println!("{:?} {:?} {:?} {:?} {:?}", c.get(), r.borrow(), a.get(), u.into_inner(), w.into_inner());
}
