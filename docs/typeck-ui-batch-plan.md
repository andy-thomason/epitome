# Plan: fixing the typeck UI failures in big batches

Starting point (main + #513, 2026-12-30): std type checks and borrowck-checks
clean. `epitome-rustc/tests/ui_typeck_todo.txt` lists 1334 tests that do not
pass: 876 "no diagnostics" (rustc reports an error that Epitome misses) and
452 "wrong diagnostics" (a different code or line).

Missing codes, by tests (a test may miss several):
E0277 545, E0080 350, E0308 241, E0658 182, E0282 49, E0107 30, E0433 23,
E0599 21, E0119 17, E0133 16, then a long tail of under 15 each.
Tests missing exactly one code: E0277 295, E0308 126, E0080 115, E0658 67,
E0282 38, E0599 16, E0119 16, E0107 12.

## What a batch is

The cost is the build (about a minute with the incremental cache, much more
when the suite runs after it), not the editing. So work in rounds:

1. **Triage without building.** With the debug binary already built, run
   `target/debug/epitome-rustc --typeck --edition <ed> file.rs` on a whole
   cluster of todo tests (a shell loop over the todo lines) and write down,
   per test, the line rustc expects (`.stderr` next to it) against what
   Epitome says. Group by cause. Nothing is rebuilt in this step.
   Better, one process for the whole cluster: `target/debug/epitome-rustc
   --batch list.txt --std --typeck --expect` (a path a line, `file.rs#rev`
   for a revision) loads `std` once and prints `path: E0308@12 ...`, or
   `PASS` / `FAIL (missing ..; extra ..)` with `--expect`; 647 todo tests
   take about 75 s, 50 tests 1.7 s against 83 s one by one. A test that
   crashes or hangs is found by halving and printed as `CRASH` / `TIMEOUT`.
2. **Pick 5 to 10 independent fixes** that touch different functions or files
   (so they do not interact), most tests per fix first.
3. **Implement them all, then build once.**
4. **Check once**, in this order, stopping at the first failure:
   - `EPITOME_UI_FILTER=<cluster dir>` run of the cluster (seconds);
   - std typeck (`--test typeck_accepts`, about 40 s);
   - std borrowck (`borrowck_accepts_the_standard_library`, about 20 s);
   - the check-pass subset (`check_pass_tests_are_accepted`, 100 to 300 s):
     no test off the allowed list may start failing;
   - the typeck suite (`typeck_expected_errors_are_found`, about 3 min), once
     per batch, to bless.
5. **Bless and commit.** `EPITOME_UI_BLESS=1` rewrites the todo lists; read
   the diff: lines may only be removed, or reworded, never added for a test
   that used to pass. One commit per batch, one PR per batch (never to main
   directly; merge `origin/main` in, never rebase).

Rules from the run policy: `EPITOME_RUST=/home/amy/rust-lang` set, `timeout`
on every run, one cargo command at a time, `--test-threads=2`, build with
`--no-run` first, the full UI suites no more than once an hour.

## Order of work

Highest yield for least risk first.

1. **E0658, feature gates (182 tests, 67 single-code).** Mostly a table:
   `typeck/gates.rs` lists a gate per feature; the tests are features used
   without `#![feature]`. One data-driven pass fixes dozens.
2. **E0080, constant evaluation (350 tests, 84 in `consts/`).** Overflow,
   out-of-bounds and panics in `const` and `static` initialisers: check what
   `consteval.rs` evaluates, and report when it hits an error. Watch for the
   debug-build overflow class of bug fixed in #513.
3. **E0277 (545 tests, 295 single-code).** The largest cluster; split by
   directory: `traits` 75, `type-alias-impl-trait` 25, `associated-types` 22,
   `async-await` 20, `impl-trait` 19, `const-generics` 16. Sub-causes to look
   for: unsatisfied bounds on calls, `Sized`, auto traits across `async`,
   `?` conversions, closures' `Fn*` kinds.
4. **Wrong code at the right line** (extra E0308 or E0277 where rustc says
   something else, e.g. `any/hrtb.rs` wants E0080 and gets E0277): fix the
   choice of code, not the detection.
5. **E0308 (241 tests; `const-generics` 33, `typeck` 14, `traits` 11).**
6. **E0282 inference (49)**: report ambiguity at the end of a body.
7. **Tail:** E0107, E0433, E0599, E0119, E0133, E0423/E0425/E0432, E0046.
   Each is a handful of tests; batch several per round.

## Stopping rules

- A fix that makes the check-pass subset or std typeck regress is reverted,
  not patched around, and written up in the notes file.
- A cause that needs a redesign (trait solver, region checking) is noted in
  `docs/` with its tests and skipped.
- Leave a notes file per round in the scratchpad (test, expected, got,
  cause) so the next round does not repeat the triage.
