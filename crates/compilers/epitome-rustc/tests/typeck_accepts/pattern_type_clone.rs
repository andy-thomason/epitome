//! A pattern type is `Clone` and `Copy` when its base type is.

#![feature(pattern_types, pattern_type_macro)]

use std::pat::pattern_type;

#[derive(Clone, Copy)]
struct NonZero(pattern_type!(u32 is 1..));

fn main() {
    let a: Option<NonZero> = None;
    let _b = a.clone();
}
