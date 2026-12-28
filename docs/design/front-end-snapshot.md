# The front-end snapshot in `.elib` (a plan)

The first part of [`.elib`](elib.md): save what the front end works out about
the library crates, so that a build does it only for the program.

## Where the time goes

Hello world with `--std` (i7-10510U, `powersave`, rough wall times):

| Stage | Time | Removed by |
|---|---:|---|
| Read, lex, parse | 0.3 s | stage 1 |
| Expand macros (29,495 calls) | 3.8 s | stage 1 |
| Resolve names, collect types | 0.6 s | stage 2 |
| Find what is used (monomorphise) | 1 s | stage 4 |
| Evaluate constants | about 4 s | stage 3 |
| Lower | 4 s | stage 4 |
| Optimise and generate code | 2.7 s | stage 4, in part |
| All | 16.7 s | |

The constants' time is what the other stages leave of the total; a build with a
time stamp between stages agrees (6.8 of 27 s on a slower run). The compiler
evaluates the constants a program reaches, the library's among them.

## What is saved

| Section | Holds |
|---|---|
| Key | Compiler build, toolchain sources, target, `cfg`s, panic strategy |
| Strings and sources | File texts, and strings made while compiling |
| Syntax | Tokens (source, offset, length), nodes, children, file positions |
| Expansion | Macro definitions, hygiene ranges, `format_args!` ranges, files included |
| Names | Definitions, modules, imports, what each path resolves to |
| Types | The interned tables, signatures, generics, predicates, impls |
| Bodies | Type check results of the library's bodies |
| Constants | Values and images of the library's constants |

A file whose key differs is ignored and written again.

## Loading: copy first, map later

The front end's structures hold `&str` slices of the sources, hash maps and
interners. Changing them all to offsets is a large rework, so do not start
there. Write flat sections and, on load, fill the same structures: a token's
`&str` is its source's address plus the offset.

The estimate is 0.1 to 0.3 s for 6.4 M tokens, 5.8 M nodes, 84 K definitions
and 46 K types; stage 1 measures it. Only if it is too slow, map `nodes` and
`children` in place (they are `Copy` and hold indices only), then others.

The sorted ranges (`def_site`, `macro_bodies`, `opaque_bodies`,
`builtin_texts`, `proc_hygiene`) are ordered by address, so they are sorted
again after loading.

## Stages

Each stage is a pull request or a few, and is kept only if the program's output
matches a build without the snapshot.

**Done since: constants.** Evaluating them took about 7 s on a loaded run
and now takes 0.9 s, and hello world builds in about 11 s: the panic and
unwinding functions, which the evaluator never runs, are no longer lowered,
and literals, newtypes of them and `SizedTypeProperties` are read off without
running anything (592 of 759). The times above are from before. Performance
fixes come before any caching.

**0. Before.**
- Make two builds of one program give the same IR. Now the order of shims and
  some names differ from run to run, so a snapshot cannot be checked by
  comparing.
- Profile constant evaluation. Code generation's cost was two repeated lookups;
  this may be alike, and fixing it would help every build.

**1. Syntax** (saves about 4 s). Expand the library crates alone, save them,
load them, then parse and expand the program's crates against them. To show:
the library expands the same without a program, and the macro tables can be
rebuilt from the saved trees or saved too. Both are expected, neither checked.

**2. Names and types** (saves about 0.6 s). `resolve` and `collect_types` must
add crates to a loaded state instead of starting empty. `DefId`, `Ty` and list
ids must come out as when saved: library crates come first, and interners are
refilled in order. The gain is small, but stages 3 and 4 save things that refer
to these ids.

**3. Constants** (saves about 4 s, less if stage 0 speeds them up). Save the
library's values. An image points at functions and `static`s, so save those by
definition and arguments, not by address. A constant at the program's own types
is still evaluated.

**4. Bodies and IR** (saves about 6 s). Save the type check
results, and optimised IR for each instance the library makes, with what each
one reaches, so that monomorphisation stops there. See
[the caching plan](std-cache.md).

## What to expect

| After | Build of hello world |
|---|---:|
| Now | 16.7 s |
| Stage 1 | about 12.5 s |
| Stage 2 | about 12 s |
| Stage 3 | about 8 s |
| Stage 4 | about 2 s (the least certain) |

Generating code for the 600 functions used takes 0.9 s, so going under 1 s also
needs machine code saved in `.elib`.

## The other way

A server that loads the library once and forks for each build saves the same
time with no file format, but a process must stay running. It is worth taking
if stage 2's incremental resolving works and loading turns out slow.
