# Tests run with `-Znext-solver` (typeck todo)

`-Znext-solver` maps to `ParsedCrate.next_solver`. About 70 todo lines carry a
`#next` revision or live in `traits/next-solver/`. Epitome has one solver (the
old-style one); the table groups what each failing test needs.

| Group | Tests (examples) | Needs | Local rule? |
|---|---|---|---|
| Unsatisfied projection trait ref gives an error type | next-solver/diagnostics/projection-trait-ref | no E0308 after the E0277 | done (`written_ty`) |
| Opaque types in their defining scope (E0282 when the hidden type is needed early) | tait/*, impl-trait/auto-trait-selection*, opaques/*, coherence/occurs-check/opaques | defining-use ordering, opaque-as-infer | no |
| Auto-trait leakage (E0277 on `impl Trait: Send` cycles) | impl-trait/auto-trait-selection*, recursive-hidden-type-canonicalization | lazy hidden types | no |
| Param-env normalisation (E0277 from ambiguous/rigid projections in bounds) | normalize/normalize-param-env-*, param-env-normalization-fallback, issue-116864 | lazy normalisation of where clauses | no |
| Fudge inference / expectation (E0277 missing) | coercion/fudge-inference/* | expectation rollback | no |
| Closure signature deduction | closures/deduce-signature/*, mismatched_types/closure-* | deduce from pending obligations | no |
| Upcasting (E0308/E0605/E0277) | trait-upcasting/*, next-solver/coercion/upcast-wrong-substs | upcast coercion checks | no |
| try_as_dyn / const eval (E0080) | any/hrtb*, wrong-typing-mode-ice-1 | const eval of intrinsics | no |
| Coinduction / coherence overlap | coherence/issue-102048, occurs-check/associated-type | overlap with rigid aliases | no |
| `#[diagnostic::do_not_recommend]` | do_not_recommend/* | solver error selection | no |

Most remaining entries fail by a missing E0277/E0282 that needs a real
solver with lazy normalisation and opaque-type typing modes, not a local rule.
