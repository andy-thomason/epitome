# Delegation / async-await / pattern triage (night15-b-deleg3)

Fixed:
- `self-ty-ice-156388`: `flatten_reuse` assumed `Self: Trait` on the fresh `Self` of a free `reuse Trait::f;`; it is no longer assumed (the call asks it: E0277), except when the target is itself a `reuse` (its signature may be an error).
- `ice-line-bounds-issue-148732`: the block of a `reuse` whose target does not resolve was never checked; it is now (the function is `fn()`), giving E0277 for `dbg!(b)`.
- `impl-reuse-self-hygiene`: the `self` of a `reuse impl` block is bound with the hygiene of the `impl` keyword, so a `self` from a macro's caller is E0424.
- `target-expr`: the block of a `reuse` is an item body: outer locals (E0434) and generics (E0401) are hidden from it in the resolver (members of impls/traits keep theirs); typeck does not judge the call or the block's mismatches where the block names what was not found.

Not fixed (causes):
- `inherent-impls-recursive`: extra E0308@55 (`<S3 as Trait1>::foo { S3 }` in a trait: the target's receiver is `&S3` for a poisoned impl fn; rustc accepts), missing E0186@49 (impl `reuse S2::foo` that is not found has no `&self`: the trait-method check is skipped for unresolved targets).
- `method-probe-self-ty-infer-var`: E0282 for `S` with an unconstrained parameter in the block is not reported; the block is coerced against the impl's `Self` which fixes the variable. Self of the target should be inferred from the block alone for trait impls.
- `correct_body_owner_parent_found_in_diagnostics`: E0277/E0308 for `<u8 as Trait>::{foo,bar,meh}` with a block of error type are missing (list form not checked with a block).
- `self-mapping-output-from-wrap-errors`, `self-mapping-output-privacy`: the self-mapping of the output (`From<W>` wrap, E0451 for the private field) is not modelled in `delegation()`.
- async-await (`issue-70935`, `issue-67893`: auto-trait leak through opaque types/aux crate; `async-error-span`: E0282 for `let a;` after an error-typed await; `recurse-ice-129215`; `async-drop/*`: E0423 beside E0603, unsized opaque) and `pattern/issue-88074` (E0282 lost because the only impl settles the scrutinee type before the range pattern is checked) were not reached.
