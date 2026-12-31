# Triage of the remaining typeck todo tests: traits, associated types, coercion, pattern, type, typeck

Counts are of todo lines (revisions count separately) when this was written (132 lines).
"Done" marks what the night10-u-misc branch fixed.

| Class | Lines | Tests | Status |
|---|---|---|---|
| Trait-object upcasting checked by definition only: arguments and bindings of the supertrait ignored (`dyn Foo` to `dyn Bar<usize>`, `Assoc = ()` vs `i32`) | 8 | traits/trait-upcasting/{illegal-upcast-from-impl x2, inference-behavior-change-deref, multiple-occurrence-ambiguousity, higher-ranked-upcasting-ub x2, type-checking-test-1 x2, -2}, next-solver/coercion/upcast-wrong-substs | Done for 5 (`unsizes_to` in traits.rs elaborates the source's bounds); the E0605 casts (cast path does not use `unsizes_to`) and higher-ranked ones remain |
| Operator with a parameter on the left whose single bound names the right side (`Self: Add<Output=Self>`, `rhs: T`) | 1 | type/type-params-in-different-spaces-1 | Done |
| Pending bounds not applied between call arguments (`T: Convert<?U>` with one impl) | 1 | traits/multidispatch-bad | Done (`check_each_arg` runs `process_pending`) |
| Dyn object whose supertrait binding mentions `Self` still needs that binding (E0191) | 1 | traits/object/with-self-in-projection-output-bad | Done (`unspecified` in coherence.rs) |
| Tuple-struct pattern of another type: E0023 besides E0308 | 1 | pattern/issue-67037 | Done |
| next-solver only diagnostics (normalize-param-env, find-param-recursion, leaking-vars, root-region, opaques in typing modes) | 14 | traits/next-solver/*, error-reporting/leaking-vars | Open: needs the solver's goal ordering, no general rule found |
| const traits: bounds, entailment, stability (`[const]` on unstable traits, item-bound entailment) | 6 | traits/const-traits/* | Open: E0658 const-stability of library traits and entailment of const item bounds |
| default_auto_traits (extern types, `?Leak` in traits and dyn) | 3 | traits/default_auto_traits/* | Open: experimental flag, needs lang `default_trait1` support in bounds |
| Deref patterns: literal patterns against smart pointers, exhaustiveness (`deref!(..)` constructors) | 4 | pattern/deref-patterns/* | Open: `pat` peels only constructor patterns; `exhaustive.rs` has no deref constructor |
| Inherent associated types: privacy (E0624), stability (E0658), WF of bounds (E0277), projection errors | 10 | associated-inherent-types/* | Open: no path in `privacy.rs` for type paths; bounds on IAT impls not checked |
| Unsized projection in impl with `where Self: Sized` assoc type: no E0046 for the missing type, E0277 on use | 3 | traits/trivial-unsized-projection* | Open |
| Impl-bound projection normalised through the impl where a supertrait bound should win (`impl Encoder for T where T: SubEncoder`) | 2 | associated-types/issue-54108 | Open: the lowering of `Self::Size` in impl signatures (ty/lower.rs) picks the impl's value; an attempt to change `project` only moved E0369 to E0308, reverted |
| E0277 reported where rustc says E0308 or the reverse (coercion fudging, obligation vs mismatch ordering) | 12 | coercion/fudge-inference/*, typeck/issue-116864, bad-index-due-to-nested, type-unsatisfiable, ... | Open |
| Pattern types (`pattern_types`), E0080 vs E0277/E0600 | 3 | type/pattern_types/* | Open |
| E0282 expected (inference failures not reported) | 8 | coercion/closure-in-array, pattern/issue-88074, resolve-impl-before-constrain-check, ... | Open: covered by the E0282 PR, remaining need per-case fallback rules |
| Miscellaneous single causes (derive duplicate name E0782, trait alias `Self::Res` E0220, E0618, E0592 object dedup, E0119 coherence) | rest | various | Open |
