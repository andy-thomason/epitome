# Why the typeck UI tests fail

An analysis of `crates/compilers/epitome-rustc/tests/ui_typeck_todo.txt` (1,415 entries,
1,328 distinct files, 238 of the entries are `#revision`s) at rust-lang/rust
`a69a632`, in the style of the borrowck analysis. No source was changed.
The table script is `crates/compilers/epitome-rustc/tests/typeck_todo_table.py`
(`python3 -I tests/typeck_todo_table.py tests/ui_typeck_todo.txt [--batches | --batch B7 | --list E0277]`).

## 1. How the suite measures

`typeck_expected_errors_are_found` (`tests/ui_check_pass.rs`) selects the
UI tests whose `.stderr` has only errors with a code in
`epitome_rustc::typeck::CODES`, all located in the test's own file. It runs
the front end over a batch of tests as crates of one session and gathers
`typeck_diagnostics`, `pattern_`, `unsafety_`, `item_`, `form_`,
`coherence_`, `gate_`, `privacy_`, `constant_` and `main_diagnostics`. It then compares the
multiset of `(code, line)` with the one read from the `.stderr`
(`expected_errors`). The reason strings are:

* `no diagnostics (missing ...)`: nothing extra, but some expected pairs missing. The
  name is misleading: we often did give *other* correct errors for the test.
* `wrong diagnostics (missing ...; extra ...)`: some pair we gave is not expected (a code or a line).
* `before type check: ...`: parse/expand/resolve failed with an error without a code.
* `cannot check: ...`: typeck stopped on a construct it cannot check.
* `crash: ...`.

Three properties of the measure matter for reading the numbers.

1. **It is a multiset.** rustc often reports two errors with one code on one line (a
   trait-bound error plus a `Sized` error, one per argument, the same error through two
   obligations). 126 tests have a repeated pair in their missing list; the expected
   list `[E0277@3, E0277@3]` against our `[E0277@3]` fails. Example: `suggestions/slice-issue-87994.rs`,
   `ufcs/ufcs-qpath-self-mismatch.rs`, `not-panic/not-panic-safe-2.rs` (checked with the suite, filtered).
2. **Lines, not messages.** A correct error on a neighbouring line is a failure (74 tests
   are exactly "same codes, other lines").
3. **Extra errors fail the test.** There is no `type check:` (false rejection of valid code)
   reason at all in this list: every false positive of the type checker shows up as
   `extra` here. The valid-program false positives are in `ui_check_pass_todo.txt`, not here.

Caveat: `epitome-rustc --std --typeck` runs the same passes, but I found it differs from the
suite in small ways (the suite also runs `constant_diagnostics` when other errors exist, and
counts duplicates), so the live reasons come from the todo file; the single-file runs below were only
used to find causes.

## 2. Counts

| class | tests |
|---|---|
| no diagnostics (we miss errors, add none) | 900 |
| wrong: missing and extra (mixed) | 341 (74 same codes on other lines; 27 extra codes are a subset of the missing ones; 240 mixed) |
| wrong: only extra | 142 |
| before type check (parse/expand/macro) | 21 |
| cannot check | 9 |
| crash | 1 (`error-codes/E0601.rs`, `ast.rs:101` index out of bounds on an empty crate) |

Of the 1,328 files, 835 have no `#![feature]` (stable behaviour), 157 use `//@ revisions`,
53 an `aux-build`, 38 `-Znext-solver`, 27 `run-rustfix`.

Missing codes (tests that miss it; tests where it is the only kind missing):
E0277 407 (317), E0308 222 (148), E0080 129 (118), E0658 88 (77), E0282 75 (40),
E0599 29, E0119 26, E0425 24, E0107 24, E0432 18, E0423 17, E0433 15, E0038 11, E0223 11,
E0046 11, E0204 11, E0605 10, E0606 9, E0005 9, E0053 8. Extra codes: E0308 134, E0277 114,
E0282 41, E0658 26, E0425 24, E0107 17, E0220 13, E0119 11, E0599 11, E0369 9.

Families: traits 148 (const-traits 31, next-solver 23, trait-upcasting 9, non_lifetime_binders 9),
consts 111 (43 const-eval, 10 miri_unleashed), const-generics 92, impl-trait 51, feature-gates 43,
associated-types 36, async-await 36, type-alias-impl-trait 36, suggestions 34, typeck 33,
pattern 28, delegation 27, specialization 22, higher-ranked 21, inference 21, generic-associated-types 20,
proc-macro 20, type 20, resolve 19, macros 18, privacy 17, coherence 16, coercion 16, hygiene 16, imports 16.

