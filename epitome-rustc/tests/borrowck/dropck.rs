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
