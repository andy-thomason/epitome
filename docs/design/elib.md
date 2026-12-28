# `.elib`: `std` compiled once (an investigation)

The counterpart of rustc's `.rlib` with its `.rmeta`: what a build needs of
`core`, `alloc` and `std`, saved on first use. It follows
[the caching plan](std-cache.md) and changes it: no ELF archive.

Measured on x86-64 Linux (i7-10510U, `powersave`), with temporary patches that
are not committed. Times are wall time and rough.

## What rustc has

Each `lib*.rlib` of the toolchain holds three members: the metadata (or a
pointer to it), a link file and object code. `core`, `alloc` and `std` have
about 85 MB of `.rmeta` beside them. They are built when Rust is released and
come with the `rust-std` component; `rustup` compiles nothing.

## Building all of `std` today

`--std --lib` roots only the program's crate. With every non-generic function
of every library crate rooted as well (the patch):

| | |
|---|---|
| Functions in the object | 25,756 |
| Code and data | 7.0 MB (object file 11.4 MB) |
| Undefined symbols | 331 |
| Functions that could not be lowered | 431 (skipped) |
| Optimise | 23 s |
| Generate code | 224 s |
| Write the object | 492 s |
| All | 810 s, 2.8 GB of memory |

Most of the 431 are `core::arch`: SIMD that is not lowered (196) and `half`
vectors across C calls (about 110).

Bugs found on the way:

- In library mode, what only the program roots is not declared: the
  personality routine, and with `panic=abort` the panic functions.
- A function-pointer shim's symbol is `<hash>.fnshim`, which begins with a
  digit, and writing `std`'s object fails on it (`.size` of no label).
- Writing the object takes twice as long as generating the code.

## How much of it a program uses

| Program | Lowered today | In the executable | Of 25,756 |
|---|---:|---:|---:|
| `fn main() {}` | 10,895 | 599 | 2.3% |
| Hello world | 10,975 | 602 | 2.3% |
| Threads, maps, sorting, files, formatting | 14,350 | 1,299 | 5.0% |

The executable's count includes the program's own functions and the C
runtime's, and is after inlining across `std` and the program. Without that
inlining more of `std` would stay.

The empty program's 587 functions (145 KB) took 8.5 s to generate: about
14 ms each. Two repeated lookups were most of that; with them fixed it is under
1 s, about 1.5 ms each. So saving machine code (5 below) is now a later step,
and IR alone is enough to start. The 224 s above was measured before the fix.
The front end's plan is [here](front-end-snapshot.md).

## Symbols

All 10,894 `std` symbols of an empty program have the same names in a program
that uses `HashMap`, `Vec`, closures and a type of its own. Its 720 other
functions are its own instances. Two programs only: a test must hold this.

## The AST and side tables

The library crates (927 files with their dependencies), after expansion:

| | Count | Flat size (estimate) |
|---|---:|---:|
| Source | 24.6 MB | 25 MB |
| Tokens (as offset and length) | 6.36 M | 51 MB |
| Nodes (20 bytes) and child lists | 5.83 M | 140 MB |
| Resolved paths | 490 K | 6 MB |
| Expression and pattern types | 759 K | 6 MB |
| Method, adjustment and binding tables | 173 K | 3 MB |

About 230 MB, before the type context (83,839 definitions) and the IR. Much
may be dead: `set_children` leaves old lists behind, and stripped items may
stay. Compacting first is worth measuring. With `mmap` only the pages read
are paid for.

Type checking all 51,353 bodies takes 5.5 s, so saving the results is cheap
to do once.

## Proposal

`.elib` holds, as flat arrays with offsets:

1. Source, tokens, nodes, children.
2. Resolver and type context.
3. Type check results per body.
4. Optimised IR per function, loadable one at a time.
5. Machine code per function (bytes and relocations), **added when a program
   first needs it**.

So the first build pays for the few percent it uses, not 13 minutes for all of
`std`; what cannot be compiled matters only to a program that calls it; and no
ELF archive is needed. The linker still needs an object: the build writes one
from the saved functions.

Default builds do not inline from `std` into the program. An option loads the
IR, inlines, and generates that code again.

## To find out next

1. Why 14 ms a function, and why writing an object is so slow.
2. Whether `Resolver` and `TyCtxt` can be flat: they hold `&str` into the
   sources, hash maps, interners, `OnceLock` and `Mutex`. This is the hardest
   part, and was not tried.
3. Whether `DefId`, `Ty` and interned lists stay good when the program's
   crates are added after the library's.
4. Load time of a prototype: write the AST arrays, `mmap` them, walk them.
5. What one function's IR and code need of the module around them (globals,
   constants, vtables, `static`s), to save each alone.
6. Writers adding to one `.elib` at once.
