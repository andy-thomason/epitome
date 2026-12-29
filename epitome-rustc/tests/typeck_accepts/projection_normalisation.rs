//! `R::Offset` where `R: Reader<Offset = O>` is an `O` wherever it is
//! written or reached: a parameter, a `let`, a field bound by a pattern, a
//! default of a type parameter, a supertrait's associated type.

trait Reader: Clone + PartialEq {
    type Offset: Copy + PartialEq;
}

#[derive(Clone, PartialEq)]
struct R8;

impl Reader for R8 {
    type Offset = u32;
}

#[derive(Clone, Copy, PartialEq)]
struct Offset<T>(T);

#[derive(Clone, PartialEq)]
enum Text<R, O = <R as Reader>::Offset>
where
    R: Reader<Offset = O>,
    O: Copy + PartialEq,
{
    Direct(R),
    Pointer(Offset<O>),
}

#[derive(Clone, PartialEq)]
enum Entry<R, Offset = <R as Reader>::Offset>
where
    R: Reader<Offset = Offset>,
    Offset: Copy + PartialEq,
{
    Define { text: Text<R> },
    Import { offset: Offset },
}

fn parameter<R, T: Copy + PartialEq>(long: <R as Reader>::Offset, short: R::Offset) -> (T, T)
where
    R: Reader<Offset = T>,
{
    let written: R::Offset = long;
    (written, short)
}

fn pattern<R, O: Copy + PartialEq>(e: &Entry<R, O>)
where
    R: Reader<Offset = O>,
{
    if let Entry::Define { text } = e {
        let _: &Text<R, O> = text;
    }
}

trait Sealed {
    type Storage;
}

trait ArrayLike: Sealed {
    type Item;
    fn as_slice(storage: &Self::Storage) -> &[Self::Item];
}

impl<T, const N: usize> Sealed for [T; N] {
    type Storage = [T; N];
}

impl<T, const N: usize> ArrayLike for [T; N] {
    type Item = T;
    fn as_slice(storage: &Self::Storage) -> &[T] {
        storage
    }
}

fn main() {
    assert!(parameter::<R8, u32>(1, 2) == (1, 2));
    let a: Entry<R8> = Entry::Define { text: Text::Pointer(Offset(3)) };
    pattern(&a);
    assert!(a.clone() == a);
    assert_eq!(<[u8; 2] as ArrayLike>::as_slice(&[1, 2]).len(), 2);
}
