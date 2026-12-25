#![feature(dropck_eyepatch, super_let)]
// Loans: borrows that conflict with what is done while they are in use.
// `//~ E0xxx` says the error that line has; there are no others.
fn use_ref<T>(_: &T) {}
fn use_mut<T>(_: &mut T) {}
fn take<T>(_: T) {}
fn longest<'a>(a: &'a u8, _b: &u8) -> &'a u8 { a }

struct Pair { a: u32, b: u32 }
struct Holder<'a> { r: &'a mut u32 }

fn two_mut() {
    let mut x = 1;
    let r = &mut x;
    let s = &mut x; //~ E0499
    use_mut(r);
    use_mut(s);
}

fn shared_then_mut() {
    let mut x = 1;
    let r = &x;
    let s = &mut x; //~ E0502
    use_ref(r);
    use_mut(s);
}

fn assign_while_borrowed() {
    let mut x = 1;
    let r = &x;
    x = 2; //~ E0506
    use_ref(r);
}

fn move_while_borrowed() {
    let s = Pair { a: 1, b: 2 };
    let r = &s;
    take(s); //~ E0505
    use_ref(r);
}

fn read_while_mut_borrowed() {
    let mut x = 1;
    let r = &mut x;
    let y = x; //~ E0503
    use_mut(r);
    take(y);
}

fn nll_ends_the_borrow() {
    let mut x = 1;
    let r = &mut x;
    use_mut(r);
    let s = &mut x;
    use_mut(s);
}

fn disjoint_fields() {
    let mut p = Pair { a: 1, b: 2 };
    let a = &mut p.a;
    let b = &mut p.b;
    use_mut(a);
    use_mut(b);
}

fn same_field() {
    let mut p = Pair { a: 1, b: 2 };
    let a = &mut p.a;
    let b = &p.a; //~ E0502
    use_mut(a);
    use_ref(b);
}

fn reborrow_is_fine() {
    let mut x = 1;
    let r = &mut x;
    let s = &mut *r;
    use_mut(s);
    use_mut(r);
}

fn reborrow_then_use_outer() {
    let mut x = 1;
    let r = &mut x;
    let s = &mut *r;
    use_mut(r); //~ E0499
    use_mut(s);
}

fn dangling_in_scope() {
    let r;
    {
        let x = 1;
        r = &x; //~ E0597
    }
    use_ref(r);
}

fn return_local() -> &'static u32 {
    let x = 1;
    &x //~ E0515
}

fn return_param_data(x: &u32) -> &u32 { &*x }

fn signature_ties(a: &u8, b: &u8) -> u8 {
    let r = longest(a, b);
    *r
}

fn result_ties_to_first_only() {
    let mut y = 1u8;
    let x = 2u8;
    let r = longest(&x, &y);
    y = 3;
    use_ref(r);
    take(y);
}

fn result_ties_to_the_first() {
    let mut x = 1u8;
    let y = 2u8;
    let r = longest(&x, &y);
    x = 3; //~ E0506
    use_ref(r);
}

fn struct_holds_the_borrow() {
    let mut x = 1;
    let h = Holder { r: &mut x };
    x = 2; //~ E0506
    *h.r = 3;
}

fn closure_borrows() {
    let mut x = 1;
    let a = || x + 1;
    x = 5; //~ E0506
    take(a());
}

fn two_closures_mutate() {
    let mut x = 1;
    let mut a = || x += 1;
    let mut b = || x += 2; //~ E0499
    a();
    b();
}

fn closures_in_turn() {
    let mut x = 1;
    let mut a = || x += 1;
    a();
    let mut b = || x += 2;
    b();
}

fn closure_fields_are_disjoint() {
    let mut p = Pair { a: 1, b: 2 };
    let mut f = || p.a += 1;
    p.b = 3;
    f();
}

fn loop_reborrow(mut cur: &mut Pair, n: u32) {
    let mut i = 0;
    while i < n {
        let next = &mut cur.a;
        *next += 1;
        i += 1;
    }
    cur.b = 1;
}

struct Guard<'a>(&'a mut u32);
impl<'a> Drop for Guard<'a> {
    fn drop(&mut self) {}
}

