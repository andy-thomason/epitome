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

## Round 3 (night19-b): 299 to about 240 runs reporting a code

`--batch LIST --std --typeck` over all 3975 check-pass runs: 299 runs reported a code at the start of night19-b, 255 after the E0308 group. Since then: pattern types (`matching`, `unsize`), never-pattern macro fragments (a lone `!` does not begin a `pat`), `in-trait/foreign` and `specialization-substs-remap` (RPITIT through patterns and specialising impls), `typeck/issue-116864` (projection behind a reference), E0195 (only early-bound lifetimes are compared; a lifetime is early-bound when named in bounds/`where`, or when it is unconstrained by the arguments but named in the return type or an `async fn`), raw lifetimes (`'r#a` is `'a`, `'r#static`), never-pattern alternatives are left out of the E0408 binding check (`Ok(x) | Err(!)`).

Measurement artefacts (23 of the files still listed): tests whose flags stop the compiler before checking (`-Zunpretty=..`, `-Zparse-crate-root-only`, `--explain`, `--print=..`): `--typeck` here does not honour `Stage::of`, the real check-pass harness does. They account for every E0601 run and the E0428 in `generic-associated-types/parse/in-trait.rs`.

Remaining by code (runs, of the 255): E0277 156 (agent afe3d71e), E0119 60, E0308 32, E0428 18 (half are artefacts), E0658 16, E0601 16 (artefacts), E0038 15, E0282 13, E0220 13 (return-type notation `T::method(..): Send`), E0195 (now 1 known-bug), E0425 10, E0392 8, E0405 7, E0261 7, E0117 6, E0747 5, E0133 5, E0053 5, E0046 5.

E0282 (13): `higher-ranked/leak-check/*` need the region leak check in impl selection (an impl whose result mentions the higher-ranked region is out); `nested-hkl-lifetime` the same; `relate_ty_with_infer_1` (`self.g()` in `impl<T> X<T> for Y` leaves `T` of the impl open; rustc accepts); `mgca/adt_expr_infers_from_value`; `next-solver/{path_lookup_wf_constraints (where-clause candidate wins over the blanket impl to guide `?T`), provisional-result-done, leak-check-coinductive-cycle, overflow-discards-constraints}`.

## E0308 group (night19-b)

47 to 39 runs. Fixed: a trait method's `impl Trait` result is revealed through the selected impl's method (the part of the impl's return type at the opaque's place; `impl-trait/in-trait/reveal`, most of `foreign`; normalised at the call and again at `coerce`); the hidden type of a function's own `impl Trait` is found where it is first used in its body (`&[impl Sized; 0]` unsized to `&[i32]`, `dyn Trait<impl Sized>` args: `trait_upcasting`, `unsize-cast-validation-rpit`). Also: an impl's associated-type `impl Trait` is defined by the impl's own fns whose signature mentions it (`struct-assignment-validity`); a written projection that works out to a defined opaque is revealed; function-pointer parts are normalised and revealed (`higher_kinded_params2`, `normalize-args-before-defining-use-check`). Still open from this: `foreign.rs` (pattern `&()` on an aux-crate RPITIT with a nested opaque), `specialization-substs-remap` (method left out by the selected impl), the TAIT cases through impl associated types (`struct-assignment-validity`, `higher_kinded_params2`, `normalize-args-before-defining-use-check`), `pattern_types`, `never_patterns/macros`, `typeck/issue-116864`, `generic-typed-nested-closures-59494`. E0282 runs: 13.

## E0308 group (night18-b)

Runs of all check-pass tests reporting E0308: 78 at the start, 47 now (`--batch LIST --std --typeck --jobs 6`).

Fixed: opaque types a body defines in struct fields/consts/via an item named in `define_opaque`; struct literal fields take the expected type's arguments as hints (`Struct { field: &[1] }` as `Struct<&[u8]>`); arrays whose element type is not yet known meet elements by their LUB (`vec![&string, "abc"]`, `vec![closure, closure]`); never patterns diverge (parameters, `let !`, `match x { ! }`) and a diverging block meets a tail where `!` is expected; env bounds that fit unknown arguments do not commit them when ambiguous or global (winnowing `global-non-global-env-*`); `deref_patterns` string literals; `CoerceShared` coercion (`reborrow/*`); `Self::Ty` prefers the inherent associated type; `tuple/coercion-never`.

Open by directory (count):       8 type-alias-impl-trait;      5 impl-trait;      2 unsized;      2 unpretty;      2 type;      2 traits;      2 specialization;      2 sized-hierarchy;      2 rfcs;      2 coercion;      2 associated-types;      2 associated-inherent-types;

RPITIT (`impl-trait/in-trait/*`) needs the opaque of a trait method revealed through the selected impl's method; TAIT open cases: higher_kinded_params2, issue-65679, issue-96572, normalize-args-before-defining-use-check, struct-assignment-validity.

```
asm/naked-functions/ffi.rs
associated-inherent-types/dispatch-on-self-type-0.rs
associated-inherent-types/dispatch-on-self-type-1.rs
associated-type-bounds/order-dependent-bounds-issue-54121.rs
associated-types/impl-trait-member-type-resolution-57399.rs
associated-types/issue-37883.rs
attributes/dont-dup-expr-attrs.rs
coercion/issue-101066.rs
coercion/lub_coercion_handles_safety.rs
consts/const-eval/issue-70804-fn-subtyping.rs
fmt/indoc-issue-106408.rs
hygiene/trait_items-2.rs
impl-trait/in-trait/foreign.rs
impl-trait/in-trait/reveal.rs
impl-trait/in-trait/specialization-substs-remap.rs
impl-trait/trait_upcasting.rs
impl-trait/unsize-cast-validation-rpit.rs
imports/ambiguous-panic-pick-std.rs
inline-const/macro-with-const.rs
keyword/soup.rs
macros/rfc-2011-nicer-assert-messages/non-consuming-methods-have-optimized-codegen.rs
mir/important-higher-ranked-regions.rs
never_type/regress/address-of-never.rs
new-range/enabled.rs
resolve/slice-as-slice.rs
rfcs/rfc-0000-never_patterns/macros.rs#e2018
rfcs/rfc-0000-never_patterns/macros.rs#e2021
sized-hierarchy/incomplete-inference-issue-143992.rs#current
sized-hierarchy/incomplete-inference-issue-143992.rs#next
specialization/source-impl-requires-constraining-predicates.rs#current
specialization/source-impl-requires-constraining-predicates.rs#next
traits/next-solver/coercion/unsize-coercion-recursion-limit.rs
traits/next-solver/opaques/wrong-typing-mode-ice-2.rs
type-alias-impl-trait/higher_kinded_params2.rs
type-alias-impl-trait/impl_trait_in_trait_defined_outside_trait3.rs
type-alias-impl-trait/issue-65679-inst-opaque-ty-from-val-twice.rs
type-alias-impl-trait/issue-96572-unconstrained.rs#default
type-alias-impl-trait/issue-96572-unconstrained.rs#edition2021
type-alias-impl-trait/normalize-args-before-defining-use-check.rs#current
type-alias-impl-trait/normalize-args-before-defining-use-check.rs#next
type-alias-impl-trait/struct-assignment-validity.rs
type/pattern_types/matching.rs
type/pattern_types/unsize.rs
unpretty/deprecated-attr.rs
unpretty/interpolation-expanded.rs
unsized/issue-97732.rs
unsized/unsize-coerce-multiple-adt-params.rs
```
