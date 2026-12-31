# Region subtyping in typeck (design, feature 4)

Status: first slice implemented in `crates/compilers/epitome-rustc/src/typeck/hr.rs`.

## 1. What the checker does for regions today

- `ty::Ty` has no regions. `TyKind::FnPtr(SigId)` keeps inputs and output but not which
  lifetimes are bound (`for<'a>`, or elided in a `fn(&u8)`), which are `'static`, or which
  are shared between positions. Unification of two function pointers is therefore plain
  structural equality, and every coercion between them succeeds.
- Regions are read again from the source by `regions::sig` (`fn_regions`, `annot_ty`,
  `item_ty`): an `RTy` is the structure of the type with a `Region` at each place, with
  `RTy::FnPtr(binder, inputs, output)` for function pointers. `regions::variance` gives the
  variance of every generic parameter of the structs, enums, unions and aliases.
- The borrow checker uses these (loan based, `borrowck/`), but only for what flows into a
  slot. Nothing compares the *types* of two function pointers modulo regions, so every
  test whose only error is "this fn pointer is not a subtype of that one" reports nothing.

## 2. The minimum model that clears the most tests

Only function pointer types need a model: every failing test of the group is of the form
"a value of fn pointer type A is used where B is wanted" (directly, under an invariant
constructor such as `Cell<_>`, or as the arms of a `match`).

Atoms (the `Region` of an `RTy`, seen from one side of the comparison):

| atom | meaning |
|------|---------|
| `E(i)` | a lifetime the *subtype's* binder introduces: chosen by the caller (existential) |
| `P(i)` | a lifetime the *supertype's* binder introduces: any (placeholder, universal) |
| `Static` | `'static` |
| `F(n)` | a named lifetime of the enclosing item: unknown relations to anything but itself |
| `U` | anything else (elided in the body, unknown): no constraint is made |

`got <: want` for two function pointers (same arity) holds iff the constraints
"`want_arg : got_arg`" for each argument region position and "`got_ret : want_ret`" for
each return position (flipped when the position's variance is contravariant, both ways under
an invariant one) have a solution for the `E`s given arbitrary `P`s. For each `E` that is a
set of lower bounds `L` (`l : E`) and upper bounds `U` (`E : u`); a solution exists iff
every `l : u` holds, where `x : y` is provable only for `x == y` and `x == 'static`.
A relation between a placeholder and anything else is *certainly* false; between two
different `F`s or an `F` and `'static` it is unknown and never reported.

Equality (invariant positions, and match arms) is the subtype relation both ways with every
inner constraint made two-sided: `for<'a> fn(&'a u8, &'a u8)` and `for<'a, 'b> fn(&'a u8,
&'b u8)` are each a subtype of the other but not equal.

Which expressions have a known region type (`RTy`): a local with a declared type (`let x: T`,
a parameter), a path to a function item (late bound lifetimes become binders), a call of a
function whose return type holds no regions of its own parameters, a cast `e as T`, a
block's tail, and a path with turbofish arguments substituted into the callee's generic
parameters. Everything else is unknown and not checked. Checked places: `let p: T = e`,
call arguments of paths to functions, `e as T` is a coercion too, the arms of a `match`
(equality), and `#[eii]` implementations against their declaration.

Nothing is reported unless both sides' types are known and some constraint is *certainly*
false, so the standard library (which type checks today) stays clean by construction.

## 3. Test by test

Cleared by the model (slice 1): `nll/relate_tys/{fn-subtype, hr-fn-aaa-as-aba,
hr-fn-aau-eq-abu, universe-violation, trait-hrtb?}`, `lub-glb/old-lub-glb-hr-{eq,noteq1,
noteq2}`, `higher-ranked/subtype/hr-subtype` (3 revisions), `regions/regions-fn-subtyping-
return-static-fail`, `eii/static/subtype_wrong`, `higher-ranked/higher-ranked-lifetime-
equality` (needs a call of an associated fn with the turbofish).

Left (not region subtyping of fn pointers): trait-solver cases (`E0277` with higher-ranked
projections, `normalize-under-binder`, `hrtb-higher-ranker-supertraits*`), E0599 with HRTB
method probing, closure signature inference with lifetimes (`regions/higher-ranked-
implied`), E0521/E0621 (borrowck), `nll/issue-57362*` (method probing with fn pointer
impls), `lifetimes/*mismatch*` (needs regions of references: a full region solver, see
`docs/borrowck-region-solver.md`).

## Higher-ranked bounds on caller parameters (night12-a-hrnext)

A callee predicate `for<'t> F: Foo<'t>` (written `F: for<'t> Foo<'t>` or
`where for<'t> F: Foo<'t>`, with the bound lifetime used in the trait's
arguments; the `Fn(&T)` sugar is excluded) asked of a caller type parameter
`F` of a plain `fn` needs the caller's own bounds to supply it. The rule
(`hr_bounds` in typeck/check.rs, a source-text check like `binder_bounds`):

- Collect the caller's written bounds on `F`, each marked higher-ranked or not.
- Close them over supertraits read from the trait's `Bounds` node: a supertrait
  is higher-ranked if it is written with `for<..>` using its lifetime, or if the
  bound it comes from is (`Baz: for<'c> Bar<'c>`, `Bar<'c>: for<'t> Foo<'t>`).
- If the demanded trait is not in the closure as higher-ranked, report E0277.
- Skipped when the demanded trait has a blanket impl, or the parameter belongs
  to an impl or trait rather than the fn.

Targets: higher-ranked/trait-bounds/hrtb-higher-ranker-supertraits and
-transitive. Not done: fn-pointer impl matching on `fn(&T)` (nll/issue-57362-1),
higher-ranked projection bounds (hrtb-doesnt-borrow-self-*), the `#next` E0282
group and constrain_in_projection*.
