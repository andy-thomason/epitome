# Typeck todo: miscellaneous directories (night14-f-misc)

Lines in `ui_typeck_todo.txt` outside the E0277 round (traits, impl-trait, type-alias-impl-trait),
macros, proc-macro, delegation, async-await, pattern, higher-ranked and `#next`. Grouped by cause.
Size: S = a few lines, M = a rule, L = new machinery.

| Cause | Tests (examples) | Rule needed | Size | Status |
|---|---|---|---|---|
| CTFE evaluation errors (E0080): const-eval UB, overflow, bad slices, transmute, c-variadic, miri_unleashed | const-ptr/*, consts/const-eval/*, consts/miri_unleashed/*, consts/extra-const-ub, statics/mutable_memory_validation, structs/default-field-values/post-mono, reflection/*, asm/fail-const-eval, explicit-tail-calls | A real const evaluator with memory model (see typeck-e0080-triage.md) | L | not attempted |
| Missing E0277 on a WF position not yet walked (foreign fn signatures, type alias with `rustc_dump_layout`, closure WF, let-pattern types, dropck-only, unsafe-binders, derive on union) | wf/wf-foreign-fn-decl-ret, associated-types/issue-85103-layout-debug, union/union-derive-eq, wf/closure-wf, wf/let-pat-inferred-non-wf, dropck/*, unsafe-binders/* | Add the position to `wf.rs` (foreign fns, aliases carrying `rustc_dump_layout`, derived `Eq` on unions) | S each | foreign fns, dump_layout aliases, union Eq done; rest open |
| Mismatch after a resolution error (the rest of the expression must still be typed) | did_you_mean/issue-103909, typeck/issue-114423, privacy/private-unit-struct-assignment, contracts/*, test-attrs/issue-12997-2 | Do not drop the type of an assignment/call whose operand failed to resolve | S-M | `if Err(e) = ..` done; rest open |
| Type ascription is not a coercion | type/type-ascription-soundness, typeck/issue-91267, coercion/coerce-expect-unsized-ascribed | `type_ascribe!(e, T)`: report E0308 when `e: T` does not unify | S | done |
| Pattern on an erroneous scrutinee | structs/struct-pat-derived-error (E0027), typeck/issue-91450 | Pattern still names its struct when the scrutinee type is an error | S | E0027 done |
| Wrong item kind in a trait impl: E0325/E0323/E0324 vs E0437 | span/impl-wrong-item-for-trait | Any same-named trait item of another sort gives E0323/4/5; E0437/E0438/E0407 only if no item has the name | S | done |
| Indexing with an `Index` impl whose where clauses fail | typeck/bad-index-due-to-nested | E0277 + E0308 instead of E0608 when the type has an `Index` impl | S | done |
| Calling a user type with an `Fn*` impl and the wrong argument count | mismatched_types/overloaded-calls-bad | E0057, not E0618, for ADTs with `Fn*` impls | S | done |
| Empty variants behind a reference are not omitted | feature-gates/feature-gate-exhaustive-patterns | Treat a deref'd place as possibly invalid (`behind`) | S | done |
| E0392 suppressed on infinite-size lines | variance/variance-regions-unused-indirect | Do not drop E0392 when E0072 is on the same line | S | done (guard to confirm) |
| Lifetime-aware supertrait impl check (`&dyn T2` vs `&'a (dyn T2 + 'static)` gives E0308) | associated-types/mismatched-types-in-trait-impl-65230, error-codes/E0308-2 | Compare impl self types for supertrait impls modulo region equality (needs region-aware matching, see typeck-regions-design.md) | M | open |
| Feature gates not modelled (E0658) | feature-gates/*, internal/internal-unstable-noallow, suggestions/impl-trait-missing-lifetime-gated, unstable-feature-bound | Per-feature gate in `gates.rs` | S each | open |
| Unsized rvalue call (`&dyn Fn() -> dyn Trait`) E0618 | typeck/unsized-rvalue-issue-41139 | In `call`, a `dyn Fn` whose output is unsized is not callable | S | open |
| Cast errors (E0606/E0605 on pointer metadata, trait objects) | cast/ptr-to-trait-obj-*, cast/casts-differing-anon, unsized/thin-ptr-to-unsized-projection | Pointer-cast metadata kinds and dyn principal/auto-trait rules | M | open |
| Inference ambiguity (E0282) not reported / reported at wrong line | closures/*, coercion/closure-in-array, inference/*, methods/call_method_unknown_referent, repeat-expr/* | Fallback and pending-obligation ordering | M-L | open |
| Privacy/resolution (E0603, E0616, E0423, E0433 ...) | privacy/*, imports/*, hygiene/*, resolve/* | resolver work, outside typeck | M | open |
| const generics / generic_const_exprs / mgca | const-generics/* | assorted | L | open |
| pattern types, view types, field projections, unsafe binders, reborrow, splat | type/pattern_types/*, view-types/*, feature-gates/feature-gate-field-projections, reborrow/*, splat/* | each is a feature | L | open |
| Specialization overlap with unsatisfied bounds | specialization/* | coherence with const bounds | M | open |
