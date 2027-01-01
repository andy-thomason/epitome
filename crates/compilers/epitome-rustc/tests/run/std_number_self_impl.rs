//! A number not yet known as the `Self` of a trait method called by path (`Dim::dim(4)`,
//! `Dim::dim((3, 2))`): the one impl it can be says which number type it is, as it does
//! for a generic function's bound. The impls here are for `u32`, tuples and an array, so a
//! literal can only be a `u32`, and `(3, 2)` only `(u32, u32)`.

trait Dim {
    fn dim(self) -> [u32; 3];
}

impl Dim for u32 {
    fn dim(self) -> [u32; 3] {
        [self, 1, 1]
    }
}

impl Dim for (u32, u32) {
    fn dim(self) -> [u32; 3] {
        [self.0, self.1, 1]
    }
}

impl Dim for (u32, u32, u32) {
    fn dim(self) -> [u32; 3] {
        [self.0, self.1, self.2]
    }
}

impl Dim for [u32; 3] {
    fn dim(self) -> [u32; 3] {
        self
    }
}

trait Half {
    fn half(self) -> f32;
}

impl Half for f32 {
    fn half(self) -> f32 {
        self / 2.0
    }
}

fn total<T: Dim>(t: T) -> u32 {
    t.dim().iter().sum()
}

fn main() {
    println!("{:?} {:?} {:?} {:?}", Dim::dim(4), Dim::dim((3, 2)), Dim::dim((1, 2, 3)), Dim::dim([7, 8, 9]));
    println!("{}", Half::half(5.0));
    println!("{} {} {}", total(10), total((1, 2)), total((1, 2, 3)));
    let big = Dim::dim(4_000_000_000);
    println!("{:?}", big);
}
