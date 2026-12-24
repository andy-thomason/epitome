# Bugs found in epitome-rustc

Bugs met while using the compiler on real programs, with a reproducer and what became of
each. Fixed ones stay here, with the test that keeps them fixed.

Run the reproducers from inside the repository: `epitome-rustc` finds `std` through
`rustc --print sysroot`, and the repository's `rust-toolchain.toml` pins the toolchain
(see the second entry).

## Fixed

### `f64 - &f64` lowered as a float subtraction of a pointer

Found compiling `distilbert/` (a CPU DistilBERT, `std` only). The compiler panicked while
lowering:

```
thread 'main' panicked at ir/src/build.rs:590:9:
fsub: operands of different types, Double and Ptr(0)
error: could not lower _Rmain.check...: internal error: fsub: operands of different types
```

Reproducer (`tests/run/std_ref_operands.rs` has this and more):

```rust
fn main() {
    let a = [1.5f32];
    let b = vec![2.0f64];
    let mut n = 0;
    for (g, w) in a.iter().zip(&b) {
        if (*g as f64 - w).abs() > 0.1 { n += 1; }   // f64 - &f64
    }
    std::process::exit(n);
}
```

Cause: in `typeck/check.rs`, `binary` decided an operator was the built-in one when the left
operand was a number and the right was *any* unresolved inference variable
(`prim(sa) && self.infer.var_kind(sb).is_some()`; `var_kind` is `Some` for general
variables too, not only the `{integer}` and `{float}` of literals). Here `w` is the item of
`zip(&b)`, still a variable when `- w` is checked, and a method call on the result (`.abs()`)
needs that result's type at once, so the operator was settled as `f64 - f64`; `w` later
became `&f64` and lowering emitted `fsub` on a pointer. Without the method call the type was
settled later and it worked.

Fix: only number variables count (`num_var`). The operator then goes through
`Sub`'s impls, `impl Sub<&f64> for f64` among them.

### A closure's parameter types were not taken from an expected `Box<dyn Fn(..)>`

Found by running `tests/run_vs_rustc`: `std_unwind` did not build, on a checkout without
my other changes too. `std::panic::set_hook(Box::new(|info| ..))` leaves `info`'s type to
`set_hook`'s parameter, `Box<dyn Fn(&PanicHookInfo<'_>) + ..>`:

```
error: could not lower ...closure.442: type not concrete: `( &( info.payload_as_str() ), )`: (&{error},)
error: could not lower ...closure.52: method call without a method: `info.payload().downcast_ref::<&str>().is_some()`
```

```rust
fn main() {
    std::panic::set_hook(Box::new(|info| {                // `info` untyped: fails
        println!("{}", info.payload().downcast_ref::<&str>().is_some());
    }));                                                   // `|info: &PanicHookInfo<'_>|` worked
}
```

Cause: `call` gives each argument a hint from the expected result (`Box<T>` against
`Box<dyn Fn(..)>` makes `T` = `dyn Fn(..)`), but drops a hint that is unsized (so that
`Box::new(x)` as a `Box<[T]>` does not make `x` an array). `dyn Fn(..)` is unsized, so the
closure was checked with no expectation and its parameter was a free variable the method
call could not use. Fix: an unsized `dyn` hint is kept for an argument that is a closure
expression, from which `closure` reads the signature. Tests: `tests/run/std_unwind.rs`
(was failing) and `tests/run/std_dyn_closure_params.rs`.

### A number as the `Self` of a trait method called by path stayed `i32`

Found by `epitome_gpu::launch!(k(..), grid = 4, block = 96)`, which calls
`IntoDim3::dim3(4)`: the impls are for `u32`, tuples and an array, so rustc makes the literal a
`u32`; `epitome-rustc` made it `i32` and lowering failed:

```
error: could not lower ...main...: built-in `epitome_gpu::IntoDim3::dim3` on i32
```

```rust
trait D { fn d(self) -> u32; }
impl D for u32 { fn d(self) -> u32 { self } }
impl D for (u32, u32) { fn d(self) -> u32 { self.0 } }
fn main() { std::process::exit(D::d(4) as i32); }       // also D::d((3, 5)) and D::d(2.5) for f32
```

Cause: `settle_numbers` made an `{integer}` the type of the one numeric impl for a generic
function's bound (`fn g<T: D>`), but not for a trait method called by path, whose `Self: D` is
implied, and not for a tuple of numbers. Fix: it takes the bounds of the item and, for a trait's
method, its trait on `Self`; and it settles any type with only numbers unknown in it (`({integer},
{integer})`) to the one non-generic impl it can be, of integers or floats. Where more than one
impl fits (`u32` and `u64`) the number is `i32`, as rustc says. Test:
`tests/run/std_number_self_impl.rs`.

### A macro that no rule fits was not reported

A `macro_rules!` call whose input no rule matches left the call in the tree, and the build failed
later with "macro `lm!` is not supported" at lowering, with no mention of the rule. (This hid
that `$k:path ( .. )` in a macro pattern takes the `(..)` as the path's own arguments, as in
rustc.) Now the program's own crate's expansion errors are printed and stop the build:
`error: in `lm!`: no rule of the macro matches this input`. The standard library's are still
not, as some of what it uses is not supported yet.

### Kernels in a module file were not seen: the launch runtime was chosen from the root file only

Found with `distilbert-gpu/`, whose kernels are in `kernels.rs` (`mod kernels;`). The compiler adds the
launch runtime (`epitome_gpu` or `epitome_launch_rv64`) to a program whose source mentions
`epitome::target`, and chose by looking at the root file's text; with the kernels in a module the program
got the RISC-V runtime (or none), and `use epitome_gpu::DeviceBuf` did not resolve (the errors that
followed, `no layout for ..: NotConcrete`, did not say so). It now reads the root file and the files it
declares as modules (`mod x;`, with or without a `#[path = ".."]` before it). Test:
`tests/distilbert_gpu.rs` (it needs the model; the kernels of `distilbert-gpu/kernels.rs`).

## Open

### `std` from Rust 1.100.1 is not supported (the toolchain the repository pins is 1.99.1)

Outside the repository, `rustc` is the stable 1.100.1, and any `--std` program fails to
lower, for example:

```
error: could not lower _R.u32.as.core.cmp.Ord..min...: intrinsic `integer_min` is not supported yet
error: could not lower _Rcore.slice.sort.unstable.quicksort.inst_partition...: macro `cfg_select!` is not supported
```

Reproducer: `cd /tmp && echo 'fn main() { println!("{}", 7u32); }' > t.rs &&
epitome-rustc --std --edition 2024 -o t t.rs`. (Inside the repository the same program
builds: `rust-toolchain.toml` selects 1.99.1.)

Needs: the `cfg_select!` built-in macro and the `integer_min`/`integer_max` intrinsics (and
whatever follows them). Not fixed: nothing in the repository uses that toolchain.
Worth making `epitome-rustc` say which `std` it found and warn when it is newer than it knows.

A missing library or type of the launch runtime is reported by something far from it
(`no layout for ..`): worth a message at the unresolved `use`.

## Not bugs, but worth knowing

- DistilBERT (`distilbert/`) built by `epitome-rustc` gives the same answers as the `rustc`
  build to the digit, and takes about 6 times as long (17.5 s against 3.0 s for 12
  sentences): the generated code is slower than rustc's `-O`.
