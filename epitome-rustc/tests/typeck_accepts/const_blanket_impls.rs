//! What a `const` context may call: through a blanket `const impl`, through a
//! `[const]` bound written as `impl Trait`, and, in a method of a `const`
//! trait that is not itself `const`, anything.

#![feature(const_trait_impl, const_cmp, const_destruct, rustc_attrs)]

use std::marker::Destruct;

const trait Longest<Other>: Sized {
    fn longest(left: &[Self], right: &[Other]) -> usize;
}

const impl<A: [const] Ord> Longest<A> for A {
    fn longest(left: &[A], right: &[A]) -> usize {
        if left.len() > right.len() { left.len() } else { right.len() }
    }
}

const fn longest<T: [const] Ord>(a: &[T], b: &[T]) -> usize {
    Longest::longest(a, b)
}

const fn apply(f: impl [const] FnOnce(u32) -> u32 + [const] Destruct) -> u32 {
    f(1)
}

struct Runner;

const trait Run {
    #[rustc_non_const_trait_method]
    fn run<F: FnOnce() -> u32>(&self, f: F) -> u32 {
        f()
    }
}

const impl Run for Runner {}

fn main() {
    assert_eq!(longest(&[1u8], &[2, 3]), 2);
    assert_eq!(apply(|x| x), 1);
    assert_eq!(Runner.run(|| 2), 2);
}
