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

## Notes: small features (branch feat-small)

- **11. `Const::Error`.** `Const::Error` already existed and `has_error`
  looks at array lengths, but nothing produced it. `Lower::konst` now gives it
  for `<P as Trait>::NAME` when `P` is a primitive and no impl of the (local)
  trait could cover it (none for `P`, none generic), so
  `[i32; <i32 as Foo>::ID]` has an error type and `assert_eq!(1, X)` no longer
  gets a false E0308. Clears `associated-consts/associated-const-array-len`.
  Only 1 test matched the described pattern in the todo list (not 30); the
  other false E0308 with missing E0080 (`const-ptr/forbidden_slices`,
  `statics/mutable_memory_validation`) are unrelated (pointer casts in
  statics). Lengths that fail by evaluation (E0080) still give no error
  constant: that needs task 3.
- **12. Frontmatter.** `lexer::frontmatter_span` / `file_frontmatter` give the
  block the lexer skips; the gate pass reports E0658 at its first line unless
  `#![feature(frontmatter)]`. Clears `feature-gates/feature-gate-frontmatter`;
  the `frontmatter/` tests already enable the feature.
- **13. `aux-crate` in the CLI.** The CLI loads the last file's
  `//@ aux-build` / `//@ aux-crate` crates before it (nested ones first, edition
  and `--cfg` from their own directives, deps for the test restricted to std
  plus its aux crates); `--no-aux` turns it off. Proc-macro aux crates are
  not loaded (use `--extern`). No todo lines change; it is for triage.
- **8. Negative bounds.** `T: !Trait` is no longer lowered as positive.
  `TyCtxt::neg_predicates` keeps (type, trait) per item; `require_item` queues
  them at each use and `check_negative` judges them after inference: held
  by the same bound in scope, a negative impl, or `!Sized` for `str`, slices
  and `dyn`. `impl !Trait` in return position (`OpaqueDef::neg_bounds`) is
  judged on the hidden type. Clears `negative-sized`, `negative-metasized`
  (both revisions) and `simple`. `opaque-type-unsatisfied-bound` still lacks
  the `impl !Trait: Trait` errors (a negative bound should make `Trait`
  unsatisfied for the opaque type). Negative bounds are not elaborated through
  supertraits and not used in coherence.
- **14. `eii` and `splat`.** `#[rustc_splat]` was gated by `rustc_attrs`; it is
  `splat`, which removes the false E0658 on all 8 `splat/` tests and clears
  `splat-invalid-trait-impl`. The other 7 need splat semantics (E0057 arity
  with a splatted tuple, E0277 for non-tuple splat types, fn pointer casts) and
  were not started. `eii/` (5) needs E0428/E0423 for the macro the attribute
  declares and a signature check between declaration and implementation:
  not started.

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

## Notes: medium features (branch feat-medium)

### Task 9: unsized const params and `ConstParamTy`

Done:
- `#[derive(ConstParamTy)]` now writes `impl ConstParamTy_ for T {}` (it was
  dropped silently). A derived impl's missing supertraits (`StructuralPartialEq`,
  `Eq`) are said at the type's name, as rustc has them.
- E0204 for an impl of `ConstParamTy_` (written or derived) for a type with a
  field that is not `ConstParamTy_`, or for `&T` with such a `T`
  (`coherence.rs`, `const_param_ty_impl`). A type may be a const parameter's if it is
  an integer, `bool`, `char`, an array or tuple of such, an ADT with an impl,
  and with `unsized_const_params` also `str`, slices and shared references.
  The supertrait E0277s of an impl that is E0204 are not said (`typeck/mod.rs`).
- E0658 `unsized_const_params` for a const parameter whose type is a
  reference, slice or `str` (also through a local alias) when only
  `adt_const_params` is on (`gates.rs`); the library's `implied_by` pairs
  (`unsized_const_params` => `const_param_ty_trait`, `adt_const_params` =>
  `min_adt_const_params`) enable the gate they imply.
