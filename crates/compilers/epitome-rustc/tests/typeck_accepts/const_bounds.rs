//! A `[const]` bound lets a `const fn` or a `const impl` call the trait's
//! methods on the parameter: nothing here is an error.
#![feature(const_trait_impl)]

const trait Same {
    fn same(&self, other: &Self) -> bool;
}

const impl Same for u8 {
    fn same(&self, other: &u8) -> bool {
        *self == *other
    }
}

struct Wrap<T>(T);

const impl<T: [const] Same> Same for Wrap<T> {
    fn same(&self, other: &Wrap<T>) -> bool {
        self.0.same(&other.0)
    }
}

const fn twice<T: [const] Same>(x: &T) -> bool {
    x.same(x) && x.same(x)
}

const YES: bool = twice(&Wrap(1u8));

fn main() {
    assert!(YES);
}
