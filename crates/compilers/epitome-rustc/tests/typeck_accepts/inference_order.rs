//! Unknowns that something later, or something waiting, settles: what a
//! pointer cast points to, what a `for` over a `zip` yields, what a bounded
//! argument is, what the arms of an `if` or `match` unsize to, and what a
//! method's expected result makes a closure's argument. And `Self::Name`
//! for an impl's generic associated type.

use std::collections::BTreeSet;
use std::fmt::Debug;

struct S(u32);

fn casts() {
    let mut buf = Vec::with_capacity(4);
    let _as_signed = buf.as_mut_ptr() as *mut i8;
    buf.push(1u8);
    let null = std::ptr::null_mut();
    let _other = null as *const u32;
    let _same: *mut u8 = null;
    // Nothing else says what `cast` gives: the pointee of the target.
    let s = S(5);
    let bytes = &s as *const S as *const u8;
    let q = bytes.cast() as *const S;
    assert_eq!(unsafe { (*q).0 }, 5);
}

fn zipped<I: Iterator<Item = u8>>(a: &[u8], b: I) -> u8 {
    let mut sum = 0;
    for (x, y) in a.iter().zip(b) {
        let y: u8 = y;
        sum += *x + y;
    }
    sum
}

fn contains<'a, T: Ord>(items: &'a [T], set: &BTreeSet<T>) -> Option<&'a T> {
    let mut items = items.iter();
    loop {
        let x = items.next()?;
        if !set.contains(&x) {
            return Some(x);
        }
    }
}

fn arms(a: u8, s: &u8, v: &Vec<u8>) -> String {
    let d: &dyn Debug = match a {
        0 => s,
        1 => v,
        _ => &"x",
    };
    let e: &[u8] = if a == 0 { &[1, 2] } else { &[3, 4, 5] };
    let b: Box<[u8]> = if a == 0 { Box::new([1]) } else { Box::new([2, 3]) };
    format!("{d:?} {e:?} {b:?}")
}

// The `0` of `extra` says nothing: the result makes `acc` a `usize`.
fn counted(v: &[u8]) -> usize {
    let extra = if v.is_empty() { 0 } else { 1 };
    v.iter().fold(extra, |acc, &b| acc.wrapping_add(b as usize))
}

trait Lend {
    type Out<'a>
    where
        Self: 'a;
    fn lend(&mut self) -> Self::Out<'_>;
}

impl Lend for S {
    type Out<'a> = &'a u32;
    fn lend(&mut self) -> &u32 {
        &self.0
    }
}

trait Once {
    type Value;
    fn once(self) -> Self::Value;
}

impl<'a, T: Lend> Once for &'a mut T {
    type Value = T::Out<'a>;
    fn once(self) -> Self::Value {
        T::lend(self)
    }
}

fn main() {
    assert_eq!(counted(&[1, 2]), 4);
    assert_eq!(*S(6).once(), 6);
    casts();
    assert_eq!(zipped(&[1, 2], [3, 4].into_iter()), 10);
    assert_eq!(contains(&[1, 2], &BTreeSet::from([1])), Some(&2));
    assert_eq!(arms(0, &9, &vec![7]), "9 [1, 2] [1]");
    assert_eq!(arms(1, &9, &vec![7]), "[7] [3, 4, 5] [2, 3]");
}
