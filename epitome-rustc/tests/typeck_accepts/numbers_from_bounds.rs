//! What settles an unsuffixed number or an empty array's element before
//! the `i32` fallback: a bound only one impl fits (of a call, a method or
//! a comparison, through that impl's `where` clauses), a cast, and a
//! closure's declared result.

trait Borrowed<X> {
    fn get(&self) -> X;
}

impl<B: Copy> Borrowed<B> for B {
    fn get(&self) -> B {
        *self
    }
}

impl<'a, B: Copy> Borrowed<B> for &'a B {
    fn get(&self) -> B {
        **self
    }
}

fn pick<A: Borrowed<usize>>(a: A) -> usize {
    a.get()
}

fn half(x: (u64, u32)) -> Result<u32, (u64, u32)> {
    Ok(x.1)
}

fn main() {
    let n = 3;
    assert_eq!(pick(n), 3);

    let empty: [isize; 0] = [];
    let xs = [1, 2, 3];
    let ys = [1, 2, 0];
    assert!(!xs.iter().lt(ys.iter()));
    assert!(ys.iter().lt(xs.iter()));
    assert!(empty.iter().lt(xs.iter()));

    let mut bytes = [0u8; 2];
    let r = &mut bytes;
    assert_eq!(&[0; 2], r);

    let none = IntoIterator::into_iter([] as [String; 0]);
    assert_eq!(none.len(), 0);
    let units: &[()] = &[];
    assert_eq!(Some(&[] as _), Some(units));

    let mut it = std::iter::once((3, 0)).peekable();
    assert_eq!(it.next_if_map(half), Some(0));
    let mut it = std::iter::once((3, 0)).peekable();
    let got = it.next_if_map(half);
    assert!(got != None);
}