fn drop_is_a_use() {
    let mut x = 1;
    let _g = Guard(&mut x);
    x = 2; //~ E0506
}

fn moved_guard_is_not_dropped() {
    let mut x = 1;
    let g = Guard(&mut x);
    take(g);
    x = 2;
}

fn vec_of_refs_may_dangle() {
    let mut x = 1;
    let _r = [&x];
    x = 2;
    take(x);
}

fn annotated_static() {
    let x = 5;
    let r: &'static i32 = &x; //~ E0597
    let _ = r;
}

fn annotated_static_ok() {
    let r: &'static i32 = &5;
    let _ = r;
}

fn cast_static() {
    let x = 1u32;
    let _y: &u32 = (&x) as &'static u32; //~ E0597
}

struct Guard8<'a>(&'a u8);
impl<'a> Drop for Guard8<'a> { fn drop(&mut self) {} }

fn declared_order() {
    let (g, owner);
    owner = 1u8;
    g = Guard8(&owner); //~ E0597
}

trait Lend {
    fn first(&mut self) -> &u8;
    fn other(&mut self);
}

fn dyn_receiver_is_reborrowed(x: &mut dyn Lend) {
    let y = x.first();
    x.other(); //~ E0499
    use_ref(y);
}

fn needs_static<F: FnOnce() + 'static>(_f: F) {}

fn closure_escapes(x: &u8) {
    needs_static(|| { let _ = x; }); //~ E0521
}

fn fine_when_static(x: &'static u8) {
    needs_static(move || { let _ = x; });
}

fn needs_any_lifetime<F: FnOnce(&u8)>(_f: F) {}

fn closure_param_escapes() {
    let mut keep: Option<&u8> = None;
    needs_any_lifetime(|y| keep = Some(y)); //~ E0521
    let _ = keep;
}

// Returned through an `impl Trait` that names no lifetime: the borrow does
// not live long enough (E0597), or the temporary (E0716).
fn opaque_local() -> impl core::fmt::Debug {
    let x = 1;
    &x //~ E0597
}

fn id(x: u32) -> u32 { x }

fn opaque_temp() -> impl core::fmt::Debug {
    &core::cell::Cell::new(id(1)) //~ E0716
}

fn opaque_bounded<'a>(_s: &'a u8) -> impl core::fmt::Debug + 'a {
    let x = 1;
    &x //~ E0515
}

// A closure returned that borrows the function's own data: E0373 at the
// closure, for each variable; but returned through a variable as an
// `impl Trait`, E0597 where it is used.
fn closure_returned(x: u32, y: u32) -> impl Fn(bool) -> u32 {
    |t| if t { x } else { y } //~ E0373 E0373
}

fn closure_returned_via_var(x: u32) -> impl Fn() -> u32 {
    let f = || x; //~ E0597
    f
}

// `#[may_dangle]` is per parameter: a drop reads the slots of the others.
struct Two<A, B>(A, B);
unsafe impl<#[may_dangle] A, B> Drop for Two<A, B> {
    fn drop(&mut self) {}
}

fn may_dangle_first() {
    let (_t, short): (Two<&u32, u32>, u32);
    short = 1;
    _t = Two(&short, 2);
}

fn may_dangle_not_second() {
    let (_t, short): (Two<u32, &u32>, u32);
    short = 1;
    _t = Two(2, &short); //~ E0597
}

// A `&self` call whose receiver is invariant in what it is given
// (`Cell::set`) stores the borrow in the receiver.
struct InCell<'a>(core::cell::Cell<Option<&'a u32>>);
impl<'a> Drop for InCell<'a> {
    fn drop(&mut self) {}
}

fn cell_set_keeps_borrow() {
    let c = InCell(core::cell::Cell::new(None));
    let x = 1;
    c.0.set(Some(&x)); //~ E0597
}

fn cell_set_outlived() {
    let x = 1;
    let c = InCell(core::cell::Cell::new(None));
    c.0.set(Some(&x));
}

