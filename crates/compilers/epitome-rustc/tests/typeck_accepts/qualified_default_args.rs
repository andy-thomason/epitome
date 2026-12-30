//! `<T as PartialEq>` is `PartialEq<T>`, whatever else implements `PartialEq`
//! for `T` and whatever the argument given derefs from.

use std::ops::Deref;

struct Plain(u32);
struct Wrapper(Plain);

impl Deref for Wrapper {
    type Target = Plain;
    fn deref(&self) -> &Plain {
        &self.0
    }
}

impl PartialEq for Plain {
    fn eq(&self, other: &Plain) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<Wrapper> for Plain {
    fn eq(&self, _: &Wrapper) -> bool {
        false
    }
}

/// Gives either: only `Rhs = Self` says which `as_ref` is meant.
struct Both(Plain, Wrapper);

impl AsRef<Plain> for Both {
    fn as_ref(&self) -> &Plain {
        &self.0
    }
}

impl AsRef<Wrapper> for Both {
    fn as_ref(&self) -> &Wrapper {
        &self.1
    }
}

fn main() {
    let both = Both(Plain(1), Wrapper(Plain(2)));
    assert!(<Plain as PartialEq>::eq(&Plain(1), both.as_ref()));
    let w = Wrapper(Plain(1));
    let p = Plain(1);
    assert!(<Plain as PartialEq>::eq(&w, &p));
    assert!(<Plain as PartialEq>::eq(&p, &w));
}
