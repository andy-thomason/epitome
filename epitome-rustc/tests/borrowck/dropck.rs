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
