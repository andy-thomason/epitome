# A from-scratch trait solver for Epitome

Status: proposal. Written after the typeck UI push (1,060 of 1,337 failing tests
fixed; about 275 remain, 217 runs of valid programs still get false errors).
Sources: the Rust compiler developer guide (public documentation, see
"Sources" at the end), our own code, and the `tests/ui` expectations. No
compiler source was read: the clean-room rule in `CLAUDE.md` stands.

## 1. Why

What we have is not a solver but a set of rules that grew around `select`:

| Piece | File | Lines |
|---|---|---|
| selection, projection, candidates, pending obligations, overlap, auto traits, unsizing | `typeck/traits.rs` | 3,932 |
| judging required bounds at the end of a body/item | `typeck/obligations.rs` | 762 |
| inference variables, unification | `typeck/infer.rs` | 465 |
| bound checking of items (WF), higher-ranked text checks, coherence | `wf.rs`, `hr.rs`, `coherence.rs` | 3,617 |
| 47 post-hoc diagnostic filters | `typeck/mod.rs` | (in 1,633) |

Symptoms, all traced to the same cause in the last day:

* `unmet_bound` only reports a failure for types it "trusts" (a head table, a
  `located.is_empty()` test). Everything else is silently accepted: about 76
  todo lines miss E0277.
* Widening a rule to catch one case reports on valid programs: 217 runs of
  `//@ check-pass` programs still get an error code from typeck.
* `select` is depth-limited (`MAX_DEPTH = 6`, 200,000 fuel, a cycle stack) and
  gives `Ambiguous`, which the final judge treats as "fine".
* Errors in one item suppress errors elsewhere by file or by line
  (`quiet_ambiguity`, `with_name_diagnostics`), and most regressions in the
  push came from those filters.

The test suite also asks for two behaviours. Of 21,241 UI tests, 463 have both
an old-solver revision (`current`/`old`) and a `#next` revision, 14 have only
`#next`, 858 mention `-Znext-solver`; the other ~20,000 expect the default
(old) solver's output. Of the 275 remaining todo tests, 139 use a nightly
feature or `-Z` flag and 136 look like stable Rust.

## 2. Goals and non-goals

Goals

1. One algorithm for every obligation: trait goals, projection/normalization,
   well-formedness, outlives (recorded, not solved), auto traits, `Unsize`,
   coherence overlap, const-trait bounds. The design follows the next solver.
2. Ambiguity, overflow and cycles are ordinary results, not special cases.
3. Old-solver behaviours that the tests require are **named policies** on top of
   the same machinery (section 7), not a second implementation.
4. Precise "no": the solver never says `Yes` unsoundly, and a definite `No`
   is reported as E0277; only a goal that is still ambiguous at the end of a
   body is an inference error. This removes the "trusted types" table.
5. Errors are computed lazily from a record of the proof search, so the happy
   path does not pay for diagnostics and diagnostics do not change results.
6. Every step measured against three guards: the todo (expected errors), the
   std typeck guard, and a new guard over valid programs (section 9).

Non-goals: regions solving (borrowck and `hr.rs` stay separate; the solver
records region constraints and does the leak check); a second, Chalk-style
engine; specialization beyond `default` items; the full `-Znext-solver` surface
on day one.

## 3. Vocabulary (from the developer guide)

* **Goal** = predicate + `ParamEnv` (the assumed where-clauses). Predicates
  include trait predicates (`Vec<T>: Clone`), projection equalities,
  `NormalizesTo`, `AliasRelate`, WF, outlives.
* **Candidate**: one way to prove a goal. Sources: `Impl`, `ParamEnv`,
  `AliasBound`, `BuiltinImpl(..)`, plus coinductive/auto trait sources.
* **Response**: `Yes` (with inference and region constraints), `Maybe`
  (ambiguity, with constraints, and an overflow flavour), or `No`.
* **Canonical goal**: a goal with inference variables and placeholders replaced by
  bound variables, so it can be cached and solved in isolation.
* **Probe**: evaluating one candidate in a snapshot so constraints do not leak
  to other candidates.
* **Provisional result / cycle head**: how a cycle is resolved by fixpoint.
* **Rigid / ambiguous / unnormalized alias**: the three states of a projection.

## 4. Architecture

### 4.1 Data

```text
struct Goal { param_env: EnvId, pred: Pred }
enum Pred { Trait(Ty, TraitRef), Projection(..), NormalizesTo(Alias, Term),
            AliasRelate(Term, Term, Dir), WellFormed(..), Outlives(..),
            ConstEvaluatable(..), Subtype(..), ... }
enum Certainty { Yes, Maybe(Cause) }        // Cause = Ambiguity | Overflow
enum Response  { Ok { certainty, var_values, region_constraints, opaques }, No }
```

`Pred` reuses the existing `ty::Pred`, extended; `EnvId` interns a normalised
list of assumed clauses (our `tcx.predicates` already elaborates supertraits).

### 4.2 Evaluation (`solve/eval.rs`)

* `evaluate_root(goal) -> Response` sets up a root `EvalCtxt`.
* `evaluate_goal(goal)`: canonicalize, consult the **search graph**, and if
  missing, create a nested `EvalCtxt` with its own `InferCtxt`, then call
  `compute_goal`, which matches the predicate kind and delegates.
* `compute_trait_goal`: assemble candidates, evaluate each in a probe, merge.
* `add_goal`: nested goals are *added*, not computed, and proven together in
  a loop to a fixpoint (`evaluate_added_goals`), so a later goal can constrain an
  earlier one (`?x: Debug` ambiguous until `(): Constrain<?x>` fixes `?x = u8`).