The most used feature gates in the failing files: type_alias_impl_trait 48, const_trait_impl 38,
generic_const_exprs 34, fn_delegation 26, rustc_attrs 25, adt_const_params 25,
min_generic_const_args 20, core_intrinsics 20, decl_macro 19, associated_type_defaults 17,
specialization 17, negative_impls 16, extern_types 14, unboxed_closures 14, sized_hierarchy 11,
non_lifetime_binders 10, coroutines 9.

The most common rustc messages behind the missing errors (first missing error of each test):
`the trait bound _ is not satisfied` 234, `mismatched types` 192, `the size for values of type _
cannot be known` 65, `type annotations needed` 74, `conflicting implementations` 30,
`use of unstable library feature` 28, `unresolved import` 21, `the trait _ is not dyn compatible` 16,
`_ cannot be sent between threads safely` 12, `expected an _ closure, found _` 11,
`the trait _ cannot be implemented for this type` (E0204) 10, `_ is not an iterator` 9,
`can't compare/cannot add` 16.

## 3. Findings by cause

Ranked by tests (the sets are the batches of section 6, which are disjoint; the
numbers there are the ones to plan with).

### 3.1 Error recovery: follow-on errors rustc suppresses (about 140 tests, M)

The largest cleanly identifiable defect, and the highest priority because it is "we reject
what rustc does not report". 142 tests have only extra errors, and a large part of the 341 mixed ones
have extras too. In the samples, rustc reported one root error and the later ones involve a
`{type error}`:

* resolution errors (E0425/E0412 on a type, E0405) then our E0277/E0308 on code using the type:
  `enum-discriminant/ice-from-type-error-issue-148515.rs`, `borrowck/bad-drop-side-effects.rs`,
  `typeck/issue-88844.rs`, `traits/associated_type_bound/assoc-type-maybe-trait-147356.rs`;
* E0038 (not dyn compatible) then our E0277 on the unsizing/`Sized` check:
  `error-codes/E0038.rs`, `type/type-parameter-defaults-referencing-Self-ppaux.rs`,
  `traits/object/canonicalize-fresh-infer-vars-issue-103626.rs`, `dyn-compatibility/taint-const-eval.rs`;
* E0107/E0106/E0261/E0401 then E0220/E0107/E0392/E0038 on the same item
  (`unboxed-closures/unboxed-closure-sugar-region.rs`, `structs/default-field-values/do-not-ice-on-invalid-lifetime.rs`,
  `associated-consts/assoc-const-equality-unexpected-region.rs`);
* E0063/E0070/E0616 then E0308/E0133 (`structs/multi-line-fru-suggestion.rs`,
  `binding/invalid-assignment-in-while-77218.rs`, `privacy/union-field-privacy-2.rs`);
* E0119 then an E0308 through the overlapping impl (`traits/object/incomplete-multiple-super-projection.rs`).

Missing: an error type (`ty::Error`) that unifies with everything without a report and
taints the obligations that mention it, and a per-item "already reported" flag. Files: `typeck/check.rs`,
`typeck/obligations.rs`, `typeck/infer.rs`, `typeck/forms.rs`, `typeck/wf.rs`.

### 3.2 Trait obligations never registered, E0277 (about 400 tests miss one; 212 in the residue batch, L)

E0277 is in 407 tests. It is a family of different checks, none of which is a "trait solver" bug as
such but an *obligation the checker never creates*. Seen by sampling:

* **Auto traits across `impl Trait`, async blocks and closures** (`Send`/`Sync`/`UnwindSafe`/`Unpin`
  leakage): `impl-trait/auto-trait-leakage/auto-trait-leak2.rs`, `async-await/partial-drop-partial-reinit.rs`,
  `async-await/async-is-unwindsafe.rs`, `associated-type-bounds/return-type-notation/path-unsatisfied.rs`.
  About 30 tests. The check is not done at all: needs an auto-trait solver over opaque hidden types,
  coroutine witness types and closure captures. L.
