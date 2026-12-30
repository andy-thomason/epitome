# Borrowck: what is left, and where to fix it

State at `borrowck-1` (commit `ad4ae18`): **757 of 1,097** borrowck UI tests pass; **340** are listed in
`crates/compilers/epitome-rustc/tests/ui_borrowck_todo.txt`. This note groups those 340 by the compiler part they need, so
that each batch can be done in one sitting. Appendix A lists every test under its group; the groups were made
by a script from the failure shape, the expected error codes and the test source, so a few tests are in the
wrong group. Check the first one or two of a group before trusting it.

## How to work a batch

1. Pick a batch below. Read its listed tests next to the `.stderr` file that sits beside each test in
   `/home/amy/rust-lang/tests/ui` (rustc's real output: codes, lines, which span gets the error).
2. Probe one test: `RUSTUP_TOOLCHAIN=1.99.1 target/release/epitome-rustc --std --borrowck --edition 2021 <test.rs>`
   (the harness runs a test with the edition of its `//@ edition:` line, or 2015 if it has none).
3. Edit, then `cargo build --release -p epitome-rustc`.
4. Run **only** the borrowck suite: `EPITOME_RUST=/home/amy/rust-lang cargo test --release -p epitome-rustc --test ui_check_pass borrowck_expected_errors_are_found`
   (about 3 s). It prints the tests that now pass, and any that passed before and now fail. Fix the latter
   before blessing. `EPITOME_UI_FILTER='a|b'` runs a subset; use plain substrings, not `^` anchors.
5. `EPITOME_UI_BLESS=1` on the same command takes the passing tests off the list. Commit with one example
   per fix. The typeck and check-pass suites are the slow ones (about 1 and 2 minutes); run them once per
   several batches, since changes to typeck, captures or `&mut` handling can reach them.

Do not read rustc's `compiler/` source (see `CLAUDE.md`). `.stderr` files and rustc's behaviour are fair.

## Where things live (`crates/compilers/epitome-rustc/src/`)

| File | What it does | Typical edits |
|---|---|---|
| `borrowck/build.rs` | AST → CFG. `expr_into_raw_in` (dispatch by node kind), `adjust` (typeck adjustments), `match_into`, `match_pat`, `flush_binds_guarded`/`rebind` (guard bindings), `let_stmt`, `closure_into`, `call_into`, `unary_into`, `binary_into`, `build_item`/`build_closure` (bodies) | new statements, flags on statements, which place a node names (`Place.at`) |
| `borrowck/cfg.rs` | `Cfg`, `Stmt { kind, node, two_phase, moved }`, `Rvalue`, `Place`, `Proj`, `AggKind`, `LocalDecl` | a new field here means updating every constructor (grep `Stmt {`, `Cfg {`) |
| `borrowck/loans.rs` | loan sets per slot (`State`), `call_flow` (signature ties), `captures`, `accesses` → `conflict` (picks the error kind by `Kind` of access and loan), `report`, `drops`/`may_dangle`, `static_requirements`/`static_annotation`/`user_*` (`'static` and user-written regions), `promotable`, `overlap` | conflicts, region requirements, promotion, error choice |
| `borrowck/moves.rs` | init/move dataflow: `mov`, `read`, `check_use`, E0381/E0382/E0384/E0505-style moves, E0507-E0509 (`mov`) | move rules, partial moves, patterns |
| `borrowck/mutability.rs` | E0594/E0596: `can_change`, `through_shared`, closure kinds (`mutating_closures`, `asked_kinds`) | mutation rules, closure kind inference |
| `borrowck/mod.rs` | driver, `CODES` (which codes the suite counts), per-body call order, `diagnostic_at` (node → file:line:col) | wiring, positions |
| `error.rs` | `ErrorKind`: three places per kind (enum, `code()`, `Display`) | new error kinds |
| `typeck/check.rs` | coercions and adjustments (`coerce`, `receiver_adjustments`), which feed `build.rs::adjust` | when the CFG needs a reborrow typeck did not record |
| `tests/ui_check_pass.rs` | the harness; `ui_borrowck_todo.txt` is its list | |

How the loan analysis models regions (read `loans.rs` header first): there are no region variables. Each local
has *slots* (one per lifetime position in its type); each slot holds a set of loans; a loan is live where a
local holding it is used later. This is flow-sensitive and errs towards accepting. Most of what is left is
what that model cannot say: requirements of the form "this loan must outlive `'x`" and loans that stay live
without a local holding them.

Edition rules already in: before 2021 a closure captures the whole variable (`loans.rs::captures`,
`build.rs::closure_into`), kept precise where the use goes through a `&`; from 2021 it captures the parts.

## Batches, easiest first

### Batch 1: error kinds that are never produced (16 tests, then each is a few lines)

`E0510`, `E0712` and `E0713` are in `borrowck/mod.rs::CODES` but no `ErrorKind` maps to them
(`error.rs::code`), so no test expecting only these can pass. Add three kinds (enum, `code()`, `Display`).

- **E0713** (7 tests: `nll/issue-31567`, `nll/enum-drop-access`, `nll/issue-45696-scribble-on-boxed-borrow`,
  `nll/issue-52059-report-when-borrow-and-drop-conflict`, `nll/issue-53773`, `rfcs/rfc-1238-nonparametric-dropck/reject-ex1`,
  `borrowck/borrowck-fn-in-const-c`). "Borrow may still be in use when destructor runs": a loan of a place that
  is reached *through a field of a value whose type has a `Drop` impl* (`&*v.0` where `v: VecWrapper<'a>`), live at
  the point that value is dropped (scope end or move into a drop). In `loans.rs::conflict`, the `Kind::Dead` arm
  picks `ReturnsLocalData`/`DoesNotLiveLongEnough`/`TemporaryDropped`; add an earlier branch: if the loan's place
  has a `Deref` after a field of a type for which `solver.has_drop_impl(base)`, give the new kind. `borrowck-fn-in-const-c`
  currently gets E0515 for the same shape, so the branch must come before the E0515 one.
- **E0712** (2: `borrowck/borrowck-thread-local-static-borrow-outlives-fn`, `thread-local/thread-local-borrow-past-function-end`).
  A borrow of a `#[thread_local]` static that must outlive the function (it flows to a `'static` requirement or
  to the return). Statics are `LocalKind::Static` and their loans are `ignored` (`loans.rs::new`, `behind_shared`).
  Record thread-local-ness on `LocalDecl` (set where the static local is made, `build.rs` near `LocalKind::Static`;
  `crate::session::has_attribute(ast, node, "thread_local")`), do not ignore its loans, and where a loan of it
  reaches `returns` or `static_requirements` report E0712.
- **E0510** (7: `borrowck/borrowck-mutate-in-guard`, `borrowck/slice-index-bounds-check-invalidation`,
  `nll/issue-27282-mutate-before-diverging-arm-1/2/3`, `nll/match-guards-partially-borrow`, `pattern/deref-patterns/fake_borrows`).
  "Cannot assign/borrow mutably in a match guard": rustc takes a *fake* shallow borrow of the scrutinee place
  (and the places the patterns test) that is live through every guard. Do it with Batch 5's guard region:
  in `match_into`, before the arms emit a loan-like marker (`Rvalue::Ref` of a new `Mutbl`-less kind, or a
  `StmtKind::FakeBorrow(place)`), make `loans.rs::accesses` treat it as a shallow shared borrow, and report
  E0510 when a write or `&mut` of an overlapping place happens while a guard runs. Do this together with Batch 5.

### Batch 2: output the harness cannot read (11 tests; 7 done, left: match-edge-cases_2 (a closure that only reads the discriminant of a single-variant enum must not capture it), structural_identity_dependent_reborrows (reborrow elision for a written `&'a`), rfc-3627 borrowck-errors structural2021/2024 (typeck binding modes))

Entries of the form `wrong diagnostics (missing ; extra X@N)`: the expected side is empty, so the test expects
errors our harness does not count (other codes, or none) and we print one extra. For each, diff against the `.stderr`
file: if rustc prints no borrowck error at that line, the extra error is a **false positive** and must be removed
(these are the tests where we reject valid code; fix first); if it prints a different code (E0308 and the
like), the test belongs to another suite and can be left. Likely real false positives: `consts/issue-78655`
(E0597 for a `const` with an unassigned `let x; &x`: rustc gives E0381), `lifetimes/issue-90600-expected-return-static-indirect`,
`lifetimes/temporary-lifetime-extension-tuple-ctor` (temporary lifetime extension through tuple *constructors*:
extend `build.rs::extending` to `Kind::Call` of a tuple-struct/variant constructor), `suggestions/option-content-move-from-tuple-match`,
`closures/2229_closure_analysis/match/partial-move` (E0373 extras: a closure that moves a part is `by_value`).

### Batch 3 (done on `borrowck-b3`, except `issue-93078`, `coroutine-upvar-mutability` (coroutines not built), and the 4 `ref-mut-inside-shared-ref-pat` revisions (typeck rejects the experimental `&` pattern on `&mut`)): local rules in the mutability and overlap code (about 20 tests; each a few lines)

- **Union fields overlap.** `loans.rs::overlap` says two different `Field`s never overlap; for a union they always
  do. Check the type at that step (`self.cx.tcx.adts.get(&d).kind == AdtKind::Union`, as `moves.rs` line ~246 does).
  Tests: `borrowck/borrowck-union-borrow`, `borrowck-union-borrow-nested`, `union/union-borrow-move-parent-sibling`;
  also `borrowck/reassignment_immutable_fields_overlapping` (writing a second union field of a non-`mut` variable:
  E0594; `mutability.rs::never_whole` wrongly excuses it).
- **Fn closure kind from an `impl Fn` return type or a stored closure**
  (`borrowck/borrow-immutable-upvar-mutation`, `borrow-immutable-upvar-mutation-impl-trait`,
  `closures/aliasability-violation-with-closure-21600`, `nll/closure-captures`, `nll/coroutine-upvar-mutability`).
  `mutability.rs::asked_kinds` only learns a closure's required kind from generic `F: Fn()` call sites. Add: a
  closure flowing into the return place of a fn whose return type is `impl Fn…`/`Box<dyn Fn…>` (read the opaque's
  bounds from `tcx`), and a closure assigned to a local that is later passed as `F: Fn`. A body asked to be `Fn`
  then reports E0594/E0596 on captured variables already (`An.shared`).
- **`&mut self` follow-ups** (`borrowck/issue-111554`, `nll/issue-51191`, `borrowck/issue-93078`): after the
  `mut`-keyword fix, `|| bar(&mut self)` in a `&mut self` method still reports nothing at line 5 (the closure
  captures the `&mut` variable by unique borrow; check `closure_env`/`upvars` for `by_value`), and
  `(&mut self).bar()` on `&self` needs a second E0596 (data behind a `&`). `issue-93078` needs typeck: a blanket
  `impl<T> Modify for T` is not applicable to `Self: ?Sized`, so autoref picks `&mut &mut Self`.
- **`ref mut` under a shared reference** (`pattern/rfc-3627-match-ergonomics-2024/experimental/ref-mut-inside-shared-ref-pat`, 4 revisions):
  matching `&(ref mut x)` must produce a `Rvalue::Ref(Mut, place-behind-&)`; check `match_pat`'s binding-mode code
  (`flush_binds_in`, `BindingMode::Ref(m)`) records the place through the `&`, so `mutability.rs` sees the Deref.
- **Copy `&mut` reborrow** (`trivial-bounds/trivial-bounds-inconsistent-copy-reborrow`): `Rvalue::Use` of a `&mut`
  place reached through a `&` is an implicit `&mut **t`; in `mutability.rs::stmt` check `Use` of a `&mut`-typed place
  with a `Deref` of a shared reference in it.
- **Pin and `DerefMut`** (`deref/pin-deref`, `deref/pin-deref-const`, 8 expected errors): `build.rs::adjust`
  (`OverloadedDeref`) picks `deref_mut` if `solver.may_implement(.., "deref_mut")`, which is too generous for
  `Pin<&T>` and `Pin<&mut !Unpin>`. Make that check exact for `Pin<P>` (`P: DerefMut` and `P::Target: Unpin`) and
  report E0596 when `deref_mut` is needed and not implemented.

### Batch 4: moves and initialisation (35 tests)

- **Array and slice elements** (`borrowck/borrowck-move-out-from-array`, `-array-use`, `-array-match`, `-array-use-match`:
  each expects 10-20 E0382; `moves/move-out-of-array-ref`, `match/slice-move-out-error-12567`, `moves/move-out-of-slice-1`,
  `unsized-locals/unsized-exprs2`). `moves.rs` tracks `ConstIndex` and `Subslice` paths: moving `a[1]` then using `a`
  or `a[1..]` must be a partial move of the array. Check `locate()` and the `paths` tree for arrays: elements need
  their own path nodes (as fields have), `Subslice` covers a range of them. `mov()` already reports E0508 for
  `Index`/`Subslice`/behind-a-reference `ConstIndex`; `move-out-of-array-ref` fails because `s @ ..` binds a `Subslice`
  by value from `*a` and no `mov` is emitted for it (check `match_pat` for `Kind::SlicePat` bindings with `@ ..`).
- **Moves out of `Drop` types** (E0509: `borrowck/borrowck-struct-update-with-dtor`, `moves/invalid-suggestions-destructuring-assignment-drop`,
  `borrowck/borrowck-describe-field-generic-param-owned-box`): struct update syntax `..base` and destructuring
  assignment must `mov` the remaining fields (so `has_drop_impl` fires); `describe-field` expects E0507 where we give E0509
  (a move out of a `Box<T>` field of a type without a destructor).
- **Derives on packed structs** (`derives/deriving-with-repr-packed-move-errors`, `-no-clone-suggestion`,
  `delegation/self-coercion-block-errors`, `borrowck/copy-overflow`): the derive expansion must read fields by value
  as rustc's does (`{ self.0 }`), which then is E0507 behind `&self`; `copy-overflow` needs the solver to answer
  `S<T>: Copy` as an overflow/ambiguity (not "Copy"), so that `*self` is a move.
- **E0381**: `asm/x86_64/type-check-5` (asm operands read uninitialised variables), `moves/issue-72649-uninit-in-loop`
  (E0381 expected, we say E0382; probably a variable declared without a value and moved inside a loop should be
  reported as uninitialised on the first iteration: check how `moves.rs` starts a declared-but-unassigned variable),
  `impl-trait/rpit/precise-capture-155151` and the `type-alias-impl-trait` twin (opaque types that the old solver
  cannot see through: known bugs, leave), `const-generics/const-generic-default-wont-borrowck` (bodies of const
  generic defaults are not built: add them to the list of bodies in `mod.rs::cfgs`/`build_item`).
- **E0382 positions and patterns** (`borrowck/or-patterns`, `pattern/bindings-after-at/borrowck-move-and-move`,
  `pattern/move-ref-patterns/*`, `moves/nested-loop-moved-value-wrong-continue`, `hygiene/fields-move`,
  `unsafe-binders/moves`, `borrowck/borrowck-multiple-captures`, `closures/2229_closure_analysis/only-inhabited-variant*`,
  `type-alias-impl-trait/type_of_a_let`, `ergonomic-clones/closure/spawn-thread`):
  `x @ Ok(b)` moves the whole and a part (the bindings must be assigned in an order where the first move of the
  whole makes the second use of a part an error, reported at the *pattern*); `hygiene/fields-move` and
  `unsafe-binders/moves` treat a macro-made place as the whole variable instead of its field path
  (`unwrap_binder!(x).0`); the loop tests report the move at the wrong `continue`/use (order of `check_use` over
  the loop back edge: report at the first use after the move in source order, `mod.rs::order`).

### Batch 5: match guards (19 tests, with E0510 from Batch 1)

rustc type-checks a guard against *stand-ins*: bindings are shared references to the scrutinee, the scrutinee is
fake-borrowed, and a guard that moves or mutates them is an error. `match_into` builds that: `flush_binds_guarded`
assigns a constant stand-in, `rebind` gives the real value after the guard. What is missing:

1. A marker for "inside the guard". Add `in_guard: bool` to `Stmt` (set from a `self.in_guard` in `build.rs::emit`, which
   `match_into` sets around `self.cond(ge, …)`), and the same for terminators (a `guard: bool` in `BlockData`,
   set by `new_block`, since a guard may span blocks).
2. `moves.rs::mov`: a move of a *binding of this arm* inside a guard is E0507 ("cannot move out of `v` in pattern
   guard"): needs the set of the arm's binding locals (`later` from `flush_binds_guarded`; store it in a new
   `Cfg.guard_locals`). Tests: `nll/issue-27282-move-ref-mut-into-guard`, `-mutation-in-guard`, `nll/match-guards-always-borrow`,
   `rfcs/rfc-0107-…/rfc-reject-double-move-across-arms`, `-in-first-arm`.
3. `mutability.rs`: `&mut` of such a binding (or through it) inside a guard is E0596 ("immutable for the pattern guard"),
   even if declared `mut`: `nll/issue-27282-reborrow-ref-mut-in-guard`, `rfcs/rfc-2294-if-let-guard/guard-mutability-1/2`.
4. E0510 as in Batch 1.
5. E0382 at the *binding* in a later arm after a guard moved the scrutinee: give the by-value binding's read the
   pattern node (`flush_binds_in`: `p.at = Some(b.pat)` for `BindingMode::Value`; the `Ref` mode already does it),
   but only for the move that follows a guard (`borrowck/issue-31287-drop-in-guard`, `nll/issue-27282-move-match-input-into-guard`,
   `closures/2229_closure_analysis/match/if-let-guards-errors`, `rfcs/rfc-2294-if-let-guard/move-guard-if-let-chain`,
   `nll/match-cfg-fake-edges`).
6. `guard-lifetime-1` / `guard-mutability-1` get E0506 where E0505 / E0596 is expected: same cause (the guard's
   stand-in is written to), fixed by item 3.

### Batch 6: temporaries and promotion (about 25 tests)

- `loans.rs::promotable` decides which temporaries a `&` may promote to `'static`. Missing rules: a call to a
  `const fn` is **not** promoted in a function body (only `#[rustc_promotable]` ones are, already), so `&id(&String::new())`
  and `&A()` where `A` has a `const Drop` are E0716 (`consts/promoted_const_call`, `promoted_const_call2`, `promoted-const-drop`);
  arrays and aggregates of things that need drop are not promoted (`droppy`: check it covers `const impl Drop`);
  `&&(Panic, 0).1`; `static/static-reference-to-fn-2`, `inline-const/dont-eval-const-block-during-promotion#fail`,
  `pin-macro/lifetime_errors_on_promotion_misusage`.
- `consts/control-flow/interior-mutability` and `consts/qualif-union` (`&X` of a `const` holding a `Cell` must be E0716):
  needs value-based qualification of the constant's initialiser (does a `Cell` possibly get built on some path),
  since `consts/promoted-storage` (same type, value `None`, accepted) shows the type alone is wrong. A type-based rule
  was tried and reverted for that reason.
- E0716 for a temporary passed to a call whose signature ties the argument to something that outlives the statement
  (`borrowck/issue-17545`: `bar.call((&id(()),))`; `borrowck/fn-item-check-trait-ref`;
  `regions/multiple-sources-for-outlives-requirement`; `wf/wf-in-where-clause-static`; `nll/issue-57265-return-type-wf-check`;
  `borrowck/alias-liveness/*`): the callee has a `T: 'a`/`'static` bound that applies to the temporary's loan.
  Route these through `static_requirements` (see Batch 7), reporting `TemporaryDropped` when the loan is of a
  `Temp` local (`def_node` is the position).
- E0515 vs E0716 vs E0713 for returns (`borrowck/cannot-return-ref-to-temporary-format-args`,
  `cannot-return-ref-to-fn-param-in-filter-map`, `suggestions/cow-into-owned-suggestion`, `nll/issue-48697`,
  `nll/promoted-closure-pair`, `nll/issue-52534-1`, `macros/return_from_external_macro`): a reference to a local made
  inside a call argument (closure result `f(&z)` where the closure's return ties to its argument; `format_args!`
  temporaries; `Cow::into_owned` of a borrowed `Cow`) must reach `returns`. `call_flow` ties through `FnRegions` of the
  callee: closures (`Callee::Value` of a closure type) and `dyn Fn` calls need a signature (from `ClosureId`'s `SigId`).

### Batch 7: region requirements, the large block (E0597, E0521, E0373, about 75 tests)

These fail because nothing says "this loan must outlive `'x`". The pieces to add to the loan model, in order of payoff:

1. **User-written regions** (`nll/user-annotations/*` 9 tests, `nll/promoted-bounds`, `nll/relate_tys/var-appears-twice`,
   `nll/issue-69114-static-ty`, `nll/local-outlives-static-via-hrtb`, `nll/do-not-ignore-lifetime-bounds-in-copy*`,
   `impl-trait/in-bindings/*`, `rfcs/rfc-2528-…/lifetime-update`): `static_annotation`, `user_args`, `user_regions`,
   `user_adt_regions` already read `&'static T` annotations and turbofish lifetimes. Extend them to: a `'static`
   inside a path expression's type (`Foo::<'static>::CONST`, `<&'static T>::method`, `drop::<&'a i32>`), `type_ascribe!`,
   and to the `Copy`-only-for-`'static` impls (`impl Copy for Foo<'static>`: `is_copy` must answer by region too,
   a second use of `a` then requires `'static`).
2. **Closure requirement propagation** (`nll/closure-requirements/*` 8 tests, `closures/issue-113087`, `borrowck/borrowed-data-escapes-closure-148392`,
   `borrowck/anonymous-region-in-apit`, `any/*`): checking a closure body yields requirements on its captured and
   argument regions (`'a: 'static`); the parent must apply them to the loans it passed in. Today `closure_hr`
   only records which parameters are higher-ranked. Add `closure_requirements: FastMap<ClosureId, Vec<Req>>`
   computed from the closure's own CFG (a loan that reaches the closure's return/`'static` sink from an
   argument or upvar slot gives `Req { slot, static }`), then apply in `static_requirements` at the call that creates
   the closure. This also gives E0521 ("borrowed data escapes", 21 tests).
3. **`dyn Trait` and `impl Trait` default `'static`** (`any/any_static`, `any/static_method_bound`,
   `impl-header-lifetime-elision/dyn-trait`, `suggestions/impl-on-dyn-trait-with-implicit-static-bound*`,
   `traits/object/issue-44454-2`, `traits/associated_type_bound/check-trait-object-bounds-3`): `Box<dyn Trait>` means
   `+ 'static` outside references; a loan flowing into such a type (by unsizing) needs `'static`. `desc()` already
   turns `RTy` into slots; add the object bound as a requirement on the inner slots at unsizing casts
   (`Rvalue::Cast` with `Adjust::Unsize`).
4. **Drop check** (`dropck/*`, `span/dropck_*` 10 tests, `span/vec-must-not-hide-type-from-dropck`,
   `span/issue-25199`, `span/send-is-not-static-std-sync`, `collections/btreemap/btreemap_dropck`): `drops()` and
   `may_dangle` decide which slots a drop reads; cyclic structures (`Rc`/`Cell<Option<&Self>>`) and object types
   (`Box<dyn Fn + 'a>`) need the dropped type's *whole* closure of field slots, and `dyn` objects count as using
   every slot. Two bugs to look for: `dropck-union` (union fields are dropck'd as `ManuallyDrop`: nothing),
   `may_dangle` on unions.
5. **GAT / implied bounds / HRTB "bugs" tests** (`generic-associated-types/bugs/*`, `implied-bounds/*`,
   `fn/implied-bounds-unnorm-associated-type*`, `borrowck/alias-liveness/*`, `nll/check-normalized-sig-for-wf`,
   `nll/issue-52534`, `nll/issue-55511`, `type-alias-impl-trait/*`): these need the signature to be
   *normalised* before reading its regions (associated types hide lifetimes). Do last; many are known rustc
   bugs whose expected errors are the buggy behaviour.
6. **E0373** (`closures/closure-bounds-static-cant-capture-borrowed`, `async-await/*escaping*`, `coroutine/*static-move-suggestion`,
   `move-expr/capture-reference`): a closure that is required `'static` (`F: 'static` bound) and captures a
   local or reference parameter by reference: the E0373 branch in `conflict`/`e0373` only fires for returns.

### Batch 8: NLL problem case 3 and the polonius tests (36 tests)

`nll/polonius/*` and `*#nll`/`#legacy` revisions. The `#nll`/`#legacy` ones expect **errors** that polonius
(and a location-sensitive analysis like ours) does not give: when a borrow flows into the return value on one
path, rustc's NLL keeps it live on *every* path after the borrow (the region is a set of points, not a path). To
imitate: in `loans.rs`, for a loan that reaches a universal region (the return value, or a parameter's outer
slot: `returns` in `report`, `Loan.universal`), count it live at every point reachable from the borrow, not only
where a holder is live. Test one case first (`nll/polonius/nll-problem-case-3-issue-51545#nll`: E0499 at the second
`get_mut`), then the rest. The `#polonius` and `#polonius_alpha` revisions expect polonius' (more permissive)
answer; the entries listed for them (`missing E0499@…`) are errors rustc *still* reports there, so check each
on its own and do not apply the NLL rule to them (check in `ui_check_pass.rs` how a revision sets its flags; I have not confirmed that the harness turns polonius on).
`nll/polonius/polonius-smoke-test` wants E0505 where we give E0499 (the second access is a move of the same value).

### Batch 9: other borrow conflicts (about 25 tests)

- Loops that re-borrow through a call: `borrowck/mut-borrow-in-loop` (3 × E0499): the callee is `(self.func)(arg)`, a
  `Callee::Value` of fn-pointer type `fn(&'a mut T)`. `call_flow` handles `Callee::Fn`; add the fn-pointer case
  from `TyKind::FnPtr(sig)` using the same `FnRegions` tie, then a loan in `arg` flows into itself around the loop.
- Drops of values with fragments (`nll/maybe-initialized-drop-*` 3 tests, `borrowck/drop-in-loop`, `borrowck/issue-81365-9`,
  `try-block/try-block-maybe-bad-lifetime`): the drop at scope end is a *use* of the `Drop` value's slots (E0506/E0505
  on the loan); make `drops()` count a partially moved struct that still has a `Drop` field as a use of that field.
- Slice patterns (`borrowck/borrowck-slice-pattern-element-loan-slice`, `-vec-pattern-nesting`,
  `borrowck/borrowck-match-already-borrowed`): `overlap()` handles `ConstIndex`/`Subslice`; the cases missing are
  the *whole slice* vs element (a `Subslice` borrow of `[a, b, rest @ ..]` against `slice[0]`), and `Len`/`Discriminant`
  reads in patterns against a live `&mut` (E0503).
- Privately uninhabited / non-exhaustive (`match/privately-uninhabited-issue-137999`, `rfcs/rfc-2008-non-exhaustive/borrowck-non-exhaustive`,
  `closures/2229_closure_analysis/only-inhabited-variant*`): `match x {}` and matches on `#[non_exhaustive]` types read
  the discriminant even with one arm (E0503 on a mutably borrowed scrutinee): extend the never-pattern read I added in
  `match_into` to those cases (arms that test nothing).
- Spans (`borrowck/issue-25793`, `nll/closure-access-spans`, `nll/closure-borrow-spans`, `coercion/coerce-overloaded-autoderef-fail`,
  `borrowck/suggest-local-var-imm-and-mut`, `borrowck/issue-109271-pass-self-into-closure`, `nll/issue-45157`, `nll/issue-57100`, `nll/get_default#nll`,
  `type-alias-impl-trait/imply_bounds_from_bounds_param`, `borrowck/borrowck-closures-unique-imm`): errors are found
  but with the wrong code or line. Compare with the `.stderr`; the common ones are macro positions
  (`mod.rs::diagnostic_at`: a node of a macro expansion is placed at its first token's origin, while rustc uses the
  macro definition when the tokens are mixed) and E0500/E0501 versus E0499 for closures (the unique-capture heuristic
  in `loans.rs::is_unique` only covers `&mut` variables that are not `mut`).

### Batch 10: coroutines, `gen` blocks and `async` (26 tests)

`build.rs::closure_into` models closures: an aggregate whose operands are `CaptureRef`s, with loans from
`loans.rs::captures`. `TyKind::AsyncBlock`, `Coroutine` and `Gen` have no such lowering, so a borrow into one is
unseen. Steps: (1) lower async/gen/coroutine blocks as `AggKind::Closure`-like aggregates with a `ClosureId`
(same `res.captures` map), build their body CFG as `build_closure` does, with `yield`/`.await` as suspension
terminators; (2) treat the result type's slots as holding the capture loans (so a returned `async {}` holding `&x`
is E0373/E0597 and `Box::new(async { x })` is E0373); (3) a variable live across a `yield` or `.await` stays live
(`coroutine/borrowing`, `dropck`, `retain-resume-ref`, `yield-while-ref-reborrowed`: E0501); (4) `x().await` of a
`FnOnce`-like async closure consumes it (`async-closures/move-consuming-capture`, `move-from-async-fn-bound`:
E0382/E0507 via `moves.rs::calls_once`); (5) the *future* of calling an async closure holds the closure
(`async-await/async-borrowck-escaping-closure-error`: E0515, we say E0373).

