//! What the derives write (bounds on associated types, `const` impls of
//! `derive_const`, a derive named by path), a `where` clause that says
//! `PointeeSized`, and an impl whose self type is a projection.

#![feature(derive_const, const_trait_impl, const_clone, const_cmp, sized_hierarchy)]

use std::marker::PointeeSized;

#[derive(Clone, Debug)]
struct Peek<I: Iterator> {
    next: Option<I::Item>,
}

#[::core::prelude::v1::derive(::core::clone::Clone, ::core::marker::Copy)]
struct ByPath(u8);

#[derive(Copy)]
#[derive_const(Clone)]
struct Octets([u8; 4]);

#[derive_const(Clone, PartialEq)]
struct Pair<T>(T, T);

const fn twice(p: &Pair<u8>, o: &Octets) -> (bool, u8) {
    let q = p.clone();
    (q.eq(p), o.clone().0[3])
}

fn address<T>(x: &T) -> usize
where
    T: PointeeSized,
{
    x as *const T as *const u8 as usize
}

struct List<T>(Vec<T>);

trait Fill<I> {
    fn fill(&mut self, iter: I);
}

impl<I: IntoIterator> Fill<I> for List<I::Item> {
    fn fill(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl<T> List<T> {
    fn take<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        <Self as Fill<I>>::fill(self, iter);
    }
}

fn main() {
    let p: Peek<std::vec::IntoIter<u8>> = Peek { next: Some(1) };
    assert_eq!(format!("{:?}", p.clone()), "Peek { next: Some(1) }");
    let b = ByPath(2);
    let c = b;
    assert_eq!(b.clone().0 + c.0, 4);
    assert_eq!(twice(&Pair(1, 2), &Octets([1, 2, 3, 4])), (true, 4));
    let text: &str = "x";
    assert_ne!(address(text), 0);
    let mut list = List(vec![1]);
    list.take([2, 3]);
    assert_eq!(list.0, [1, 2, 3]);
}
