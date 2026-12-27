# Caching the standard library: a plan

Every `--std` build compiles what it needs of `core`, `alloc` and `std` from
source. This is the plan for doing that once.

## Where the time goes

`fn main() {}`, x86-64, a 4-core laptop (i7-10510U, `powersave`), wall time;
it varies a lot, so read these as rough.

| Stage | Time |
|---|---|
| Parse, expand, resolve, types | 6–8 s |
| Type check bodies and monomorphise | 2–3 s |
| Lower | 5–9 s |
| Optimise | 2.5 s |
| Generate code | 9.5 s |
| **All** | **23–34 s** (rustc, with its prebuilt `std`: 0.07 s) |

`--dump-mono` lists 13,539 items. Of the functions, closures and drop glue,
about 83% are generic instances (judged by name).

## What is cached

The split is not "non-generic or generic" but **whether the standard library
itself makes the instance**:

| | Cached as |
|---|---|
| A non-generic function of `std` | object code |
| A generic instance that `std`'s own code reaches, at `std`'s own types (`Vec<u8>::push`) | object code |
| Those of the above worth inlining (small, `#[inline]`) | also optimised IR |
| A generic instance at the program's types (`Vec<Mine>::push`) | nothing: compiled per program, from the front end's data |

Caching only the non-generic functions would cover under a fifth.

An AST is not enough for the generic bodies. Lowering one needs the expanded
AST, what each path resolves to, item signatures and impls, and spans (panic
locations). Body type checking can stay as it is, on demand: it is cheap.

## Stage 1: object code (the front end unchanged)

`std` is still parsed, expanded and resolved, so nothing has to be serialised
but the output.

**Making the cache** (on first use, or `--build-std-cache`): compile the
standard library's crates as a library, rooted at every non-generic function,
with all they reach. Write to `~/.cache/epitome/std/<key>/`:

- `std.a`: the code, one section (or member) per function, so that the linker
  drops what a program does not use (`--gc-sections`).
- `inline.ir`: the optimised IR of the functions worth inlining.
- `symbols`: every symbol the archive defines.

**Using it**: monomorphisation stops at an item whose symbol is in `symbols`
(the cache is closed: all it calls is in it), and lowering declares it
instead of defining it. Those in `inline.ir` are imported as
`available_externally`.

**The key**: the compiler's own build, the `rust-src` version, target, CPU and
features, each library crate's optimisation level, panic strategy,
`debug_assertions`, overflow checks. Written to a temporary directory and
renamed, so that concurrent builds are safe.

**Expected**: about 33 s to 8–12 s. An estimate: lowering, optimisation and
code generation go for all but the program's own instances.

### What must be true, and is to be checked first

1. **Symbols are the same in every session.** `Lowerer::symbol` hashes the
   crate, file and node of the item and its type arguments. The library's
   crates come first, so these should hold; a test compiles two different
   programs and compares. Drop glue, vtables and shims need the same.
2. **A `static` is defined once**, in the archive. A second copy (`stdout`'s
   lock, a thread local) would be a silent bug.
3. **What `std` calls in the program** (the global allocator, `main`) is by
   name, through shims the program's build makes.
4. **The inliner handles `available_externally`.** The linkage exists in the
   IR; its treatment by the optimiser and the code generator is not checked.
5. **The ELF writer can split sections**, or the archive takes one object per
   function.

### Steps

1. Test for (1). `--build-std-cache` writing `std.a` and `symbols`.
2. Use it: stop monomorphisation, declare, link. Off by default.
3. `run_vs_rustc` with the cache on and off: same output.
4. `inline.ir`; measure the programs' run time with and without.
5. On by default.

## Stage 2: the front end

What is left after stage 1 is mostly loading `std`. Two ways:

- **Serialise** the expanded AST, the resolver's tables and the type context,
  and map them back. Zero-copy needs offsets in place of pointers and `Vec`s,
  and ids (`DefId`, `Ty`) that stay good when the program's crates are added
  after: a large change.
- **A compile server**: load `std` once and fork for each program. Much less
  work, with the same saving, but a process has to stay up, and forking a
  process with a thread pool needs care.

Which to take is decided on what stage 1 measures. Under 2 s is hoped for,
and is the least certain figure here.

## Not covered

macOS and RISC-V archives (x86-64 Linux first), `#[epitome::target]` kernels,
and caching the program's own dependencies, which would use the same parts.
