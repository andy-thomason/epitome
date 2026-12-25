# Closure region requirements in the borrow checker (scoped design)

Not a region solver. A closure body is checked alone (`cfg.closure`); what it
needs of regions it does not control is recorded as a *requirement* and
checked where the closure is passed on. Code: `borrowck/loans.rs`
(`closure_regions`, `closure_requirements`, `check_closure_requirements`,
`Loan::region`, `Req`, `Cx::reqs`).

## Vocabulary in our model

We have loans and slots, not region variables. So:

- A *region name* is a `sig::Region` taken from the closure's declared
  parameter types (`hr_tys`, read from the callee's `F: for<'x> FnMut(..)`
  bound): `Bound(n)` is a `for<'x>` region (the caller cannot name it);
  `Param(n)` is a region of the *callee's* signature (`'a` of
  `establish_relationships<'a, 'b, F>`), a *free* region of the closure.
- On entry each slot of a parameter whose declared region is `Bound` or
  `Param` holds one *ignored* loan whose `region` field names it
  (`closure_regions`; the existing `universal` loans of batch A get the
  field too). Flow tracking then carries "this value is of region `'x`"
  for free: `cell_x.get()` returns a value holding the loan of `'x`.
- A *requirement* is `longer: 'static` with a set of alternatives
  (`Req { alts, node }`): one of the callee-named regions `alts` must
  outlive `'static`. `node` is where the body made the need (the error
  line). We keep nothing between two free regions (see "Later").

## Deriving them in the body

At each call in a closure body (`closure_requirements`), using the callee
signature (`desc`) and `Cx::invariant_slots`: for every slot `s` that is
invariant (inside `Cell`, `&mut`, ..) and holds exactly one named region `M`,
and every other slot `t` the signature ties to it (same region or type
parameter: `Cell::set(&self, T)`, `demand_y(&Cell<&'y u32>, &'y u32)`) holding
named region `L`: the call needs `L: M`. Known facts, from the declared types
(`&'r T` gives `g: 'r` for every `g` in `T`) closed transitively, discharge it.
Otherwise, with `M' = 'static` if `M` is `for<>` (we approximate the shorter
end, as rustc does), else `M`:

| longer `L` | shorter | result |
|---|---|---|
| `Bound`, no known free lower bound | free | E0521 "escapes outside of closure" at the call (comparing-against-free case 1) |
| `Bound`, with free lower bounds `g..` | any | `Req { alts: g.., ..}`, `g: 'static` (no-bound, wrong-bound) |
| free `'a` | `Bound` | `Req { alts: ['a] }` (comparing-against-free case 2) |
| `Bound`, no bound | `Bound` | nothing (rustc: codeless "may not live long enough"; we accept) |
| free | free | nothing (needs relations) |

Summary per closure: `Cx::reqs[closure] = Vec<Req>`. Closure bodies are
checked before other bodies (mod.rs) so the summary exists when the creator
is.

## Checking in the creator

At a call that passes a closure (`check_closure_requirements`), the
callee's `Param(n)` regions are mapped to what the call gives: the loans in
the slots of the *other* arguments whose signature region is `Param(n)`.
For each requirement, an alternative fails if its mapped loans include a
`universal` loan (the creator's own parameter region, not declared
`'static`: E0521 "escapes outside of the function" at `node`) or a borrow of
the creator's data (the existing `flag_static`: E0597/E0716 at the borrow).
The requirement fails only if every alternative fails; an alternative with
nothing mapped holds. The same loans are what the existing 'static
call checks use, so a new error is only ever one that an explicit
`T: 'static` bound would have given.

## Accepting

Only loans carrying `region` take part, found only via flows already tracked;
no sets, no guessing about lengths. Missing facts only ever cause *fewer*
requirements except in the `Bound`-vs-free closure error, which relies on the
declared parameter types being all the closure knows (the callee's own
where-clauses on `'x` cannot be written in a `for<>` bound). Not covered ->
nothing reported.

## Result

Fixed: `propagate-approximated-shorter-to-static-{no-bound,wrong-bound,comparing-against-free}`.
`ui_borrowck_todo.txt` loses those three lines; no regressions in the fast run.

## Not reached, and why: `propagate-multiple-requirements` (E0597@15)

The closure's parameter types are bare type parameters (`F: FnOnce(S, T)`,
`S`, `T` inferred from the closure *and* from the other arguments), and the
requirement is a *local* loan (a capture of `local_arr`) flowing by
assignment (`z = &local_arr`, `*out_val = &local_arr`) into a slot of one
of them. Needed beyond this design:

1. detect requirements from plain stores, not just calls (a final-state
   scan of parameter slots for loans of the capture, mapped to `Par(S, k)`);
2. a creator that knows `*out`'s inner region is `'static` from its
   *annotation* (`&mut &'static [i32]`). Types carry no regions, so the
   creator cannot tell a `'static` slot from any other; accepting that
   store would be required for valid code, and rejecting needs the
   annotation. It needs types (or slots) with region constants.

## Later

- Requirements as pairs between free regions, with a relation graph on the
  creator's side (`'a: 'b` facts from signatures); closes the "free/free"
  row, `propagate-approximated-ref/val`, `region-lbr*`.
- Upvar regions as named regions (a captured variable's slot): `escape-upvar-*`.
- Nested closures: a closure's requirement on a region of its own creator
  that is itself a closure's parameter is passed up (summary composed).
- Region constants from annotations in slots would make the 'static
  checks exact and finish the multiple-requirements case.
