//! A `&str` behind twelve references (std's `to_string`), and `_` in a cast
//! filled from a `*const` wanted.

use std::ffi::c_void;

fn wants(_: *const c_void) {}

fn main() {
    let s = "hi";
    let r = &&&&&&&&&&&&s;
    let t: &str = r;
    assert_eq!(t, "hi");
    let mut x = 0u8;
    let p: *mut u8 = &mut x;
    wants(p as *mut _);
}
