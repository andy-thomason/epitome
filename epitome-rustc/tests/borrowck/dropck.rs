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

// A borrow of an element, kept in another one, when the owner's destructor runs.
struct Concrete<'a>(u32, Cell<Option<&'a Concrete<'a>>>);
struct Foo<T> { data: Mv<T> }
impl<T> Drop for Foo<T> { fn drop(&mut self) { let _ = &self.data[0]; } }
fn element_cycle() {
    let foo: Foo<Concrete> = Foo { data: Mv::new() };
    foo.data[0].1.set(Some(&foo.data[1])); //~ E0713
    foo.data[1].1.set(Some(&foo.data[0]));
}

// A union with a destructor, borrowed through `Deref`.
use core::mem::ManuallyDrop;
use core::ops::Deref;
union Wrap<T> { x: ManuallyDrop<T> }
impl<T> Drop for Wrap<T> { fn drop(&mut self) { unsafe { core::ptr::drop_in_place(&mut *self.x as *mut T); } } }
impl<T> Wrap<T> { fn new(x: T) -> Self { Wrap { x: ManuallyDrop::new(x) } } }
impl<T> Deref for Wrap<T> { type Target = T; fn deref(&self) -> &T { unsafe { &self.x } } }
struct Cc<'a>(Cell<Option<&'a Cc<'a>>>);
impl<'a> Drop for Cc<'a> { fn drop(&mut self) {} }
fn union_cycle() {
    let v: Wrap<Cc> = Wrap::new(Cc(Cell::new(None)));
    v.0.set(Some(&v)); //~ E0597
}

// A guard's by-ref bindings are made eagerly, before the by-value ones: the
// first alternative of an or-pattern decides which.
struct Gs<T>(T);
impl<T> Drop for Gs<T> { fn drop(&mut self) {} }
fn guard_ref_bindings(res: &Result<u8, &u8>) {
    match (Gs(&&0), 1) {
        (mut long2, ref short2) if true => long2.0 = &short2,
        _ => unreachable!(),
    }
    match (Gs(&&0), res) {
        (mut long4, &Err(short4) | Ok(short4)) if true => long4.0 = &short4, //~ E0597
        _ => unreachable!(),
    }
}

// A field whose type is a projection of a type parameter that normalizes to a
// type with a destructor.
trait Assoc { type As; }
impl<T> Assoc for T { type As = Sc2<T>; }
struct Sc2<T>(T);
impl<T> Drop for Sc2<T> { fn drop(&mut self) {} }
struct WrapA<A: Assoc>(<A as Assoc>::As);
fn projection_field() {
    let (_w, bomb);
    bomb = [0u8];
    _w = WrapA::<&[u8]>(Sc2(&bomb)); //~ E0597
}
