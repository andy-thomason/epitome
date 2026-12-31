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
