# Typeck leftovers: cause table (night 18-b)

Fixed in this pass: `did_you_mean/issue-103909` (an `if A = B` assignment in a
condition is an E0308 whatever names fail in it: new `ErrorKind::CondNotBool`,
which the name-error line filter in `resolve/errors.rs` lets through),
`consts/issue-104768` (`const A: &_ = 0_u32;`: the type is lowered again with
holes for the body check, so the value is still checked after E0121).

| Test | Cause | Where to fix |
|---|---|---|
| `closures/generic-typed-nested-closures-59494` | we say E0282 on the outer closure's parameter; rustc reports the E0308 from the call `t7p(f, g)(((env, a), b))` against the closure's inferred tuple parameter | closure param inference: unify the call argument first, report E0282 only if still open at the end |
| `function-pointer/signature-mismatch` | array LUB of fn items to fn pointer with `_` in the cast target: we leave `&_` open (E0282) instead of the E0308 on element 3 | array element coercion to a fn-pointer target in `Kind::Array` |
| `error-codes/E0308-2` | `&'a (dyn DynEq + 'static)` vs `&'x (dyn DynEq + 'x)`: the supertrait `PartialEq<Self>` check for `impl Eq for &dyn` needs region equality | regions design (docs/typeck-regions-design.md) |
| `did_you_mean/casting-fn-item-to-fn-pointer` | line 8, `Vec::from([foo])`: rustc expects `[fn(); N]` through the only matching `From` impl; we pick `[fn() {foo}; 1]` and then say E0277 | expected-type from the single applicable impl, in `call` |
| `impl-trait/dyn-impl-type-mismatch` | (a) `check_needed` says E0277 for `let a: dyn Trait`, rustc stays quiet once the initialiser has E0308; (b) no E0308 for a `Struct` branch wanted as `dyn Trait` | drop the Sized error when the initialiser is wrong; coerce branch to unsized expectation |
| `coercion/fudge-inference/...149379-3` | fudging: the return type's object expectation must not propagate into argument inference | `call` expected-inputs |
| `typeck/issue-116864`, `normalize-under-binder/issue-62529-3` | argument coerced against a projection of an unresolved variable: rustc registers the `FnMut` obligation (E0277) instead of unifying (E0308) | `coerce` with projection target |
| `coercion/closure-in-array`, `expected-type-of-closure-...113776`, `issue-105608`, `resolve-impl-before-constrain-check` | our closure inference is more lenient; E0282 silenced by E0207/E0392 elsewhere | `quiet_ambiguity` + closure sig deduction |
| `methods/call_method_unknown_referent` | `ptr as &_` is unified eagerly in the cast code (`pointer_casts`): needs deferral so the method call sees `&?T` | `Kind::Cast` |
| `cast/issue-85586` | `a + 1` with `a` a general variable unifies `a` with the int (builtin-op shortcut at `both_prim`); rustc keeps a projection and the cast says E0282 at the operand | binary-op shortcut, risky |
| E0080: `consts/issue-64506` | union read into a zero-variant enum is a trap in const eval that is not turned into E0080 | `lower/eval.rs` |
| E0080: `const_transmute_type_id*`, `const_cmp_type_id` | `TypeId` needs pointer provenance fragments | const eval values |
| E0080: field defaults post-mono, `generic_const_exprs` anonymous consts | consts evaluated only at mono time | `constness.rs` |
| E0080: `asm/fail-const-eval-issue-121099` | `global_asm!` const operands are not lowered | asm lowering |
| E0080: c-variadic intrinsics | `va_arg` family not in const eval | `lower/eval.rs` |

Second pass: `impl-trait/dyn-impl-type-mismatch` and `methods/call_method_unknown_referent` fixed
(a method on `(p as &_)` / `Rc<_>` is E0282; a `dyn` binding's size error is dropped beside a mismatch;
`dyn` is a plain expectation for `if` arms). The FAILs of `--typeck --expect` over `did_you_mean/` and
`consts/` that are not in the todo (run-pass tests with `-O` or aux crates, E0080 from `promote_borrowed_field`)
fail identically with the binaries from before #613 (night17-c, night15-c): not a regression of the
out-of-bounds load check; they are harness-mode artefacts of the bare `--batch` run.

