# A region solver for the borrow checker (design)

Status: design only, no behaviour change. Code today: `crates/compilers/epitome-rustc/src/borrowck/`
(`loans.rs` 4100 lines, `build.rs`, `cfg.rs`, `mod.rs`) and
`crates/compilers/epitome-rustc/src/regions/sig.rs` (`Region`, `RTy`, `FnRegions`, `fn_regions`).
Related: `docs/borrowck-closure-requirements.md` (PR #438).

## 0. Why

The checker is loan-based. `State::held: BTreeMap<local, Vec<Set>>` says which
loans each slot of each local may hold; a loan is live where a slot holding it is
used later. Everything about regions that is not "a loan flows into a slot" is a
separate ad hoc form: batch 7b signature requirements, `static_requirements`,
`flag_static`, `closure_hr`/`hr_tys`, `impl_static`/`bound_static` (batch I),
`user_annotations` (batch B), `Loan::region` plus `Req` summaries (#438), sticky
scopes (`compute_sticky`). Each handles one syntactic shape of "`'a: 'b` must hold"
and none can chain: `Later` in the closure doc lists what they cannot do
(free/free requirements, upvar regions, nested closures, region constants in
slots). A solver replaces the shapes with one fact kind.

Today's baseline (main, this worktree): `ui_borrowck_todo.txt` has 208 entries
(the task said 212; the file moved). By missing code: E0597 46, E0716 17,
E0521 13, E0515 20, E0499 21, E0505 14, E0506 15, E0382 15 (moves, not regions),
E0502 9, E0503 9, E0507 7, E0373 5. 26 mention polonius, 31 have *extra*
diagnostics (false positives, the worst kind), 16 fail before borrowck (typeck,
out of scope). `borrowck_accepts_the_standard_library` (core+alloc+std): 6.5 s
test time (about 50 s wall including a release build, 3m49 user CPU). Budget: the
solver, shadow mode included, adds at most 25% (8 s) to that test; no single body
may cost more than 50 ms extra.

## 1. The model

### 1.1 Region variables

One region variable (`RegionVid`, a `u32`) per region position of each local's
type. We already have the positions: a slot of `held` is exactly "a region
position of local `l`'s type" (`desc` slots), and `RTy` is the type with a
`Region` at each position. A local of type `&'a mut Vec<&'b T>` has vids
`['a, 'b]`, in the order `RTy::regions` enumerates. Vids come from:

- **universal (free) regions**: the fn's own `Region::Param(n)`, `Elided(n)`,
  `ImplAnon(n)`, `Static`, plus `'env` (the body itself, below). Numbered first
  (`0` is `'static`), never solved, only compared.
- **existential regions**: each position of each local and temp, each fresh
  instantiation of a callee signature at a call, each borrow expression, each
  closure capture.
- **placeholder (higher-ranked) regions**: `Region::Bound(n)` met while checking
  a body that is *under* a `for<'x>` (a closure body whose declared parameter
  type has bound regions, a fn pointer or HRTB callee used contravariantly).
  Treated like a universal region that is related only to `'static` (it outlives
  nothing but itself, and `'static: 'x`). At a call site that *instantiates* a
  `for<'x>` callee, `Bound` becomes a fresh existential.

### 1.2 Constraints

All are `a: b` edges, with an optional location:

| kind | meaning | source |
|---|---|---|
| `Outlives(a, b)` | `a: b` for all points | subtyping `&'a T <: &'b T` (covariant), reversed for contravariant, both for invariant (`&mut`, `Cell`): we already have `Variances` (`var`) |
| `OutlivesAt(a, b, p)` | `a: b` from point `p` (location-sensitive) | assignment at `p`; used only by the polonius mode |
| `TyOutlives(T, 'a)` | every region in `T` outlives `'a` | `T: 'a` bounds, `'static` bounds, `dyn Trait + 'a` object bounds, `Box<dyn Trait>` default `'static` |
| `Live(r, p)` | point `p` is in `r` | liveness, 1.4 |
| `Loan(r, L)` | loan `L` is in scope wherever `r` is | a borrow `&'r place` creates it |
| `Eq(a, b)` | both ways | invariance, annotations `let x: &'a T`, user type args |

Universal-region relations (the **free-region graph**) are seeded from the
signature: `'a: 'b` where-clauses (`FnRegions` bounds), `T: 'a`, `'static`, and
*implied bounds*: for every argument and return type, `&'a T` implies `T: 'a`,
`&'a &'b U` implies `'b: 'a`, and the same through ADT fields with outlives
bounds (`struct S<'a, T: 'a>`) and through projection-normalised types
(`check-normalized-sig-for-wf`, `implied-bounds-unnorm-associated-type*`). The
graph is closed transitively once per fn (`Universal::outlives(a, b)`); for
closures it also includes the creator's closure-requirement relations (1.5).
`'env` is not a vid; the body's own locals are not regions, StorageDead is a
point where loans of that local end (`Kill`).

### 1.3 Solving

NLL view: each existential vid's value is a **set of points** (plus the set of
universal regions it must outlive, the "end(`'u`)" elements). Propagate to a
fixpoint: for `Outlives(a, b)`, `value(b) ⊆ value(a)`. Implementation: build the
`Outlives` graph, condense to SCCs (all members of an SCC are equal), then one
pass in reverse topological order unions each component's value into its
predecessors. Seeds: `Live` facts and `end(u)` elements for universals.

After solving:
- **Universal check** (E0521, "lifetime may not live long enough", fn-return
  errors): for each universal `u` and each universal `v` in `value(u)`, require
  `u: v` in the free-region graph; otherwise an error at the constraint that
  put `v` there (we keep one witness edge per (vid, element) when needed, to
  name the span; not the full path).
- **Loan check** (E0499/E0502/E0505/E0506/E0597/E0716/E0515/E0713): a loan `L`
  taken at `p` with region `r` is *in scope* at point `q` iff `q ∈ value(r)` and
  `q` is reachable from `p` without crossing a kill of `L`. Conflicts are the
  existing access checks (`loans.rs`) run against that scope instead of
  against "loans in live slots". E0597/E0716/E0515: `value(r)` contains
  `end(u)` for a universal or a point after the borrowed local's StorageDead.

### 1.4 Liveness gives points

For each local and each region position of its type, the position's vid contains
point `p` iff the local may be used later *through that position* ("use-live")
or may be dropped later and the drop may use the position ("drop-live", from
`needs_drop` and `may_dangle`, today's `moves.rs` + dropck pieces; these also
target the dropck entries, about 9). Positions of an ADT with a `Drop` impl whose
type parameter is `#[may_dangle]` are skipped for drop-live. Liveness is a
backward dataflow over `Cfg` with a bitset of locals per block, the existing
`cfg.rs` successors. `(block, idx)` pairs flatten to `PointIdx` (`u32`).
A fn with `P` points and `V` vids has `V` bitsets of `P` bits: 1.4 MB for
`P = 10 000, V = 1000`. The biggest `core` bodies stay well under that (checked
in step 0 by logging max `P*V`).

Location-insensitive baseline (Polonius "insensitive"): ignore points; a loan is
live iff its region reaches some live use anywhere. Cheaper and a
**superset of errors**: so it is NOT the accepting direction. We use it only as
the *prefilter*: if the insensitive solver finds nothing, skip the sensitive one.

### 1.5 Loans as facts

A borrow `&'r place` at `p` creates loan `L` and the facts `Loan(r, L)`, with
`r` a fresh vid; assignments `x = &'r ..` add `Outlives(r, region_of(x))`
(from the type relation of the rvalue's type and `x`'s type, positions paired).
That replaces `held`: `held[x][slot]` equals "loans `L` with `r ⊆-reaches
region_of(x, slot)`" and is derived, not stored. Two-phase borrows keep
`act`/`reserved`: reservation is a point set on the loan, orthogonal to regions.
Reborrows `&'r2 *x` add `Outlives(region_of(x), r2)` for each deref'd reference
(the standard reborrow constraints, with the stop at a shared reference, which is
the existing `ignored`). `universal` loans become the universal vids themselves.

### 1.6 Calls

At a call, instantiate the callee `FnRegions` with fresh existentials for early
and late bound regions (elided ones get a fresh vid each, `sig.rs` already
numbers them), relate argument types (subtype, with each position's variance) to
the parameter types, and the return type to the destination. The callee's
`'a: 'b` where-clauses become `Outlives`; `T: 'a` and `T: 'static` bounds
(incl. `impl_static`/`bound_static`, which find them via impl headers) become
`TyOutlives` over the argument types' vids. `dyn Trait + 'a` gives object bounds
as `TyOutlives(dyn.., 'a)` when the type is *unsized-coerced into*, with the
default (`Box<dyn T>` is `'static`, `&'a dyn T` is `'a`; `elided_object_ref` in
sig.rs already decides which).

### 1.7 Closures

A closure body is solved as its own body with its signature regions as
universal regions: the declared (`F: for<'x> FnMut(&'x ..)`) parameter regions
are *placeholders*, the callee's `Param(n)` regions are universals, upvars get
one universal each (the capture's region), `escape-upvar-*` handled by that.
Instead of dropping unprovable `u: v` obligations as errors, a closure body
*exports* them: the pair `(u, v)` after SCC propagation where `v` is a universal
of the closure and `u` is not provable from its own free-region graph becomes a
**closure requirement** `u: v` (or `u: 'static` when `v` is a placeholder, the
rustc approximation of the shorter end). The creator adds these as ordinary
`Outlives` between the vids it instantiated for the closure's signature, then
solves as usual. This is exactly the present `Req` with alternatives, but over
pairs, not just `: 'static`; the alternatives case (one of several) is dropped:
constraints are conjunctive, and when a requirement can only be stated by naming
a creator-local region it is simply an edge in the creator.

## 2. Existing mechanisms: delete or keep

| mechanism | fate |
|---|---|
| `State::held` | **keep during shadow and replace-steps 1-2** (it drives conflict checks); deleted in step 4, derived from solver (1.5). Its `join`/`kill` become Kill-points on loans. |
| `Loan::{place,mutbl,act,reserved,ignored,capture,use_node,deref_only}` | keep: access conflicts, two-phase, closure capture diagnostics. |
| `Loan::universal` | replaced by universal vids (step 2). |
| `Loan::region` / marker loans (#438) | deleted with step 3: a placeholder or universal vid replaces the marker loan; `closure_regions` goes. |
| `flag_static` | deleted in step 1: "loan flows to `'static`" is `end('static) ∈ value(r)`. |
| `static_requirements`, `impl_static`, `bound_static` | the *detection* (which type params of which bounds require `'static`/`'a`, impl-header lookups) is kept and now emits `TyOutlives`; the checking half is deleted in step 1. |
| batch 7b signature requirements | deleted in step 1: universal-check (1.3). |
| `closure_hr`, `hr_tys` | kept as input (declared closure parameter `RTy`s with `Bound` regions); the downstream `closure_requirements`/`check_closure_requirements`/`Req` deleted in step 3. |
| `user_annotations` (batch B) | kept as the extractor of `let x: &'a T`/turbofish/`<T>::f` regions; emits `Eq`/`TyOutlives` (step 2). |
| sticky scopes, `compute_sticky`, `scope_step` | These approximate "loan still in scope where it reaches the return value" without regions. Replaced in step 4 by 1.3 scopes (NLL case 3 `entry`). Under the polonius switch (`polonius` skips them today) the sensitive solver is the correct implementation; non-polonius case 3 becomes "points of region include whole function when region reaches a universal" (this is the `end(u)` seed, no special code). Delete in step 4. |
| `cfg.rs` | unchanged; add `points()` and per-point preds. |
| `moves.rs` | unchanged (E0382/E0505 moves); supplies drop-liveness needs. |
| `mutability.rs` | unchanged. |

## 3. Migration (never reject valid code on the way)

Invariant on every step: the *old* checker's error set is an upper bound; a
step only ever removes an old error source *after* shadow mode shows the new
solver covers it, and a step may add errors only with a test list entry that
rustc also gives (the `ui_check_pass` accept list protects the other
direction).

**Step 0: shadow mode (no behaviour change; 0 entries). DONE (this section records what was built and measured).**
Code: `crates/compilers/epitome-rustc/src/borrowck/solver/mod.rs` (`BitSet`, `Universals` free-region
matrix with closure, `Problem`, `solve`: CSR + iterative Tarjan SCC + one pass of
bitset unions; unit tests) and `solver/shadow.rs` (builds a `Problem` per body from
the `Cfg`: vids per `slots(ty)` position of each local, universal regions from
`sig::fn_regions`, `desc` to align `RTy` regions with slots, calls instantiate the
callee signature with fresh vids, reborrow edges through derefs, `Eq` for
invariant slots; use-live backward dataflow (a `Drop` of a never-moved local with a
`Drop` impl counts as a use); derives E0597/E0716/E0515 (loan reaching a universal or
the borrowed local's StorageDead), E0499/E0502/E0503/E0505/E0506 (conflicting access
at a point in the loan's scope), E0521 (universal `u` whose value contains
`end(v)` without `u: v`). Hooks: `observe` after `loans::check` and `finish` in
`borrowck/mod.rs`; `pub(crate)` on `Cx::{sig,slots,invariant_slots,is_box,after}`,
`desc`, `Sym` in `loans.rs`. It runs only with `EPITOME_REGION_SHADOW=1`
(`=2` also prints a `shadow-body:` line per body); it prints to stderr (and appends to
the file named by `EPITOME_REGION_SHADOW_LOG`, because the UI test children's stderr is
not passed on) `shadow: <body> <file>:<line> <code> new|missing` (`new`: the solver
reports it, the checker does not; `missing`: the reverse) and one `shadow-summary:`.
Comparison is by (code, file, line). Only region-ish codes are compared.
Run it over the todo list (`tests/shadow_todo_table.py` has the commands):
`EPITOME_REGION_SHADOW_LOG=f EPITOME_REGION_SHADOW=1 EPITOME_UI_FILTER=@files cargo test
--release -p epitome-rustc --test ui_check_pass borrowck_expected_errors_are_found`,
then `python3 crates/compilers/epitome-rustc/tests/shadow_todo_table.py crates/compilers/epitome-rustc/tests/ui_borrowck_todo.txt f`.

Measured (x86_64 Linux, `-j6`, release):
- `borrowck_accepts_the_standard_library`: 4.3-5.0 s with shadow off, 4.5-6.1 s with it on
  (noisy machine); the solver itself takes 0.31-0.40 s of CPU summed over bodies, the
  slowest body under 10 ms. Within the 25% budget.
- std (core+alloc+std): 30817 bodies solved, 2074 skipped (constants/statics, polonius
  crates, `P*V > 64M` cap, panics), 246915 vids, 803321 points, 172886 edges, 4246
  loans considered, **max P*V = 535402** (about 65 KB of bitsets). **0 solver-only errors, 0 disagreements.**
- `check_pass_tests_are_accepted` with shadow on: **0 solver-only errors**; the same three
  known failures only (4268 pass, 30 todo-listed fail).
- Todo list (`ui_borrowck_todo.txt`, 179 entries have region/move errors; the solver
  alone fixes 5 of them completely). Region-code agreement (found/total missing):
  E0499 7/25, E0597 1/64, E0502 0/20, E0503 0/11, E0505 0/17, E0506 0/21, E0515 0/25, E0521 0/14,
  E0716 0/22; extras it would not give: E0499 3/3, E0716 6/6, E0597 3/11, E0505 1/1, E0521 1/1.
  It also gives 8 errors in the todo tests that the checker does not (E0515 in
  `ice-on-non-ref-sig-ty`, E0597 in `promoted-bounds`, E0499 in the `polonius/*` problem-case-3
  tests: these are expected errors of those files or NLL-only answers, not accept-list
  violations).

What this says: the shadow solver is accurate enough to never reject (gates a+b hold) but
finds few of the todo entries, because the first version drops every constraint whose
structure it does not read (closure bodies and captures, ADT fields with lifetimes
(`adt_fields`), aggregates of ADTs, casts/unsizing, `Callee::Value`, impl-header implied bounds,
user annotations). Those drops are exactly what steps 1-3 add. Entries still needing
more than constraints: E0382/E0381/E0596/E0507 etc. are not regions (about 100 entries).

Known conservatism (each can only hide errors, none was needed for a false positive except
where noted): macro-made loans are skipped (`pin!` `super let`: otherwise 5 false positives
in check-pass); loans of temporaries only when a call made them with a non-constant
argument (otherwise promotion `&RawWakerVTable::new(f, ..)` gives false E0716); a `Drop` of a
local that is moved somewhere is not a use (`drop(hole)`); `Discriminant` is not an access
(one-variant enum `match` with a live `&mut`: false E0503); `Len` likewise; `ConstIndex` and `Subslice`
parts of a slice pattern are disjoint; contravariant ADTs are left unconstrained
(`variance-use-contravariant-struct-2`); E0521 is not reported for elided/impl/bound
universals or for regions inside ADT/projection arguments (aliases in `self` types,
`implied-bounds/normalization-nested`: implied bounds from where-clauses are not read);
closures get no universals.

Open issues for step 1 (false positives avoided only by those suppressions, so they are
what step 1 must model): (1) implied bounds from impl headers, ADT where-clauses and normalised
projections (`self/elision/ref-alias.rs`, `implied-bounds/normalization-nested.rs`); (2) `super let`/temporary
lifetime extension (`pin!`: `self/arbitrary_self_types_pin_getref.rs`,
`rust-2024/prelude-migration/future-poll-*.rs`); (3) variance of ADT parameters
(contravariant); (4) match on a single-variant enum while mutably borrowed.
Gates: (a) and (b) above are met; (c) is the table above (re-run the script, it is not a CI
artifact yet); (d) recorded above.

**Step 1a: ADT region flow (shadow only; PARTIAL, this is what was done).**
Added to `solver/shadow.rs`: field projections of ADT places (`walk` maps a field's slots to the
ADT's slots with `field_map`, from `adt_fields`; used only when the slots are one contiguous run,
otherwise the place is unknown and unconstrained) and ADT aggregates (struct/enum constructors:
per-slot edges from each operand into the destination's slots). Hooks in `loans.rs`: `adt_fields`
and `lifetimes` made `pub(crate)`. Measured: std 0 solver-only errors, time 0.33 s over 30817
bodies (as before); the todo table is unchanged from step 0 (entries with errors 171; fixed
completely 5; E0499 7/25, E0597 1/64, E0515 0/22, E0521 0/14, E0716 0/21; family nll 8/57, borrowck 0/48).
Conclusion: ADT fields alone do not find more entries, because the sampled E0597/E0515 entries need
calls through generic trait bounds (`Vec<&[u8]>::extend(I: IntoIterator<Item = &'a [u8]>)`,
`collect`, closures and `for_each`), i.e. projection normalisation and closure bodies, not fields.
Not done yet (no behaviour risk, nothing switched over): implied bounds (1), variance of
contravariant ADTs (3), `super let` (4), closure bodies (5). **No error family is ready to switch
to the solver in step 1b**: the solver still finds no E0521/E0597/E0515/E0716 entry the checker misses.
Next, in order: normalised projections in `call` (`desc` for `Proj` signature types), then implied bounds.

**Step 1b: generics, impl methods, bounds, closure externals (shadow only; PARTIAL).**
Added to `solver/shadow.rs` (`call` and `analyze`; hooks elsewhere: `params` `pub(crate)` in `loans.rs`, and
one `build.rs` change, see below):
- *Generic parameters.* `Sym::Par(p, j)` in a callee signature is now a vid per (parameter, slot), shared by
  every argument and the result that mention it (`Vec::push(&mut Vec<T>, T)`, `id`). Before, every `T` was
  dropped, so no generic call moved a loan.
- *Trait methods run the impl's signature* (`Solver::resolve_method`, as `static_requirements` does), so
  `AddAssign::add_assign(&mut Counter<'l>, Counter<'l>)` relates its two arguments as the impl says.
- *Projections* (`Self::Item`, `I::IntoIter`, `Deref::Target`): a projection result holds everything the
  parameters it mentions hold; `I: Iterator<Item = X>`/`IntoIterator`/`Deref`/`Index` bounds flow `I`'s
  slots into `X`; `collect::<B>()` with `B: FromIterator<Self::Item>` flows the bound's arguments into `B`
  (only if `B` can hold a borrow; the old checker's rule). `FnOnce::Output` is deliberately NOT flowed from the
  closure (`a.fold(acc, &mut f)` gave false E0597 in std).
- *Where-clauses*: the types of a bound are well-formed (`&'static S: Static` gives `S: 'static`); a trait
  method called on a type parameter `F` of the body takes the arguments' regions from the body's own bound
  (`F: Fn(&'a ())`: `bar.call((&tmp,))` must outlive `'a`); regions only a where-clause names are universals
  (marked weak, so they never give E0521).
- *Closure bodies* get externals: the slots of the result and of each parameter are universals of the
  caller (all mutually related, never E0521): a closure-local loan reaching them is E0515/E0597.
- *Liveness*: `&x`/`&mut x` is a use of `x` (before, only borrows through a deref were), the cause of the
  largest group found (a `&mut acc` in a loop keeps `acc` and its regions live).
- *Invariance*: behind a `&mut`, every ADT parameter is invariant even where the variance table says
  unused/contravariant (`&mut HashMap<&str, V>`); own copy `inv_slots`, `Cx::invariant_slots` untouched.
- `build.rs`: `let _ = f(..);` no longer extends the result's temporary to the block (rustc drops it at the end
  of the statement; the solver otherwise saw `Vec<T, &A>`'s Drop as a use: `Rc::from(Vec)` false E0505).
- Debug: `EPITOME_REGION_SHADOW=3` also prints skipped calls, each body's locals/invariance/edges and each loan's
  reach (`dump-body`, `loan ...`).

Measured (`-j6`, release): std 30817 bodies, **0 solver-only errors, 0 disagreements**; solver CPU 0.43-0.57 s
(was 0.31-0.40 s), the test itself 5-7 s with shadow on against 4.5-6 s off (noise dominates; +25% holds).
`check_pass_tests_are_accepted` with shadow on: **0 solver-only errors**, the same three known failures only (4268 pass, 30 todo-listed fail); the first run found 6 (a `TransmuteFrom` bound taken as flowing, `#[may_dangle]` drops counted as uses), fixed by dropping those constraints (the bound rule now only for `FromIterator`/`From`/`Into`/`FromResidual`/`Sum`/`Product`/`Extend`; `Cx::may_dangle` moved out of `An` to be shared).

Agreement table over the todo list, before (step 1a) and after (step 1b):

| | 1a | 1b |
|---|---|---|
| entries fixed completely | 5 | 11 |
| E0597 found | 1/64 | 5/64 |
| E0515 found | 0/22 | 1/22 |
| E0716 found | 0/21 | 1/21 |
| E0521 found | 0/14 | 0/14 |
| E0499 found | 7/25 | 7/23 |
| extras avoided | E0597 2/11 | E0597 1/11, E0716 6/6, E0499 3/3, E0521 1/1 |
| family nll / borrowck | 8/57, 0/48 | 9/57, 5/46 |

(Totals differ slightly from 1a because the script now counts only entries whose todo line parses.)
What is still missing, from the 10 sampled E0515/E0716/E0521 entries and ~10 E0597 ones:
(a) dyn object lifetime bounds (`Box<dyn Any + 'static>`, `S<T: 'static>`, `dyn Trait` casts): the
`cfg` types are erased, so the solver does not know the `'static` the annotation or default gives; this is the
largest cause of the E0521 entries (`issue-57265`, `issue-44454-2`, `any_static`) and is step 2's user
annotations; (b) opaque types (`impl Trait + 'a` results; the `rpit/rpitit-hide-lifetime-*` family): needs
capture rules, not constraints; (c) closure bodies as separate bodies with exported requirements (step 3:
`propagate-*`, `resume-arg-outlives-2`, `coroutine/*`) and `Callee::Value` calls (29 in the todo files);
(d) implied bounds from impl headers and ADT where-clauses (`S<T: 'static>`, `hrtb-implied-*`);
(e) macro-made loans and `super let`; (f) not regions at all (moves, patterns).

**Which family is ready for step 1c?** None yet. The solver finds 5/64 E0597 and 1/22 E0515 of the entries the old
checker misses, and it has never reported an error the checker does not (0 solver-only errors on std and
check-pass), so it is safe, but a switch means "an error is reported if either reports it": today that only adds
the 5+1+1 entries. The first family to switch is E0597/E0515 for *locals escaping through calls* (generic and
trait calls, which are now modelled); E0521 stays with the old checker until (a) and (d) are read.

**Step 1: 'must outlive' family (target about 50 entries).**
Universal check and loan-to-universal/`'static`: E0521 (13), E0597/E0716 where
the borrowed value's region reaches `'static` or a universal (about 30 of the
46+17: `any_static`, `static_method_bound`, `anonymous-region-in-apit`,
`ice-on-non-ref-sig-ty`, `issue-72312`, `wf-in-where-clause-static`,
`hrtb-implied-2/-3`, `check-normalized-sig-for-wf`, `issue-57265`,
`implied-bounds-*`, `local-outlives-static-via-hrtb`). Includes implied bounds
(1.2) and `TyOutlives`. Replace 7b requirements, `flag_static`, and the
checking half of `static_requirements`: each only after shadow shows
parity on its test lines. Old and new run together for one release: an error is
reported if **either** reports it, until the old one is deleted (deletion is a
separate commit).

**Step 2: annotations and placeholders (target about 15).**
`relate_tys/var-appears-twice`, `user-annotations/*` (4), `local-outlives-static-via-hrtb`,
`hrtb-identity-fn-borrows`, `normalization.rs`, `method-ufcs-1/-2`, `promoted-bounds`,
plus `dyn` leftovers (`try_as_dyn`, `Trait<ARG: 'static>`,
`check-trait-object-bounds-3`, `issue-44454-2`). `universal` loans replaced by
universal vids; `user_annotations` emits `Eq`.

**Step 3: closure requirements (target about 12).**
`propagate-multiple-requirements`, `propagate-approximated-*` (ref, val, fail,
shorter), `region-lbr*`, `escape-upvar-*`, `multiple-sources-for-outlives-requirement`,
`regions/*`. Export/import requirements as pairs (1.7). Delete `Req`,
`closure_requirements`, `check_closure_requirements`, marker loans. The three
entries #438 fixed are the regression tests for the move.

**Step 4: scopes and conflicts from the solver (target about 40, many overlap).**
Loan scopes from `value(r)` (1.3): NLL case 3 (`E0499@..` from
returning/stashing a borrow through a conditional, about 20 of the E0499/E0502/E0506/E0505
entries), the `alias-liveness` family (`rpit/rpitit/gat-hide-lifetime-*`, 14),
dropck liveness (about 9), and the 31 *extra*-diagnostic entries where
sticky scopes are too coarse (e.g. `gat-outlives-env` extra E0499). Delete
`held`, sticky scopes, `compute_sticky`.

**Step 5: polonius (26 entries).** `OutlivesAt` and the location-sensitive
solve; today's `polonius` switch (skips sticky) selects it. Same solver, a
different propagation (edges at points, kill/liveness gate), reusing the SCC
code on the insensitive prefilter.

Entries not touched by regions (moves, patterns, E0373 captures, E0507, the 16
before-borrowck typeck failures) are out of scope: about 100 of 208.
Counts above are estimates from filename/code, to be fixed in step 0 by the
log (c).

**Step 2: reporting and opaque types (active; PARTIAL).**
Fixed, in `solver/shadow.rs` (one new `ErrorKind::BorrowedByDestructor`, E0713, in `error.rs`):
- E0515 is reported at the node of the edge that carries the loan into the returned value (the
  return site), not at the loan; the search for that edge does not pass through universal regions
  (that would join every use of `'static`). A loan that reaches the return place but is also held by a
  `let x: &'static T` is blamed on the annotation (E0597 at the loan; the annotation adds `x: 'static`).
- A borrow of a field of a local whose type has a `Drop` impl (not `#[may_dangle]`) gives E0713 ("borrow may
  still be in use when destructor runs"; rustc's code, not E0597). An `impl Trait` return with a loan of a
  non-parameter local gives E0597, as rustc does.
- The call's argument types are well-formed: `&'r &'s T` adds `'s: 'r`. E0521 joins the codes the active
  mode may add.
- `impl Trait` and GAT-projection results capture invariantly: the slots of type parameters that sit in an
  invariant place of an argument (and, from edition 2024 or in a projection, regions in such a place) are
  tied both ways to the result's one slot; the result is then not also related to what the signature
  names (one slot would join them). Opaque and projection slots are invariant in `inv_slots`. Only slots
  the argument already holds invariantly are tied, a projection only to what it names (a tie to
  everything made a false E0515 in `core::array::try_map`: dropped).
- Dedupe: a solver error is dropped if the old checker has the same (code, line); E0597/E0713/E0521 also
  if the old checker has that code anywhere in the body (rustc reports one per local).

Entries removed from the todo list: `borrowck-fn-in-const-c` became "extra E0597@17" -> now passes with
E0713; `ice-on-non-ref-sig-ty` (wrong -> missing E0521@13 only), `cow-into-owned-suggestion`,
`impl-on-dyn-trait-with-implicit-static-bound-needing-more-suggestions`, `rpit-hide-lifetime-for-swap#edition2024`,
`rpit-hide-lifetime-in-type-arg-for-swap` (2015, 2024), `rpitit-hide-lifetime-for-swap#edition2024` (the
2015 revision passed already), and all non-polonius revisions of `gat-hide-lifetime-for-swap` and
`gat-hide-lifetime-in-type-arg-for-swap`. The `polonius_alpha` revisions stay: the solver does not run on
polonius crates.

Not done: `ice-on-non-ref-sig-ty` E0521 (an impl method's regions are all taken as tied, so
`'a: 'static` is not a failure; needs the impl header's implied bounds), `higher-ranked-outlives-for-capture`
(`for<'a> Outlives<'a>` as `'static`, a known bug), `escaping-bounds-2` (the GAT's declared `'a: 'b: 'c`
bounds), step 3 (erased `dyn` bounds; user annotations other than `let x: &'static`).

Gates: std test ok (no new rejections), `check_pass_tests_are_accepted`: only the three known failures,
timing within noise of solver off (7.6-9.7 s off, 9.3-9.5 s on, machine busy).
Shadow table over the remaining todo list (159 entries; 14 fully fixed by the solver alone): missing found
E0515 6/16, E0499 7/25, E0505 2/11, E0502 1/15, E0716 1/17, E0597 1/58; extras avoided E0499 3/3, E0716 6/6,
E0505 1/1, E0521 1/1, E0597 1/14; 18 solver-only errors in the todo tests.
Next: the impl-header implied bounds (E0521), GAT/assoc-type declared bounds, annotations and casts as
constraints (step 3), then the pattern and closure families.

## 4. Data structures and complexity

- `RegionVid(u32)`; `Universal` table (`Vec<RegionKind>`), a dense bitmatrix
  `Vec<u64>` of `U*U` bits for the transitive free-region relation (`U` is
  small: tens).
- Constraints: `Vec<(a, b)>` insensitive, `Vec<(a, b, PointIdx)>` sensitive;
  adjacency as CSR after sorting.
- Values: `Vec<BitSet>` of `P` bits per existential vid plus the universal
  bitset `U` (end elements). Sparse representation (sorted ranges) when `P` is
  large and values are thin, since most vids are live over a few points.
- SCC: iterative Tarjan over the outlives edges, `O(V + E)`, then one
  reverse-topological pass of bitset unions, `O(E * P/64)`. Liveness: backward
  dataflow per block, `O(B * L/64)` per iteration with the existing worklist.
- Loans scope check: for each loan, a reachability from its point limited to
  `value(r)`, `O(P)` per loan; only loans that are conflict candidates
  (`ignored` ones are skipped, as today) are walked.
- Quadratic risks: `P * V` bitsets for giant bodies (`core::fmt`, macros-heavy
  tests); mitigations: skip existentials of types without references (most
  locals have no vids), merge vids of Copy temps assigned once (union-find
  before solving), the insensitive prefilter, and a hard cap
  (`P*V > 64M` bits: fall back to insensitive for that body; if that finds
  something, still report it only when the old checker agrees).
- Budget as above: baseline 6.5 s for `borrowck_accepts_the_standard_library`,
  target at most 8 s with the solver on; measure in step 0 and re-measure at
  each step.

## 5. Risks and keeping to "accept"

1. **False positives from approximate vids** (the largest risk): our types come
   from `typeck` without regions, regions are re-derived from `sig.rs`
   (`RTy`), so any call, closure, adt-field or projection where the region
   structure is not known (`RTy` absent, associated types unnormalised,
   `impl Trait` captures) must yield *no constraint* and a fresh unconstrained
   vid (an unconstrained vid cannot cause an error). Rule: constraints may only
   be dropped, never invented.
2. **Invariance imprecision**: wrongly treating a position as invariant adds
   `Eq`; use `var` only when `Variances` is computed; otherwise covariant for
   references, no constraint for unknown.
3. **Universal relations incomplete** (missing implied bounds): a missing
   `'a: 'b` makes the universal check fail on valid code. Mitigation: any
   universal pair where either side's origin is not fully understood (extern
   trait objects, GAT, `impl Trait` in arg position) is marked "unknown" and
   treated as related to everything.
4. **Closure inference** (two-way: requirements depend on the creator's
   facts): only export a requirement when both sides are universals of the
   closure; otherwise keep the constraint local; an unexported obligation is
   an accept.
5. **Performance** on `core`: see section 4; shadow mode measures first.
6. **Diagnostic spans**: `ui` tests check error line; every error carries the
   witness constraint's node; missing witness: do not report (accept).
7. **Divergence between old and new during migration**: reported-by-either
   can only add errors; protected by the accept list and the std gate at
   every step; a step is reverted if either gate shows a new error not in
   rustc's expectations.

Rule that unifies 1-7: **unknown means unconstrained, an error needs a known
witness chain from two known regions**; each step ships behind the gates
(std zero errors, accept list zero new, todo list monotone: no line that passed
may fail).

**Step 3: impl-header implied bounds (active; PARTIAL).**
Fixed, in `solver/shadow.rs` (`impl_header_parts`): the universal-region graph of an impl method no
longer ties all of its regions together. The header is read from its tokens: the regions written in one
part (the trait reference before `for`, the self type) are taken as tied among themselves (a safe
over-approximation of the implied bounds), regions of different parts are unrelated, `'static` counts
in the part it is written in. An anonymous region (`'_`, `ImplAnon`) or an unreadable header keeps the old
tie-everything fallback (accept). Where-clauses of the impl were already in `sig.outlives`. Result:
`borrowck/ice-on-non-ref-sig-ty` now passes (E0521@13 found; removed from the todo list). Gates: std test
ok, `check_pass_tests_are_accepted` only the three known failures.
Not done (next): ADT where-clause implied bounds, GAT/assoc-type declared bounds
(`escaping-bounds-2`), erased `dyn`/cast/annotation constraints (the step 3 target list), and
`Callee::Value` calls. The other E0521 todo entries (apit, coroutine, hrtb-implied, check-normalized-sig)
need those.

**Step 3b: ADT where-clauses, E0716 (active; PARTIAL).**
Done (`solver/shadow.rs`, `regions/sig.rs::adt_bounds`, `Cx::adt_bounds` cache in `loans.rs`):
- (a) An ADT's declared `T: 'a` / `T: 'static` (generics and `where`) is read from its declaration and, at every call,
  applied to the ADT types in the callee's instantiated inputs and output (`struct S<T: 'static>`: `S<&'a T>`
  in the result gives `'a: 'static` at the call site; the same edges as the `&'r T` rule). Parameters are matched by position
  in `tcx.all_params`, lifetimes by position among the region arguments.
- E0716 joins the active codes (same dedupe as E0597). The temporaries rule changed: a call's result temporary counts when
  the callee is not a `const fn` (constant arguments only make a promotable call for a `const fn`; `to_string("hello")`
  is not promoted), else as before (some non-constant argument).
- Entries removed from the todo file: `borrowck/issue-17545`, `wf/wf-in-where-clause-static` (`#current`, `#next`);
  `nll/issue-57265-return-type-wf-check` now has only the extra E0521@11.
Table after (151 entries; 17 fully fixed, was 14): E0716 4/17 (was 1/17), E0515 6/16, E0597 1/58, E0521 0/13, E0499 7/25.
Gates: std test ok, small run ok, `check_pass_tests_are_accepted` only the three known failures (4269 pass, 29 todo fail).
Std test, solver off/on alternated 3 times on a busy machine: 8.97/10.32/9.28 s vs 9.94/12.03/12.33 s (mean +20%).

Not done, with the reason:
- (b) GAT declared bounds (`escaping-bounds-2`): `RTy::Proj` keeps only the arguments it mentions, not the associated
  type's `DefId` (resolution of `T::Gat` through the bounds of `T` is not done in `sig.rs`), so the declared `'a: 'b: 'c`
  cannot be found. Needs `Proj` to carry the resolved assoc type.
- (c) erased `dyn` bounds, casts, turbofish lifetimes (`multiple-sources-for-outlives-requirement` needs the explicit
  `'b` of `outlives_indir::<'_, 'b, _>`; `any_static` and `issue-44454-2` need the `dyn Any + 'static` of annotations/casts):
  `Callee::Fn` carries type arguments only, and cast targets are erased in the cfg. Needs the typeck results' user types
  (and explicit region arguments) copied into the cfg.
- (d) `Callee::Value`: the callee's signature lives in the type of a closure/fn-pointer/`dyn Fn` value, which is `Ty` (regions
  erased) in the cfg, and in a static's declaration (`issue-69114-static-ty`); needs an `RTy` of a value's declared type.
Next: carry `DefId` in `RTy::Proj`; record explicit lifetime arguments and cast/annotation `RTy`s in the cfg; then `Callee::Value`.

**Step 4: conflicts from the solver (active; PARTIAL).**
Done in `solver/shadow.rs` only (no hook changes elsewhere): E0499/E0502/E0503/E0505/E0506 join the active codes. The
union rule is E0597's (a solver error is added only if the old checker has no error of that code in the body), plus: the
solver's conflict is dropped when the old checker has any conflict code on the same line (the two give the same conflict
a different code). A conflict is only reported when the access point is in the loan's region (the scan walks the points of
`value(r)` from the loan). What the old sticky scopes got wrong and the solver gets right:
- the scan no longer skips accesses to the borrowed local when the assignment is not a whole-local one: `*node_ref = None`
  is E0506 (before, any `Assign` to the loan's local was skipped); an assignment to a prefix of the borrowed place kills
  the loan after reporting (rustc's kill), so one loan does not also give a later E0499 at the next use
  (`drop-in-loop`, `nll-problem-case-3-issue-112087`);
- a discriminant read is a read access (E0503 in `while let Some(now) = p`) except for a one-variant enum (as `loans.rs`);
- two-phase `&mut` loans are no longer skipped: they are scanned from the activation (the first call on each path that takes
  the reference, so `self.f(self.head)` stays accepted), and the reservation access of a two-phase borrow is `Acc::Reserve`
  (E0499 against a mutable loan, nothing against a shared one; as a shared access it gave E0502 where rustc says E0499);
- `walk_full`: a reborrow through `**x` where `x: &mut Box<S>` no longer loses the reference edges when the slots at the end
  are not known (`Box<Node<T>>`): the loan now reaches `next_ref`, so the loop-carried cursors (`issue-63908`) work.
  No special loop code was needed: the carried flow `elements = &mut el.children` is an ordinary edge and the SCC region
  of the loan covers the whole loop. `compute_wide` was not needed.
Dropped constraints (false positives found in `check_pass`): where-clauses that bound a projection/opaque by a region
(`for<'a> T::Assoc<'a>: 'static`, a non-parameter subject in `sig.ty_outlives`) skip the scope scan of the body; return type
notation (`Trait<m(..): 'static>`, not read by `sig.rs`) drops conflicts in a file that has it.

Entries removed from the todo file: the `#nll` revisions of `nll/issue-46589`, `polonius/boring-local-liveness`,
`iterating-updating-cursor-issue-108704`, `-57165`, `-63908`, `location-insensitive-constraints-issue-70044`,
`nll-problem-case-3-issue-58787`, and (bless effect of E0505, not targets) `associated-types/associated-types-outlives`
and `fn/implied-bounds-unnorm-associated-type-4`. The `polonius*`/`legacy` revisions are unchanged (the solver does not run
on polonius crates; the harness mapping is untouched).
Not done: `nll-problem-case-3-issue-68934` (the loan reaches the result only through the `Err` arm of a tuple match; the
flow of `self` through `(self, value)` and the binding `this` is not modelled), `lending-iterator-sanity-checks`
(`drop_live`: `Option<T::Item<'_>>` is drop-live because the projection may have a destructor; the solver's `Drop` rule
needs a drop-impl notion for projections, risky), the `get_default` family (not examined).
Table after (shadow, 117 entries with errors): E0499 3/14, E0506 3/14, E0503 1/6, E0502 0/6, E0505 0/8, E0515 6/16, E0597 1/54.
Gates: std test ok, `check_pass_tests_are_accepted` only the three known failures (4269 pass, 29 todo fail), small run ok.
Time (std test, solver off/on alternated): 10.21/11.43/10.41 s vs 11.80/12.17/11.12 s, mean +9%.
Next: drop-liveness of projection/GAT results, tuple-match flow (`68934`), `get_default`; `compute_sticky` is not deleted
(the old conflicts stay primary and the solver only adds).

**Step 5 (active; PARTIAL: only 5.1 done).**

*5.1 Calls of values with a declared type.* `Callee::Value` calls and `Fn::call(&*f, (args,))` calls
where `f` has a `dyn Fn(..)` type read the signature from the callee's declared type (`RTy`) instead of
dropping the call. The cfg's types have no regions, so the declared type is recovered where the source
says it (`Builder::build_rtys` in `solver/shadow.rs`, `place_rty`): a parameter of the body (the body's
`FnRegions::inputs`), a `static` (`regions::sig::item_ty`, new; elided regions are `'static`; the cfg
records which static a `LocalKind::Static` local stands for in `Cfg::static_defs`, the one hook in
`build.rs`), and temporaries assigned exactly once from those by a copy, move or reborrow. Derefs
of `&` strip the reference; anything else (fields, indexing, `Box`, locals with several assignments)
gives no type and the call stays dropped. `callable_sig` reads `dyn Fn/FnMut/FnOnce(A..) -> R`
(binder regions become fresh vids per call, as `for<'a>` should), `fn(A..) -> R`, and a
parameter `F: Fn(A..)` bound; `call` was split into `call` + `call_sig(def: Option<DefId>, sig, ..)`.
Measured: the todo list has 26 (13 distinct) skipped `Callee::Value` bodies (the 29 entries of the task
include the `dyn Fn::call` path); most are closures and `fn` items whose type the cfg erased
(`{closure}(&i32) -> ()`, `fn(&())` constants): they need the closure signature (5.2) or the
fn item's signature (`Callee::Value(Const)`: not read yet).
Entries removed from the todo list: `nll/issue-69114-static-ty`.
Table (todo list, 109 entries with errors): E0597 1/49 -> 2/49, E0521 0/13 (unchanged), E0515 6/16,
every error found or avoided: 15 -> 16 entries; family nll 7/39 -> 8/39.

Not done (next, in this order): 5.2 closure bodies as separate bodies with exported requirements
(the creator checks `'x: 'y`; the cfg's closure types need their signatures: `Callee::Value` of a
`Closure` type, then `Fn::call` of a closure local); 5.3 erased `dyn` bounds, casts/unsizing and user
annotations (`Callee::Fn` carries only type args: the typeck user types and explicit region
arguments must be copied into the cfg); 5.4 GAT declared bounds (`RTy::Proj` needs the associated
type's DefId).
Gates for 5.1: std test ok (solver on 10.9/11.5/14.6 s, off 10.6/12.2/11.3 s, noisy machine: about +8%);
`check_pass_tests_are_accepted`: 4269 pass, only the three known failures; no new solver rejections.

*5.1b Constants of `fn` type.* `Callee::Value(Operand::Const(text, _))` for a `const FUN: fn(&'static ())`
(also associated consts, through `typeck::tables.consts`): `Cfg::const_defs` (text -> item, the second
build hook) gives the item, `sig::item_ty` its declared type (now also for `AssocConst`), and `callable_sig`
the `fn` pointer signature. If one text names two different items the call is dropped. Fixed:
`nll/user-annotations/constant-in-expr-inherent-2` (4 x E0597). Table: E0597 found 1/41 -> 1/37 missing
(5 errors fewer to find, the 4 found are removed from the todo list; the E0597 row counts only remaining entries).
Not done in this PR (next, in order): closure signatures and closure-body requirements (5.2), user
annotations/explicit region arguments and erased `dyn` bounds (5.3), assoc-type DefId in `RTy::Proj` (5.4).

*5.2a Implied bounds of reference arguments.* A call argument type `&'r S<'a>` now adds `'a: 'r`
(every region an ADT argument holds outlives the reference to it; `nested` in `call_sig`; before only
`&'r &'s T` was read). Fixed: `borrowck/cannot-return-ref-to-fn-param-in-filter-map` (E0515: the closure
passes `&line` to `make_entry(&'1 self: &'1 History<'a>, s: &'a String)`, `'a: '1`, and `'1` flows to the
closure result) and `span/wf-method-late-bound-regions`. Table: E0515 6/16 -> 7/15 missing found; 2 entries
fewer in the todo list.

Closure work not done (analysis for the next session). Closure bodies are already separate problems whose
parameter/result slots are mutually related universals (never error), which is why nothing is exported.
What is missing, in order of need: (a) the closure environment: `walk_full` cannot map a field of a
`Closure`-typed place (one slot for all captures) to the field's slots, so captured values (`foo`, `self`)
are unconstrained inside the body (needed by `anonymous-region-in-apit`, `propagate-multiple-requirements`);
a sound way is one env slot with every field slot tied to it both ways, which needs `walk` to allow
ranges whose length differs from the type's slots; (b) exports: after solving a closure body, the flows
between its externals (environment, each parameter slot, result slot, `'static`) are its requirements; they
must be stored per `ClosureId` (closure bodies are analysed first, mod.rs) and applied at the creator's call
where the closure is an argument for `F: Fn*(A..)` (parameter slot `(k, j)` <-> the vid of `A_k`'s slot `j`
through `desc`), and at `Callee::Value(closure)`; (c) non-higher-ranked closures (`let c = |_| {}`: the
parameter regions are single inferred regions living in the closure type, `closure_hr` tells which)
(`closures/issue-113087`); (d) `Option<Box<dyn Fn>>` defaults (`+ 'static`, step 5.3) for
`unboxed-closures-failed-recursive-fn-1`; the `E0597@15` of `propagate-multiple-requirements` is reported at the
use inside the closure body, which needs the `upvar` field of `Raw`.

*5.2b Closure infrastructure (inert so far; no todo entry changes).* (1) Environment: in a closure body the
fields of the environment (`_1.f`) have blocks of slots tied both ways to the environment's one slot
(`build_env_fields`, `envf`; only closure bodies; `walk_full` has one new arm for `Closure`-typed places).
(2) A closure aggregate gives its one slot what every capture operand holds. (3) Summaries: after a closure
body is built, `summary()` takes the flows (BFS over the constraint graph, not through universals, stopping at
an external) between its externals `Env`, `Par(k,j)`, `Ret(j)`, `Static` and stores them in `Cx::exports`
(per `ClosureId`; the only hook in `loans.rs`). `apply_closure_args` applies them at a call where the closure is
an argument for `F: Fn*(A..) -> R` (the symbols of the bound's argument types give the callee-side vids; bound
(`for<'x>`) regions are dropped) and `apply_closure_call` at a direct call of a closure value (only flows
out of the parameters and captures). Gates: std ok, check-pass only the 3 known failures, time about +4%.
Why nothing is found yet, and the measured obstacle: the creator does not make a loan for a closure's
by-reference capture (`Rvalue::CaptureRef` is ignored by the solver), so the capture of `local_arr` in
`propagate-multiple-requirements` never reaches the closure's slot. Making it a loan (with conflicts
suppressed) is NOT safe as is: 11 todo/expected entries get a wrong code (a capture that must outlive
the function is E0373 in rustc, the solver says E0597/E0515: `borrowck-escaping-closure-error-2`,
`cannot-move-out-of-borrowed-ref-closure`, `closures/2229_closure_analysis/*`, `regions/region-borrow-params-issue-29793-*`,
`unboxed-closure-region`, `impl-trait/does-not-live-long-enough`, ...) and the std test gets false positives. What
that needs: a capture loan whose escape is reported as E0373 where rustc does (the loan reaches a
universal or `'static` through the closure value itself) and E0597 only where the capture flows into
something else first, plus the use-site node (`upvar` of `Raw`); then these summaries apply.
`anonymous-region-in-apit` additionally needs the closure parameters' higher-ranked-ness (annotation
`|baz: &str|` is higher-ranked, `closure_hr` does not read annotations) and the owner's `impl Trait`
bound for a captured `impl Foo<&str>` (an `RTy::Opaque` input, matched to the captured parameter).

**Step 5.3/5.4 (PARTIAL: two pieces of 5.3 done; 5.4 not started).**

*5.3a ADT where-clauses are implied bounds of the signature.* `-> S<&'a T>` with `struct S<T: 'static>` implies `'a: 'static`
(`adt_implied` in `solver/shadow.rs`, used by `universals` for the universal-region relation, and by
`static_requirements` in `loans.rs` through `sig_implies_static`: a universal loan is no longer an E0521 there when
the caller's own signature implies a `'static`; this hides, never adds, errors). Fixed: `nll/issue-57265-return-type-wf-check`
(the extra E0521@11 came from the old `static_requirements`; the solver already agreed).

*5.3b `let` annotations as constraints.* `Cfg::local_annots` (`Local`, type node; one push in `build.rs::let_stmt`, one new
`Cfg {..}` field) and `regions::sig::annot_ty` (the written type lowered with the function's lifetimes in scope; elided
regions are `Unknown`, i.e. inferred, and left alone). In `analyze`, each slot of the variable whose annotation region is
`'static` or a named lifetime of the function is tied both ways to that universal region (as parameters are), so
`let m: Machine<'static, S> = ..` makes what flows into it escape. Bodies of closures are skipped. Fixed:
`rfcs/rfc-2528-type-changing-struct-update/lifetime-update`.

Not done, with the reason (all looked at):
- `any/any_static`, `any/static_method_bound`: the solver now reports E0597@18 where rustc says E0521. rustc's error comes
  from `try_as_dyn::<'a, T: 'a, U: TryAsDynCompatible<'a>>` with `U = dyn Any + 'static`: the *turbofish type argument*
  (erased in `Callee::Fn`) fixes `'a = 'static` through the impl of `TryAsDynCompatible<'a>`. Needs explicit type
  arguments as `RTy` in the cfg and impl-selection for that bound; E0597 vs E0521 is then the "universal reached first" rule.
- `nll/user-annotations/method-ufcs-*`, `normalization`, `nll/issue-55511`, `relate_tys/var-appears-twice`: user types of
  *paths* (`<&'static u32 as Bazoom<_>>::method`, a pattern const `<() as Foo<'static>>::C`, a type alias with a repeated
  parameter whose `_` must be a shared inference region, normalisation of `<() as Foo>::Out`). They need the typeck user
  substitutions copied into the cfg per expression node (not just `let` types) and alias arguments that are inference
  variables (here `Unknown`, which is dropped, so the repeated `A` is not tied).
- `local-outlives-static-via-hrtb`, `issue-44454-2` (`for<'a>` bounds read as `'static`, a `dyn for<'a> Trait<&'a str>` alias): same family.
- 5.4: `RTy::Proj` still carries only the arguments it mentions; not started.

Table (shadow, todo list now 88 entries; 89 with errors before the table was rerun): E0597 1/31, E0515 6/14, E0499 3/14,
E0506 3/13, E0521 0/13, E0716 0/9; extras avoided E0499 3/3, E0716 5/5.
Gates: std test ok; `check_pass_tests_are_accepted` 4269 pass, only the three known failures; solver off/on alternated 3 times
(std test): 6.79/6.82/7.35 s vs 7.29/7.42/7.92 s (+8%).

*5.4 Generic associated types' declared bounds.* `RArg::Assoc(DefId)` is appended to the arguments of a `RTy::Proj` that
names a GAT with lifetime arguments (`T::Gat<'a, '_, 'static>`); the associated type is found by name and lifetime count
among the trait-declared associated types with only lifetime parameters (`gat_named`; none or ambiguous: nothing is
assumed). At a call, the declared outlives bounds of that type (`type Gat<'a: 'b, 'b: 'c, 'c>`, read by `adt_bounds`,
now also for `AssocType`) are edges between the region arguments of each such `Proj` in the callee's signature, including a
`Bound` region of a `fn` pointer (`'_` in `fn(T::Gat<..>)`). Also: a call of a `const fn` is promoted in a fn body only if the
callee is `#[rustc_promotable]` (before, `&String::new()` was taken as promoted, so its E0716 was never reported).
Fixed: `borrowck/alias-liveness/escaping-bounds-2`, `higher-ranked-outlives-for-capture` (the second only by the
promotion rule).
Not done: `hrtb-implied-1/2/3` (`for<'a> I::Item<'a>: Debug` as "for all 'a", a known bug), `issue-74684-1`
(normalising `F<'a> = [u8]` through the `Fun<F<'a> = [u8]>` bound), `check-trait-object-bounds-3`,
`check-normalized-sig-for-wf` (implied bounds of normalised signatures), `local-outlives-static-via-hrtb`
(`for<'a> G: Outlives<'a>` with a blanket `T: 'this` impl is `G: 'static`). Step (1) of the plan (typeck user substitutions
of paths and turbofish types in the cfg) was not started.
Gates: std ok; `check_pass_tests_are_accepted` 4269 pass, only the three known failures; std test solver off/on x3:
6.90/6.75/8.11 vs 8.37/7.09/7.36 s (about +6%).

*5.5 Explicit types of calls (infrastructure; no todo entry changes).* No typeck change was needed: the solver reads the
written types from the AST of the call node (as `user_args` does for the old checker). `B::user_types` collects the turbofish
type arguments and the `<T as Trait<X>>` qself arguments of a call, lowers each with `sig::annot_ty` and keeps those that name
`'static` or a lifetime of the function; `call_sig` ties the slots of the callee's parameter to those universals (both ways).
For a trait method resolved to an impl, the trait method's signature is used when such types exist (they are written for it).
Also in `call_sig`: `T: 'r` for a type parameter now gives edges from every slot of the type given for `T` to `'r` (before only
region-only subjects were read), and `U: TryAsDynCompatible<'a>` (a built-in impl: `dyn Trait + 'd` implements it only for
`'a == 'd`) ties `'a` to `U`'s object region. Closure bodies are skipped.
Result: `method-ufcs-1/2` now give the E0597 of the non-closure functions but the todo entry is the closure one (`@51`, a capture:
out of scope, see 5.2b); `any_static` and `static_method_bound` have the edge `'1 -> 'static` in the solver, but the
parameter is an *elided* region (`a: &Payload`), which the universal check treats as weak (never E0521). Letting an elided region
that must outlive `'static` give E0521 was tried and gave std false positives (reverted): the elided weak rule hides cases where
implied bounds are not read. The E0521-vs-E0597 split therefore stays. `normalization`, `issue-55511` (a pattern const),
`var-appears-twice` (an alias whose `_` argument must be one shared region; here it is `Unknown`, dropped),
`local-outlives-static-via-hrtb`, `issue-44454-2` and `issue-74684-1` (normalising GAT equalities) were not reached.
Gates: std ok; `check_pass_tests_are_accepted` 4269 pass, the three known failures only; std test solver off/on x3:
10.04/10.18/10.60 vs 10.56/11.13/10.94 s (+6%).

## Polonius (step 5; alpha, `-Zpolonius=next`)

Design. The harness sets cfg `epitome_polonius_alpha` for `-Zpolonius=next` only (and still
`epitome_polonius` for every non-off flag; `legacy` and bare `-Zpolonius` keep today's behaviour:
NLL without sticky scopes, no solver). On alpha crates the solver runs, with one change in `analyze`:
every subset edge now remembers the point of the statement or call that made it (`edge_pt`; edges
from signatures and environments hold everywhere, `u32::MAX`). A loan taken at `p` in origin `r` is
then followed by a forward dataflow over the CFG (`polonius_scope`): the set of origins holding it
starts as `{r}`, at each point the edges made there (and the global ones) are applied to a fixpoint
(`a: b` moves the loan from `a` to `b`), and the sets flow to successors. The loan is in scope at a
point where an origin holding it is live (use-live from the existing liveness, universals live
everywhere); a universal origin ever holding it is an escape. The access checks, kills (assignment to
a prefix of the borrowed place), two-phase activation and StorageDead handling are the NLL ones
unchanged. Active mode uses the same union rule as NLL (errors added only where the old checker found
none of that code). `EPITOME_POLONIUS=0` turns the alpha mode off.

Implemented: all of the above, in `solver/shadow.rs` (about 100 lines; hooks `polonius_alpha` in
`Cx`, `mod.rs`, the test harness). Not implemented: location-sensitive universal checks (E0521 is
still insensitive), `legacy` (datalog) mode, Polonius-specific kill of origin contents on reassignment
of the holding variable.

Result (todo list, fast run): 4 entries removed: `nll/polonius/boring-local-liveness#polonius_next`,
`iterating-updating-cursor-issue-108704#polonius`, `-57165#polonius`, `-63908#polonius`. No
regressions: `borrowck_accepts_the_standard_library` ok (non-alpha path only pushes one `u32` per edge),
`check_pass_tests_are_accepted`: only the three known failures.

Remaining polonius entries (not got): `alias-liveness/*#polonius_alpha` (E0515/E0597 from hidden
lifetimes in opaque/GAT/RPITIT results: needs the opaque-type liveness of step 2, not Polonius),
`gat-outlives-env#polonius_alpha` (extra E0499: the GAT-in-environment edge is global in this model),
`issue-46589#polonius` (E0499 with a loan held through a reassigned slot: needs content kill on
reassignment), `lending-iterator-sanity-checks`, `nll-legacy-unnecessary-error` (`legacy` revisions).
Next: kill origin contents on reassignment of a local, point-tag the closure and GAT edges, then a
sensitive E0521 check.

### Polonius, second round

The first version was too strict: `-Zpolonius=next` still reports errors that depend on a
*dead* origin holding a loan. Rule added (found by trying; it matches the expected output of six
tests): an origin that holds the loan at a point but is not live there still reaches live origins
through the location-insensitive subset edges (the global graph), so the loan is live if such an
origin's reach contains a live origin (`nll/issue-46589`: the scrutinee's origin is dead in the `None`
arm, but reaches the live inner region of `*other` through the `Some` arm's edges). The reach does not
go through universal regions or the return place (that would undo the position-dependent case,
`polonius-smoke-test` `position_dependent_outlives`, the `else` branch). For escapes (E0515/E0597) it
does reach universals, which is what the `alias-liveness/*-hide-lifetime-*-for-swap#polonius_alpha`
entries need (the solver did find them in shadow mode; the first Polonius path dropped them because the
loan was only on the returned path, in a dead origin).

Entries removed: `nll/issue-46589#polonius` and the five `alias-liveness/{gat,rpit,rpitit}-hide-lifetime-*-for-swap#polonius_alpha`.
Polonius entries left: `gat-outlives-env#polonius_alpha` (extra E0499@39: the
`T::Changes<'a,'b>: 'b` where-clause is not read; the same cause as the NLL revisions, not a Polonius
matter), `lending-iterator-sanity-checks` (`polonius`, `nll`, `legacy`: drop-liveness of an associated
type's value), `nll-legacy-unnecessary-error#legacy`. Not done: clearing contents on reassignment (not
needed once the dead-origin rule was found), point-tagging closure/GAT edges, a location-sensitive E0521
(the check is still insensitive).

Table (`shadow_todo_table.py`, whole todo list, shadow mode, after this round): 71 entries with errors to
fix, 4 completely done by the solver; missing errors found, by code: E0515 1/9, every other code 0/n
(E0499 0/11, E0502 0/6, E0505 0/7, E0506 0/10, E0521 0/13, E0597 0/30, E0716 0/6); extra errors avoided:
E0499 3/3, E0716 5/5, E0597 0/8. The script's counts are dominated by the NLL revisions; the polonius
entries it covers are the list above.

Refinement of the dead-origin rule (needed by three check-pass tests that polonius accepts:
`location-insensitive-constraints-issue-70044`, `nll-legacy-unnecessary-error`,
`nll-problem-case-3-issue-58787`): for conflicts the chain from the dead origin to the live one must
(a) end in an *invariant* slot (an equality is location-insensitive), (b) use at least one edge made on
another path than the access point `q` (neither reaching `q` nor reached from it), after which
later edges (reached from `q`) may follow, and (c) skip edges made at a point that reaches `q` or at `q`
(already applied sensitively on the way). Escapes (E0515/E0597) use the unrestricted insensitive reach.
Found by trying these three tests; no rustc source was read, so the rule is a fit to the expected output
and may be wrong on programs outside the test list.
