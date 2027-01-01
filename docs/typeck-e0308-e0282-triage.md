# E0308 / E0282 todo triage (night17)

Cause classes of the todo lines that miss E0308 or E0282 (about 108 lines).

| Class | Examples | State |
|---|---|---|
| `type_ascribe!` unified silently, no E0308 | coercion/coerce-expect-unsized-ascribed | fixed: an ascription is exact, a failed unify says E0308 |
| Name error in the left of an assignment makes the assignment `{error}` so a wanted `bool` is not a mismatch | did_you_mean/issue-103909 | assignment is `()` now, but that test still loses it (the path error returns earlier) |
| Private/unresolved path types stop the value check | privacy/private-unit-struct-assignment, consts/issue-104768 | open |
| Region/higher-ranked generality (fn pointers, trait-method lifetime mismatch, upcasting) | closures/closure-to-fn-pointer-lifetime-error, traits/matching-lifetimes, type/closure-with-wrong-borrows, mir/field-projection-mutating-context | open: needs regions in unify |
| Deferred impl selection unifies args (single impl chosen) | did_you_mean/casting-fn-item-to-fn-pointer, type-inference/issue-30225 | open |
| `#[requires]`/`#[ensures]` contracts, `#[bench]` signature, intrinsic signature | contracts/*, test-attrs/issue-12997-2, error-codes/E0308 | open: attribute bodies are not checked |
| E0282 lost to a lenient closure/cast inference | coercion/closure-in-array, cast/issue-85586, methods/call_method_unknown_referent | open |
| E0282 under the next solver (`#next`) | opaques, TAIT | open |
| E0282 silenced by E0207/E0392 elsewhere | traits/resolve-impl-before-constrain-check | open |
