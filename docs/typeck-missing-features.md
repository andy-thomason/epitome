# Missing compiler features behind the typeck UI failures

Written 2026-12-30 from `crates/compilers/epitome-rustc/tests/ui_typeck_todo.txt`
(1275 lines after #532). Counts are todo lines per directory; causes come from
the triage the agents did that night, not a full audit. Each task is an
investigation for one agent: find out what the feature needs, count the tests
it would clear, and either implement it or write a design note.

Clean room (CLAUDE.md): never read rustc's `compiler/` tree. Use `tests/ui`
(source and `.stderr`), `library/`, published docs, `rustc --explain` and
`rustc` run as a program.

How to run (from `docs/typeck-ui-batch-plan.md`): `EPITOME_RUST=/home/amy/rust-lang`,
`timeout` on every run, one cargo command at a time, `CARGO_BUILD_JOBS=6`,
`--test-threads=2`, at most three agents building at once. Triage single-file
tests with `target/debug/epitome-rustc --typeck --std --edition N file.rs`;
`EPITOME_UI_FILTER=<dir>` and `EPITOME_UI_SHOW=<file>` run a cluster of the
harness. Never run `error-codes/e0119/issue-28981` with `--std` without a
timeout (it hangs).

## Tasks

Sorted by expected yield per unit of work. "Tests" is the todo-line count in
the directories named; a feature may also unlock tests elsewhere.

| # | Feature | Tests | Size | Independent of |
|---|---|---|---|---|
| 1 | Macro hygiene | 15 in `hygiene/`, plus many E0425/E0432/E0433 elsewhere | large | 2 shares expansion code |
| 2 | Macro-argument expansion before checking | 13 `macros/`, 20 `proc-macro/`, many E0658 | large | 1 |
| 3 | Const evaluation as an interpreter (E0080) | up to 350 tests miss E0080 | very large | all |
| 4 | Higher-ranked types and region subtyping | 21 `higher-ranked/`, plus E0308 and E0521 tails | very large | all |
| 5 | Delegation (`reuse`) | 28 `delegation/` | medium | all |
| 6 | Next trait solver | 22 `traits/next-solver/` | design note first | all |
| 7 | Auto traits through opaque types | about 8 in `type-alias-impl-trait/`, `async-await/` | medium | all |
| 8 | Negative bounds (`T: !Sized`, `!Copy`) | about 6 | small | all |
| 9 | Unsized const params and `ConstParamTy` | about 8 in `const-generics/adt_const_params/` | medium | all |
| 10 | Specialization and coherence | 18 `specialization/`, 17 E0119 | medium | all |
| 11 | `Const::Error` for unevaluable constants | about 30 false E0308 (`assert_eq!(1, X)`) | small | 3 |
| 12 | Frontmatter (`---cargo`) | about 10 E0658 | small | all |
| 13 | `aux-crate` in the CLI | tests only checkable via the harness | small | all |
| 14 | External implementable items (`eii`) and `splat` | 5 and 8 | small each | all |
| 15 | Trait-ambiguity reporting (E0282 vs E0277) | about 15 swaps | medium | all |
| 16 | Opaque types defined by closures and async blocks | about 8 | medium | 7 |

### 1. Macro hygiene
What fails: names introduced by a macro resolve at the call site, so
`hygiene/arguments`, `hygiene/rustc-macro-transparency`,
`hygiene/extern-prelude-from-opaque-fail*`, `hygiene/no_implicit_prelude`,
`delegation/self-hygiene` and `macros/metavar-expressions/concat-hygiene` miss
E0425, E0432, E0433 and E0424.
Investigate: how syntax contexts could be carried by identifiers through
`macro_rules!` expansion in `resolve`; which tests need only local-variable
hygiene (cheap) and which need module-level (`macro` 2.0 transparency).
Deliverable: the per-test split and an implementation of local-variable
hygiene if it is a contained change.

### 2. Macro-argument expansion before checking
What fails: error sites inside macro arguments are never expanded
(`discard! { ... }` wrapping generic const items, `identity! { macro c() {} }`),
so E0658 and other codes there are missing; proc-macro tests give illegal
instruction or nothing.
Investigate: where the checker skips `MacroCall` nodes (`opaque` in `items.rs`,
the gates walk) and what expanding a built-in or `macro_rules!` call before
typeck would change; list the tests that need only declarative macros.

### 3. Const evaluation as an interpreter (E0080)
What fails: 350 tests expect E0080 for overflow, out-of-bounds, invalid
values, panics and UB-like reads in `const`/`static` initialisers
(84 in `consts/`). `lower/eval.rs` interprets lowered code but reports only
some errors.
Investigate: classify the 350 by cause (arithmetic overflow, index OOB,
`unreachable`/`panic!`, transmute validity, pointer provenance, drop in const),
cheapest classes first. Overflow and OOB are probably a table of checks in the
evaluator. Beware debug-build overflow panics in the evaluator itself (see
#513).

### 4. Higher-ranked types and region subtyping
What fails: `higher-ranked/` (21) plus E0308 and E0521 cases that need
region checking (`for<'a>` bounds, closure signatures, lub/glb in
`lub-glb/`, `lifetimes/`, `nll/`).
Investigate: what the checker does for regions today (`ty/`, borrowck
interaction); decide whether a minimal region-constraint solver in typeck is
feasible; write the design note first.

### 5. Delegation (`reuse`)
What fails: 28 `delegation/` tests; delegated signatures are not computed, so
E0308, E0425, E0423, E0433 and E0599 are missing or wrong.
Investigate: how `Kind::Delegation` is handled (`opaque` exits early);
signature inference from the target; the error codes for `reuse` of a
non-function and glob delegation.

### 6. Next trait solver
What fails: 22 `traits/next-solver/` tests (revisions `#next`).
Investigate only: which of the 22 differ from the old-solver result and why;
list the semantic differences (coinduction, canonical queries, opaque type
handling); produce a design note. Do not implement a new solver in one pass.

### 7. Auto traits through opaque types
What fails: auto-trait-leak2, auto-trait-leakage2, issue-67893,
partial-drop-partial-reinit, async-is-unwindsafe and similar (about 8).
Cause: bodies are checked in parallel and hidden types exist only after all
are done. Investigate a post-pass that re-judges `Send`/`Sync`/`UnwindSafe`
obligations of opaque types after the defining bodies finished.

### 8. Negative bounds
What fails: `negative-sized`, `negative-metasized` and `!Copy`-style bounds;
they are lowered as positive bounds. Investigate: a `Pred::NegTrait`, and how
it interacts with coherence (negative impls) and `Sized` hierarchy tests
(`sized-hierarchy/`).

### 9. Unsized const params and `ConstParamTy`
What fails: `unsized-anon-const-*`, `unsizing-wfcheck-issue-126272`,
`const_param_ty_*`, `reference_pointee_is_const_param-1`, `size_of-dyn-trait-2/-3`.
Needs: E0204 and E0658 for `unsized_const_params`, Sized checks on const
parameter types and on explicit `dyn` const args.

### 10. Specialization and coherence
What fails: `specialization/` (18), E0119 (17): const-traits overlap,
negative coherence, trait aliases, `default` item normalisation
(`default-type-normalize-issue-50318`). Investigate each failure for the rule
it needs; one rule per test is likely.

### 11. `Const::Error` for unevaluable constants
What fails: `assert_eq!(1, X)` where X's array length is an erroring constant:
Epitome gives a false E0308 because no error constant is ever produced.
Investigate: introducing `Const::Error` in `ty/` and suppressing follow-on
errors as `TyKind::Error` does.

### 12. Frontmatter
`skip_frontmatter` in the lexer drops `---cargo` blocks. Investigate plumbing
the block to the gates so E0658 (`frontmatter`) is reported; list tests.

### 13. `aux-crate` in the CLI
The CLI cannot load `//@ aux-crate` dependencies, so triage must go through the
harness. Add `--extern`-style loading of aux crates to the CLI (the harness
already does it) so agents can triage faster.

### 14. `eii` and `splat`
New features (`eii/` 5 tests, `splat/` 8). Read the tests; write what each
needs; implement if each is a few checks.

### 15. Trait-ambiguity reporting
E0277 expected, E0282 got (`traits/explicit-reference-cast-unrelated-leaf`,
`methods/filter-relevant-fn-bounds`, `const-generics/occurs-check/unused-substs-1`):
an ambiguous obligation at the end of a body should choose E0277 or E0282 by
what is unresolved. Investigate the rule from the `.stderr` files.

### 16. Opaque types defined by closures and async blocks
`future`, `issue-53092`, `issue-89686`, `issue-90400-1/2`, `wf-check-fn-def`,
`wf_check_closures`: a closure or async block in the defining body uses
bounds the alias lacks. The failing obligation resolves from the defining
function's environment, so there is nothing to tag; needs the body's use of
the environment re-checked against the alias's own clauses.

## Already-known regressions and oddities

- `closures/local-type-mismatch-attribution-issue-127048`: extra E0277@39 in an
  async block (deferred `?` check, #521 with #525).
- `error-codes/e0119/issue-28981`: hangs with `--std`.
- `delegation/ice-issue-124342`, `match/issue-92100`: wrong codes.
- `type/type-check/assignment-expected-bool`, `assignment-in-if`: lost an E0308
  when invalid assignment targets became E0070-only.

## Suggested agent split

Three agents at once at most: (A) tasks 1+2 (they share expansion code, so one
agent), (B) tasks 3 then 11, (C) tasks 5 or 8/9/15 (small, independent).
Later rounds: 4, 7+16, 10, 6 (design note only). Each agent investigates first
and reports a per-test split before implementing.

## Notes from the macro and const-eval round (feat-macros)

### Task 1, hygiene: how it works today and the per-test split

Local-variable hygiene already exists: `Resolver::ctx_of` gives a token the
index of the macro body it was written in (by the address of its text, as
tokens are slices of the source), and `lookup_name` in `resolve/paths.rs`
matches a local only in the same context, falling back to the macro's
definition site. What was missing was hygiene of items and of associated
items in macros 2.0 (`macro`, which is opaque by default).

Done: an item whose name was written in an opaque macro 2.0's body is seen
only by names written in that body (`lookup_in`, `resolve/mod.rs`);
`#[rustc_macro_transparency = "opaque"]` counts as opaque; a path that
falls back from the macro's definition site to the call site no longer sees
the call site's prelude (`#[no_implicit_prelude]`); a lifetime parameter is
hygienic only in an opaque macro (`duplicate_lifetimes`); an impl item and a
trait item written in different opaque macros are different members
(`assoc_item_ctxt`, the check is asymmetric: a trait item with a call-site
name matches any).

Fixed: `hygiene/arguments`, `rustc-macro-transparency`, `duplicate_lifetimes`,
`cross-crate-name-hiding`, `cross-crate-name-hiding-2`.

Left, with the reason:
- `globs`: recursion limit while expanding (`n!(f)` defining `macro n`
  inside itself), then glob hygiene.
- `extern-prelude-from-opaque-fail*`: `extern crate` in an opaque macro adds
  to the extern prelude only for names of the same context.
- `privacy-early`: `use f as g` in a macro 2.0 body must resolve at the
  definition site (imports do not use `def_site_module`), then E0364.
- `nested_macro_privacy`, `macros/private-struct-member-macro-access-25386`:
  a macro 2.0 defined by another macro's expansion has its body in the outer
  macro's text, so `def_site` (by address range) gives the outer macro's
  module, not the module the inner macro is defined in. Needs a real syntax
  context per expansion (a table beside `Ast::origin`), not address ranges.
- `no_implicit_prelude`: E0433 now reported; E0599 (`().clone()`) needs the
  traits in scope computed per macro body, not per fn (`in_scope`).
- `cross-crate-glob-hygiene`, `delegation/*-self-hygiene`,
  `macros/metavar-expressions/concat-hygiene`: not triaged further
  (`${concat}` must make a hygienic ident of the first piece's context).

### Task 2, macro-argument checks

The "as written" pass of `gate_diagnostics` (`typeck/gates.rs`, `forms`)
now parses the arguments of every macro call (as items, else a type, else an
expression) and gates the syntax found, whatever the macro does with them.
Fixes `generic-const-items/feature-gate-generic_const_items`. The
per-test split of the 13 `macros/` and 20 `proc-macro/` failures:
- cheap, done: `repeated-macro-expansion-error` (a fault in a macro called
  twice is two errors: the dedup in `typeck_diagnostics` is per node now);
  `issue-118048` and `macro-span-issue-116502` need one E0121 per `_`
  (was one per signature; generic defaults and where clauses are covered).
- needs the stable-attribute tables for macros (`macro-stability`,
  `macro-attr-feature-gate-cross-crate`, `expand-to-unstable`).
- needs paths in built-in macro arguments resolved (`builtin-std-paths-fail`,
  `meta-item-absolute-path`).
- needs a trailing empty macro statement to type as `()`
  (`empty-trailing-stmt`).
- all of `proc-macro/` needs a proc-macro host that runs; not attempted.

### Task 3, E0080 split (127 tests that expect it)

By the first line of the expected message: arithmetic overflow 11 (+2
negation, 2 shifts), static cycles 8, `unreachable` 7, size too big for the
target 6, uninitialised memory read 6, writes into another static or
read-only memory 8, explicit panics 12, non-const call 6, pointer to integer
5, extern and thread-local statics 4, out-of-bounds 5, allocation errors
10, validity of values (bool, enum, `NonNull`, references, wide pointers)
about 25 and `TypeId` transmutes 5.
Cheap, done in `lower/body.rs`, `lower/intrinsic.rs`, `lower/image.rs`:
`unchecked_add/sub/mul/shl/shr` overflow, `unchecked_div/rem` by zero and
`MIN / -1`, `ctlz_nonzero(0)`/`cttz_nonzero(0)`; `-128i8` is a literal, not
a negation that overflows; an error is said once, at the first constant
(a constant that reads another failed one, `const D: i8 = 50 - A`, no longer
reports its own: `lower/eval.rs`).
Not cheap: everything about validity needs a value validator over the
interpreter's memory (`image.rs` has no types); pointer provenance needs
byte-level pointer fragments; `static` mutation rules need to know which
allocation is a static; `size too big` needs the layout error surfaced as
E0080 from `[0u8; !0usize]` inside a const.