* **Closure traits**: `Clone`/`Copy` of a closure requires the captured types
  (`closures/closure-clone-requires-captured-clone.rs`, `async-await/async-closures/not-clone-closure.rs`),
  `expected an FnOnce closure, found _` (11). M.
* **WF obligations of signatures and types**: where-clauses of a *used* item are checked at the use
  but not those of the types in foreign fn signatures, trait method returns, closure arguments
  (`wf/wf-foreign-fn-decl-ret.rs`, `wf/closure-wf.rs`, `impl-trait/in-trait/synthetic-hir-has-parent.rs`,
  `associated-types/issue-27675-unchecked-bounds.rs`). M, `typeck/wf.rs`.
* **`Sized`** (65 tests: "the size for values of type _ cannot be known"): unsized locals/params/returns,
  `dyn Trait` in by-value positions, unsized const-param types, extern types. Also this is where the
  doubled errors come from (a bound error and a `Sized` one on one line). M.
* **Operator and method bounds**: `cannot add _ to _`/`can't compare` through UFCS paths
  (`<i32 as Add<u32>>::add`), `_ is not an iterator`/`IntoIterator` for `[T]`, `FromIterator`
  messages (`iterators/*`). S each, about 40.
* **Const-trait bounds** (`T: const Trait`, `[const]`): 18 tests, see 3.5.

### 3.3 Mismatched types, E0308 (222 tests miss, 134 extra; 127 in the residue batch, L)

* **Const arguments are not typed**: `Const::<{ [4] }>` for a `usize` parameter, `foo::<3, { [1; 2] }>()`,
  `Arr<{usize::MAX}>`; about 40 tests under `const-generics/`. The checker does not check const
  generic arguments against the declared parameter type. M.
* **Higher-ranked subtyping and fn-pointer signature relation** (`let b: fn(&u32) -> &u32 = a`,
  `nll/relate_tys/universe-violation.rs`, `higher-ranked/nested-binder-cmp-fn-sig-print.rs`): the
  relation ignores universes and binders, about 15. L.
* **Opaque types**: hidden type mismatches between defining uses (`type-alias-impl-trait/*`). See 3.6.
* The 28 tests of "E0308 on the wrong line" (the line of the `let` rather than the argument, or of
  the tail expression rather than the block): span/expectation selection. S to M, the same
  pattern for E0282 (17 tests): the error is reported where we notice the unresolved variable, not
  where rustc names the binding.

### 3.4 Constant evaluation, E0080 (134 tests; 118 miss only this, L)

`consts/const-eval` (43), `miri_unleashed` (10), `extra-const-ub`, `required-consts`, plus
`any`, `type`, `layout`, `statics`. We detect arithmetic overflow, but not the Miri
checks: invalid enum/bool/ref/niche values (`ub-enum.rs`), `offset_from` and pointer arithmetic UB
(`offset_from_ub.rs`), uninitialised reads, heap intrinsics (`heap/*`, `const_heap`), `c-variadic`,
type-size limits ("values of the type are too big"), static self-reference and mutation of statics,
calls of non-const functions through function pointers, `assert_type_inhabited`-style intrinsics,
`unreachable` in promoteds (`required-consts`). 5 tests also fail only because a const error is
reported twice (`const-eval-overflow-2.rs`: the const and its use) so the multiset differs.
The evaluator is `consteval.rs` with `constant_diagnostics` (the CLI only runs it when there is no
other error). Needs a memory model with provenance, initialisation and validity: this is a
separate project ("Miri in the const evaluator"), but the first 40 tests (overflow, divide,
indexing, panics, unreachable, `required-consts` evaluation of unused consts) are S to M.

### 3.5 Const traits (`const_trait_impl`, 38 files; 31 in `traits/const-traits`, L)

`T: const Trait` / `[const] Trait` bounds are parsed and ignored. Missing: constness as an
obligation (E0277 "the trait bound `T: const Trait` is not satisfied", `item-bound-entailment-fails`,
`unsatisfied-const-trait-bound`, `const-drop-fail`), `~const` in impls vs traits, const destruct.
Files: `typeck/constness.rs` (142 lines), `typeck/traits.rs`, `wf.rs`.

### 3.6 Opaque types, TAIT, async, coroutines (105 in the batch, L)

