//! A const parameter is the same constant in `Self`, in the trait's own
//! bound and as written in `Simd<N>`.

#[derive(Debug, Clone, Copy, PartialEq)]
struct Simd<const N: usize>([u8; N]);

struct Mask<const N: usize>(Simd<N>);

impl<const N: usize> Mask<N> {
    fn make(v: Simd<N>) -> Self {
        Mask(v)
    }
    fn twice(v: Simd<N>) -> (Self, Self) {
        (Self::make(v), Self(v))
    }
}

trait Swizzle<const N: usize> {
    fn swizzle<const M: usize>(v: Simd<M>) -> Simd<N> {
        Simd([v.0[0]; N])
    }
    fn swizzle_mask<const M: usize>(mask: Mask<M>) -> Mask<N> {
        Mask::make(Self::swizzle(mask.0))
    }
    fn by_path<const M: usize>(v: Simd<M>) -> Simd<N> {
        <Self as Swizzle<N>>::swizzle(v)
    }
    fn method(&self) -> Simd<N> {
        Self::swizzle(Simd([7u8; 1]))
    }
    fn through_self(&self) -> Simd<N> {
        self.method()
    }
}

struct First;
impl Swizzle<2> for First {}

fn main() {
    let (a, b) = Mask::twice(Simd([1, 2, 3]));
    assert_eq!(a.0, b.0);
    assert_eq!(First::swizzle_mask(a).0, Simd([1, 1]));
    assert_eq!(First::by_path(Simd([9])), Simd([9, 9]));
    assert_eq!(First.through_self(), Simd([7, 7]));
}
