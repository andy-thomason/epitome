//! Moves and initialisation. A line with `//~ E0382` (and so on) is where that
//! error is; no other line has one.
#![no_std]
#![feature(type_alias_impl_trait, move_expr)]
#![allow(unused)]

struct S(u32);
struct Pair(S, S);
struct D(u32);
impl Drop for D {
    fn drop(&mut self) {}
}
fn take(_: S) {}
fn read(_: &S) {}

// ---- moves ----

fn use_after_move() {
    let a = S(1);
    take(a);
    take(a); //~ E0382
}

fn borrow_after_move() {
    let a = S(1);
    take(a);
    read(&a); //~ E0382
}

fn partly_moved() {
    let t = Pair(S(1), S(2));
    take(t.0);
    take(t.1);
}

fn partly_moved_then_whole() {
    let t = Pair(S(1), S(2));
    take(t.0);
    let u = t; //~ E0382
}

fn moved_in_a_loop() {
    let a = S(1);
    loop {
        take(a); //~ E0382
    }
}

fn moved_in_one_branch(c: bool) {
    let a = S(1);
    if c {
        take(a);
    }
    take(a); //~ E0382
}

fn moved_in_both_branches(c: bool) {
    let a = S(1);
    if c {
        take(a);
    } else {
        take(S(2));
    }
}

fn reinitialised() {
    let mut a = S(1);
    take(a);
    a = S(2);
    take(a);
}

fn moved_into_a_closure() {
    let a = S(1);
    let c = move || take(a);
    take(a); //~ E0382
}

fn copies_are_free(x: u32, y: (u32, u32)) -> u32 {
    x + x + y.0 + y.0
}

fn reference_is_copy(r: &S) {
    read(r);
    read(r);
}

fn mut_reference_is_reborrowed(r: &mut S) {
    r.0 += 1;
    r.0 += 1;
}

fn generic_moves<T>(t: T) {
    let a = t;
    let b = t; //~ E0382
}

fn generic_copy<T: Copy>(t: T) {
    let a = t;
    let b = t;
}

// ---- conditions ----

fn short_circuit() {
    let z;
    true && { z = 3; true } && z == 3;
}

fn guard_does_not_move(o: Option<S>) {
    match o {
        Some(s) if s.0 > 3 => take(s),
        Some(s) => take(s),
        None => {}
    }
}

// ---- initialisation ----

fn uninitialised() -> u32 {
    let x: u32;
    x //~ E0381
}

fn initialised_in_branches(c: bool) -> u32 {
    let x: u32;
    if c {
        x = 1;
    } else {
        x = 2;
    }
    x
}

fn initialised_in_one_branch(c: bool) -> u32 {
    let x: u32;
    if c {
        x = 1;
    }
    x //~ E0381
}

fn assigned_twice() {
    let x = 1;
    x = 2; //~ E0384
}

fn assigned_twice_in_a_loop() {
    let x;
    loop {
        x = 1; //~ E0384
    }
}

fn assigned_once_in_a_branch(c: bool) {
    let x;
    if c {
        x = 1;
    }
}

// ---- what cannot be moved out of ----

fn out_of_a_reference(r: &S) {
    take(*r); //~ E0507
}

fn out_of_a_box(b: &mut [S; 1], i: usize) {
    take(b[i]); //~ E0508
}

fn out_of_a_drop_type(d: D) -> u32 {
    let D(n) = d;
    n
}

// A closure that captures two moved variables: an error for each.
fn call_once<F: FnOnce()>(f: F) { f() }
fn two_captures_moved() {
    let a = S(1);
    let b = S(2);
    take(a);
    take(b);
    call_once(move || { //~ E0382 E0382
        take(a);
        take(b);
    });
}

// A value moved in an inner loop and used where the loop is left (and again
// by the loop's next turn): the one error is where the loop is left.
fn moved_in_inner_loop(xs: [S; 1], flags: [bool; 2]) {
    for x in xs {
        for f in flags {
            if f {
                take(x);
                continue;
            }
        }
        read(&x); //~ E0382
    }
}

// An `async` closure called more than once that moves out of what it
// captured: the error is at the closure.
fn call_mut<F: FnMut()>(mut f: F) { f() }
fn async_closure_moves_capture(a: S) {
    call_mut(async || { //~ E0507
        take(a);
    });
}

fn unreachable_after_never() {
    let x: u32;
    loop {}
    x;
}