### Batch 11: `Reborrow`, pin ergonomics (20 tests)

- `reborrow/*` (13): `#[derive(Reborrow)]` and `#[derive(CoerceShared)]` are not expanded, so no impl exists and
  `moves.rs` (which already consults `implements_lang(t, "reborrow")`) moves the value (E0382 extras). Add the two
  derives to the builtin derives (`expand/`, find `"Clone"` for the pattern; `Reborrow` has no methods, `CoerceShared`
  has an associated target named in `#[coerce_shared(T)]`). Then in `build.rs::call_into`, a by-value operand whose type
  implements `Reborrow` becomes `tmp = Ref(Mut, place)` typed as the ADT (loans flow by slot, so the loan lands in the
  type's lifetime slot), and a `CoerceShared` target type gets a shared borrow. `mutability.rs::stmt` must skip an
  `Rvalue::Ref(Mut)` whose destination is not a reference (a `Reborrow` does not require a `mut` variable).
- `pin-ergonomics/*`, `pin-macro/*` (7): `moves.rs` has `pin_reborrow`; `&pin mut x` of a non-`Unpin` type moves
  `x` (E0382 expected), of an `Unpin` one borrows it (E0596 on non-`mut`, E0499/E0502/E0505 on conflicts).
  Lower `&pin mut/const place` to `Ref` plus a `Pin` wrapper aggregate; `pin!(42)` twice is E0499 (the macro's
  result holds a `&mut` to its temporary).

### Batch 12: typeck failures that stop the test before borrowck (19 tests)

Not borrowck work: the test fails with a type error first (`type annotations needed` ×9: the three `alias-liveness/gat-hide-lifetime-*`,
`moves/suggest-borrow-for-generic-arg`, `moves/move-out-of-slice-1`, `borrowck/mut-borrow-conflict-in-closures-vec`;
`reference pattern on a value that is not a reference` ×3 (match ergonomics 2024 `classic2024`, `type-alias-impl-trait/*`);
`pattern of another type` (deref patterns); `iterating needs IntoIterator` (`for await`); `call of something that is not a function`
(generator capture tests); `typeof` in `E0516` (parser); mismatched types ×2). Fix in `typeck/check.rs`; each one
usually unlocks the borrowck error behind it.

## Suggested order

1 (E0510/E0712/E0713 kinds, small) → 3 (local rules) → 2 (false positives, correctness first) → 4 (moves) →
5 (guards, with E0510) → 6 (promotion) → 11 (derives) → 9 → 8 → 7 (largest, region requirements) → 10 (async/coroutines) → 12.
Batches 3, 4, 5, 6 are each one to two hours and each should clear 10-25 tests.

## Appendix A: every remaining test, by group

Group letters are those of the script; the batch that fixes each is given in brackets. `#name` is a revision.


### A. Fails before borrowck (typeck/parse) (19) [batch 12]

- `async-await/for-await-consumes-iter.rs`: before borrowck: type check: iterating needs `IntoIterator`
- `borrowck/alias-liveness/gat-hide-lifetime-for-swap.rs#edition2015`: before borrowck: type check: type annotations needed
- `borrowck/alias-liveness/gat-hide-lifetime-for-swap.rs#edition2024`: before borrowck: type check: type annotations needed
- `borrowck/alias-liveness/gat-hide-lifetime-for-swap.rs#polonius_alpha`: before borrowck: type check: type annotations needed
- `borrowck/alias-liveness/gat-hide-lifetime-in-type-arg-for-swap.rs#edition2015`: before borrowck: type check: type annotations needed
- `borrowck/alias-liveness/gat-hide-lifetime-in-type-arg-for-swap.rs#edition2024`: before borrowck: type check: type annotations needed
- `borrowck/alias-liveness/gat-hide-lifetime-in-type-arg-for-swap.rs#polonius_alpha`: before borrowck: type check: type annotations needed
- `borrowck/let_underscore_temporary.rs`: before borrowck: type check: mismatched types
- `borrowck/mut-borrow-conflict-in-closures-vec.rs`: before borrowck: type check: type annotations needed
- `error-codes/E0516.rs`: before borrowck: error: expected a type, found `typeof` (E0516.rs:2:12)
- `iterators/generator_capture_.rs`: before borrowck: type check: call of something that is not a function
- `iterators/generator_capture_fail.rs`: before borrowck: type check: call of something that is not a function
- `moves/move-out-of-slice-1.rs`: before borrowck: type check: type annotations needed
- `moves/suggest-borrow-for-generic-arg.rs`: before borrowck: type check: type annotations needed
- `pattern/deref-patterns/cant_move_out_of_pattern.rs`: before borrowck: type check: pattern of another type
- `pattern/rfc-3627-match-ergonomics-2024/experimental/borrowck-errors.rs#classic2024`: before borrowck: type check: reference pattern on a value that is not a reference
- `pin-ergonomics/pattern-matching-deref-pattern.rs#normal`: before borrowck: type check: mismatched types
- `type-alias-impl-trait/error-tainting-issue-122904.rs`: before borrowck: type check: reference pattern on a value that is not a reference
- `type-alias-impl-trait/recursive-drop-elaboration-2.rs`: before borrowck: type check: reference pattern on a value that is not a reference

### B. Harness artifact: expected output unreadable (check whether the extra error is a real false positive) (11) [batch 2]

- `borrowck/suggestions/overloaded-index-without-indexmut.rs`: wrong diagnostics (missing ; extra E0515@7)
- `borrowck/two-phase-nonrecv-autoref.rs#base`: wrong diagnostics (missing ; extra E0499@55 E0499@67)
- `closures/2229_closure_analysis/match/match-edge-cases_2.rs`: wrong diagnostics (missing ; extra E0505@23)
- `closures/2229_closure_analysis/match/partial-move.rs`: wrong diagnostics (missing ; extra E0373@59 E0373@71 E0373@83 E0373@95 E0373@106)
- `coercion/structural_identity_dependent_reborrows.rs`: wrong diagnostics (missing ; extra E0373@8)
- `consts/issue-78655.rs`: wrong diagnostics (missing ; extra E0597@3)
- `lifetimes/issue-90600-expected-return-static-indirect.rs`: wrong diagnostics (missing ; extra E0597@9)
- `lifetimes/temporary-lifetime-extension-tuple-ctor.rs`: wrong diagnostics (missing ; extra E0716@23 E0716@24 E0716@26 E0716@27 E0716@29)
- `pattern/rfc-3627-match-ergonomics-2024/experimental/borrowck-errors.rs#structural2021`: wrong diagnostics (missing ; extra E0596@43 E0596@48)
- `pattern/rfc-3627-match-ergonomics-2024/experimental/borrowck-errors.rs#structural2024`: wrong diagnostics (missing ; extra E0596@43 E0596@48)
- `suggestions/option-content-move-from-tuple-match.rs`: wrong diagnostics (missing ; extra E0716@4)

### C. `Reborrow`/`CoerceShared` (feature reborrow): derive + reborrow lowering (13) [batch 11]

- `reborrow/custom_marker_coerce_shared_move.rs`: wrong diagnostics (missing E0505@23; extra E0382@22)
- `reborrow/custom_marker_coerce_shared_move_no_conflict.rs`: wrong diagnostics (missing E0505@24; extra E0382@23)
- `reborrow/custom_marker_mut_a_b.rs`: wrong diagnostics (missing E0499@17; extra E0382@17)
- `reborrow/custom_marker_mut_field_borrow.rs`: wrong diagnostics (missing E0502@16; extra E0505@16)
- `reborrow/custom_marker_mut_self.rs`: wrong diagnostics (missing E0505@16; extra E0382@16)
- `reborrow/custom_marker_mut_self_a.rs`: wrong diagnostics (missing E0499@17 E0505@19; extra E0382@17)
- `reborrow/custom_marker_mut_self_b.rs`: wrong diagnostics (missing E0505@18; extra E0382@17)
- `reborrow/custom_marker_place_conflict.rs`: no diagnostics (missing E0502@14)
- `reborrow/custom_marker_place_conflict_deref.rs`: no diagnostics (missing E0502@23)
- `reborrow/custom_marker_place_conflict_field.rs`: no diagnostics (missing E0502@14)
- `reborrow/custom_marker_place_conflict_parallel_field.rs`: no diagnostics (missing E0502@19)
- `reborrow/custom_mut_place_conflict.rs`: no diagnostics (missing E0502@14)
- `reborrow/custom_mut_place_conflict_field.rs`: no diagnostics (missing E0499@14)

### D. Pin ergonomics / Pin DerefMut (7) [batch 3 / 11]

- `borrowck/super-let-lifetime-and-drop.rs#borrowck`: wrong diagnostics (missing E0506@246 E0716@172; extra E0597@28 E0597@103 E0597@121 E0597@141 E0597@185 E0597@2
- `deref/pin-deref-const.rs`: wrong diagnostics (missing E0596@39 E0596@52 E0596@68 E0596@76; extra E0596@51 E0596@67)
- `deref/pin-deref.rs`: wrong diagnostics (missing E0596@36 E0596@49 E0596@65 E0596@73; extra E0596@48 E0596@64)
- `pin-ergonomics/borrow-unpin.rs#pinned`: no diagnostics (missing E0382@39 E0382@43 E0382@52 E0382@56 E0382@76 E0382@80 E0382@99 E0382@103 E0382@123 E03
- `pin-ergonomics/borrow-unpin.rs#unpin`: no diagnostics (missing E0499@103 E0502@80 E0502@115 E0502@127 E0505@43 E0505@56 E0505@68 E0596@38 E0596@42)
- `pin-ergonomics/reborrow-once.rs`: no diagnostics (missing E0499@12)
- `pin-macro/lifetime_errors_on_promotion_misusage.rs`: no diagnostics (missing E0716@11 E0716@18)

### E. Polonius-only or NLL problem cases (location-sensitive loans) (36) [batch 8]

- `borrowck/alias-liveness/gat-outlives-env.rs#polonius_alpha`: no diagnostics (missing E0499@51)
- `borrowck/alias-liveness/gat-outlives-implied.rs#polonius_alpha`: no diagnostics (missing E0506@20)
- `borrowck/alias-liveness/rpit-hide-lifetime-for-swap.rs#polonius_alpha`: no diagnostics (missing E0515@46 E0597@62)
- `borrowck/alias-liveness/rpit-hide-lifetime-in-type-arg-for-swap.rs#polonius_alpha`: no diagnostics (missing E0515@35)
- `borrowck/alias-liveness/rpitit-hide-lifetime-for-swap.rs#polonius_alpha`: no diagnostics (missing E0515@33)
- `nll/issue-46589.rs#polonius`: no diagnostics (missing E0499@26)
- `nll/polonius/boring-local-liveness.rs#nll`: no diagnostics (missing E0506@22 E0506@32)
- `nll/polonius/boring-local-liveness.rs#polonius_next`: no diagnostics (missing E0506@22 E0506@32)
- `nll/polonius/filtering-lending-iterator-issue-92985.rs#nll`: no diagnostics (missing E0499@50)
- `nll/polonius/iterating-updating-cursor-issue-108704.rs#nll`: no diagnostics (missing E0499@42)
- `nll/polonius/iterating-updating-cursor-issue-108704.rs#polonius`: no diagnostics (missing E0499@42)
- `nll/polonius/iterating-updating-cursor-issue-57165.rs#nll`: no diagnostics (missing E0499@31 E0503@31)
- `nll/polonius/iterating-updating-cursor-issue-57165.rs#polonius`: no diagnostics (missing E0499@31 E0503@31)
- `nll/polonius/iterating-updating-cursor-issue-63908.rs#nll`: no diagnostics (missing E0506@44)
- `nll/polonius/iterating-updating-cursor-issue-63908.rs#polonius`: no diagnostics (missing E0506@44)
- `nll/polonius/iterating-updating-mutref.rs#nll`: no diagnostics (missing E0499@77)
- `nll/polonius/lending-iterator-sanity-checks.rs#legacy`: no diagnostics (missing E0499@19 E0499@31)
- `nll/polonius/lending-iterator-sanity-checks.rs#nll`: no diagnostics (missing E0499@19 E0499@31)
- `nll/polonius/lending-iterator-sanity-checks.rs#polonius`: no diagnostics (missing E0499@19 E0499@31)
- `nll/polonius/location-insensitive-constraints-issue-70044.rs#nll`: no diagnostics (missing E0502@23)
- `nll/polonius/nll-legacy-unnecessary-error.rs#legacy`: no diagnostics (missing E0506@20)
- `nll/polonius/nll-legacy-unnecessary-error.rs#nll`: no diagnostics (missing E0506@20)
- `nll/polonius/nll-problem-case-2-issue-92038.rs#nll`: no diagnostics (missing E0499@17)
- `nll/polonius/nll-problem-case-3-issue-112087.rs#nll`: no diagnostics (missing E0506@24)
- `nll/polonius/nll-problem-case-3-issue-123839.rs#nll`: no diagnostics (missing E0506@38)
- `nll/polonius/nll-problem-case-3-issue-124070.rs#nll`: no diagnostics (missing E0502@29)
- `nll/polonius/nll-problem-case-3-issue-124254.rs#nll`: no diagnostics (missing E0499@31 E0503@31)
- `nll/polonius/nll-problem-case-3-issue-21906.rs#nll`: no diagnostics (missing E0499@27 E0499@28 E0499@46 E0499@65 E0499@98 E0502@83 E0502@99)
- `nll/polonius/nll-problem-case-3-issue-51526.rs#nll`: no diagnostics (missing E0502@27)
- `nll/polonius/nll-problem-case-3-issue-51545.rs#nll`: no diagnostics (missing E0499@18)
- `nll/polonius/nll-problem-case-3-issue-54663.rs#nll`: no diagnostics (missing E0499@21)
- `nll/polonius/nll-problem-case-3-issue-58787.rs#nll`: no diagnostics (missing E0499@36 E0499@43 E0499@52 E0499@58 E0499@67 E0503@35 E0503@42 E0503@51 E0506@74)
- `nll/polonius/nll-problem-case-3-issue-68934.rs#nll`: no diagnostics (missing E0505@36)
- `nll/polonius/polonius-smoke-test.rs#legacy`: wrong diagnostics (missing E0505@46; extra E0499@46)
- `nll/polonius/polonius-smoke-test.rs#polonius`: wrong diagnostics (missing E0505@46; extra E0499@46)
- `regions/issue-78262.rs#polonius`: no diagnostics (missing E0521@12)

### F. Coroutines / gen blocks (no capture or yield model) (14) [batch 10]

- `async-await/async-gen-move-suggestion.rs`: no diagnostics (missing E0373@17 E0373@27)
- `async-await/drop-live-upvar-2.rs#may_not_dangle`: no diagnostics (missing E0597@31)
- `coroutine/borrowing.rs`: no diagnostics (missing E0597@9 E0597@16)
- `coroutine/dropck-resume.rs`: no diagnostics (missing E0502@26)
- `coroutine/dropck.rs`: no diagnostics (missing E0597@11 E0597@17)
- `coroutine/gen_block_move.rs`: no diagnostics (missing E0373@7)
- `coroutine/moved-twice.rs`: no diagnostics (missing E0382@21)
- `coroutine/partial-initialization-across-yield.rs`: no diagnostics (missing E0381@12 E0381@22 E0381@32)
- `coroutine/ref-escapes-but-not-over-yield.rs`: no diagnostics (missing E0521@12)
- `coroutine/resume-arg-outlives-2.rs`: no diagnostics (missing E0521@21)
- `coroutine/retain-resume-ref.rs`: no diagnostics (missing E0499@24)
- `coroutine/static-move-suggestion.rs`: no diagnostics (missing E0373@10)
- `coroutine/yield-while-ref-reborrowed.rs`: no diagnostics (missing E0501@40)
- `nll/coroutine-upvar-mutability.rs`: no diagnostics (missing E0594@10)

### G. async fn/blocks/closures (no async-block capture model; futures hold borrows) (12) [batch 10]

- `async-await/async-borrowck-escaping-block-error.rs`: no diagnostics (missing E0373@6 E0373@11)
- `async-await/async-borrowck-escaping-closure-error.rs`: wrong diagnostics (missing E0515@5; extra E0373@5)
- `async-await/async-closures/closure-shim-borrowck-error.rs`: wrong diagnostics (missing E0507@11; extra E0507@13)
- `async-await/async-closures/move-consuming-capture.rs`: no diagnostics (missing E0382@15)
- `async-await/async-closures/move-from-async-fn-bound.rs`: no diagnostics (missing E0507@9)
- `async-await/drop-live-upvar.rs`: no diagnostics (missing E0505@19)
- `async-await/feature-self-return-type.rs`: no diagnostics (missing E0597@21)
- `async-await/issue-67765-async-diagnostic.rs`: no diagnostics (missing E0515@13)
- `async-await/issues/issue-72312.rs`: no diagnostics (missing E0521@12)
- `async-await/issues/issue-78938-async-block.rs`: no diagnostics (missing E0373@8)
- `async-await/multiple-lifetimes/ret-ref.rs`: no diagnostics (missing E0506@17 E0506@28)
- `borrowck/cloning-in-async-block-121547.rs`: no diagnostics (missing E0382@5)

### H. Thread-local statics (E0712) (2) [batch 1]

- `borrowck/borrowck-thread-local-static-borrow-outlives-fn.rs`: no diagnostics (missing E0712@8)
- `thread-local/thread-local-borrow-past-function-end.rs`: no diagnostics (missing E0712@8)

### I. Match guards (stand-in bindings; moves/mutation inside a guard) (19) [batch 5]

- `borrowck/borrowck-mutate-in-guard.rs`: no diagnostics (missing E0510@10 E0510@12 E0510@23 E0510@25)
- `borrowck/issue-31287-drop-in-guard.rs`: wrong diagnostics (missing E0382@5 E0382@11; extra E0382@3 E0382@9)
- `closures/2229_closure_analysis/match/if-let-guards-errors.rs#e2018`: no diagnostics (missing E0382@27)
- `closures/2229_closure_analysis/match/if-let-guards-errors.rs#e2021`: no diagnostics (missing E0382@27)
- `dropck/eager-by-ref-binding-for-guards.rs`: wrong diagnostics (missing E0597@27; extra E0597@17)
- `nll/issue-27282-move-match-input-into-guard.rs`: no diagnostics (missing E0382@12 E0382@22)
- `nll/issue-27282-move-ref-mut-into-guard.rs`: no diagnostics (missing E0507@9 E0507@17)
- `nll/issue-27282-mutation-in-guard.rs`: no diagnostics (missing E0507@6 E0507@18)
- `nll/issue-27282-reborrow-ref-mut-in-guard.rs`: no diagnostics (missing E0596@13 E0596@23)
- `nll/match-cfg-fake-edges.rs`: no diagnostics (missing E0381@70 E0381@77 E0381@84 E0382@14 E0382@22 E0382@30 E0382@36)
- `nll/match-guards-always-borrow.rs`: no diagnostics (missing E0507@10 E0507@19)
- `nll/match-guards-partially-borrow.rs`: no diagnostics (missing E0506@223 E0506@233 E0510@98 E0510@109 E0510@121 E0510@133 E0510@170 E0510@181 E0510@1
- `rfcs/rfc-0107-bind-by-move-pattern-guards/rfc-reject-double-move-across-arms.rs`: no diagnostics (missing E0507@5 E0507@13)
- `rfcs/rfc-0107-bind-by-move-pattern-guards/rfc-reject-double-move-in-first-arm.rs`: no diagnostics (missing E0507@6 E0507@15)
- `rfcs/rfc-2294-if-let-guard/guard-lifetime-1.rs`: wrong diagnostics (missing E0505@6; extra E0506@6)
- `rfcs/rfc-2294-if-let-guard/guard-mutability-1.rs`: wrong diagnostics (missing E0596@6; extra E0506@6)
- `rfcs/rfc-2294-if-let-guard/guard-mutability-2.rs`: no diagnostics (missing E0596@6)
- `rfcs/rfc-2294-if-let-guard/move-guard-if-let-chain.rs#edition2021`: no diagnostics (missing E0382@61)
- `rfcs/rfc-2294-if-let-guard/move-guard-if-let-chain.rs#edition2024`: no diagnostics (missing E0382@61)

### J. Closure/escape regions: E0521 (borrowed data escapes), E0373 (closure may outlive) (21) [batch 7]

- `any/any_static.rs#next`: no diagnostics (missing E0521@18)
- `any/any_static.rs#old`: no diagnostics (missing E0521@18)
- `any/static_method_bound.rs`: no diagnostics (missing E0521@30)
- `borrowck/anonymous-region-in-apit.rs`: no diagnostics (missing E0521@8)
- `borrowck/borrowed-data-escapes-closure-148392.rs`: no diagnostics (missing E0521@11)
- `borrowck/ice-on-non-ref-sig-ty.rs`: no diagnostics (missing E0521@13)
- `closures/closure-bounds-static-cant-capture-borrowed.rs`: no diagnostics (missing E0373@6)
- `generic-associated-types/bugs/hrtb-implied-2.rs`: no diagnostics (missing E0521@18)
- `generic-associated-types/bugs/hrtb-implied-3.rs`: no diagnostics (missing E0521@19)
- `impl-header-lifetime-elision/dyn-trait.rs`: no diagnostics (missing E0521@24)
- `move-expr/capture-reference.rs`: wrong diagnostics (missing E0597@8; extra E0373@7)
- `nll/check-normalized-sig-for-wf.rs#current`: no diagnostics (missing E0521@19 E0521@27 E0597@11)
- `nll/check-normalized-sig-for-wf.rs#next`: no diagnostics (missing E0521@19 E0521@27 E0597@11)
- `nll/closure-requirements/propagate-approximated-shorter-to-static-comparing-against-free.rs`: no diagnostics (missing E0521@22 E0597@30)
- `nll/closure-requirements/propagate-approximated-shorter-to-static-no-bound.rs`: no diagnostics (missing E0521@34)
- `nll/closure-requirements/propagate-approximated-shorter-to-static-wrong-bound.rs`: no diagnostics (missing E0521@37)
- `nll/issue-54779-anon-static-lifetime.rs`: no diagnostics (missing E0521@32)
- `regions/issue-78262.rs#base`: no diagnostics (missing E0521@12)
- `suggestions/impl-on-dyn-trait-with-implicit-static-bound-needing-more-suggestions.rs`: no diagnostics (missing E0521@66)
- `suggestions/impl-on-dyn-trait-with-implicit-static-bound.rs`: no diagnostics (missing E0521@21 E0521@38 E0521@56 E0521@92 E0521@112)
- `traits/object/issue-44454-2.rs`: no diagnostics (missing E0521@16)

### K. Promotion and `&'static` of temporaries/consts (E0716) (12) [batch 6]

- `borrowck/alias-liveness/escaping-bounds-2.rs`: no diagnostics (missing E0716@10)
- `borrowck/alias-liveness/higher-ranked-outlives-for-capture.rs`: no diagnostics (missing E0716@13)
- `borrowck/fn-item-check-trait-ref.rs`: no diagnostics (missing E0716@13)
- `consts/promoted-const-drop.rs`: no diagnostics (missing E0716@13)
- `consts/promoted_const_call.rs`: no diagnostics (missing E0716@14 E0716@14 E0716@20 E0716@23)
- `consts/promoted_const_call2.rs`: no diagnostics (missing E0716@4 E0716@4 E0716@10)
- `impl-trait/precise-capturing/migration-note.rs`: no diagnostics (missing E0499@67 E0502@19 E0503@145 E0505@49 E0505@97 E0505@200 E0506@117 E0506@133 E0597@29 E
- `inline-const/dont-eval-const-block-during-promotion.rs#fail`: no diagnostics (missing E0716@48 E0716@50 E0716@52)
- `nll/issue-57265-return-type-wf-check.rs`: no diagnostics (missing E0716@20)
- `static/static-reference-to-fn-2.rs`: no diagnostics (missing E0716@18 E0716@24 E0716@30)
- `wf/wf-in-where-clause-static.rs#current`: no diagnostics (missing E0716@18)
- `wf/wf-in-where-clause-static.rs#next`: no diagnostics (missing E0716@18)

### L. E0597: region constraints (annotations, outlives, trait-object/impl bounds, dropck) (55) [batch 7]

- `borrowck/alias-liveness/rpit-hide-lifetime-for-swap.rs#edition2024`: no diagnostics (missing E0515@46 E0597@62)
- `borrowck/assign-op-invariance-lifetime.rs`: no diagnostics (missing E0597@35)
- `borrowck/buffer-reuse-pattern-issue-147694.rs`: no diagnostics (missing E0597@11 E0597@32 E0597@49)
- `borrowck/const-fn-ptr-borrow-annotation.rs`: no diagnostics (missing E0597@11)
- `borrowck/span-semicolon-issue-139049.rs`: no diagnostics (missing E0597@11)
- `closures/2229_closure_analysis/diagnostics/borrowck/borrowck-4.rs`: wrong diagnostics (missing E0597@12; extra E0597@11)
- `closures/issue-113087.rs`: no diagnostics (missing E0597@7)
- `dropck/dropck-union.rs`: no diagnostics (missing E0597@37)
- `dropck/dropck_trait_cycle_checked.rs`: no diagnostics (missing E0597@111 E0597@112 E0597@113 E0597@114 E0597@115 E0597@116)
- `explicit-tail-calls/ctfe-arg-bad-borrow.rs`: no diagnostics (missing E0597@8)
- `generic-associated-types/issue-74684-1.rs`: no diagnostics (missing E0597@13)
- `impl-trait/feature-self-return-type.rs`: no diagnostics (missing E0597@22)
- `impl-trait/in-bindings/lifetime-failure.rs`: no diagnostics (missing E0597@10)
- `impl-trait/in-bindings/nesting-lifetime-failure.rs`: no diagnostics (missing E0597@8)
- `implied-bounds/assoc-ty-wf-used-to-get-assoc-ty.rs`: no diagnostics (missing E0597@24)
- `implied-bounds/implied-bounds-on-trait-hierarchy-1.rs`: no diagnostics (missing E0597@34)
- `inline-const/const-expr-lifetime-err.rs`: no diagnostics (missing E0597@20)
- `nll/capture-ref-in-struct.rs`: no diagnostics (missing E0597@18)
- `nll/closure-requirements/escape-argument.rs`: no diagnostics (missing E0597@27)
- `nll/closure-requirements/escape-upvar-nested.rs`: no diagnostics (missing E0597@21)
- `nll/closure-requirements/escape-upvar-ref.rs`: no diagnostics (missing E0597@23)
- `nll/closure-requirements/propagate-multiple-requirements.rs`: no diagnostics (missing E0597@15)
- `nll/do-not-ignore-lifetime-bounds-in-copy-proj.rs`: no diagnostics (missing E0597@9)
- `nll/do-not-ignore-lifetime-bounds-in-copy.rs`: no diagnostics (missing E0597@8)
- `nll/dont-print-desugared.rs`: no diagnostics (missing E0597@17)
- `nll/issue-52534.rs`: no diagnostics (missing E0597@9 E0597@15)
- `nll/issue-55511.rs`: no diagnostics (missing E0597@12)
- `nll/issue-69114-static-ty.rs`: no diagnostics (missing E0597@7)
- `nll/local-outlives-static-via-hrtb.rs`: no diagnostics (missing E0597@24 E0597@25)
- `nll/promoted-bounds.rs`: no diagnostics (missing E0597@19)
- `nll/relate_tys/var-appears-twice.rs`: no diagnostics (missing E0597@20)
- `nll/user-annotations/adt-nullary-enums.rs`: no diagnostics (missing E0597@33 E0597@41 E0597@54)
- `nll/user-annotations/adt-tuple-struct-calls.rs`: no diagnostics (missing E0597@27 E0597@33 E0597@45 E0597@53)
- `nll/user-annotations/constant-in-expr-inherent-2.rs`: no diagnostics (missing E0597@23 E0597@24 E0597@25 E0597@26)
- `nll/user-annotations/method-ufcs-1.rs`: no diagnostics (missing E0597@30 E0597@37 E0597@51)
- `nll/user-annotations/method-ufcs-2.rs`: no diagnostics (missing E0597@30 E0597@37 E0597@51)
- `nll/user-annotations/normalization.rs`: no diagnostics (missing E0597@10 E0597@13)
- `nll/user-annotations/promoted-annotation.rs`: no diagnostics (missing E0597@6)
- `nll/user-annotations/type_ascription_static_lifetime.rs`: no diagnostics (missing E0597@6)
- `regions/regions-free-region-ordering-caller1.rs`: no diagnostics (missing E0597@9)
- `regions/regions-nested-fns-2.rs`: no diagnostics (missing E0597@7)
- `rfcs/rfc-2528-type-changing-struct-update/lifetime-update.rs`: no diagnostics (missing E0597@19)
- `span/dropck-object-cycle.rs`: no diagnostics (missing E0597@27)
- `span/dropck_arr_cycle_checked.rs`: no diagnostics (missing E0597@99)
- `span/dropck_direct_cycle_with_drop.rs`: no diagnostics (missing E0597@38)
- `span/dropck_misc_variants.rs`: no diagnostics (missing E0597@24 E0597@32)
- `span/dropck_vec_cycle_checked.rs`: no diagnostics (missing E0597@104)
- `span/issue-25199.rs`: no diagnostics (missing E0597@71)
- `span/send-is-not-static-std-sync.rs`: no diagnostics (missing E0505@13 E0505@27 E0597@16 E0597@30)
- `span/vec-must-not-hide-type-from-dropck.rs`: no diagnostics (missing E0597@119)
- `span/wf-method-late-bound-regions.rs`: no diagnostics (missing E0597@20)
- `traits/associated_type_bound/check-trait-object-bounds-3.rs`: no diagnostics (missing E0597@15)
- `try-block/try-block-bad-lifetime.rs`: no diagnostics (missing E0382@31 E0506@32 E0597@15)
- `unboxed-closures/unboxed-closures-failed-recursive-fn-1.rs`: no diagnostics (missing E0506@20 E0506@33 E0597@15 E0597@28)
- `wf/wf-misc-methods-issue-28609.rs`: wrong diagnostics (missing E0515@22 E0515@36 E0515@43 E0515@53 E0515@58 E0515@63; extra E0597@35 E0597@36 E059

### M. E0716/E0515/E0713: temporaries and returned references (region flow into calls/returns) (25) [batch 6]

- `associated-inherent-types/late-bound-regions.rs`: no diagnostics (missing E0515@20)
- `borrowck/alias-liveness/rpit-hide-lifetime-in-type-arg-for-swap.rs#edition2015`: no diagnostics (missing E0515@35)
- `borrowck/alias-liveness/rpit-hide-lifetime-in-type-arg-for-swap.rs#edition2024`: no diagnostics (missing E0515@35)
- `borrowck/alias-liveness/rpitit-hide-lifetime-for-swap.rs#edition2015`: no diagnostics (missing E0515@33)
- `borrowck/alias-liveness/rpitit-hide-lifetime-for-swap.rs#edition2024`: no diagnostics (missing E0515@33)
- `borrowck/borrowck-fn-in-const-c.rs`: wrong diagnostics (missing E0713@17; extra E0515@17)
- `borrowck/cannot-return-ref-to-fn-param-in-filter-map.rs`: no diagnostics (missing E0515@6)
- `borrowck/cannot-return-ref-to-temporary-format-args.rs`: no diagnostics (missing E0515@16)
- `borrowck/issue-17545.rs`: no diagnostics (missing E0716@7)
- `borrowck/issue-36082.rs`: wrong diagnostics (missing E0716@9; extra E0507@9)
- `borrowck/promote-ref-mut-in-let-issue-46557.rs`: wrong diagnostics (missing E0515@15 E0515@21; extra E0515@16 E0515@22)
- `borrowck/return-local-binding-from-desugaring.rs`: wrong diagnostics (missing E0515@30; extra E0716@26)
- `generic-associated-types/bugs/hrtb-implied-1.rs`: no diagnostics (missing E0716@31)
- `macros/return_from_external_macro.rs`: no diagnostics (missing E0515@7 E0716@10)
- `nll/enum-drop-access.rs`: no diagnostics (missing E0713@13 E0713@22)
- `nll/issue-31567.rs`: no diagnostics (missing E0713@10)
- `nll/issue-45696-scribble-on-boxed-borrow.rs`: no diagnostics (missing E0713@34 E0713@39 E0713@44)
- `nll/issue-48697.rs`: no diagnostics (missing E0515@7)
- `nll/issue-52059-report-when-borrow-and-drop-conflict.rs`: no diagnostics (missing E0713@11 E0713@16 E0713@21)
- `nll/issue-52534-1.rs`: no diagnostics (missing E0515@19)
- `nll/issue-53773.rs`: no diagnostics (missing E0713@41)
- `nll/promoted-closure-pair.rs`: no diagnostics (missing E0515@7)
- `regions/multiple-sources-for-outlives-requirement.rs`: no diagnostics (missing E0716@5)
- `rfcs/rfc-1238-nonparametric-dropck/reject-ex1.rs`: no diagnostics (missing E0713@32)
- `suggestions/cow-into-owned-suggestion.rs`: no diagnostics (missing E0515@6 E0515@13 E0515@20)

### N. Moves out of slices/arrays/Drop types/references (E0507-E0509) (15) [batch 4]

- `borrowck/borrowck-closures-slice-patterns.rs`: wrong diagnostics (missing E0382@52 E0502@8 E0502@17; extra E0382@8 E0382@17 E0508@50)
- `borrowck/borrowck-describe-field-generic-param-owned-box.rs`: wrong diagnostics (missing E0507@52; extra E0509@52)
- `borrowck/borrowck-in-static.rs`: no diagnostics (missing E0507@5)
- `borrowck/borrowck-struct-update-with-dtor.rs`: no diagnostics (missing E0509@24 E0509@29 E0509@52 E0509@58)
- `borrowck/copy-overflow.rs`: no diagnostics (missing E0507@12)
- `delegation/self-coercion-block-errors.rs`: no diagnostics (missing E0507@19 E0507@19 E0507@24 E0507@24)
- `derives/deriving-with-repr-packed-move-errors.rs`: no diagnostics (missing E0507@13 E0507@13 E0507@13 E0507@13 E0507@13 E0507@13 E0507@13)
- `derives/deriving-with-repr-packed-no-clone-suggestion.rs`: no diagnostics (missing E0507@5 E0507@5)
- `match/slice-move-out-error-12567.rs`: no diagnostics (missing E0508@4)
- `moves/invalid-suggestions-destructuring-assignment-drop.rs`: no diagnostics (missing E0509@12)
- `moves/move-out-of-array-ref.rs`: no diagnostics (missing E0508@13 E0508@23)
- `moves/moves-based-on-type-block-bad.rs`: no diagnostics (missing E0507@24)
- `pattern/move-ref-patterns/move-ref-patterns-closure-captures-inside.rs`: wrong diagnostics (missing E0382@76 E0382@77 E0382@78 E0382@79 E0382@80 E0382@81 E0382@82 E0382@83 E0382@84 E0
- `span/borrowck-call-is-borrow-issue-12224.rs`: no diagnostics (missing E0505@55 E0507@57)
- `unsized-locals/unsized-exprs2.rs`: no diagnostics (missing E0508@19)

### O. E0381 (uninitialised) (5) [batch 4]

- `asm/x86_64/type-check-5.rs`: no diagnostics (missing E0381@10 E0381@13 E0596@19)
- `const-generics/const-generic-default-wont-borrowck.rs`: no diagnostics (missing E0381@3)
- `impl-trait/rpit/precise-capture-155151.rs#current`: no diagnostics (missing E0381@19)
- `moves/issue-72649-uninit-in-loop.rs`: wrong diagnostics (missing E0381@83; extra E0382@83)
- `type-alias-impl-trait/precise-capture-155151.rs#current`: no diagnostics (missing E0381@20)

### P. E0382 (use after move): positions, partial moves, patterns (15) [batch 4]

- `borrowck/borrowck-move-out-from-array-match.rs`: no diagnostics (missing E0382@13 E0382@23 E0382@33 E0382@45 E0382@56 E0382@67 E0382@78 E0382@89 E0382@99 E0382
- `borrowck/borrowck-move-out-from-array-use-match.rs`: no diagnostics (missing E0382@13 E0382@23 E0382@33 E0382@45 E0382@56 E0382@67 E0382@78 E0382@89 E0382@99 E0382
- `borrowck/borrowck-move-out-from-array-use.rs`: no diagnostics (missing E0382@10 E0382@16 E0382@22 E0382@30 E0382@36 E0382@42 E0382@48 E0382@54 E0382@60 E0382
- `borrowck/borrowck-move-out-from-array.rs`: no diagnostics (missing E0382@10 E0382@16 E0382@22 E0382@30 E0382@36 E0382@42 E0382@48 E0382@54 E0382@60 E0382
- `borrowck/borrowck-multiple-captures.rs`: wrong diagnostics (missing E0382@27 E0505@12; extra E0382@49)
- `borrowck/or-patterns.rs`: no diagnostics (missing E0382@10 E0382@40 E0502@20 E0502@31 E0502@48 E0502@57)
- `closures/2229_closure_analysis/only-inhabited-variant-stable.rs`: wrong diagnostics (missing E0499@14; extra E0382@14)
- `ergonomic-clones/closure/spawn-thread.rs#edition2018`: no diagnostics (missing E0382@15)
- `hygiene/fields-move.rs`: no diagnostics (missing E0382@18 E0382@29)
- `move-expr/use-after-move.rs`: wrong diagnostics (missing E0382@6; extra E0382@9)
- `moves/nested-loop-moved-value-wrong-continue.rs`: wrong diagnostics (missing E0382@19 E0382@46; extra E0382@6 E0382@37)
- `pattern/bindings-after-at/borrowck-move-and-move.rs`: wrong diagnostics (missing E0382@18 E0382@18 E0382@25 E0382@29; extra E0382@17)
- `pattern/move-ref-patterns/borrowck-move-ref-pattern.rs`: no diagnostics (missing E0382@30 E0505@14)
- `type-alias-impl-trait/type_of_a_let.rs#current`: no diagnostics (missing E0382@23 E0382@24)
- `unsafe-binders/moves.rs`: wrong diagnostics (missing E0382@35; extra E0382@33)

### Q. Mutability E0594/E0596 (13) [batch 3]

- `borrowck/borrow-immutable-upvar-mutation-impl-trait.rs`: no diagnostics (missing E0594@11)
- `borrowck/borrow-immutable-upvar-mutation.rs`: no diagnostics (missing E0594@53)
- `borrowck/issue-111554.rs`: no diagnostics (missing E0596@5 E0596@10)
- `borrowck/issue-93078.rs`: no diagnostics (missing E0596@11)
- `borrowck/reassignment_immutable_fields_overlapping.rs`: no diagnostics (missing E0594@13)
- `closures/aliasability-violation-with-closure-21600.rs`: no diagnostics (missing E0596@15)
- `nll/closure-captures.rs`: no diagnostics (missing E0596@28 E0596@32 E0596@39 E0596@43 E0596@49 E0596@52)
- `nll/issue-51191.rs`: no diagnostics (missing E0596@23)
- `pattern/rfc-3627-match-ergonomics-2024/experimental/ref-mut-inside-shared-ref-pat.rs#classic2021`: no diagnostics (missing E0596@16 E0596@22 E0596@31 E0596@36 E0596@36 E0596@43)
- `pattern/rfc-3627-match-ergonomics-2024/experimental/ref-mut-inside-shared-ref-pat.rs#classic2024`: no diagnostics (missing E0596@16 E0596@22 E0596@31 E0596@36 E0596@36 E0596@43)
- `pattern/rfc-3627-match-ergonomics-2024/experimental/ref-mut-inside-shared-ref-pat.rs#structural2021`: no diagnostics (missing E0596@16 E0596@22 E0596@31 E0596@36 E0596@36)
- `pattern/rfc-3627-match-ergonomics-2024/experimental/ref-mut-inside-shared-ref-pat.rs#structural2024`: no diagnostics (missing E0596@16 E0596@22 E0596@31 E0596@36 E0596@36)
- `trivial-bounds/trivial-bounds-inconsistent-copy-reborrow.rs`: no diagnostics (missing E0596@6 E0596@10)

### R. Borrow conflicts E0499/E0502/E0503/E0505/E0506 (loan flow, two-phase, drop, spans) (40) [batch 9]

- `asm/type-check-4.rs`: no diagnostics (missing E0503@21 E0506@13)
- `associated-types/associated-types-outlives.rs`: no diagnostics (missing E0505@22)
- `borrowck/alias-liveness/gat-outlives-env.rs#edition2015`: no diagnostics (missing E0499@51)
- `borrowck/alias-liveness/gat-outlives-env.rs#edition2024`: no diagnostics (missing E0499@51)
- `borrowck/alias-liveness/gat-outlives-implied.rs#edition2024`: no diagnostics (missing E0506@20)
- `borrowck/borrowck-closures-unique-imm.rs`: no diagnostics (missing E0502@12)
- `borrowck/borrowck-match-already-borrowed.rs`: wrong diagnostics (missing E0503@12 E0503@22 E0503@23; extra E0503@21)
- `borrowck/borrowck-slice-pattern-element-loan-slice.rs`: no diagnostics (missing E0502@22 E0502@25 E0502@28 E0502@33 E0502@36 E0502@39)
- `borrowck/borrowck-union-borrow-nested.rs`: no diagnostics (missing E0503@24)
- `borrowck/borrowck-union-borrow.rs`: no diagnostics (missing E0499@87 E0502@44 E0502@76 E0503@81 E0506@49 E0506@92)
- `borrowck/borrowck-vec-pattern-nesting.rs`: no diagnostics (missing E0506@9)
- `borrowck/drop-in-loop.rs`: no diagnostics (missing E0506@18)
- `borrowck/issue-109271-pass-self-into-closure.rs`: wrong diagnostics (missing E0499@25 E0499@25; extra E0505@25)
- `borrowck/issue-25793.rs`: wrong diagnostics (missing E0503@4; extra E0503@20)
- `borrowck/issue-81365-9.rs`: no diagnostics (missing E0506@21)
- `borrowck/mut-borrow-in-loop.rs`: no diagnostics (missing E0499@10 E0499@16 E0499@23)
- `borrowck/suggest-local-var-imm-and-mut.rs`: no diagnostics (missing E0502@24)
- `closures/2229_closure_analysis/only-inhabited-variant.rs#exhaustive_patterns`: no diagnostics (missing E0499@15)
- `closures/2229_closure_analysis/only-inhabited-variant.rs#normal`: no diagnostics (missing E0499@15)
- `coercion/coerce-overloaded-autoderef-fail.rs`: wrong diagnostics (missing E0502@28 E0506@17; extra E0499@23 E0499@28)
- `collections/btreemap/btreemap_dropck.rs`: no diagnostics (missing E0505@15)
- `fn/implied-bounds-unnorm-associated-type-4.rs`: no diagnostics (missing E0505@21)
- `fn/implied-bounds-unnorm-associated-type.rs`: no diagnostics (missing E0505@20)
- `higher-ranked/trait-bounds/hrtb-identity-fn-borrows.rs`: no diagnostics (missing E0506@14)
- `impl-trait/precise-capturing/foreign-2021.rs`: no diagnostics (missing E0502@10)
- `match/privately-uninhabited-issue-137999.rs`: no diagnostics (missing E0503@25 E0503@36)
- `nll/closure-access-spans.rs`: wrong diagnostics (missing E0500@18; extra E0499@18)
- `nll/closure-borrow-spans.rs`: wrong diagnostics (missing E0501@78; extra E0499@78)
- `nll/get_default.rs#nll`: no diagnostics (missing E0502@25 E0502@41)
- `nll/issue-45157.rs`: no diagnostics (missing E0502@27)
- `nll/issue-46589.rs#nll`: no diagnostics (missing E0499@26)
- `nll/issue-57100.rs`: no diagnostics (missing E0502@42 E0502@60)
- `nll/maybe-initialized-drop-implicit-fragment-drop.rs`: no diagnostics (missing E0506@17)
- `nll/maybe-initialized-drop-with-fragment.rs`: no diagnostics (missing E0506@19)
- `nll/maybe-initialized-drop-with-uninitialized-fragments.rs`: no diagnostics (missing E0506@20)
- `pattern/deref-patterns/fake_borrows.rs`: no diagnostics (missing E0502@8 E0502@15 E0510@25 E0510@32)
- `rfcs/rfc-2008-non-exhaustive/borrowck-non-exhaustive.rs`: no diagnostics (missing E0503@17 E0503@25)
- `try-block/try-block-maybe-bad-lifetime.rs`: no diagnostics (missing E0506@17)
- `type-alias-impl-trait/imply_bounds_from_bounds_param.rs#edition2024`: no diagnostics (missing E0499@36 E0502@38 E0502@40 E0502@42)
- `union/union-borrow-move-parent-sibling.rs`: no diagnostics (missing E0502@54 E0502@68 E0502@82)

### Z. Other (4) [batch 1]

- `borrowck/slice-index-bounds-check-invalidation.rs`: no diagnostics (missing E0510@36 E0510@50 E0510@64 E0510@71)
- `nll/issue-27282-mutate-before-diverging-arm-1.rs`: no diagnostics (missing E0510@22)
- `nll/issue-27282-mutate-before-diverging-arm-2.rs`: no diagnostics (missing E0510@27)
- `nll/issue-27282-mutate-before-diverging-arm-3.rs`: no diagnostics (missing E0510@21)

- `consts/control-flow/interior-mutability.rs`: no diagnostics (missing E0716@40 E0716@41 E0716@42) [batch 6, see above]
- `consts/qualif-union.rs`: no diagnostics (missing E0716@28 E0716@29 E0716@30 E0716@31 E0716@32) [batch 6, see above]

## Batch 4 status (branch `borrowck-b4`)

Done: array element/subslice move paths (`moves.rs` `ELEM`, `sub_paths`), struct-update E0509 (one error per field),
E0507 before E0509 behind a reference, tuple-struct destructuring assignment, or-pattern alternatives all considered,
`x @ p` whole binding reported at the binding, derives on `repr(packed)` read fields by value, E0381 preferred over E0382
when both hold, E0382 deduplicated per moved path (not per variable).
Left: `slice-move-out-error-12567`, `unsized-exprs2`, `copy-overflow`, `self-coercion-block-errors`, `borrowck-in-static`,
`moves-based-on-type-block-bad`, `borrowck-call-is-borrow-issue-12224` (each needs its own work), E0382 tests that need the
move *site* tracked (rustc reports one error per set of moves: `hygiene/fields-move`, `nested-loop-moved-value-wrong-continue`,
`borrowck-move-ref-pattern`, `unsafe-binders/moves`, `move-expr/use-after-move`), `const-generic-default-wont-borrowck`
(typeck does not list the default's body), asm/TAIT/closure-capture tests.