`type_alias_impl_trait` is the most common gate in the failing files (48). The defining-use check
(hidden type inferred from all defining uses, E0308 for differing uses, E0277 for
unmet bounds `underconstrained_generic.rs`, E0282 `dont-type_of-tait-in-defining-scope.rs`),
auto-trait leakage (3.2), `impl Trait` in traits (return-position, RPITIT mismatch against impls:
E0053/E0107), return type notation (E0220/E0277), coroutine `Coroutine<_>` impls and
`{coroutine}: Copy/Clone` (`coroutine/clone-impl.rs`), `async fn` bodies without a future (`_ is not a future`).
Files: `typeck/check.rs`, `typeck/traits.rs`, `typeck/items.rs`.

### 3.7 Const generics (113 in the batch; 92 in `const-generics/`, M to L)

Mostly feature-gated (`generic_const_exprs` 34, `adt_const_params` 25, `min_generic_const_args` 20,
`macroless_generic_const_args` 14, `generic_const_items` 6): E0747 kind-mismatch
(`constant provided when a type was expected`, 8), the E0308 const argument types (3.3),
E0277 `Sized` for unsized const params, E0658 gates for const-generic syntax, and
`generic_const_exprs` evaluation and well-formedness (`where [(); N + 1]:`). Needs
const arguments as typed terms in the type representation, normalisation of unevaluated
consts, and the `ConstParamTy` obligation (E0741/E0277). 

### 3.8 Name-resolution error classification (112, S to M each)

We find that a name is unresolved but give the wrong code or phase:
E0425 where rustc says E0423 (struct used as value), E0532 (pattern), E0401 (outer generic), E0782
(bare trait path in pattern/expr), E0433/E0432 for global `::super`, and unresolved import
cascades (E0432 emitted per name rather than once for a `use` group, wrong line). Also `E0191`
(missing associated type in a trait object / path call) shown as E0425
(`associated-types/resolve-method-with-missing-assoc-type.rs`). Swaps seen: E0277->E0308 10,
E0080->E0277 6, E0277->E0282 6, E0282->E0574 4 (struct literal `Self {}` on a missing type), E0532->E0425 2.
Files: `resolve/*`, `typeck/mod.rs` (`with_name_diagnostics`), `typeck/privacy.rs`.

### 3.9 Feature gates and stability, E0658 (71; M, many S)

88 tests miss E0658. 22 are *library* gates (`use of unstable library feature _`): the
`#[unstable]`/`#[stable]` attributes of std and of `staged_api` auxiliary crates (stability
attribute tests, `internal-unstable`, `feature-gates/bench.rs`, `unstable-crate-import-gated-in-2018-edition`)
are not applied to paths, methods, imports and macros. The rest are language gates one by one:
`attributes on expressions`, `type changing struct update`, `associated type defaults`,
`inherent associated types`, `let-chain/ never patterns`, `return_type_notation`, `negative bounds`,
`frontmatter`, `meta-variable expressions`, `f16/f128`, `c_variadic` targets, `asm` experimental registers,
`rustc_attrs` (rustc_intrinsic, rustc_*), `splat` (8, all gates). `typeck/gates.rs` exists (733
lines): each gate is a small table entry, plus the stability pass for library items.

### 3.10 Item checks, coherence, impl vs trait (53, S to M each)

E0119 (26 missing: overlap through associated types, `derive`d impls twice,
const-trait impls, negative impls, `with_negative_coherence`; see
`coherence/warn-when-cycle-is-error-in-coherence.rs`), E0204 (Copy with a non-Copy field, 11),
E0207 (unconstrained parameter via associated types), E0046/E0053/E0049 (impl vs trait, with
RPITIT and GATs and associated type defaults), E0210 orphan rules with generic params, E0592
(inherent overlap) and E0392. `typeck/coherence.rs` (915 lines), `typeck/items.rs`.

### 3.11 Inference ambiguity, E0282/E0283 (55, S to M)

75 tests miss E0282, 41 give it extra. Missing: ambiguity after defaults/fallback, `let x = Default::default()`,
`(a + 1) as usize` (the cast and the arithmetic with an unresolved integer variable),
closure arguments never constrained (`select(|x| match x ...)`), `impl Sized` in `dyn` generic arguments.
17 are on the wrong line (see 3.3). Files: `typeck/infer.rs`, `quiet_ambiguity`.

### 3.12 Methods, dyn compatibility, generic argument count, casts, patterns (109)

