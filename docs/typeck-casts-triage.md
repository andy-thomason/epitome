# Triage: cast / privacy / resolve / imports / misc todo lines (night15-d)

| Group | Tests | Cause |
|---|---|---|
| Pointer-metadata casts | cast/ptr-to-trait-obj-*, casts-differing-anon | No principal/metadata comparison for `*mut dyn A as *mut dyn B`; needs E0606 rule on differing principals or generic args. |
| Unresolved cast operand | cast/issue-85586 | `(a + 1) as usize` with `a` an unconstrained `sum()` result: no E0282 at the cast operand. |
| Private path loses type | privacy/private-unit-struct-assignment, destructure-box-private-fields | E0603 is reported, the path gets no type, so E0308/E0614 differ. |
| Imports inside std/cycles | imports/cycle-import-in-std-*, import, issue-59764, private-from-decl-macro | Failed `use` inside a module (E0432) and private-item access (E0603/E0364) not reported in these shapes. |
| Unused param via cycle | variance/variance-regions-unused-indirect | Not the E0072 same-line suppression (removing it changed nothing). `unused_parameters` in typeck/forms.rs counts any token mention of `'a` as a use, so `Bar<'a>` where `Bar`'s `'a` is itself bivariant is judged used. Fix: take the computed variances (bivariant fixpoint) instead of token mentions for ADT arguments. |
| Feature gates | feature-gates/*, rfcs/*, suggestions/impl-trait-missing-lifetime-gated | Missing E0658 sites (struct update, arbitrary_self_types, exhaustive_patterns, 2018 unstable crate import). |
| Suggestions | suggestions/* | Various E0277/E0308 shapes, see typeck-e0277-triage.md. |

No code changes were made in this pass.
