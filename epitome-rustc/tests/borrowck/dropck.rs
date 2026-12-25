#![feature(dropck_eyepatch)]
// Drop check: `//~ E0xxx` says the error that line has; there are no others.
use core::cell::Cell;
struct Dc<'a> { p: Cell<Option<&'a Dc<'a>>> }
impl<'a> Drop for Dc<'a> { fn drop(&mut self) { let _ = self.p.get(); } }
fn dc_new<'a>() -> Dc<'a> { Dc { p: Cell::new(None) } }
fn drop_cycle() {
    let d1 = dc_new();
    let d2 = dc_new();
    d1.p.set(Some(&d2)); //~ E0597
    d2.p.set(Some(&d1)); //~ E0597
}

struct Sc(u32);
impl Drop for Sc { fn drop(&mut self) {} }
struct Fo<'a>(u32, &'a Sc);
impl<'a> Drop for Fo<'a> { fn drop(&mut self) { let _ = self.1; } }
fn use2<T>(_: &T, _: &T) {}
fn lifetime_param() {
    let (last, foo0);
    let (foo1, first);
    last = Sc(1);
    first = Sc(2);
    foo0 = Fo(0, &last);
    foo1 = Fo(1, &first); //~ E0597
    use2(&foo0.1, &foo1.1);
}

// A `Vec`-like (its destructor is `#[may_dangle]` in `T`) of elements that have
// a destructor reading what they borrow.
use core::ops::Index;
struct Mv<T> { p: *mut T, _m: core::marker::PhantomData<T> }
unsafe impl<#[may_dangle] T> Drop for Mv<T> { fn drop(&mut self) {} }
impl<T> Index<usize> for Mv<T> { type Output = T; fn index(&self, _: usize) -> &T { unsafe { &*self.p } } }
impl<T> Mv<T> { fn new() -> Mv<T> { Mv { p: core::ptr::null_mut(), _m: core::marker::PhantomData } } }
struct Chk<T: Has>(T);
trait Has { fn n(&self) -> u32; }
impl<T: Has> Drop for Chk<T> { fn drop(&mut self) { let _ = self.0.n(); } }
struct Cn<'a> { v: Mv<Chk<Cell<Option<&'a Cn<'a>>>>> }
impl<'a> Has for Cell<Option<&'a Cn<'a>>> { fn n(&self) -> u32 { 0 } }
fn vec_cycle() {
    let (c1, c2);
    c1 = Cn { v: Mv::new() };
    c2 = Cn { v: Mv::new() };
    c1.v[0].0.set(Some(&c2)); //~ E0597
    c2.v[0].0.set(Some(&c1)); //~ E0597
}