// Lifetimes the source writes in explicit type arguments.
struct Wrap<T> { t: T }
impl<T> Wrap<T> {
    fn with<U>(&self, _u: U) {}
}

fn turbofish_static() {
    let c = 66;
    take::<&'static u32>(&c); //~ E0597
    take::<&u32>(&c);
    take::<_>(&c);
}

fn turbofish_named<'a>(d: &'a u32) {
    let c = 66;
    take::<&'a u32>(&c); //~ E0597
    take::<&'a u32>(d);
    let _w = Wrap::<&'a u32> { t: &c }; //~ E0597
    let w = Wrap::<&u32> { t: &c };
    w.with::<&'a u32>(&c); //~ E0597
    w.with::<&'a u32>(d);
}

fn turbofish_in_closure<'a>(d: &'a u32) {
    let _f = || {
        let c = 66;
        take::<&'a u32>(&c); //~ E0597
    };
    let _g = || take::<&'a u32>(d);
}

// A `#[may_dangle]` parameter held in a `ManuallyDrop` is not dropped.
struct NoDrop<T>(core::mem::ManuallyDrop<T>);
unsafe impl<#[may_dangle] T> Drop for NoDrop<T> {
    fn drop(&mut self) {}
}

fn may_dangle_manually_drop() {
    let mut x = 1;
    let _n = NoDrop(core::mem::ManuallyDrop::new(Guard(&mut x)));
    x = 2;
    take(x);
}

// A path written with `'static` in a type argument fixes the type for the
// other arguments of the call.
enum Opt<T> {
    Some(T),
    None,
}
fn same<T>(_: T, _: T) {}

fn annotated_path_shares_type<'a>(d: &'a u32) {
    let c = 66;
    same(Opt::Some(core::cell::Cell::new(&c)), Opt::None::<core::cell::Cell<&u32>>);
    same(
        Opt::Some(core::cell::Cell::new(&c)), //~ E0597
        Opt::None::<core::cell::Cell<&'static u32>>,
    );
    same(Opt::Some(core::cell::Cell::new(d)), Opt::None::<core::cell::Cell<&'a u32>>);
}

// A path with a written lifetime, bound outside a closure and called in it.
fn annotated_fn_across_closure<'a>(_: &'a u32) {
    let f = Wrap::<&'a u32>;
    let _g = || {
        let c = 66;
        f(&c); //~ E0597
    };
}

// The self type and the trait arguments of a qualified path.
trait Tr<T>: Sized {
    fn m(self, _a: T) {}
}
impl<T, U> Tr<U> for T {}

fn qualified_path_annotations<'a>(_d: &'a u32) {
    let a = 22;
    let b = 44;
    <&'a u32 as Tr<_>>::m(&a, b); //~ E0597
    <_ as Tr<&'a u32>>::m(a, &b); //~ E0597
}

// A reference to a function with written type arguments, called.
fn ref_to_annotated_fn<'a>() {
    let x = 0;
    let f = &drop::<&'a i32>;
    f(&x); //~ E0597
}

// A field of a temporary guard, reborrowed by a coercion (not a written `&`):
// the temporary is not extended.
struct Inner<'g> {
    r: &'g mut u32,
}
struct RefGuard<'g>(Inner<'g>);
impl<'g> Drop for RefGuard<'g> {
    fn drop(&mut self) {}
}
impl<'g> core::ops::Deref for RefGuard<'g> {
    type Target = Inner<'g>;
    fn deref(&self) -> &Inner<'g> { &self.0 }
}
fn make_ref_guard<'g>(_: &'g mut u32) -> RefGuard<'g> { loop {} }
fn guard_field_reborrow() {
    let mut r = 0;
    let val: &_ = make_ref_guard(&mut r).r; //~ E0716
    use_ref(val);
}

// An error in `$this.width` is in the macro's body, not at the argument.
macro_rules! width_of {
    ($this:expr) => {
        $this.width.unwrap() //~ E0503
    };
}
struct Sized1 {
    width: Option<usize>,
}
impl Sized1 {
    fn size(&mut self, n: usize) -> usize { n }
    fn other(&mut self) -> usize {
        let r = &mut *self;
        r.size(width_of!(self))
    }
}