- A const item of slice type written as an array (`const V: [u32] = [0; 4]`)
  says E0308 (the size error was already there); `[x; n]` where a slice is
  wanted takes the element type from it.
- E0277 for a const item of unsized type named as a generic const argument.

Fixed tests (typeck todo): const_param_ty_bad, const_param_ty_impl_bad_field,
const_param_ty_impl_no_structural_eq, nested_bad_const_param_ty,
reference_pointee_is_const_param-1 and -2, unsized-anon-const-func-err,
unsized-anon-const-struct-err, transmute-const-param-static-reference
(`#adt_const_params`); `fn/issue-39259` also cleared. `unsized-anon-const-err-1`
is down to one missing E0308 (the inner `[0; 4]` against `&u32` in
`[[0; 4]; 4]`: the elements are expected `&u32` but no second error comes).

Skipped: `unsized_field-1` (needs `aux-crate` in the CLI; the harness may pass),
`unsizing-wfcheck-issue-126272` (needs `dyn` in a field type of a const param
ADT, with the `Eq` of the derive on `Bar<dyn Debug>` failing: Sized and
trait-bound errors from derived bodies), `const_param_ty_unchecked-unsupported`,
`transmutable-ice-110969`, `size_of-dyn-trait-2/-3` (both need
`generic_const_exprs`: `size_of::<dyn Send>()` in an impl header and a
`where [u8; size_of::<T>() + 1]:` bound).

### Task 15: trait-ambiguity reporting

An obligation `closure: LocalTrait` where the trait has no impl whose self type
could be a closure (and no blanket impl) is now certainly unmet whatever the
closure's parameter types are (`obligations.rs`, `unmet_bound`: head `Closure`),
so E0277 is said and E0282 is not. This gave the E0277 of
`traits/explicit-reference-cast-unrelated-leaf` (one of its two; the second
`for<'a> _: From<<closure as Output<'a>>::Type>` needs a bound with an
unresolvable projection to count). Not done: `methods/filter-relevant-fn-bounds`
(E0277 at the `where` clause for `<F as Output<'a>>::Type` with no `F: Output`,
and the `FnOnce` closure mismatch), `const-generics/occurs-check/unused-substs-1`
(`A<_>: Bar<_>` against an impl for `A<{6+1}>`: rustc's occurs check makes this
unsatisfied, not ambiguous), `traits/explicit-reference-cast` (no error at all:
`ToolA: From<&PathBuf>` with two other `From` impls is not judged).

### Task 10: specialization and coherence

Done:
- `default impl`s are in no trait index (they are no impl of the trait), so
  nothing overlapped them. Coherence now also checks every impl against the
  `default impl`s of its trait (`default-impl-coherence-overlap-issue-77026`).
- A `const impl` is not specialized by an impl that is not const: still E0119
  (`specializing-constness`, `const-default-impl-non-const-specialized-impl`
  in both revisions), and `overlap-const-with-nonconst` (both revisions) and
  the first line of `const-default-bound-non-const-specialized-bound`.
- An impl whose header has a projection that cannot be normalized
  (`Trait<<T as Iterator>::Item> for T` with no `T: Iterator`) is not a
  specialization of anything (`issue-45814#current`; the `#negative` revision
  still fails).

Skipped: `specialization-overlap-hygiene` (needs macro 2.0 hygiene, task 1),
`overlap-due-to-unsatisfied-const-bound` (`type const` associated items),
`bad-const-wf-doesnt-specialize` (const parameters of different types should
not unify but still overlap), the `default`-item normalisation tests
(`default-type-normalize-issue-50318`, `specialization-default-types`,
`specialization-default-projection`: they need `default` associated types to
stay opaque to normalisation, a trait-solver change), `issue-44861`,
`issue-59435`, `issue-79224`, `specialize_on_type_error`, and
`negative-impls/ambiguity-cause#negative_coherence`.

