//! Inside `impl It for S`, a `where` clause that also gives `S: It` (by a
//! supertrait) does not hide what `Self::Item` is.

trait It {
    type Item;
    fn last(&mut self, f: impl FnMut(Self::Item))
    where
        Self: Back;
}

trait Back: It {
    fn back(&mut self) -> Option<Self::Item>;
}

struct S<'a, T>(&'a [T]);

impl<'a, T> Back for S<'a, T> {
    fn back(&mut self) -> Option<&'a T> {
        let (last, rest) = self.0.split_last()?;
        self.0 = rest;
        Some(last)
    }
}

impl<'a, T> It for S<'a, T> {
    type Item = &'a T;
    fn last(&mut self, mut f: impl FnMut(Self::Item))
    where
        Self: Back,
    {
        while let Some(x) = self.back() {
            f(x);
        }
    }
}

fn main() {
    let mut seen = Vec::new();
    S(&[1u8, 2]).last(|x| seen.push(*x));
    assert_eq!(seen, [2, 1]);
}