// The future an `async` closure's call makes, returned: it references the
// local (E0515); the closure itself is not what is returned.
fn async_closure_future_returned() -> impl core::future::Future<Output = u32> {
    let x = 0u32;
    (async || x)() //~ E0515
}

// A borrow stored through a parameter's reference outlives the function.
struct ParamHolder<'h> {
    f: &'h u32,
}
fn store_in_param(s: &mut ParamHolder, v: &mut &u32) {
    let x = 3;
    s.f = &x; //~ E0597
    *v = &x; //~ E0597
    s.f = &3;
}

// A closure that matches an enum with several variants captures the whole
// enum, not the fields of one variant.
enum CaptureEnum {
    A((u32, u32)),
    B,
}
fn closure_pattern_captures_enum() {
    let mut r = CaptureEnum::A((0, 0));
    let mut f = || {
        match r {
            CaptureEnum::A((ref mut a, _)) => *a = 1,
            CaptureEnum::B => {}
        }
    };
    let mut g = || { //~ E0499
        match r {
            CaptureEnum::A((_, ref mut b)) => *b = 2,
            CaptureEnum::B => {}
        }
    };
    f();
    g();
}

// A single-variant enum matched in a closure is not captured: it has no
// discriminant to read.
enum SingleVariant {
    A,
}
fn single_variant_with_guard() {
    let sv = SingleVariant::A;
    let condition = true;
    let _a = || {
        match sv {
            SingleVariant::A if condition => (),
            _ => (),
        }
    };
    let _moved = sv;
    _a();
}

// Slice patterns of two matches: an element from the start and one from the
// end may be the same one, if the slice is short.
fn slice_start_against_end(s: &mut [i32]) {
    if let [.., _, ref from_end2, _] = *s {
        if let [_, ref mut from_begin1, ..] = *s { //~ E0502
            let _ = (from_end2, from_begin1);
        }
        // (Two from the end are different elements.)
        if let [.., ref mut last] = *s {
            let _ = (from_end2, last);
        }
    }
}

// `.await` hands the output what the future holds.
struct Fut<'a> {
    bar: &'a i32,
}
impl<'a> Fut<'a> {
    async fn make(_bar: &'a i32) -> Self {
        Fut { bar: &22 }
    }
}
async fn await_output_keeps_the_borrow() {
    let x = {
        let bar = 22;
        Fut::make(&bar).await //~ E0597
    };
    drop(x);
}

// `T: 'a, 'a: 'b` with `'b` written in the turbofish: the caller lifetime.
fn outlives_indir<'a: 'b, 'b, T: 'a>(_x: T) {}
fn outlives_written<'b>() {
    outlives_indir::<'_, 'b, _>(&mut 1u32); //~ E0716
}

// A `#[non_exhaustive]` enum of one variant still has its discriminant read.
#[non_exhaustive]
enum OneVariant {
    V(u32),
}
fn non_exhaustive_discriminant() {
    let mut x = OneVariant::V(1);
    let y = &mut x;
    match x { //~ E0503
        OneVariant::V(_) => {}
        _ => {}
    }
    drop(y);
}

// A `move` closure that holds a value that is not `Copy` is not `Copy`: it is
// borrowed by a call of it, and an argument that moves it is in error.
struct Holds;
impl Holds {
    fn len(&self) -> usize { 0 }
}
fn call_borrows_the_closure() {
    let s = Holds;
    let mut f = move |_: &dyn Fn()| {
        let _ = s.len();
    };
    f(&|| { //~ E0505
        take(f);
    });
}

// A `super let` keeps its variable as a temporary where the block is, not in the block.
fn super_let_in_an_argument() {
    let r = identity_ref({ super let x = Holds; &x }); //~ E0716
    take(r);
}
fn super_let_extended() {
    let r = { super let x = Holds; &x };
    take(r);
}
fn identity_ref<T>(x: &T) -> &T { x }

// A comparison in a closure borrows its operands: `x` is not moved into it.
fn comparison_in_closure_borrows() {
    let x = String::new();
    let c = || x == "foo";
    let _y = &x;
    c();
}
