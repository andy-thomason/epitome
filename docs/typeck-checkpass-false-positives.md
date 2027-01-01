# Typeck false positives on `//@ check-pass` tests

`target/release/epitome-rustc --batch LIST --std --typeck --jobs 6` over every
`//@ check-pass` test of tests/ui (3609 files, with revisions 4021 runs) reports an
error code for each test rustc accepts: a false positive. The harness for check-pass
never runs typeck, so no todo tracks them. Run it in the background; the output is
written at the end.

Counts of runs with a reported code: 354 at the start of this work, 340 after the
first group below. By code (first run): E0277 241 (88 runs of E0277 only), E0308 118,
E0119 77, E0106 32, E0658 24, E0599 23, E0428 18, E0601 16, E0038 15, E0282 13,
E0220 13, E0195 11, E0392 10.

## Fixed

| Test | Cause |
|---|---|
| associated-types/issue-91069 | a `where` clause with a lifetime parameter (`Wrap<'a>: Associate`) is no global bound: not judged bare |
| associated-types/issue-69398 | a clause written through `Self::Assoc` is not judged bare |
| impl-trait/divergence | `panic!(); MyStruct`: the tail's own type stands (a struct), not `!` |
| dropck/dropck_fn_type | E0392: `A` in `F: FnOnce() -> [A; 10]` is settled by the used `F` |
| associated-types/issue-21726 | E0392: `'a` of `P: IntoRef<'a>` is in `P::T` (variance and the unused check) |
| traits/issue-40085 | `S[bar]` of `Index<fn()>`: a function item coerces to the impl's pointer type |
| repeat-expr/dont-require-copy-on-infer | `[String::new(); _]`: `Copy` not judged while the length is a hole |
| inference/untyped-primitives | `f32::from(3.14)`: an impl bound to a feature the crate does not enable (`From<f16> for f32`) takes no part beside another that fits |
| tuple/coercion-never | a `!` field of a tuple with nothing expected is a diverging variable, not `!` |
| const-generics/arg-in-pat-2, -3, pattern/usefulness/const-pat-ice, issue-71930 | `match todo!() { pat => .. }` with a pattern of a type: the scrutinee `!` is a diverging variable (not where every arm is a plain binding: `match loop {} { y => y.m() }`) |

Runs with a code: 331 after these (from 354).

## Open (by cause, from the run)

See the run output; the big families are E0277 on `transmutability/*` (22 at one
test), `any/*` (`try_as_dyn`), `traits/const-traits/*`, `traits/next-solver/*`,
`borrowck/borrowck-move-out-from-array-*` (`Copy` of arrays of patterns),
`const-generics/array-impls/*`, E0308 on `associated-inherent-types/*`,
E0119 on `coherence/*` (30 tests), E0599 on trait-in-scope tests.
