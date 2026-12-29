//! `impl Trait` results inside nested adapters have layouts, and a trait's
//! `Self::Output` of a supertrait is at that supertrait's arguments.

trait Second: std::ops::Index<usize> {
    fn second(&self) -> &Self::Output {
        &self[1]
    }
}

impl<T> Second for [T] {}

fn below(x: usize) -> impl Iterator<Item = usize> {
    0..x
}

fn main() {
    let a: usize = (0..5).flat_map(below).flat_map(below).sum();
    let b: usize = (0..5usize).flat_map(|x| (0..x).flat_map(|y| 0..y)).sum();
    println!("{a} {b}");
    println!("{}", [7u8, 8, 9][..].second());
}
