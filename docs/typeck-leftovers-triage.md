# Typeck leftovers: cause table (night 18-b)

Fixed in this pass: `did_you_mean/issue-103909` (an `if A = B` assignment in a
condition is an E0308 whatever names fail in it: new `ErrorKind::CondNotBool`,
which the name-error line filter in `resolve/errors.rs` lets through),
`consts/issue-104768` (`const A: &_ = 0_u32;`: the type is lowered again with
holes for the body check, so the value is still checked after E0121).

| Test | Cause | Where to fix |
|---|---|---|
| `closures/generic-typed-nested-closures-59494` | we say E0282 on the outer closure's parameter; rustc reports the E0308 from the call `t7p(f, g)(((env, a), b))` against the closure's inferred tuple parameter | closure param inference: unify the call argument first, report E0282 only if still open at the end |
| `function-pointer/signature-mismatch` | array LUB of fn items to fn pointer with `_` in the cast target: we leave `&_` open (E0282) instead of the E0308 on element 3 | array element coercion to a fn-pointer target in `Kind::Array` |
| `error-codes/E0308-2` | `&'a (dyn DynEq + 'static)` vs `&'x (dyn DynEq + 'x)`: the supertrait `PartialEq<Self>` check for `impl Eq for &dyn` needs region equality | regions design (docs/typeck-regions-design.md) |
| `did_you_mean/casting-fn-item-to-fn-pointer` | line 8, `Vec::from([foo])`: rustc expects `[fn(); N]` through the only matching `From` impl; we pick `[fn() {foo}; 1]` and then say E0277 | expected-type from the single applicable impl, in `call` |
| `impl-trait/dyn-impl-type-mismatch` | (a) `check_needed` says E0277 for `let a: dyn Trait`, rustc stays quiet once the initialiser has E0308; (b) no E0308 for a `Struct` branch wanted as `dyn Trait` | drop the Sized error when the initialiser is wrong; coerce branch to unsized expectation |
| `coercion/fudge-inference/...149379-3` | fudging: the return type's object expectation must not propagate into argument inference | `call` expected-inputs |
| `typeck/issue-116864`, `normalize-under-binder/issue-62529-3` | argument coerced against a projection of an unresolved variable: rustc registers the `FnMut` obligation (E0277) instead of unifying (E0308) | `coerce` with projection target |
| `coercion/closure-in-array`, `expected-type-of-closure-...113776`, `issue-105608`, `resolve-impl-before-constrain-check` | our closure inference is more lenient; E0282 silenced by E0207/E0392 elsewhere | `quiet_ambiguity` + closure sig deduction |
| `methods/call_method_unknown_referent` | `ptr as &_` is unified eagerly in the cast code (`pointer_casts`): needs deferral so the method call sees `&?T` | `Kind::Cast` |
| `cast/issue-85586` | `a + 1` with `a` a general variable unifies `a` with the int (builtin-op shortcut at `both_prim`); rustc keeps a projection and the cast says E0282 at the operand | binary-op shortcut, risky |
| E0080: `consts/issue-64506` | union read into a zero-variant enum is a trap in const eval that is not turned into E0080 | `lower/eval.rs` |
| E0080: `const_transmute_type_id*`, `const_cmp_type_id` | `TypeId` needs pointer provenance fragments | const eval values |
| E0080: field defaults post-mono, `generic_const_exprs` anonymous consts | consts evaluated only at mono time | `constness.rs` |
| E0080: `asm/fail-const-eval-issue-121099` | `global_asm!` const operands are not lowered | asm lowering |
| E0080: c-variadic intrinsics | `va_arg` family not in const eval | `lower/eval.rs` |

Second pass: `impl-trait/dyn-impl-type-mismatch` and `methods/call_method_unknown_referent` fixed
(a method on `(p as &_)` / `Rc<_>` is E0282; a `dyn` binding's size error is dropped beside a mismatch;
`dyn` is a plain expectation for `if` arms). The FAILs of `--typeck --expect` over `did_you_mean/` and
`consts/` that are not in the todo (run-pass tests with `-O` or aux crates, E0080 from `promote_borrowed_field`)
fail identically with the binaries from before #613 (night17-c, night15-c): not a regression of the
out-of-bounds load check; they are harness-mode artefacts of the bare `--batch` run.
