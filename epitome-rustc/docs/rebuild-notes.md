# Rebuilding epitome-rustc faster: how we worked

Notes from the sessions that built the type checker, trait solver, borrow
checker, unwinding and proc-macro support. Aimed at someone (or some session)
starting a compiler like this from scratch.

## 1. Build order, with a differential test at each step

1. Lexer, then macro expansion, then name resolution.
2. Type checker and trait solver.
3. Borrow checker.
4. Monomorphisation, lowering, optimiser, codegen.

Test against the real thing from the first day:

- Compile programs with both Epitome and `rustc`, then compare output and exit
  codes (`run_vs_rustc`). It was the most useful single test.
- Compile the real `library/` (core, alloc, std) as rust-src from the start. A
  toy std hides most of the hard problems (projections, auto-deref, closures,
  `dyn`, const generics).

## 2. rust-lang's `tests/ui` is the specification

- Three suites (typeck, check-pass, borrowck) compare the error codes and line
  numbers we give with the expected `.stderr`.
- Each suite has a checked-in todo list. The harness fails if a listed test
  starts passing, and if an unlisted one fails. Progress is monotonic and a
  regression is a red test.
- `EPITOME_UI_FILTER="a|b"` or `@file` runs a subset. `EPITOME_UI_BLESS=1`
  rewrites the lists and only works on an unfiltered run.
- `EPITOME_UI_SHOW=file` appends `path: expected [...]; got [...]` per test.
  Use it, not eyeballing: the children's stderr is swallowed.
- One process loads std once per batch and batches run in parallel. Cold full
  run: about 67 s typeck, about 142 s for all five suites on a 16-core box.
- A todo line "no diagnostics (missing E0277@9)" can mean we gave fewer errors
  than expected, not none. "wrong diagnostics (missing ; extra ...)" means a
  cascade.

## 3. The fix loop

1. Dump failures as expected versus got.
2. Group them by shape: missing error, extra cascade, wrong line.
3. Probe one example from each group on the build machine.
4. Fix several groups before rebuilding (a build is the expensive step).
5. Check only the affected tests after each build.
6. Run the full suites once about 20 fixes are in. Compare name sets with
   `comm` against the committed list, not against an old scratch file.
7. Bless, commit, push, open a PR, merge. Next branch from the merged `main`.

Yields: removing cascade errors rustc does not give was worth about 30 tests
an hour. Features that need new machinery (stability paths per segment,
higher-ranked subtyping, const-expression equality, E0080 const evaluation)
gave one or two tests each; defer them.

## 4. Rules of thumb for matching rustc

- One error per site. Do not add a second error for what a first error already
  poisoned (a type with an error in it, an unknown field, a failed import).
- Error types must propagate: anything touching an error type is an error
  type, silently. Most late fixes were this.
- A rule that breaks an old test is narrowed or reverted, never kept for the
  sake of the new one. Examples: E0277 on an E0038 line (reverted, three old
  tests expect both); E0308 on an E0277 line (narrowed to statics and consts
  of unsized type).
- Diagnostics are deduplicated on exact equality, so a deliberate second
  report needs its own `ErrorKind` (`GenericCountAgain`).
- Judge macro-written code by where the macro is, not where it is called
  (trait-in-scope checks, attribute gates).
- Keep a list of temporary measures (size limits, caps, leniencies) in
  `bilbo.md` and remove them once the suites are clean.

## 5. Process and tooling

- Never commit or push to `main`. One branch per piece of work, one PR each,
  merged only after the suites pass. Merge `main` into a pushed branch; never
  rebase or force-push.
- Clean room: never read LLVM source or rustc's `compiler/` tree. Fair use:
  docs, `rustc --explain`, behaviour of `rustc`, `tests/ui`, `library/`.
- Build and test on the big machine; the laptop is for editing.
- Keep the helper scripts in the repo, not in `/tmp`: `sync` (build a branch
  remotely), `show` (expected versus got for a filter), `sync_ui` (full run
  plus bless). Losing them and a stale baseline file cost real time.
- Each commit message lists a one-line example of each kind of fix.
- Use stable host names (or mDNS) for build machines; the amys changed IP
  address twice. Check a changed ssh host key by fingerprint before trusting
  it.

## 6. What to do differently

- Design trait solving, projections and error recovery up front, with error
  types and one-error-per-site built into the type representation.
- Write the differential harness and todo-list mechanism in the first week.
- Make the helper scripts and the baseline list part of the repo.
- Treat unwinding, drop glue and proc macros as design constraints early; they
  touch lowering, the pipeline and the runtime and are hard to retrofit.
