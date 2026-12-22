# Epitome

## Branches and pull requests

Never commit or push directly to `main`. Do work on a branch of its own
(one per session or piece of work), push the branch, and open a pull
request for it; `main` changes only by merging pull requests. Several
sessions may be working on the repository at once, so:

- Start a branch from an up-to-date `origin/main`.
- To pick up changes that landed on `main` since, merge `origin/main` into
  the branch (and run the tests again) rather than rebasing a branch that
  has been pushed.
- Never force-push, and never push to a branch another session or person
  owns.

## Clean room

Epitome is written without reading LLVM's source. LLVM's documentation
(the LangRef) and the behaviour of LLVM's tools as programs (`llc`,
`clang`, run and compared against) are fair to use; its code is not.

The same holds for rustc: never read its source code (the `compiler/`
tree of rust-lang/rust, including `rustc_error_codes`, in a checkout or
online). Fair to use: published documentation (doc.rust-lang.org, the
Rust Compiler Error Index), `rustc --explain`, and the behaviour of
`rustc` run and compared against. From a rust-lang/rust checkout, only
`tests/ui` (the UI tests and their expected output) and `library/` (the
standard library, which Epitome compiles as rust-src) are used.

## Linting and formatting

Do not run `clippy` or `rustfmt` (`cargo clippy`, `cargo fmt`), and do not
reformat code or fix lints as part of a change. They are not installed for
the pinned toolchain and are not wanted here; keep diffs to the change
itself.