fn match_slices<'a, T>(l1: &'a [T], l2: &'a [T]) {
    match (l1, l2) { //~ E0508 E0508
        (&[], &[]) => {}
        (&[], &[hd, ..]) | (&[hd, ..], &[]) => {}
        (&[hd1, ..], &[hd2, ..]) => {}
    }
}

fn subarray_out_of_a_ref(a: &[S; 4]) -> [S; 2] {
    let [_, s @ .., _] = *a; //~ E0508
    s
}

// A closure that captures a moved variable and uses it twice: the second use
// is the error, not the capture.
fn captured_after_move_used_twice() {
    let x = S(1);
    take(x);
    call_once(move || {
        take(x);
        take(x); //~ E0382
    });
}

fn assign_parts_of_moved() {
    let mut t = (S(0), 0);
    take(t);
    t.0 = S(1); //~ E0382
    t.1 = 2;
    take(t.0);
}

// Errors about one moved place are told apart by where it was moved: a
// second move after the first error is a second error.
fn second_move_after_error() {
    let t = (S(0), S(1));
    let (_a, _b) = t;
    take(t.1); //~ E0382
    let _r = &t.1; //~ E0382
}

// A use a macro's body makes of a field of what it was passed is at the body.
mod macro_field {
    struct NonCopyF(u8);
    struct FooF { x: NonCopyF }
    macro_rules! copy_legacy {
        ($foo: ident) => {
            $foo.x //~ E0382
        }
    }
    fn two(_a: NonCopyF, _b: NonCopyF) {}
    fn main_f() {
        let foo = FooF { x: NonCopyF(1) };
        two(foo.x, copy_legacy!(foo));
    }
}

// A local of a type alias `impl Trait` the body defines is as `Copy` as its
// bounds say, not as its hidden type is.
type Hidden = impl core::fmt::Debug;
type HiddenCopy = impl Copy;
#[define_opaque(Hidden)]
fn opaque_is_not_copy() -> (u32, Hidden) {
    let x: Hidden = 22_u32;
    let y: Hidden = x;
    let z: Hidden = x; //~ E0382
    (y, z)
}
#[define_opaque(HiddenCopy)]
fn opaque_copy() -> (HiddenCopy, HiddenCopy) {
    let x: HiddenCopy = 22_u32;
    let y: HiddenCopy = x;
    (x, y)
}

// `move(e)` evaluates `e` where the closure is made: a later use of what it
// moved, in the body, is an error at the closure.
fn move_expr_use_after_move() {
    let x = [S(1)];
    let _c = || { //~ E0382
        let y = move(x);
        let _ = &x;
    };
}
fn move_expr_ok(s: S) {
    let _c = || {
        let t = move(s);
        drop(t);
    };
}

// A `&mut` given to a constructor's type parameter is moved.
struct Holder<T>(T);
fn mut_ref_into_generic_constructor() {
    let mut i = 0;
    let k = &mut i;
    let h = Holder(k);
    let m = k; //~ E0382
}

// A slice passed by value out of a reference.
fn takes_slice<T: ?Sized>(_x: T) {}
fn slice_by_value(r: &[u8]) {
    takes_slice::<[u8]>(*r); //~ E0508
}

// A `Copy` impl that needs itself overflows: the type is not `Copy`.
struct Cyc<T: 'static>(Option<&'static T>);
impl<T: 'static> Copy for Cyc<T> where Cyc<T>: Copy + Clone {}
impl<T: 'static> Clone for Cyc<T> {
    fn clone(&self) -> Self {
        *self //~ E0507
    }
}

// ---- a `&mut` local passed on in a loop ----

#[derive(Default)]
struct Tok(u32);
struct Chan;
impl Chan {
    fn start(&self, _t: &mut Tok) -> bool { true }
    fn read(&self, _t: &mut Tok) -> Result<u32, ()> { Ok(0) }
}

fn mut_local_in_loop(c: &Chan, d: Option<u32>) -> Result<u32, ()> {
    let token = &mut Tok::default();
    loop {
        if c.start(token) {
            let res = unsafe { c.read(token) };
            return res.map_err(|_| ());
        }
        if d.is_some() {
            return Err(());
        }
    }
}

fn hook<T>(_r: &mut T) -> usize { 0 }
fn with<R>(f: impl FnOnce(u32) -> R) -> R { f(0) }

fn mut_local_passed_on_in_closure(c: &Chan, d: Option<u32>) -> Result<u32, ()> {
    let token = &mut Tok::default();
    loop {
        if c.start(token) {
            return Ok(0);
        }
        with(|cx| {
            let oper = hook(token);
        });
    }
}