* Higher-ranked goals instantiate bound regions with placeholders
  (`for<'a> F: FnOnce(&'a ())` becomes `F: FnOnce(&'!a ())`), in a new universe.

### 4.3 Candidates (`solve/assemble.rs`)

Assembled per goal kind:

* `Impl`: unify the impl header with the goal (only self type and trait args
  at first, nested goals from the impl's where clauses).
* `ParamEnv`: matching clauses of the environment (and elaborated supertraits).
* `AliasBound`: item bounds of a rigid alias self type.
* `BuiltinImpl`: `Sized`/`MetaSized`/`PointeeSized`, `Copy`/`Clone` for builtin
  types, `Fn*` for closures and fn pointers, `Tuple`, `Unsize`/`CoerceUnsized`,
  `Drop`, `Send`/`Sync`/`Unpin` (auto traits), `TransmuteFrom`, `Pointee`,
  `Field`, `TryAsDynCompatible`, and the `[const]` const-trait rules.
* Normalising the self type one level before matching
  (`assemble_candidates_after_normalizing_self_ty`), because types may hold
  unnormalised aliases.

Preference (`solve/prefer.rs`), as in the guide:

1. trivial builtin impls (`Sized`, `MetaSized`) first;
2. once at least one non-global `ParamEnv` candidate exists, prefer all
   `ParamEnv` candidates over impls, alias bounds and builtin impls;
   global where-bounds (not higher-ranked, no generic parameters) get no
   preference but still weaken inference guidance;
3. alias bounds over impls;
4. otherwise merge: equal responses are fine, different ones are `Maybe`
   (the guide's `flounder`).

For `NormalizesTo`: always consider alias bounds; prefer a where-bound that
specifies the associated type; where-bounds shadow impls once the trait goal
was proven via the environment.

### 4.4 Canonicalization (`solve/canon.rs`)

Input: inference variables become existential bound variables, placeholders
universal ones, all regions uniquified into fresh existentials in the highest
universe. Output: a `Response` over bound variables; the caller instantiates it
with fresh variables and equates it with its originals. This is what makes the
cache key stable and what allows candidate responses to be merged.

### 4.5 Search graph, cycles, overflow (`solve/graph.rs`)

* Stack of canonical goals with their depth and `available_depth`.
* Overflow does not abort: it returns `Maybe(Overflow)`; a cache entry is
  usable only if its `reached_depth` fits `available_depth`.
* A cycle is a goal equal (canonically) to one on the stack. The goal on the
  stack is the **cycle head**. Heads are iterated to a fixpoint: first
  provisional result `Yes` (coinductive) or overflow (inductive); recompute and
  compare until stable. Only **cycle roots** are cached globally; participants
  are cached only while their head is not on the stack.
* Which goals are coinductive: auto traits, `Sized`-family, WF. Everything else
  inductive.

### 4.6 Normalization (`solve/normalize.rs`)

* An alias is **rigid**, **ambiguous** (depends on an unresolved variable) or
  **unnormalized**. Types may contain unnormalised aliases anywhere; every match
  on a type kind first structurally normalises (`try_normalize_ty`).
* `AliasRelate(a, b)` defers alias equality until normalisable; `NormalizesTo`
  is a function: the expected term is replaced by a fresh unconstrained
  variable before the search, so it cannot influence the result.
* A projection in a bound is a goal, not a pass over the type: this removes
  `project` (318 lines today) and the separate `normalize(t, depth)` calls.
* Free and inherent aliases cannot be rigid; diverging aliases are detected
  best-effort (cycle) and are an error only if all goals must hold.

### 4.7 Opaque types (`solve/opaque.rs`)

Opaques are aliases. Typing modes: `Coherence` (ambiguous), `Analysis`
(defining scope: args must be placeholders; first use stores the hidden type,
later uses unify with it; item bounds are checked), `PostAnalysis` (reveal).
Defining uses can occur anywhere in the scope, removing today's ordering
problems (TAIT/RPITIT: `own_opaque`, `defines`, the `late_traits` list).

### 4.8 Higher-ranked and regions

Placeholders and universes as above; the leak check rejects a placeholder
related to a region that pre-existed the match. Region constraints are returned
in the response and collected for the existing region pass (`hr.rs` shrinks to
the checks that are not goals). Goals must not depend on lifetimes being equal
or different (guide invariants).

### 4.9 Coherence

Overlap is the same machinery in a `Coherence` mode: the implicit-negative
check asks whether the intersection has an impossible obligation; the explicit
check uses negative impls. Opaque types are aliases in this mode and ambiguity
means "may overlap". The specialization graph is built from overlap results.

### 4.10 Diagnostics

Every evaluation records a compact proof tree (goal, candidate, nested goals,
result). Errors are produced from the tree lazily:

* a goal whose result is `No`: E0277 at the obligation's node, with the leaf
  that failed as the note;
* a goal still `Maybe` at the end of the body: the inference errors. The guide
  does not say how ambiguity maps to E0282/E0283/E0284. We derive the rule
  from the `.stderr` files (an unresolved variable as the self type is E0282,
  a trait needing an annotation E0283, a projection E0284) and record it in
  `solve/report.rs` with the tests as its specification.
* an error type (`TyKind::Error`) unifies with anything and makes any goal that
  mentions it `Yes` with no constraints, so follow-on errors are silent where
  they arise. This replaces the 47 post-hoc filters one by one.

## 5. Interface to the existing checker

`FnCtxt` gets an `ObligationCtxt` (`typeck/obligations.rs`, stage 1). It is a
thin view over the body's four queues and keeps no state of its own. The real
API (not the single `register(cause, goal)` first drafted):

```text
register(cause, ty, tr, args, why)   // -> needed: the only queue that carries a `why`
require(cause, ty, tr, args)         // register with why = E0277
register_late(ty, tr, args)          // -> late_traits: tried only once the rest is settled
flush_late_traits()                  // late_traits -> pending_traits (called mid-fallback)
select_where_possible()              // process_pending over pending / pending_traits
select_all_or_error()                // judge_required over needed: end of body
```

The four queues are `needed` (goals with a cause node and an error kind),
`late_traits`, `pending` and `pending_traits` (goals without one). Because the
late-trait flush happens in the middle of the inference-variable fallback,
`select_all_or_error` is not one step: the body calls `select_where_possible`,
fallback, `flush_late_traits`, `select_where_possible` again, and only then
`select_all_or_error`. `flush_late_traits` therefore stays a separate method.
When the new solver replaces the queues, goals get a `Goal` and a cause
(`register(cause, goal)`), and the late/pending distinction becomes a priority
on the obligation.

* `check.rs` stops calling `select`/`unmet`/`process_pending` directly; every
  place that today pushes to `pending`, `late_traits` or `required` registers a
  goal instead. `coerce` registers `Unsize`/`CoerceUnsized` goals.
* Items (`wf.rs`) register their WF goals with the item's `ParamEnv` and run to
  completion.
* `infer.rs` keeps unification; `solve` takes snapshots through it
  (probes), and the canonicaliser reads its variable tables.
* `settle_by_only_impl` cannot simply disappear: it also reads `compared`,
  `wanted`, `methods` and the hidden types of opaques, not just the impls. What
  replaces each: the single applicable impl is the result of assembly and merge
  (the impl-selection part); `compared` (types already compared) becomes the
  search graph's cache and provisional results; `wanted` (what the expected type
  asks for) becomes the goals' inference variables, solved by the fixpoint in
  `evaluate_added_goals`; `methods` (method-call candidates that pick an impl)
  stays in method probing, which asks the solver `evaluate` per candidate;
  the opaques' hidden types move into `OpaqueStorage` (`opaque.rs`), read through
  the typing mode. Until those exist, the function stays.

## 6. The next solver and the classic solver

One engine, two **policies**. A policy is a struct of named switches, chosen per
crate from `-Znext-solver` (default classic, as the tests expect):

```text
struct SolverPolicy {
    normalize: Lazy | Eager,                 // next | classic
    alias_eq: AliasRelate | Structural,
    inductive_cycle: Overflow | Error,
    overflow: Maybe | Error,
    param_env_over_impl: Always | NonGlobalOnly,
    opaque_mode_in_body: Define | Infer,
    ...
}
```

Each old-solver quirk that a test demands is one field with a comment naming
the tests, so "implement old solver features if so directed" means adding a
switch with its tests, not a fork. The table below is the starting list; each
row comes from the guide's description of the differences or from a failing
`#current`/`#next` pair in the todo.

| Behaviour | next | classic | tests that distinguish |
|---|---|---|---|
| alias equality | `AliasRelate` goal | equate generic args, assuming rigid | `traits/next-solver/*` |
| normalization | lazy, in the search | eager, before selection | `normalize-param-env-*`, `issue-54108#next` |
| nested goals | always fixpoint | fixpoint only in fulfillment | order-dependent inference |
| overflow | `Maybe` | error | `overflow-discards-constraints` |
| cycles | fixpoint | stack, auto traits coinductive | `coinductive-cycle` tests |
| opaque types | defined anywhere in scope | fixed pass order | `opaques/*`, `#next` E0282 |
| leak check | placeholders and universes | post-hoc leak check | `higher-ranked/leak-check/*` |
| ambiguous errors | `Maybe` at end | E0282/E0283/E0284 per `.stderr` | inference tests |

## 7. Staged plan

Each stage ends with: std typeck, std borrowck, check-pass, the typeck bless,
variances, borrowck bless, and the valid-program guard. No stage merges with a
new regression.

0. **Guard for valid programs. DONE (PR #626).** A test that runs typeck over every
   `//@ check-pass` program and fails on an unexpected code, with a todo file
   (about 217 runs today). Without it the solver cannot be measured.
1. **`solve/` skeleton behind a flag. DONE (PR #626; with stage 1b, the
   `ObligationCtxt` view over the body's queues, also DONE).** Types (`Goal`, `Response`), canonicalizer,
   `EvalCtxt`, search graph with cycle heads, trait goals for `Impl` and
   `ParamEnv` candidates only; a unit test harness that parses small
   `Goal`s from text (so the solver has tests that do not go through the whole
   compiler). Old code untouched.
2. **Builtin candidates**: `Sized`-family, `Copy`/`Clone`, `Fn*`, tuples, arrays,
   auto traits (coinductive), `Unsize`/`CoerceUnsized`, `Drop`. Differential
   mode: on every `select` call of the old code, also evaluate with the new solver
   and log disagreements (a `--solver-diff` flag); run over the whole UI suite.
   **2A DONE**: `InferDelegate` over the checker (`typeck/solver_bridge.rs`,
   `CheckerInfer`), candidate assembly for `Impl`, `ParamEnv`, `AliasBound`,
   `Object` (a `dyn` type's own bounds) and a `Builtin` stub (`solve/assemble.rs`),
   preference (`solve/prefer.rs`), a recursive evaluation with a depth limit and
   fuel (`Evaluator::real`), and the differential mode (`solve/diff.rs`,
   `EPITOME_SOLVER_DIFF=FILE` / `--solver-diff FILE`, outermost `select` calls
   only; `FnCtxt::select` became a wrapper of `select_old`). Not yet (2A): the
   `Builtin` answers, projection where clauses (assumed to hold), `T: Sized`
   where clauses of impls (skipped), obligations on variables as clauses (all done in 2C, except projections).
   Correction: `Evaluator` has two lifetimes (`&'a TyCtxt<'s>`) as `TyCtxt` is invariant.
   **2C DONE (builtin candidates, `solve/builtin.rs`)**: `Sized`/`MetaSized`/`PointeeSized`
   by the shape of the type (a real builtin: the stage-2 hack that skipped `T: Sized` where
   clauses of impls is gone); auto traits structural and coinductive (`auto_stack`), with an
   explicit impl, positive or negative (`ImplLookup::negative_impls_of`), overriding them (the
   builtin answers `No` when an impl for the type exists, so a fallback builtin no longer makes
   the impl ambiguous), proven parts memoized; `Copy`/`Clone` of tuples, arrays, pattern types,
   closures (by what they hold: `InferDelegate::closure_upvars`), function items and pointers and
   `!` (a fallback again: an impl for the type that is not a blanket one wins); `Fn*`/`AsyncFn*`
   of closures, function items (also tuple-struct and variant constructors) and pointers, the
   argument tuple unified with the goal's; `Tuple`, `FnPtr`, `Destruct` and the other markers,
   `Unsize` (array to slice, to `dyn`), `Coroutine`, `Future` of an `async` block, `Iterator` of a
   `gen` block. Bounds on inference variables (the checker's `obligations`) are visible through
   `InferDelegate::var_bounds`: a goal whose self type is an unbound variable holds if a bound on it
   (or a supertrait of one) says so, else it is ambiguous; the bridge gives none while the old
   solver checks the obligations themselves (`skip_assumed`). The differential log gained `# test
   <crate> <file>` marker lines, and a `selected` counter (the old `Yes`, an impl selected with its
   clauses left pending, against the new `Maybe` with that impl picked) and an `improved` counter
   (old `Maybe`, new `Yes` for a variable with a bound: supertraits).
3. **Projections**: `NormalizesTo`, `AliasRelate`, alias bounds, GATs, RPITIT.
   Differential again.
   **3D DONE (measurement only)** (`solve/normalize.rs`): `NormalizesTo` with
   `Impl` (the impl's associated type with its fresh parameters, its `where`
   clauses as goals, else the trait's default), `ParamEnv`, `AliasBound`,
   `Object` and `Builtin` candidates (the builtin ones are stubs answering
   `Maybe(Ambiguity)`: `Fn*::Output` of closures/fn items/pointers,
   `Pointee::Metadata`, `DiscriminantKind`, coroutine and `gen` items);
   `Projection` is an `AliasRelate` of the alias and the term; `AliasRelate`
   normalizes the alias side one step with a fresh variable and relates again,
   a rigid alias is equated structurally. `InferDelegate::unify` now replaces
   each alias by a fresh variable, unifies the rest, and returns an
   `AliasRelate(alias, variable)` goal per alias (environment `NO_ENV`, filled
   in by the evaluator); `unify_raw` is the structural one. Impl `where`
   clauses that are projections are goals. The stage-2 rule (a failed
   unification with an alias leaves the candidate in doubt) is kept behind
   `Evaluator::lazy_aliases = false` (`EPITOME_SOLVER_CLASSIC=1` in the
   differential mode). Rules found: a bound of the environment (or of the
   alias) that proves the trait goal but names no associated type shadows the
   impls (the alias stays rigid); an alias with no such bound and a type
   that names a parameter is rigid too; the self type of a projection is
   normalized until rigid (`<<I as IntoIterator>::IntoIter as Iterator>::Item`
   is two steps). Correction: replacing aliases by variables, not zipping the
   two types, is needed because `zip_children` drops what is no child type
   (an array's length).
4. **Body integration**: `ObligationCtxt` in `FnCtxt`; end-of-body
   `select_all_or_error`; E0277/E0282-4 from proof trees. Remove `unmet_bound`'s
   head table, `settle_by_only_impl`, `process_pending`, `late_traits`. Flip the
   default; keep the old path one release behind `-Zclassic-solver` until the
   guards are green.
5. **Items and coherence**: WF through goals; overlap and orphan in
   `Coherence` mode; delete the duplicated logic in `wf.rs` and `coherence.rs`.
6. **Opaques and higher-ranked**: typing modes; placeholder universes and the
   leak check replace the text checks in `hr.rs`; `#next` revisions.
7. **Error type**: poison goals that mention `TyKind::Error`; delete filters from
   `quiet_ambiguity` one at a time, each removal a commit proven by the guards.
8. **Policies**: move each classic/next difference behind `SolverPolicy`;
   for each `traits/next-solver/*` todo line add the switch and its test.

Rough size: the new module is of the order 5,000-7,000 lines and removes of the
order 6,000 from `traits.rs`, `obligations.rs` and the filters, after stage 7.

### Known old-solver leniencies (differential log, stage 2C)

Where the new solver differs from `select_old` and the new one is the one to keep. Each is pinned by a
test in `solve/tests/builtin.rs`.

* **`Yes` for an impl whose `where` clause is in doubt** (`u8: Into<?N>`, `Range<?3>: Iterator`): the old
  `Yes` means "this impl is selected, its clauses pending"; the new answer is `Maybe` with the impl picked.
  The differential mode counts the pair as agreeing (`selected`).
* **`Yes` where a nested clause fails**: `&str: Error` (needs `str: Error`), `&mut [?N]: Iterator`,
  `!: TryFrom<u64>` (needs `!: From<u64>`), `dyn Tr: Sized`, `[T]: Sized`. The old solver does not look
  through a reference or a blanket impl's clause when a variable or an unsized type is inside.
* **`Maybe` for a variable with a bound on a supertrait**: `?0: FnOnce<A>` with `?0: FnMut<A>` registered;
  the old `assumed` only compares the same trait. The new one elaborates (`improved`).
* **Two bounds that fit arguments not yet known** (`#0: Tr<u8>` and `#0: Tr<u16>` for `#0: Tr<?U>`): the old
  solver says it holds and fixes nothing, the new one floats (ambiguous), as the guide does.
* **Closures of other bodies are `Clone`/`Copy`/auto** without a look at what they hold (old); the new
  solver answers `Maybe` unless `closure_upvars` knows them.
* **Auto traits through a variable** (`Vec<?0>: Send` is `Yes` in the old solver, `Maybe` in the new).
* **`Maybe` where several impls differ only by specialization** (`Vec<T>: SpecExtend<..>`,
  `TryFrom`'s blanket impl beside the specific one): the old solver picks the most specific; the new one
  has no specialization rule yet (stage 6+). Old `Maybe(Ambiguous)` where the new `Yes` is right appears
  for `usize: TryFrom<u64>` and kin (the old solver does not rule out the blanket impl's `where` clause).
* **Item-level checks** (`W: Write`, `I: Iterator` with file-level locations): the old solver is given bounds
  by its item context that the body's environment of the bridge lacks.

Open, for the projection stage: an environment clause or impl argument naming an alias the goal has normalized
(`F: FnMut<(B, <Self as Iterator>::Item)>` against `F: FnMut<(?, T)>`), and a rigid alias in a clause
(`<I as Iterator>::Item: Clone` making `bool: Clone` doubtful) are answered `Maybe` (`alias_doubt`).

## 8. Risks

* **Big bang.** Mitigated by stage 2-3 differential mode and by the valid-program
  guard; no stage changes behaviour until it agrees with the old code on the
  whole suite.
* **Performance.** The next solver canonicalizes and caches; std typeck is about
  6-10 s today. Budget: no more than 2x. Caching by canonical goal is essential.
* **Incompleteness the guide admits** (method selection, opaque inference,
  type-outlives, preferring `ParamEnv`): reproducing rustc's behaviour exactly
  means reproducing these on purpose; they become policy switches with tests.
* **Parts the guide marks TODO** (provisional cache details, canonicalization
  internals): we design these ourselves and let the tests decide; the design
  here is the minimum (section 4.5).
* **Ambiguity error codes** are not in the guide (section 4.10); inferred from
  `.stderr`.

## 9. Testing

1. `solve/` unit tests on textual goals (no compiler driver).
2. `--solver-diff`: a mode that logs every difference between old and new over a
   file list; the UI suite is the corpus.
3. The four existing guards plus the valid-program guard (stage 0):
   `check_pass_programs_typeck_clean` (about 21 s; todo
   `tests/ui_typeck_pass_todo.txt`). The typeck bless
   (`EPITOME_UI_BLESS=1 ... typeck_expected_errors_are_found`) takes about 45 s
   now; it took 16 min only because of one hung test (PR #625).
4. The `#current` and `#next` revisions pair up: each policy switch lists the
   tests it flips, and the harness reports per revision.

## 10. Code layout

New module `crates/compilers/epitome-rustc/src/solve/` (no dependency on
`typeck/`; it depends on `ty/`, `resolve/` and a small `InferDelegate` trait
that `typeck/infer.rs` implements, so the solver can be unit-tested with a fake).

Correction from stage 1: the solver cannot be unit-tested on its own without a
`TyCtxt`. `Ty` and `List` are `u32` indices into tables that live in `TyCtxt`, so
`solve` depends on `ty/`'s tables (tests build a small `TyCtxt`), and
`TyCtxt::new` became `pub(crate)` for that. The fake `InferDelegate` is still
used, for the inference side only.

```text
src/solve/
  mod.rs          ~150   public API: Goal, Response, Certainty, SolverPolicy,
                         re-exports; the only file other modules import
  goal.rs         ~250   Goal, Pred, EnvId (interned param envs), Cause
  response.rs     ~200   Response, Certainty::{Yes, Maybe(Ambiguity|Overflow)},
                         var_values, region_constraints, opaque_uses
  infer_api.rs    ~200   trait InferDelegate { fresh vars, unify, snapshot,
                         probe, universes, region obligations }
  canon.rs        ~500   canonicalize goal / response; instantiate response
  graph.rs        ~700   SearchGraph: stack, global cache, provisional results,
                         cycle heads/roots, depth and overflow
  eval.rs         ~700   EvalCtxt: evaluate_goal, compute_goal, add_goal,
                         evaluate_added_goals (fixpoint), probes, flounder
  assemble.rs     ~900   candidate assembly per goal kind (impl, param env,
                         alias bound, builtin dispatch)
  prefer.rs       ~300   candidate preference and merge (the guide's rules)
  builtin/
    sized.rs      ~250   Sized, MetaSized, PointeeSized
    copy_clone.rs ~250   Copy, Clone for builtin types
    fn_traits.rs  ~350   Fn/FnMut/FnOnce for closures, fn items, fn pointers
    auto.rs       ~400   Send, Sync, Unpin, UnwindSafe (coinductive), negative
    unsize.rs     ~500   Unsize, CoerceUnsized, upcasting
    misc.rs       ~500   Tuple, Drop, Pointee, Field, Destruct,
                         TryAsDynCompatible, transmutability hook
    transmute.rs  ~530   moved from typeck/transmute.rs (engine unchanged)
    const_traits.rs ~400 [const] bounds (from typeck/constness.rs)
  normalize.rs    ~600   NormalizesTo, AliasRelate, structural normalisation,
                         rigid/ambiguous/unnormalised states
  opaque.rs       ~400   typing modes, define/reveal, storage of hidden types
  coherence.rs    ~500   overlap (implicit/explicit negative), orphan hooks
  policy.rs       ~250   SolverPolicy and the table of classic/next switches
  proof_tree.rs   ~400   recorded proof tree and its visitor
  report.rs       ~500   Response -> diagnostics: E0277, E0282/3/4, notes,
                         error-type poisoning rules
  tests/                 unit tests on textual goals (~1,500 lines)
```

Estimated total: about 9,000 lines including the moved transmute and const-trait
code (about 930), or 7,500 new. Tests add about 1,500.

### Public API (`solve/mod.rs`)

```rust
pub struct Solver<'a, D: InferDelegate> { /* tcx, policy, graph, cache */ }

impl Solver {
    pub fn evaluate(&mut self, goal: Goal) -> Response;            // one goal
    pub fn evaluate_all(&mut self, goals: &[Goal]) -> Vec<Response>;
    pub fn structurally_normalize(&mut self, env: EnvId, ty: Ty) -> Ty;
    pub fn proof_tree(&self, id: ProofId) -> &ProofTree;           // for report.rs
}

// What the checker uses (typeck/obligations.rs becomes this thin layer):
pub struct ObligationCtxt { pending: Vec<Obligation> /* goal + cause node */ }
impl ObligationCtxt {
    pub fn register(&mut self, cause: NodeId, goal: Goal);
    pub fn select_where_possible(&mut self, cx: &mut FnCtxt) -> Vec<Progress>;
    pub fn select_all_or_error(&mut self, cx: &mut FnCtxt) -> Vec<ErrorKind>;
}
```

### What changes elsewhere

| File | Today | After |
|---|---|---|
| `typeck/traits.rs` | 3,932 | about 300: the `InferDelegate` impl and helpers for method probing |
| `typeck/obligations.rs` | 762 | about 250: `ObligationCtxt` glue, const-argument checks |
| `typeck/check.rs` | 8,592 | about 8,000: `pending`, `late_traits`, `required` and the 60 `select` call sites replaced by `register(..)` |
| `typeck/wf.rs` | 1,374 | about 700: item WF registers goals, bound checking logic removed |
| `typeck/coherence.rs` | 1,219 | about 700: overlap and orphan call `solve::coherence` |
| `typeck/hr.rs` | 1,024 | about 400: higher-ranked checks that are not goals |
| `typeck/transmute.rs`, `constness.rs` | 993 | moved into `solve/builtin/` |
| `typeck/mod.rs` | 1,633 | about 900: `quiet_ambiguity` filters deleted as the error-type rule lands |
| `typeck/infer.rs` | 465 | about 600: adds the `InferDelegate` impl, universes |

Net: the checker loses about 7,500 lines and the solver adds about 7,500, so
the crate stays about the same size, but with one entry point, one algorithm
and unit tests for the solver on its own.

## 11. Data structures

Types (`Ty`), lists (`List`) and predicates (`Pred`) are the existing interned
handles from `ty/`. New structures are small, `Copy` where possible, and keyed
by interned ids so they hash cheaply (`FastMap`/`FastSet`).

Provenance of the names in this section (table in section 12): **[G]** from the
developer guide, **[M]** from memory of rustc, **[O]** ours. Where a type has no
tag below it is in the table.

### 11.1 Goals and responses

```rust
#[derive(Copy, Clone, Eq, Hash)]
pub struct Goal { pub env: EnvId, pub pred: PredKind }   // as built (stage 1): see below

pub enum PredKind {
    Trait { self_ty: Ty, tr: DefId, args: List },           // T: Tr<args>
    Projection { alias: AliasTy, term: Term },              // <T as Tr>::A == term
    NormalizesTo { alias: AliasTy, term: Term },            // one-step, term unconstrained
    AliasRelate { a: Term, b: Term, dir: Dir },             // deferred alias equality
    WellFormed(Term),
    Outlives(Region, Region),                               // NOT in the skeleton: `ty/` has no regions
    ConstEvaluatable(ConstId),
    Subtype(Ty, Ty), Coerce(Ty, Ty),
}

pub enum Certainty { Yes, Maybe(MaybeCause) }               // MaybeCause = Ambiguity | Overflow
pub enum Response  { No, Ok(Box<Solution>) }
pub struct Solution {
    certainty: Certainty,
    var_values: CanonicalVarValues,        // what each input variable became
    external: ExternalConstraints,         // regions, opaque uses, nested goals left
}
```

`EnvId` interns a list of clauses (supertraits expanded) so that two goals with
the same environment compare equal by one integer. As built it is in the order
given with duplicates dropped, not sorted: `ty::Pred` has only `Trait` and
`Projection` and no `Ord`. `Goal` holds a `PredKind` directly: interning it as a
`PredId` is not needed yet because `PredKind` is `Copy` and small.

`ty/` has no regions, so `Outlives`, `fresh_region` and `record_region_obligation`
have nothing to attach to and were left out of the skeleton; they come with a
region representation.

### 11.2 Canonical forms

```rust
pub struct CanonicalGoal { goal: Goal, vars: CanonicalVarInfos /* kind + universe */ }
pub struct CanonicalResponse { resp: Response, vars: CanonicalVarInfos }
pub enum CanonicalVarKind { Ty(Universe), Const(Universe), Region(Universe),
                            PlaceholderTy(..), PlaceholderRegion(..) }
pub struct Universe(u32);
```

Existential variables become `Bound(index)` in a canonical value; placeholders
stay universal. All regions in an input become distinct existentials in the
highest universe. `CanonicalGoal` is the **cache key**: it hashes by structure.

### 11.3 The search graph

```rust
pub struct SearchGraph {
    stack: Vec<StackEntry>,                       // goals being evaluated
    global_cache: FastMap<CanonicalGoal, CacheEntry>,
    provisional: FastMap<CanonicalGoal, Provisional>,   // results inside a cycle
}
struct StackEntry {
    goal: CanonicalGoal, depth: u32, available_depth: u32,
    cycle_head_of: SmallSet<StackIdx>,            // heads this entry participates in
    provisional_result: Option<CanonicalResponse>,
    encountered_overflow: bool, coinductive: bool,
}
struct CacheEntry { resp: CanonicalResponse, reached_depth: u32,
                    participants: Vec<CanonicalGoal> /* cycle members */ }
```

Only cycle roots are written to `global_cache`. A root's entry is usable only if
none of its `participants` is currently on `stack`.

### 11.4 Evaluation state

```rust
pub struct EvalCtxt<'a, D> {
    delegate: &'a mut D,                 // InferDelegate: unification, snapshots, universes
    graph: &'a mut SearchGraph,
    env: EnvId, depth: u32, max_universe: Universe,
    nested: Vec<Goal>,                   // added, not yet proven
    opaques: OpaqueStorage,              // hidden types defined so far
    trace: Option<ProofBuilder>,         // on only when diagnostics are requested
}
pub struct Candidate { source: CandidateSource, result: CanonicalResponse }
pub enum CandidateSource {
    Impl(ImplId), ParamEnv(ClauseIdx, Global: bool), AliasBound(ItemBound),
    Builtin(BuiltinKind), CoherenceUnknown,
}
```

`candidates: SmallVec<[Candidate; 4]>` is built per goal; `prefer.rs` reduces it
and `merge` yields the response or `Maybe`.

### 11.5 Normalization and opaques

```rust
pub enum AliasState { Rigid, Ambiguous, Unnormalized }      // per alias occurrence
pub enum TypingMode { Coherence, Analysis { defining: DefSet }, PostAnalysis }
pub struct OpaqueStorage { defined: FastMap<OpaqueKey /*def + args*/, Ty /*hidden*/>,
                           member_constraints: Vec<MemberConstraint> }
```

### 11.6 Proof tree and diagnostics

```rust
pub struct ProofTree { nodes: Vec<Node> }                   // arena
pub struct Node { goal: CanonicalGoal, candidate: Option<CandidateSource>,
                  result: Response, children: SmallVec<[NodeIdx; 4]> }
pub struct Obligation { goal: Goal, cause: NodeId /*AST node*/, why: ErrorKind,
                        proof: Option<ProofId> }
```

`report.rs` walks the tree from a failed `Obligation` to the **deepest failing
leaf** (for the note) and maps the root result to a code.

### 11.7 Policy

```rust
pub struct SolverPolicy {
    pub normalize: Normalize,          // Lazy | Eager
    pub alias_eq: AliasEq,             // AliasRelate | Structural
    pub inductive_cycle: CycleRule,    // Overflow | Error
    pub overflow: OverflowRule,        // Maybe | Error
    pub param_env_over_impl: PrefRule, // Always | NonGlobalOnly
    pub opaque_in_body: OpaqueRule,    // Define | Infer
}
```

Plain data with no behaviour, read at the decision points in `prefer.rs`,
`graph.rs`, `normalize.rs` and `opaque.rs`.

### 11.8 The inference delegate

```rust
pub trait InferDelegate {
    fn fresh_ty(&mut self, u: Universe) -> Ty;   fn fresh_region(&mut self, u: Universe) -> Region;  // region: not built
    fn var_of(&self, t: Ty) -> Option<u32>;      // added: the variable a type is, if it is one
    fn unify(&mut self, a: Term, b: Term) -> Result<Vec<Goal>, NoSolution>;
    fn snapshot(&mut self) -> Snap;  fn rollback(&mut self, s: Snap);  fn commit(&mut self, s: Snap);
    fn resolve(&self, t: Ty) -> Ty;  fn shallow(&self, t: Ty) -> Ty;
    fn enter_universe(&mut self) -> Universe;
    fn record_region_obligation(&mut self, c: RegionConstraint);
}
```

`unify` returns `Result<Vec<Goal>, NoSolution>` (the nested goals a successful
unification leaves). `TyKind::Infer(u32)` is the only variable form, so `var_of`
is all the canonicaliser needs. The region methods (`fresh_region`,
`record_region_obligation`) are left out as above.

`typeck/infer.rs` implements it over the existing variable tables; a
`FakeInfer` in `solve/tests` implements it for unit tests.

## 12. Names checked against the guide

Read after the first draft: `/solve/proof-trees.html`, `/typing-parameter-envs.html`,
`/solve/sharing-crates-with-rust-analyzer.html`, `/traits/separate-projection-bounds.html`,
`/effects.html`. Where the design's names differ from the guide's, this section says which is which.

| Design name | Guide | Status |
|---|---|---|
| `Goal`, `PredKind`, `Candidate`, `CandidateSource`, `CanonicalResponse`, `EvalCtxt`, `SearchGraph`, `ExternalConstraints`, probe, `flounder`, `add_goal` | yes (solve/*) | from the guide |
| `ObligationCtxt` | named in typing-parameter-envs, normalization and the rust-analyzer page; API not specified | name from the guide, methods from memory |
| `TypingMode` | typing-parameter-envs: tracks the compiler phase, coherence's stronger requirements; variants not named on the page | name yes; our variants `Coherence/Analysis/PostAnalysis` are from memory and opaque-types prose |
| `ProofTree`, `ProofTreeBuilder`, visitor | proof-trees: `ProofTreeVisitor`, `ProofTreeBuilder`, `CanonicalState` | use the guide's names: rename ours `ProofTreeBuilder` + `ProofTreeVisitor` |
| `InferDelegate` | guide: `InferCtxtLike` (inference) + `SolverDelegate` (solver-dependent behaviour) | ours merges the two; keep one trait until the split is needed |
| `Interner` | guide: the central trait holding every implementation-specific type and query | we do not abstract over an interner: `TyCtxt` is concrete (see below) |
| `Goal.env`/`EnvId` | guide: `ParamEnv`, `TypingEnv` (= env + typing mode) | rename `EnvId` -> `ParamEnv` (interned) and add `TypingEnv` |
| `Pred::Trait` and `Pred::Projection` kept separate | guide: separate-projection-bounds explains why | confirmed: keep them separate |
| const-trait goals | guide: `HostEffectPredicate { trait_ref, constness: Maybe | Const }`, `const_conditions`, `explicit_implied_const_bounds` | add `PredKind::HostEffect`, not an ad hoc `[const]` rule |
| `SolverPolicy`, `AliasState`, `Solution`, `PredId`, `OpaqueStorage`, `StackEntry`, `CacheEntry` | not in the guide | ours |
| `Certainty`, `MaybeCause`, `NoSolution`, `CanonicalVarValues`, `Universe`, `Term`, `AliasTy` | yes (solve/canonicalization, invariants) | from the guide |
| `Response`, `CanonicalGoal`, `CanonicalVarInfos`, `CanonicalVarKind`, `PlaceholderTy`/`PlaceholderRegion`, `Region`, `ConstId` | canonicalization page names the concepts, not these types | from memory of rustc (`Response` is ours for the guide's `QueryResult`) |
| `EnvId`, `Provisional`, `Snap`, `Node`, `Obligation`, `ProofId`, `Dir`, `ImplId`, `ItemBound`, `BuiltinKind`, `OpaqueKey`, `MemberConstraint`, `RegionConstraint`, `Normalize`/`AliasEq`/`CycleRule`/`OverflowRule`/`PrefRule`/`OpaqueRule` | no | ours (`OpaqueKey`, `MemberConstraint` echo rustc's opaque-type storage, from memory) |
| `PredKind` variants `NormalizesTo`, `AliasRelate`, `WellFormed`, `ConstEvaluatable`, `Subtype`, `Coerce`; `Outlives` | yes for the first four (solve/*); `Subtype`/`Coerce` and `Outlives` from memory | `Outlives` not built (no regions in `ty/`) |

### What the new pages change in the design

1. **Proof trees are recorded with canonicalized state.** Data using inference
   variables or placeholders is canonicalized together with the list of all
   unconstrained variables created during the computation, so a tree can later be
   instantiated in the parent context. Our `Node` must store a `CanonicalState`
   (goal, result, variable list), not raw types. Debugging the solver itself uses
   `tracing`, not proof trees (the guide says it tried and the requirements differ).
2. **The `ParamEnv` is elaborated but, for the next-solver mode, not normalized.**
   Supertraits are elaborated explicitly and deduplicated (`util::elaborate`). The
   old solver additionally requires a fully normalized env (a bootstrapping
   problem); the next solver does not. This is a `SolverPolicy` switch
   (`normalize_param_env`), not a separate data structure.
3. **The typing mode belongs to the whole inference context; the `ParamEnv` is
   per goal.** Our `EvalCtxt` holds `typing_mode`; `Goal` holds the env.
4. **`ObligationCtxt` and `FnCtxt` already exist as separate notions in rustc**,
   the former carrying only a typing mode with per-goal envs. Our design matches.
5. **Const traits are a predicate kind** (`HostEffectPredicate`) with conditions
   proven at the call site (`enforce_context_effects`), at impl WF, at method/type
   entailment, and in MIR const checking. Our `solve/builtin/const_traits.rs`
   should implement `HostEffect` goals and the three proof routes (assumed bound,
   `const` impl plus the trait's implied const bounds, builtin const impls such as
   `Fn` for fn items and `Destruct`).
6. **Sharing the solver with another embedding** is done by making the solver
   generic over `Interner` + inherent forward traits + `InferCtxtLike` +
   `SolverDelegate`, plus derive macros for fold/visit. We do not need a second
   embedder, so we deliberately keep the solver concrete over `TyCtxt` and
   isolate only inference behind `InferDelegate` (enough for unit tests). Revisit
   if we ever want to reuse the solver from another tool.
7. **Where `search_graph` is concerned** the guide separates `Cx`/`Delegate` so the
   graph can be fuzzed independently of the solver: we do the same in `graph.rs`
   (a trait over the goal and result types) and add a fuzz test in `tests/`.

## 13. Sources

Rust compiler developer guide (rustc-dev-guide.rust-lang.org), read for this
document:

* Solve: trait-solving (overview), invariants, the-solver, candidate-preference,
  canonicalization, coinduction, caching, significant-changes, opaque-types.
* Aliases and normalization (`normalization.html`).
* Traits: resolution (old solver), goals-and-clauses, canonical-queries,
  specialization, implied-bounds, hrtb, caching, unsize.
* Type inference (`type-inference.html`) and coherence.

Pages not found or not covering what we need: `/solve/normalization.html` and
`/traits/associated-types.html` return 404 (the content is in
`/normalization.html`). The guide has no page for expression checking, `FnCtxt`,
fulfillment, `ObligationCtxt`, or the E0282/E0283/E0284 ambiguity errors
(section 4.10 says how we cover that gap). It marks the provisional cache and
part of canonicalization as TODO.

To read before stage 1 (not yet read): `/solve/proof-trees.html` (diagnostics from
proof trees, closure signature inference) and
`/solve/sharing-crates-with-rust-analyzer.html` (the abstraction points of the
next solver: `Interner`, `InferCtxtLike`/`SolverDelegate`,
`search_graph::{Cx, Delegate}`: the closest thing to an embedding design guide);
`/typing-parameter-envs.html` (typing modes); `/traits/separate-projection-bounds.html`.
