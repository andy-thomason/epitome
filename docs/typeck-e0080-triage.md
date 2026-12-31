# E0080 todo tests, triaged by cause

State after the night8-l-postmono branch (heap model, post-mono `const {}`,
`static mut` reads, dangling references in final values). 62 lines in
`tests/ui_typeck_todo.txt` named E0080 before; 11 now pass (marked DONE).

| Class | Tests | Needs |
|---|---|---|
| DONE heap intrinsics | `consts/const-eval/heap/{alloc_intrinsic_errors,dealloc_intrinsic_duplicate,dealloc_intrinsic_incorrect_layout,make-global-other}` | `heap_op` in `lower/image.rs`: `const_allocate`/`const_deallocate`/`const_make_global` lowered to `epitome.const.ptr.heap.*` calls when `const_eval`; align power of two, layout match, double free, make-global of non-heap or twice, freed or unglobalised heap in the final value. Remaining heap gap: `ptr_made_global_mutated` (write to global heap gives Unsupported, not E0080), `alloc_intrinsic_uninit` final-value check is done but its harness expectation was clean (see batch.rs 64bit.stderr fallback) |
| DONE post-mono `const {}` in generic fn | `inline-const/required-const`, `inline-const/const-expr-generic-err` | `eval.rs`: each `Item::Fn(d, args)` of the mono set with a `ConstBlock` is evaluated at its args |
| DONE dangling reference in final value | `consts/dangling-alloc-id-ice`, `consts/dangling-zst-ice-issue-126393` | dead stack block reachable from the result |
| DONE `static mut` read | `consts/no-ice-from-static-in-const-issue-52060` | `Job.mutable`: set of `static mut` globals, loads from them are errors |
| Post-mono, other forms | `structs/default-field-values/post-mono` (both), `structs/default-field-values/invalid-const`, `generic-const-items/unsatisfied-evaluatable-bounds`, `const-generics/generic_const_exprs/{simple_fail,from-sig-fail,type-alias-bounds#neg}`, `const-generics/issues/issue-100313`, `coherence/const-errs-dont-conflict-103369`, `checked-type-alias/*` | field defaults and `generic_const_exprs` anon consts evaluated at use with args (a new Target kind, like `ConstBlock` but rooted at the struct literal / type use) |
| Impossible or trivial bounds ("entering unreachable code") | `layout/*` (3), `traits/trivial-const-with-impossible-bounds`, `generic-const-items/trivially-unsatisfied-bounds` (2), `traits/next-solver/opaques/wrong-typing-mode-ice-1` | layout or lowering of a type that only exists under impossible where clauses must become a panic, not an Unsupported |
| Pointer provenance / fragments | `const_transmute_type_id*` (6), `ptr_fragments_mixed`, `ub-invalid-values`, `issue-64506` (zero-variant enum field in union), `mutable_memory_validation`, `ub-write-through-immutable`, `const-ptr/forbidden_slices` (E0308 extra) | `TypeId` as pointer-with-provenance value; more validity rules in `validity.rs` |
| Intrinsic semantics | `const-ptr-is-null` (null-ness undeterminable), `slice-index-overflow-issue-130284`, `c-variadic-fail`, `const_fn_ptr_fail2`, `ctfe-tail-call-panic`, `asm/fail-const-eval-issue-121099`, `simd` | per-intrinsic checks in `image.rs` |
| Miri-unleashed / extra-ub | `consts/miri_unleashed/*`, `extra-const-ub/detect-extra-ub#with_flag`, `missing_span_in_backtrace` | flag-driven checks; only partly present in `static_self_access` |
| Extern types / unsized | `issue-91827-extern-types-field-offset`, `validation-ice-extern-type-field`, `statics/unsized_type2` | layout of extern type fields |
| Reflection | `reflection/{trait_info_of_too_big,variant_index_out_of_bounds}` | `reflect.rs` argument checks |
| Not E0080's: other codes wrong | `any/hrtb*`, `any/try_as_dyn_generic_trait` (extra E0277), `cast/func-pointer-issue-140491` (E0605), `consts/const-integer-bool-ops` (E0308), `type/pattern_types/{nested,reverse_range}` | typeck work |