E0599 `the method exists but its trait bounds were not satisfied` (method probing ignores
where-clause failures on the receiver), E0038 for GAT/assoc-const/`Self: Sized` dyn rules (16),
E0107 for assoc types and GAT argument counts, E0605/E0606 casts (non-primitive, pointer
and function-pointer casts, trait upcasting cast failures in `traits/trait-upcasting`), E0005/E0004
for patterns in consts, empty types and `deref_patterns`, `E0451`/`E0616` field privacy in patterns.

### 3.13 Next solver (103 revisions or files)

62 failing `#next` revisions against 1 `#current`: we have one behaviour for both solvers.
Where the new solver rejects more (coinductive cycles, ambiguity, opaque defining scope, `Sized`
hierarchy `sized_hierarchy`, `MetaSized`, `-Znext-solver` negative bounds), we accept. It is
only worth doing as a part of 3.2, 3.6; the revision test count is dominated by the one set of ~30 files.

### 3.14 fn delegation (`reuse`, 26)

`fn_delegation`: `reuse Trait::method`, `reuse impl`, glob delegation, `self`-mapping.
The checker lacks the *signature inference of the generated item* and its obligations (E0277
for the wrapper types, E0046/E0201/E0324/E0423 for glob delegation to non-fns, E0107 for generics).
One feature, one place (`typeck/items.rs` plus `ast`); all 26 tests are about it. M to L.

### 3.15 Before typeck (21) and the crash (1)

`macro not found` (6: `clone!`/`Ok!` as macro paths, `decl_macro` privacy, `is_x86_feature_detected!`,
`abort!`, `__internal_extract_let!`, `inner!`), parse errors that rustc recovers from (6:
`cfg(version(..))`, `cfg(crate_name)` predicates, `guard` fragments, named fn-trait parameters,
attributes on statements, `missing parentheses`), `recursion limit reached` (hygiene/globs), `dbg!`
expansion, `asm!` goto-blocks (`const`/`sym` operands), two proc-macro failures ("reached code Epitome
cannot compile"; "the macro panicked"). Crash: `error-codes/E0601.rs` (`ast.rs:101` on an
empty crate). S each. Files: `parse/`, `expand/`, `ast.rs`.

## 4. Classification

| group | kind | tests | size |
|---|---|---|---|
| 3.1 follow-on errors after an error | **false positive (extra errors)** | ~140 | M |
| 3.11 E0282 on the wrong line, extra E0282 | false positive | ~45 | S-M |
| 3.3 E0308 on the wrong line, extra E0308 (134 extra) | false positive / span | ~60 | S-M |
| 3.2 E0277 obligations not created | check missing | ~350 | L (several) |
| 3.3 const argument types, HR subtyping | check missing | ~55 | M-L |
| 3.4 Miri-grade E0080 | feature missing | 134 | L |
| 3.5 const traits | feature missing | ~60 (with those in other families) | L |
| 3.6 TAIT, RPITIT, coroutines, async | feature missing | ~105 | L |
| 3.7 const generics exprs | feature missing | ~113 | L |
| 3.8 resolution error codes | check missing | ~110 | S-M |
| 3.9 gates and library stability | check missing | ~71 | S-M |
| 3.10 coherence and item checks | check missing | ~53 | M |
| 3.13 next solver | feature missing | ~100 | L |
| 3.14 fn delegation | feature missing | 26 | M-L |
| 3.15 before typeck | feature missing / harness | 32 | S |
| duplicates (multiset of two errors on one line) | check missing / harness artefact | ~100 (overlaps the above) | S |
| `//@ aux-build` and proc-macro failures | harness (aux crate expansion) | ~15 | M |
| `run-rustfix` tests | none: the `.stderr` is the same; not an artefact | 27 | |
| lints/warnings | no test is in the list because of a warning: the suite requires every error to be coded | 0 | |

Test-harness artefacts proper are few: the multiplicity of identical `(code,line)` pairs (rustc
emits two diagnostics; the expected multiset counts both), the second error of one const
(`const-eval-overflow-2.rs`), the lines of macro-expanded errors (the line of the macro call or of the
macro definition: `hygiene/nested_macro_privacy.rs`, `macros/private-struct-member-macro-access-25386.rs`,
`diagnostic_namespace/on_unknown/*`), `#next` revisions that differ from `#current` only by solver. None
is out of scope: no lints, `//@ ignore` or `rustfix` fixes are present in the list.

