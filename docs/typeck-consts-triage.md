# `consts/` and `const-generics/` todo lines, by cause

- **Const-eval errors the evaluator does not model (E0080):** `miri_unleashed/{abi-mismatch,assoc_const,drop}`, `const_fn_ptr_fail2` (`-Zunleash-the-miri-inside-of-you`: calls to non-const functions, ABI mismatch, non-const drops), `ub-slice-get-unchecked`, `validation-ice-extern-type-field`, `no-ice-from-static-in-const-issue-52060`, `detect-extra-ub#with_flag`, `issue-100313`, `type-alias-bounds#neg`. The unleash ones are found by syntax in `lower/eval.rs`; the UB ones need the evaluator to check validity.
- **Errors said elsewhere that silence others:** `array-len-mismatch-type` (E0277 after a bad length), `const-integer-bool-ops` (E0080 after an error-typed constant), `required-consts/collect-in-dead-fn-behind-assoc-type` (extra E0308).
- **Inference in constants:** `size_of-requires-type-annotation-in-const`, `issue-105608`, `unconstrained_impl_param` (E0282), `macro-const-arg-infer`.
- **Const generics, generic_const_exprs:** `opaque_type`, `opaque_types2`, `size_of-dyn-trait-2`, `issue-79674`, `issue-69654`, `const-arg-coherence-conflicting-methods`, `normalize-before-const-arg-has-type-goal`, `unsizing-wfcheck-issue-126272`, `ice-unexpected-inference-var-122549`, `77919`.
- **Crash:** `transmute-size-mismatch` (a `custom_mir` body's statements were type checked, and a node past the token list broke a gate): fixed.