## Notes from the delegation / auto-trait / opaque-by-closure round

### Task 5: delegation (`reuse`)

Done. Fixed 11 of the 28 `delegation/` todo tests: `duplicate-definition-inside-trait-impl`,
`explicit-paths`, `foreign-fn`, `generics/impl-to-trait-method`, `glob-glob-conflict`,
`glob-non-fn`, `ice-issue-122550`, `ice-issue-138362`, `impl-reuse-non-reuse-items`,
`method-call-choice`, `reuse-trait-path-with-empty-generics`.

What was added:
- `FnCtxt::delegation` (`typeck/check.rs`): a `reuse` is checked as the call it stands for. The
  target path is typed like a path expression (qualified `<T as Tr>::f` and the `<T as Tr>::{a, b}`
  list form give `Self`), its bounds are obliged (E0277 at the `reuse`), and the block, if any, is
  the first argument: coerced to the target's first input (E0308), or auto-referenced when the path
  names a method unqualified (a method call on the block). `self` in the block is the impl's type,
  as `&self`/`&mut self`/`self` the trait's function has it in a trait impl, or the trait's `Self`
  in a trait. Trait impls have no defs for their `reuse`s, so the impl itself is the owner and each
  `reuse` of it is checked in `check_body` (`body_of` now takes `Impl` defs; it returns at once when
  an impl has no `reuse`).
- Without a block, in a trait impl, the first parameter (the impl's `Self`) must match the target's
  (explicit-paths E0308 at `<S2 as Trait>::foo1`).
- `typeck/items.rs::reused`: the members a trait impl's `reuse`s define, against the trait's: E0407
  (not a member), E0324 (a constant or type of that name), E0423 (a constant or type reached by a
  glob or `reuse impl` is no function), E0201 (`ReuseTwice`, with the E0061 and E0308 the second,
  signature-less function gets), E0061 where the target's parameter count differs from the trait
  function's, and E0046 through the existing missing-members check (which now also runs for
  `reuse impl`).
- Resolution: `reuse path` where the name exists in the type namespace is E0423, not E0425; a
  target that resolves to a module, trait, type or constant is E0423; `<T as Tr>::{..}` resolves
  the list's names in `Tr`; extern crate names count as type-namespace names.
- A function of an `extern` block is `unsafe` unless written `safe` (the sig said so only for an
  explicit `unsafe`), so `let _: extern "C" fn() = default_unsafe_foo` is E0308.

Left (17 tests): `correct_body_owner_parent_found_in_diagnostics` (three E0261 for one lifetime
in a block shared by a list, and E0308 is dropped beside E0261 by `quiet_ambiguity`),
`ice-issue-124342` (excluded), `ice-line-bounds-issue-148732` (a delegation of an unresolved target
needs a `fn()` signature), `ice-non-fn-target-in-trait-impl` (E0423 reported twice for
`std::path::<>`), `impl-reuse-self-hygiene` and `self-hygiene` and `target-expr` (need macro
hygiene, task 1, and E0401/E0434 for the block's own rib), `inherent-impls-receiver-mapping` (E0425
x4 for a list prefix naming a type), `inherent-impls-recursive` (E0186 and a wrong `Self`),
`method-probe-self-ty-infer-var` (E0282 for a block's type), `self-mapping-output-*` (wrapping the
result with `From`, privacy of the struct literal in the block), `self-ty-ice-156388` (`Self: const
Default`), and the `generics/` tests (E0107 on defaults, the generic-argument mapping of a
delegated signature).

### Task 7: auto traits through opaque types

Fixed 2 tests: `impl-trait/auto-trait-leakage/auto-trait-leak2`,
`type-alias-impl-trait/auto-trait-leakage2`.