## 5. Highest priority: where we reject or mis-report valid or cascading code

1. Follow-on errors after resolve/E0038/E0107/E0106/E0063 (3.1): ~140 tests.
2. E0308/E0282 on the wrong line, and extras (3.3, 3.11): ~60.
3. `Self`/qualified-path items we cannot check at all (`cannot check: trait in qualified path not found`
   in `privacy/privacy-ufcs.rs`, `traits/fully-qualified-syntax-cast.rs`; `Self used as a value`
   in `privacy/issue-111220-*`, `generics/generic-struct-self-unconstrained-inference-vars-69306.rs`;
   `unsupported expression` in `feature-gates/feature-gate-yeet_expr.rs`): 6, S.
4. E0425 emitted for names that should be E0423/E0532/E0401/E0782 (3.8): ~25.
5. The valid-code false positives (`type check:` reasons) of the *check-pass* suite are in
   `ui_check_pass_todo.txt`, not here: analyse that file next in the same way.

## 6. Batch plan

The batches are produced by `typeck_todo_table.py`: the first rule that matches decides, so the
sets are disjoint. `python3 -I tests/typeck_todo_table.py tests/ui_typeck_todo.txt --batch B7`
prints the explicit list (paths with their reasons); `--batches` prints the sizes. The size, and one or
two examples each:

| batch | tests | what to do | start with |
|---|---|---|---|
| B0 | 32 | macro paths for builtin names, cfg(version), `guard` fragment, recovery, recursion limit, the E0601 panic | `macros/macro-path-prelude-fail-1.rs`, `error-codes/E0601.rs` |
| B6 | 116 | error type and tainting (3.1) | `error-codes/E0038.rs`, `borrowck/bad-drop-side-effects.rs` |
| B9 | 112 | resolution codes (3.8) | `generics/enum-definition-with-outer-generic-parameter-5997.rs` |
| B7 | 71 | gates and stability (3.9) | `feature-gates/feature-gate-f16.rs`, `feature-gates/bench.rs` |
| B10 | 53 | item checks (3.10) | `coherence/warn-when-cycle-is-error-in-coherence.rs` |
| B11 | 55 | inference ambiguity (3.11) | `cast/issue-85586.rs` |
| B12 | 109 | method probing with failing bounds, dyn compatibility, casts, patterns | `methods/method-suggestion-trait-with-extra-generics-no-ice.rs` |
| B13 | 212 | E0277: closure Clone/Copy, WF of signatures, Sized, ops through UFCS, iterator bounds (3.2) | `closures/closure-clone-requires-captured-clone.rs`, `wf/wf-foreign-fn-decl-ret.rs` |
| B14 | 127 | E0308: lines, HR subtyping, impl header mismatch | `nll/relate_tys/universe-violation.rs` |
| B5 | 113 | const generic arguments and `generic_const_exprs` (3.7) | `const-generics/different_generic_args_array.rs` |
| B8 | 105 | TAIT, RPITIT, async, coroutines, auto-trait leakage (3.6) | `type-alias-impl-trait/underconstrained_generic.rs` |
| B3 | 24 | const traits (3.5) | `traits/const-traits/unsatisfied-const-trait-bound.rs` |
| B4 | 26 | delegation (3.14) | `delegation/glob-non-fn.rs` |
| B1 | 134 | const evaluation errors (3.4); split S: overflow/panic/unreachable/required-consts first | `consts/const-eval/issue-50814.rs` |
| B2 | 103 | next-solver revisions (do after B8, B13) | `traits/next-solver/cycles/normalizes-to-is-not-productive.rs` |
| B15 | 23 | leftover | `duplicate/duplicate-check-macro-exports.rs` |

Suggested order for agents (batches that touch different files can run together): first
B0 and B6 (they remove noise from the others), with B9 and B7 in parallel (resolve/gates files);
then B10, B11 and B12; then B13 and B14 (both in `check.rs`/`traits.rs`, so one at a time);
then the large features B5, B8, B3, B4, B1; last B2. A batch should start from its list, fix the
causes seen in the first ten, re-run its list with `EPITOME_UI_FILTER` and update the todo list.
Because the measure is a multiset, an agent working on any batch should also look at the tests
whose missing list repeats a pair (`typeck_todo_table.py` prints the count), as the repeat is
frequently the same second obligation.