Third pass (all fixed; see git log of PR #618): c-variadic const eval (`va_start`/`va_arg`/`va_copy`/`va_end` with
handles stored in the `VaList` memory, `image.rs`), shared-borrow provenance (`FROZEN` offset mark set by
`epitome.const.freeze` at a borrow of a type with no `UnsafeCell`, stripped at every use, a write through it is E0080),
`TypeId` bytes (`Mem::tid`: reading part of one, or a reference made of one, is E0080), `global_asm!` const operands,
field defaults, `Vec::from([foo])` (bounds waiting on a call's arguments are settled before the result is coerced),
`function-pointer/signature-mismatch` (a fn pointer with a reference parameter does not meet one with an unknown one),
`issue-62529-3` (a value against a projection of a concrete type that does not reduce is a bound that fails).

Still open: `typeck/issue-116864` (the E0277 is the declaration's: `impl FnMutFut<&BAZ::Param, ()>` as `FnMut(&i32)` under
`for<'any>` is judged with the where clause `BAZ: Baz<Param = i32>` before normalising, and the call's E0308 should
not be said; needs the impl-trait argument's supertrait bounds normalised in the param env), `error-codes/E0308-2`
(region equality of `&'a (dyn T + 'static)` and `&'x (dyn T + 'x)` in the supertrait check), `generic-typed-nested-closures-59494`
(rustc's E0308 is "recursive type with infinite-size name" of the nested closure/opaque types, not an occurs-check failure).

## E0308 group (night18-b, run of all check-pass tests, 78 runs)

Runs reporting E0308 on a valid program, by top directory (counts), then the list. Causes found so far:
- `tuple/coercion-never`: `let x = (loop {},); let _: ((),) = x;` still E0308 although the tuple branch makes a diverging variable (not traced further).
- TAIT / `type-alias-impl-trait/*` (about 14), `traits/next-solver/*` (about 10), `rfc-0000-never_patterns/*` (5), `impl-trait/in-trait/*`: opaque hidden types and never patterns not coerced.

```
     12 type-alias-impl-trait
     12 traits
      6 impl-trait
      4 rfcs
      4 reborrow
      4 pattern
      4 coercion
      3 associated-inherent-types
      2 unsized
      2 unpretty
      2 type
      2 specialization
      2 sized-hierarchy
      2 const-generics
      2 associated-types

asm/naked-functions/ffi.rs
associated-inherent-types/dispatch-on-self-type-0.rs
associated-inherent-types/dispatch-on-self-type-1.rs
associated-inherent-types/prefer-inherent-over-trait.rs
associated-type-bounds/order-dependent-bounds-issue-54121.rs
associated-types/impl-trait-member-type-resolution-57399.rs
associated-types/issue-37883.rs
attributes/dont-dup-expr-attrs.rs
coercion/issue-101066.rs
coercion/lub_coercion_handles_safety.rs
coercion/struct-literal-field-type-coercion-to-expected-type.rs
coercion/vec-macro-coercions.rs
const-generics/arg-in-pat-2.rs
const-generics/arg-in-pat-3.rs
consts/const-eval/issue-70804-fn-subtyping.rs
fmt/indoc-issue-106408.rs
hygiene/trait_items-2.rs
impl-trait/define-via-const.rs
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
pattern/bindings-after-at/borrowck-pat-at-and-box-pass.rs
pattern/deref-patterns/refs.rs
pattern/usefulness/const-pat-ice.rs
pattern/usefulness/issue-71930-type-of-match-scrutinee.rs
reborrow/generic-reborrow-expr-use-visitor-closure.rs
reborrow/generic-reborrow-expr-use-visitor.rs
reborrow/generic-reborrow-rvalue-contract.rs
reborrow/reborrow-promotion-rejected.rs
resolve/slice-as-slice.rs
rfcs/rfc-0000-never_patterns/diverges.rs
rfcs/rfc-0000-never_patterns/macros.rs#e2018
rfcs/rfc-0000-never_patterns/macros.rs#e2021
rfcs/rfc-2528-type-changing-struct-update/coerce-in-base-expr.rs
sized-hierarchy/incomplete-inference-issue-143992.rs#current
sized-hierarchy/incomplete-inference-issue-143992.rs#next
specialization/source-impl-requires-constraining-predicates.rs#current
specialization/source-impl-requires-constraining-predicates.rs#next
traits/next-solver/coercion/unsize-coercion-recursion-limit.rs
traits/next-solver/global-param-env-after-norm.rs
traits/next-solver/method/param-method-from-unnormalized-param-env.rs
traits/next-solver/normalization-shadowing/ambig-env-no-shadow.rs
traits/next-solver/opaques/trivial-const-defines-opaque.rs#current
traits/next-solver/opaques/trivial-const-defines-opaque.rs#next
traits/next-solver/opaques/wrong-typing-mode-ice-2.rs
traits/next-solver/typeck/guide-ctors.rs
traits/winnowing/global-non-global-env-3.rs#current
traits/winnowing/global-non-global-env-3.rs#next
traits/winnowing/global-non-global-env-4.rs#current
traits/winnowing/global-non-global-env-4.rs#next
tuple/coercion-never.rs
type-alias-impl-trait/field-types.rs
type-alias-impl-trait/higher_kinded_params2.rs
type-alias-impl-trait/impl_trait_in_trait_defined_outside_trait3.rs
type-alias-impl-trait/issue-65679-inst-opaque-ty-from-val-twice.rs
type-alias-impl-trait/issue-96572-unconstrained.rs#default
type-alias-impl-trait/issue-96572-unconstrained.rs#edition2021
type-alias-impl-trait/nested-tait-inline-mir-validation.rs
type-alias-impl-trait/normalize-alias-type.rs
type-alias-impl-trait/normalize-args-before-defining-use-check.rs#current
type-alias-impl-trait/normalize-args-before-defining-use-check.rs#next
type-alias-impl-trait/struct-assignment-validity.rs
type-alias-impl-trait/type-alias-impl-trait-const.rs
type/pattern_types/matching.rs
type/pattern_types/unsize.rs
unpretty/deprecated-attr.rs
unpretty/interpolation-expanded.rs
unsized/issue-97732.rs
unsized/unsize-coerce-multiple-adt-params.rs
```
