# Triage of todo lines that miss E0277 (night14-b)

110 lines miss only E0277 with nothing extra; the rest also have other codes. Causes, by size.
"Done" marks what this branch fixed (9 lines).

| Cause | Tests | Rule needed | Size | Status |
|---|---|---|---|---|
| A value or place must be `Sized`: assignment target, `yield` operand, `offset_of!` field | dst/dst-bad-assign{,-3}, coroutine/sized-yield, feature-gate-offset-of-slice | push the type onto `sized_written` at those sites | 4 | Done |
| Where clauses of lazy type aliases (`checked_type_aliases`) hold at each use | checked-type-alias/{trailing-where-clause, extern-crate-has-lazy-type-aliases x2} | `TyCtxt::alias_uses` records uses, `wf::check_items` judges them where the alias's crate has the feature | 3 | Done |
| `Tuple` builtin trait on a number, struct or reference | tuple/builtin-fail, offload/non_tuple_args | `unmet` no longer skips `tuple_trait` for those types | 2 | Done |
| Unsized arguments/places not at a sized site: `f(*slice)` through a fn pointer, block/if/match yielding `*foo()` as an argument, closure params of `[str; _]`, `[()]` default param | unsized-locals/*, closures/missing-body, generics/issue-61631, higher-ranked/well-formed-aliases, dyn-coerce-unsized-ice | WF of argument expressions that are not places; default-param WF | ~7 | Open |
| `Copy`-family bounds of builtin impls: `Reborrow` fields, unsafe binders, `[const]` traits, closure captures | reborrow/*, unsafe-binders/*, contracts/*, traits/const-traits/*, consts/* | check supertrait-like bounds of lang impls | ~9 | Open |
| Auto-trait leakage (Send/Sync/Unpin) through async blocks, coroutines, `dyn`, unions | async-await/issue-67893, issue-70935, auto-traits/hashmap-send, coroutine/static-not-unpin, unsafe-fields/auto-traits | auto traits of coroutine witnesses and closure captures | ~7 | Open |
| Bounds on associated-type projections (`<T as X>::U: Clone`, GAT, `normalize-param-env`, dropck) | associated-types/*, dropck/*, wf/issue-103573, next-solver/normalize/* | judge projection bounds under binders | ~12 | Open |
| Obligations in written types with inference holes (`S<_>::T`, `Alias<_>`) | associated-inherent-types/unsatisfied-bounds-inferred-type, generic-const-items | judge after inference | 3 | Open |
| `Iterator`/`FnOnce`/`Debug`/`From` on concrete types with no impl, hidden by lenient `unmet` (`Fn` skipped for fns, `?` conversions) | traits/issue-50480, suggestions/suggest-remove-refs-5, delegation/*, termination-trait, impl-trait/*, type-alias-impl-trait/* | narrower leniency in `unmet` | ~20 | Open |
| next-solver only, `do_not_recommend`, experimental flags | traits/next-solver/*, diagnostic_namespace/*, default_auto_traits | see typeck-traits-triage.md | ~15 | Open |
