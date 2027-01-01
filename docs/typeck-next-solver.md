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


---

# Typeck and the `-Znext-solver` tests

The tests in `tests/ui/traits/next-solver/` (and the `#next` revisions elsewhere)
pass `-Znext-solver`. Epitome has one trait solver (the existing selection and
projection code in `typeck/`), and it is run for both revisions. The harness
ignores the flag, so a next-solver test is only a normal test whose expected
codes must come out of that one solver.

## What this means for triage

- A next-solver test that expects the same code as the old solver would give is
  ordinary work: fix it like any other test.
- A test that exists because the new solver differs (coinduction, lazy
  normalization of the param env, opaque-type typing modes, deep-norm cycles,
  recursion-limit overflow) needs a different algorithm and is out of scope
  until there is a second solver. These are listed below and left alone.

## Left alone (need a new solver)

- `normalize/normalize-param-env-*`, `param-env-normalization-fallback`: the
  param env must be normalized lazily, so `T: Trait<Unit>` and `T: Trait<()>`
  are the same bound only after normalizing.
- `find-param-recursion-issue-152716`: recursion-limit overflow reported as E0277.
- `opaques/*typing-mode*`, `dont-type_of-tait-in-defining-scope`,
  `recursive-hidden-type-canonicalization`: opaque typing modes.
- `coherence/issue-102048`, `coercion/upcast-wrong-substs`: coherence overlap
  through projections, and upcast substs inference.

## Worked on

Whatever is a plain missing obligation (sized bounds, wf of trait refs in impl
headers, `?Sized` implicit bounds) is fixed in the shared obligation code, not
under a next-solver switch, so both solvers' tests benefit.

## Single differences of the `traits/next-solver/*` todo lines

Each differs from the old-solver result in one rule (none is implemented yet):

- `normalize/normalize-param-env-1`, `-3`, `associated-types/issue-54108#next`: a bound of the environment keeps
  a projection in its arguments un-normalized (`T: Trait<Unit>` is not `T: Trait<()>`); the body's goals are
  normalized lazily. Epitome adds the normalized bound to the environment (`env_predicates`); skipping that
  alone under the flag was not enough: the lowering of `type Unit = <() as Add<()>>::Sum` already works it out.
- `find-param-recursion-issue-152716`: normalizing `<T as Proj<'b>>::Assoc` through a where clause that names
  itself hits the recursion limit; the goal is then an E0277 on the where clause.
- `opaques/dont-type_of-tait-in-defining-scope`, `recursive-hidden-type-canonicalization`: in the defining
  scope an opaque type is an inference variable until its use is seen (E0282 where a method is called on it).
- `coherence/issue-102048`, `diagnostics/iterator-item-suggest-no-ice`, `issue-118950-root-region`: overlap or
  a bound through a rigid projection / ambiguous goal is an error where the old solver is silent.
- `wrong-typing-mode-ice-1`: a const evaluated in the wrong typing mode (E0080).
