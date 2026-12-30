# epitome-cc: a C compiler: a plan

Status: **Planned**.

This is the plan for a C front end, `epitome-cc`, that lowers C to Epitome IR
the way `epitome-rustc` lowers Rust. It says how much of `epitome-rustc` to
reuse, the crate layout, and the milestones. The grammar it implements is in
`docs/grammar/` (C23 and C++ as BNF, added in pull request 511).

## Keep the compilers separate

`epitome-rustc` is Rust-specific from name resolution onward. `resolve`, `ty`,
`typeck`, `borrowck`, `regions`, `mono` and most of `lower/` (about 16k lines)
are built around Rust's `Ty`, traits, inference, generics and
monomorphisation. C has none of those: its type checking is local (integer
promotions, usual arithmetic conversions, pointer decay). Making C use the Rust
`Ty` and solver would cost more than it saves, and every Rust change would
risk C.

So `epitome-cc` is a separate crate. What it shares with `epitome-rustc` goes
in a small crate that both depend on.

| Piece | Verdict |
|---|---|
| `epitome-ir`, `-opt`, `-codegen` | Reuse as they are. Most of the shared value is here. |
| `epitome_ir::layout::DataLayout` (`struct_layout`, `alloc_size`, alignment) | Use for C struct layout. `crates/compilers/epitome-rustc/src/layout.rs` (981 lines) imports `ty`, `resolve`, `typeck` and `consteval`, so it cannot be reused. |
| `hash.rs`, `intern.rs`, `pool.rs` (about 325 lines) | Neutral. Move to the shared crate. |
| `source.rs`, `error.rs` (about 1,030 lines) | Share the diagnostic and source-map types. Leave behind the Rust error codes, which are most of `error.rs`. |
| `lexer.rs` (651 lines) | Not reusable. It has Rust editions, lifetimes and raw strings. C needs digraphs, header names, preprocessing numbers and encoding prefixes. |
| `ast.rs` | Copy the design (kind, token range, child range, one arena, side tables keyed by `NodeId`). Do not reuse the `Kind` enum. |
| The link driver in `main.rs` (`-o`, `--emit=obj`, `-l`, link with `cc`) | Lift into the shared crate. About 300 lines. |
| `session`, `resolve`, `ty`, `typeck`, `borrowck`, `regions`, `mono`, `lower/*`, `expand`, `proc_macro`, `jit` | Rust-specific. |

That is about 1.5k lines from `epitome-rustc` plus the whole back end. The
rest of `epitome-rustc` stays where it is.

## Crate layout

```
epitome-front/        shared: hash, intern, pool, source map, diagnostics, link driver
epitome-cc/
  src/
    lexer.rs          C tokens, digraphs, pp-numbers, header names, encoding prefixes
    pp/               preprocessor: directives, macro expansion, #include,
                      __VA_OPT__, __has_include, __has_embed
    ast.rs            CKind and the token-range arena
    parse/
      expr.rs         the precedence ladder (shared later with a C++ front end)
      decl.rs         declaration specifiers, declarators, initialisers,
                      typedef scope table
      stmt.rs
    ty.rs             C types: integers, pointers, arrays, structs, functions, qualifiers
    sema/
      scope.rs        ordinary, tag and label namespaces
      conv.rs         promotions, usual arithmetic conversions, pointer decay
      check.rs        expression types, lvalues, constant expressions
    lower/
      expr.rs  stmt.rs  init.rs  abi.rs  va.rs
    main.rs           epitome-cc file.c -o out
  tests/              C programs, compared against clang's behaviour
```

C's declaration grammar is context-sensitive: whether `a * b;` is a
declaration depends on whether `a` is a typedef name. So `decl.rs` and
`scope.rs` are built together and the parser keeps a scope table. The
preprocessor is its own stage that hands the parser tokens.

## Milestones

1. **Lexer and preprocessor.** `-E` output compared with `clang -E`: `#include`
   search paths, function-like macros, `#` and `##`, conditionals. Large, well
   defined and easy to test.
2. **Parse C23.** Every system header (`stdio.h`, `stdlib.h`, `string.h`)
   parses with no errors.
3. **Hello world.** Integers, pointers, calls, `if`, `while`, `for`, and a
   call to `printf` through variadics. The first `.c` to IR to ELF.
4. **Full types and expressions.** Structs, unions, arrays, enums, typedefs,
   casts, `sizeof`, and the conversion rules. Small programs compared with
   `clang` output.
5. **Initialisers and constant expressions.** Designators, partial
   initialisation, string initialisers, static data, `_Static_assert`.
6. **Calling convention.** Structs by value (register, `sret` and byval
   cases), variadics (`VaArg`), function pointers. Tested by linking with
   `clang`-compiled objects and with libc.
7. **The rest of C23.** Bitfields, `_Generic`, `typeof`, `_BitInt`, `_Atomic`,
   VLAs, `_Complex`, `constexpr`, `nullptr`, attributes. A core set of GNU
   extensions, because real code uses them.
8. **Real programs.** Compile and run the test suites of something substantial
   (SQLite, Lua, zlib). Most remaining bugs show up here.
9. **C++, later.** Reuse the lexer, preprocessor, expression parser and types.
   Add a separate declaration parser, templates and overload resolution. That
   is a separate project, comparable in size to `typeck`, and out of scope
   here.

Milestones 1 to 3 are about a quarter of the work and give a working
compiler. The whole is perhaps 15 to 25k lines.

## Risks

- **Headers.** glibc headers use GNU extensions (`__attribute__`,
  `__extension__`, `__asm__`, `__builtin_*`). Support a core set, though the
  standard does not require it.
- **ABI.** Struct passing differs by target. The back end's `abi.rs` is
  data-driven, but the front end must choose registers, `sret` or byval
  correctly for each type. This is where silent miscompiles are most likely, so
  test it against `clang`-compiled objects.
- **Clean room.** As in `CLAUDE.md`, do not read LLVM's source. Use the C
  standard, the BNF in `docs/grammar/`, and `clang`'s behaviour as a program
  (`clang -E`, `clang -S -emit-llvm`).
