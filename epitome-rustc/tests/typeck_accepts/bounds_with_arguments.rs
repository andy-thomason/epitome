//! `T::name` where two bounds of one trait offer it: the argument says which.
//! And `G::Output` of a bound `G: Source` takes the trait's default argument.

trait Make<T> {
    fn make(t: T) -> Self;
}

struct Tag(&'static str);

impl Make<u8> for Tag {
    fn make(_: u8) -> Self {
        Tag("u8")
    }
}

impl Make<bool> for Tag {
    fn make(_: bool) -> Self {
        Tag("bool")
    }
}

fn pick<S, A>(a: A, n: u8) -> (S, S)
where
    S: Make<u8> + Make<A>,
{
    (S::make(a), S::make(n))
}

fn convert<W>(x: u16) -> (W, W)
where
    W: From<u8> + From<u16>,
{
    (W::from(x), W::from(1u8))
}

trait Source<R = ()> {
    type Output;
    fn get(&self, r: R) -> Self::Output;
}

struct Seven;

impl Source for Seven {
    type Output = u32;
    fn get(&self, _: ()) -> u32 {
        7
    }
}

fn read<G: Source>(g: &G) -> Option<G::Output> {
    match Some(g.get(())) {
        Some(n) => Some(n),
        None => None,
    }
}

fn main() {
    let (a, b): (Tag, Tag) = pick(true, 3);
    assert_eq!((a.0, b.0), ("bool", "u8"));
    let (c, d): (u32, u32) = convert(300);
    assert_eq!((c, d), (300, 1));
    assert_eq!(read(&Seven), Some(7));
}