An auto-trait bound on a type that holds an opaque type used to be taken to hold. Now `judge_required`
records such a bound (`deferred_auto`, in `BodyResult` and `TypeckResults`) and
`TypeckResults::judge_leaks` judges it again once every body is checked: the opaque types are
revealed with `mono::reveal`, closures of other bodies hold what `captures` and the node types say
(`FnCtxt::foreign_captured`), and `auto_fails` decides. Types with generic parameters are skipped.

Not done: `async-is-unwindsafe`, `issue-67893`, `partial-drop-partial-reinit`. Those need the
coroutine witness (the values live across an `.await`), which Epitome does not compute at all: an
async block is judged by its captures only. That is a liveness analysis of the body (MIR-like), a
task of its own.

### Task 16: opaque types defined by closures and async blocks

Fixed 6 tests: `future`, `issue-53092`, `issue-90400-1`, `issue-90400-2`, `wf-check-fn-def`,
`wf_check_closures`.

Mechanism, `alias_wf` (`typeck/check.rs` queues it, `typeck/obligations.rs::judge_required` judges
it): the hidden type of a type alias's or associated type's `impl Trait`, if it is a closure, async
block, fn item or ADT, is well formed only if the bounds it relies on hold from the alias's own where
clauses: the defining function's (and its impl's) predicates for a closure or async block, the item's
for a fn item or struct, each with the alias's predicates (at the opaque's arguments) as the only
environment. A bound that names a generic parameter and is not there is E0277 at the tail of the
defining body.

Left: `issue-89686` expects `T: Trait` unmet where the bound is the trait's own implicit `Self:
Trait`, which Epitome keeps in no predicate list.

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

## Notes from the const-generics leftovers round (night9-q)

Fixed (const-generics todo 45 -> 28 entries): `occurs-check/unused-substs-1..5`,
`adt_const_params/unsizing-wfcheck-issue-126272`, `anon-const-type-of-issue-158818` and
`-defaulted-param-`, `generic_const_exprs/{from-sig-fail, simple_fail, issue-80742,
size_of-dyn-trait-3, post-analysis-user-facing-param-env}`, `invariant`,
`mgca/{type_as_const_in_array_len, resolution-with-inherent-associated-types,
unbraced_const_block_const_arg_gated}`, plus E0207 for const parameters in `ice-unexpected-inference-var-122549`.

- `Const::Unev(value, args)`: with `generic_const_exprs`, arithmetic (`6 + 1`, `N + 1`) in an item
  with generics carries the item's identity arguments. `resolve_const` makes it its value once no
  argument is a variable; before that it agrees only with the value of the other side, and a
  variable among the arguments cannot be what holds it (`occurs` now looks into array lengths and
  const arguments). Only crates with the feature get one, so std is untouched.
- `unmet_bound`: an obligation `A<_>: Tr<_>` where every impl of a local trait fails to match (and one
  has an `Unev` self type) is unmet (E0277), not ambiguous.
- E0207 now also covers const parameters (`UnconstrainedConst`: it does not hide E0046 as a type
  parameter's does).
- E0080 for a function used with arguments for which a constant in its signature overflows
  (`check_const_overflow`).
- `Type::<unsized>::item` on an impl whose parameter is implicitly `Sized`: E0599 and E0277.
- A fn pointer impl pair differing only in regions (`for<'a> fn(&'a ())` / `fn(&'static ())`) is a
  leak-check warning, not E0119.
- A field of unknown size keeps its E0277 beside a derive's E0369/E0204 (`FieldSizeUnknown`).
- A bare generic struct or trait path as a constant (`C`, `Struct::N`, `Tr::N`): E0107 / E0223.
- Not done: `size_of-dyn-trait-2`, `gca/non-type-equality-fail` and `wrong_type_const_arr_diag_trait`
  (unevaluated projection/aggregate consts agree with anything), `issue-73260`/`79674`/`obligation-cause`
  (comparison consts in bounds), `issue-100313` (read-only allocation), the `mgca` E0658 gates.
