# bilbo: incomplete features in Epitome

From the "Not done" notes in `crates/compilers/epitome-rustc/docs/design.md`, the todo files, and what turned up while finishing proc macros. Roughly by how much each matters.

1. ~~**Unwinding and backtraces**~~ — done (#372): panics unwind, drops run, `catch_unwind`, aborts like rustc (double panic, `extern "C"`), JIT hosts unwind. Backtraces are frame addresses only (no names or lines: needs `addr2line`/`object` and DWARF).
2. **Trait-solver gaps behind the typeck failures**
   - `ui_typeck_todo.txt` has about 2,070 entries; check-pass has 30 failing, 13 of them "type annotations needed".
   - The depth-limited design (where-clause depth, projection ordering, method probing) looks like the cause of many of them.
3. **Borrow checker**
   - `ui_borrowck_todo.txt` has 423 entries, including false positives that reject valid code.
   - Moving out of a closure's captures isn't handled (`design.md:1034`).
4. **Macro hygiene and token fidelity**
   - `macros/issue-34171` (invisible groups for `$x:tt`), `nested-macro-rules-edition` (per-token edition), `mod x;` in macro output.
   - Call-site spans are approximated; `Span::parent()` returns `None`.
5. **Unlowered std functions** (each is a trap at run time)
   - `Path::components` (`parse_single_component`: literal pattern of a type in memory).
   - `io::Error::from_raw_os_error` (shorthand field without a local).
   - `Custom`'s `Debug` (`dyn` upcasting).
6. **Targets**
   - GPU backend (gfx1151) only assembles; pointers and the rest not done (`design.md:1602`).
   - x86 missing: AVX-512 FP16, AMX, Key Locker, SHA-512, SM3, SM4, rdrand, rdseed (AVX-512 proper is done).
   - Arm missing: SVE/SME, SHA-512, SM3, SM4, `fmlal`.
7. **Test infrastructure**
   - One process, many threads for the UI suites: blocked by trait-impl leakage between tests and crash isolation.
   - `epitome_as_and_clang_agree` unverified.
   - E0614/E0615 results depend on the batch they run in.
8. **128-bit (and larger) integers on x86** — not fully tested through lowering and codegen. Found so far (by the core tests, `epitome-rustc --test`): `u128::MAX` as a constant was evaluated as `i128::MAX` (fixed in the const evaluator); `carrying_mul`/`carrying_mul_add` are lowered by hand at 128 bits (`mul_add_128`) and need checking against known values, signed and unsigned, with every carry; 128-bit `/`, `%`, shifts, `count_ones`, `leading_zeros`, `from_str_radix`, float conversions and `i256`-style widening (`wide_mul`) are untested. To do: a differential test of every 128-bit operation, against rustc's results, at `-O0` and `-O2`, on random and edge-case values (0, 1, -1, MIN, MAX, powers of two, 2^64 +- 1), through lowering, the optimiser and x86 codegen.
9. **`async` functions and blocks, `async` closures, `gen` blocks** — typeck knows their types, but lowering rejects them (`lower/body.rs`: "`async` and `gen` blocks are not supported yet"; "no layout for {async block}"). Needs: the state machine (a struct of the state and the locals live across each `.await`, with a `poll` that resumes it; `gen` and coroutines the same way), layouts with niches, drop glue per state and unwinding out of a poll, and pinned self-borrows. A first version could take blocks that hold no borrow across an `.await`. Blocks 6 of the core tests directly (`future`, `pin_macro`) and the `Future` projections in `iter`.
10. **Memory use: compiling on small machines** — the compiler needs far more memory than it should: the whole core test crate (about 1,500 tests) is a build that has been killed at 50 GB, where a small machine has 8 or 16. To do: measure where the memory goes (each optimiser thread has its own copy of the module; the IR, the machine code and the typeck tables for every instantiated function are kept at once), make the data structures as small as possible (smaller ids and instructions, shared types, interned strings and constants, no copies of function bodies that are only read), and compile in pieces (functions streamed through lowering, optimisation and code generation, and their memory freed, rather than all held to the end). Allocation failure should not be fatal: where a task cannot get memory, it should be able to wait (the task polls `Pending` when an allocation gets an out-of-memory and is woken when memory is freed, so that a scheduler can run the others and finish the ones that free their memory), as an asynchronous allocation, and not abort. The same machinery would let the compiler run in a memory limit given on the command line (`--memory 4G`), as `--threads` limits its threads.

Next: the solver depth problem (drives many typeck entries).

## Progress (UI todo entries left)

Counted at 359d01c (merge of #373): typeck 2072, check-pass 37, borrowck 420 (2,529 in all).
Rate while working on E0277 (first 22 minutes): about 17 fixed per hour, so about 150 hours for everything at that pace. The fixes are long-tail (one mechanism per three to ten tests), and some of the rest need nightly-only features.

## Found while working the solver list
- **Traits in scope for method calls.** `s.abc()` finds a method of any trait of an accessible crate, whether or not the trait is imported (`can_use` checks crates only). rustc gives E0599 unless the trait is in scope (a `use`, a glob, `use T as _`, the prelude, an enclosing block's `use`, macro hygiene). About 20 typeck tests wait on it (`suggestions/use-placement-typeck`, `hygiene/trait_items`, `imports/issue-114682-3`). Risky: a wrong scope rule rejects valid code, so it needs a run over all of std first.
- **Unresolved names cascade.** Type errors after an unresolved name in a signature (`projection-error`) still leak; the filter keeps E0308 and E0061 beyond the name's column.

## Temporary measures to remove once all the UI tests pass
These keep the suites quick or stop one case spoiling others; each should
go, with the real fix, when the todo lists are empty:
- Borrowck `loans::check` skips bodies over a size limit (`MAX_LOANS`, and
  blocks x locals, now 40M): analyse every body, and make the analysis fast
  enough that no limit is needed.
- Borrowck dataflow `flow()` stops after 40 passes.
- `quiet_ambiguity` in `typeck/mod.rs` drops E0282/E0308/E0277 after other
  errors by file or line rules, standing in for real error recovery.
- A `&mut` is treated as `Copy` in the move analysis (reborrow) except in
  the places named (type-parameter arguments, closure captures, patterns);
  typeck should record the reborrow adjustments and the analysis use them.
- Or-pattern guards are lowered twice to stand for one run per alternative.
