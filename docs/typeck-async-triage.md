# Async and delegation leftovers (night16-f)

| Test | Cause | State |
| --- | --- | --- |
| `async-await/async-drop/ex-ice1` | `core::future::async_drop(..)` names a private module: rustc says E0423 (no such function, a module exists in another namespace) as well as E0603 | fixed: resolver adds E0423 for a value path whose last name is only in the type namespace |
| `async-await/async-drop/open-drop-error2` | the hidden type of `-> impl Sized` is unsized (`*"abc"`): E0277 at the written return type | fixed: str, slice and dyn hidden types of a function's `impl Trait` return |
| `pattern/issue-88074-pat-range-type-inference-err` | E0282 in `bar` was dropped by `quiet_ambiguity` because of the E0029 in `foo` (another body) | fixed: E0029 is a body error and does not hide ambiguity elsewhere |
| `async-await/async-error-span` | E0282 in `foo` is hidden by the E0277 at the signature of `get_future` (another item) in `quiet_ambiguity` | open: needs a rule for errors of other items that do not taint this body |
| `async-await/issue-70935-complex-spans` | auto traits (Send/Sync) through closures in async blocks | night16-e-auto |
| `async-await/recurse-ice-129215` | not in the test tree | none |
| `delegation/*` (inherent-impls-recursive, method-probe-self-ty-infer-var, correct_body_owner..., self-mapping-output-*) | delegation bodies with `Self`-mapped outputs, privacy of the block's `S` literal (E0451), E0186 for a reused item that mismatches the trait | open |

Delegation "regressions" (default-functions, explicit-paths-pass, glob-override, self-coercion, self-mapping-output-from-wrap): still fail on the integration head; the missing-target `fn()` fallback in `ty/collect.rs` was narrowed to plain paths (no qualified self, no glob or group) but this did not change them, so they come from elsewhere in the delegation checking (`FnCtxt::delegation`).
