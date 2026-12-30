# epitome-rustc

This is the plan for `epitome-rustc`, a Rust compiler written in Rust
that does not use rustc. It reads Rust source, expands macros, resolves
names, infers types and lowers the syntax tree straight to Epitome IR,
which Epitome's optimiser and code generator compile.

`epitome-rustc-wrapper` (`src/bin/epitome-rustc-wrapper.rs`) is a different program: it
wraps the real rustc and replaces only LLVM's code generation. It stays
useful as a reference. The same crate built by both must behave the
same.

**Status:** The front end works up to name resolution, and type
checking is under way.

- **Parsing.** The lexer and the parser (sections 3 and 4) are written.
  Every `.rs` file of the toolchain's `rust-src` (2994 files, nightly
  syntax included) parses in about a second, and so does every file of
  the local crates.io cache (69108 files) except 37 that are not Rust
  that rustc would accept.
- **`cfg` and `macro_rules!` expansion** (section 6) are done.
  - `core`, `alloc` and `std` together expand about 12,000 macro calls,
    in 0.16 s on mandelbrot, in four rounds.
  - Afterwards they consist of exactly the files rustc reads for them,
    according to rustc's dep-info.
  - The test programs in `tests/expand/` expand to the same tokens as
    `rustc -Zunpretty=expanded`.

- **Name resolution** (section 5) is done: on `core`, `alloc` and `std`,
  99.6% of paths resolve, or resolve as far as a type, in 0.1 s. Macros
  are found through the same module tree and imports.
- **Types** (section 7).
  - Signatures and the type table (7.1, 7.2) are done: 54,523 signatures
    of `core`, `alloc` and `std` in 0.07 s. The 159 that have an error
    type all name crates outside the session.
  - Bodies (7.3) are checked in parallel, with traits: selection over
    impls and `where` clauses, associated types, trait methods with
    autoderef, operators, `Deref`, `Index`, `Fn`, `IntoIterator` and
    `Try`, and closures typed from the bounds they are passed to.
  - The 32,847 bodies of `core`, `alloc` and `std` take 0.4 s, and 93%
    of them type completely. Most of the rest use `libc` and other
    crates outside the session.
  - `--dump-types` prints every expression's type.

- **Lowering** (section 8): layout, constants, monomorphisation and
  bodies are done for small `#![no_std]` programs, which compile through
  Epitome IR and Epitome's code generator, run, and print what rustc's
  builds print. Of the functions `core` reaches, 97% lower, SIMD aside.

Everything after that is a plan.

## 1. Goals

- **Compile real crates.** `core`, `alloc` and `std` from the toolchain's
  `rust-src`, then crates from crates.io, built by Cargo with
  `epitome-rustc` as `RUSTC`.
- **Run existing procedural macros.** Proc-macro crates (`serde_derive`,
  `thiserror`, ...) are built by the real rustc, as Cargo builds them for
  the host, and run unchanged (section 6.6).
- **No HIR or MIR.** The AST is the only tree. Later stages add facts
  about AST nodes in side tables indexed by `NodeId`: what a name refers
  to, an expression's type, which method a call picks. Lowering walks the
  AST with these tables and writes Epitome IR, as a C compiler's front
  end walks its AST.
- **Every stage can be printed.** The tree after parsing, after
  expansion, with resolutions, with types, and the IR each function
  becomes, so each step of lowering can be checked by eye against rustc's
  `-Zunpretty` output (section 12).
- **A library first.** The compiler is a crate with an API (section
  11); the `epitome-rustc` program is a thin command line over it. A
  host can compile several crates in one process.
- **Parallel everywhere** (section 10): files, modules, items, function
  bodies and instances are jobs on one pool of threads, across all the
  crates of a run, with the same output for any number of threads.
- **Stay linear in the size of the input.**
- **Clean room** (section 13).

Not goals for now: borrow checking (planned, in `borrowck.md`; a program rustc rejects for
lifetimes or borrows may compile here; we compile programs rustc has
accepted), incremental compilation, and diagnostics as good as rustc's.
Errors point at the line and column and say what was expected; that is
all.

## 2. Where it fits

```text
  .rs files (crate root + modules)
        │
        ▼
 ┌────────────────────────────── epitome-rustc ───────────────────────────┐
 │ source map ─► lex ─► parse ─► AST                                       │
 │                                 │                                       │
 │      expand: cfg, macro_rules!, built-in macros, derives,               │
 │              proc macros (rust-analyzer-proc-macro-srv) ─► more AST     │
 │                                 │                                       │
 │      resolve: modules, `use`, paths      ─► side table: NodeId → Def    │
 │      collect: items, impls, traits       ─► definitions                 │
 │      type check: inference, methods,     ─► side tables: NodeId → Ty,   │
 │                  traits, coercions          method, adjustments         │
 │                                 │                                       │
 │      lower: monomorphise on demand; AST + tables ─► epitome_ir::Module  │
 │      metadata: what a dependent crate needs (.rmeta, our own format)    │
 └─────────────────────────────────┬───────────────────────────────────────┘
                                   ▼
                   epitome-opt ─► epitome-codegen ─► .o / .rlib / binary
```

The library uses `epitome-ir` only. The program also uses the optimiser
and code generator (`-o`, section 8.4); Cargo makes them dependencies of
the package, but the library does not use them.

## 3. Source text and tokens

### 3.1 Tokens are slices

As in the IR, MLIR and SystemVerilog lexers, a token is a slice of the
source:

```rust
pub struct Token<'a>(pub &'a str);
```

Its kind is worked out from its text when needed (`is_ident`,
`is_lifetime`, `is_literal`, ...), and its position from where the slice
sits: offset = token pointer − source pointer; line and column only when
an error is reported. The end-of-file token is the empty slice at the end
of the text.

All text lives in a `SourceMap` (as in `epitome-sv`): every file read,
and every piece of text made later (proc-macro output, `stringify!`,
`concat!`), at an address that never changes. A slice of any of it lives
as long as the map, and `SourceMap::find` says which source it is in.
The map is shared by all threads (adding a source takes a lock; reading
one does not).

### 3.2 What the lexer does

- White space and comments are skipped; block comments nest.
- Doc comments (`///`, `//!`, `/** */`, `/*! */`) are tokens, so the
  parser can turn them into `#[doc]` attributes.
- Identifiers, raw identifiers (`r#match`), lifetimes and labels (`'a`),
  and character literals (`'a'`, `'\n'`, `'\u{1F600}'`) are told apart
  by looking past the quote.
- Literals keep their suffix in the same token: `1u8`, `2.5f32`,
  `"x"suffix`. `1.foo()` and `1..2` lex as `1` `.` and `1` `..`; `1.` is
  a float only when the next character cannot start a name or a `.`.
- Strings: `"..."`, `b"..."`, `c"..."`, and raw `r#"..."#`, `br##"..."##`,
  `cr"..."` with any number of `#`.
- Punctuation is one character per token, as `proc_macro` sees it:
  `::` is two `:` tokens that touch. The parser joins touching tokens
  into the operator it wants (`at_op("::")`, longest first from a table),
  so nothing ever needs splitting: `Vec<Vec<u8>>` closes two generic
  lists with two `>` tokens, `&&x` is two borrows, and `||` is an empty
  closure parameter list or the operator depending on where the parser
  is. Whether two tokens touch is known from their addresses, which is
  also what a proc macro's `Spacing::Joint` means.
- After a lone `.` a number is read without a fraction, so `x.0.1` is
  two field accesses, not a field and a float.
- A `#!` at the very start that is not `#![` is a shebang line and is
  skipped.

Tokens are made on demand from a byte offset, so the parser (or the
macro expander) can lex from anywhere.

### 3.3 Token trees

Macro calls, attribute arguments and `macro_rules!` bodies are kept as
token trees: delimited groups whose contents are not parsed until a
macro needs them. A `TokenTree` node in the AST covers the tokens of the
group. Nothing is re-lexed: matchers and expansions work on the same
token list.

## 4. The syntax tree

### 4.1 Nodes are slices of the token list

As tokens are slices of the source, nodes are slices of the token list:

```rust
pub struct Node {
    pub kind: Kind,        // what it is
    pub first: u32,        // tokens covered: Ast::tokens[first..end]
    pub end: u32,
    child_start: u32,      // children: Ast::children[child_start..][..child_len]
    child_len: u32,
}
```

All nodes live in one arena, `Ast::nodes`, and refer to each other by
`NodeId`. Children are the parts that carry meaning (names, literals,
operators, the keywords that choose a form such as `mut` or `unsafe`, and
sub-constructs); punctuation is only in the token range. Each `Kind`'s
comment lists its children. This is the shape `epitome-sv` uses; it is
small, needs no allocation per node, and is easy to print.

### 4.2 What is in it

The tree follows the Rust Reference's grammar:

- **Items:** `fn`, `struct`, `enum`, `union`, `trait`, `impl`, `mod`,
  `use`, `const`, `static`, `type`, `extern crate`, `extern` blocks,
  `macro_rules!`, macro calls in item position; with attributes,
  visibility, generics and `where` clauses.
- **Types:** paths with generic arguments, references, raw pointers,
  arrays and slices, tuples, `fn` pointers, `impl Trait`, `dyn Trait`,
  `!`, `_`, macro calls.
- **Patterns:** identifiers with `ref`/`mut`/`@`, literals, ranges,
  tuples, structs, tuple structs, slices with `..`, references, or-
  patterns, paths, macro calls.
- **Expressions:** with precedence climbing; and the restriction that a
  struct literal cannot appear where `{` would start a block (`if`,
  `while`, `match` scrutinees, `for` iterators); blocks, `unsafe`,
  `async`, `const` blocks, closures, labels, `let` chains in `if` and
  `while`.
- **Statements:** `let` (with `else`), items, expression statements, and
  the rule that a block-like expression ends a statement without `;`.

The parser is hand-written recursive descent, building with a node stack
(`mark` / `finish(mark, kind)`), as `crates/compilers/sv/src/parse` does. The first error
stops the parse. Where a fixed lookahead is not enough (a parameter that
is `pattern: Type` or only a `Type`; a generic argument that is `Item =
T` or a type) it tries one reading and backs up.

`epitome-rustc --parse-tree dir` parses every `.rs` file under a
directory and lists the failures: the parse corpus of section 12.

### 4.3 Printing

- `--dump-ast`: one node per line, indented, `Kind` or `Kind text`
  (done).
- `--sexp` / `Ast::sexp`: the same on one line, for tests (done):
  `(Binary (PathExpr (Path (Segment (Name a)))) (Op +) (Literal 1))`.
- `--pretty` (done, `src/pretty.rs`): the tree printed back as Rust
  source in a fixed style: four-space indents, one statement or field
  per line, spaces around binary operators. Parentheses are nodes, so
  the printer never adds any. Macro input (token trees) is printed as
  the source text it covers, comments and all. `--parse-tree dir
  --roundtrip` prints every file, parses the output and checks the tree
  is the same, node for node and token for token. All of `rust-src`
  and of the crates.io cache that parses round-trips.

## 5. Name resolution

**Done** for items, imports and paths (`src/resolve/`).
`epitome-rustc --dump-res` prints every path with what it resolved to,
and `--resolve-stats` counts them.

### 5.1 Definitions and modules

`collect.rs` makes a `Def` for every item, and a module for the crate
root, each `mod`, each `enum` (its variants), each `trait` (its items)
and each block that holds items. A module has names in three namespaces,
types, values and macros, each with a visibility: public, or seen only
inside a module (`pub(crate)`, `pub(super)`, private). A tuple or unit
struct or variant is in both the type and value namespaces.
`#[macro_export]` macros are also at the crate root.

### 5.2 Imports

`use` trees are flattened into single and glob imports, and resolved in
rounds until a round resolves nothing new (`imports.rs`).

- **Path starts.** A path starts at `crate`, `self`, `super`, `::crate`,
  a name in the module, or a crate in the extern prelude. The extern
  prelude is the crates of the session plus any `extern crate` at the
  crate root, renames included. 2015 crates start at the crate root.
- **Globs** are edges to other modules, followed when a name is looked
  up, so names a module defines or imports by name come first.
- **The prelude** is what `#[prelude_import]` names, else
  `std::prelude::rust_20xx` (or `core`'s with `no_std`).

### 5.3 Paths

`paths.rs` walks every file in parallel. It keeps scopes for generic
parameters and `Self`, function and closure parameters, `let` bindings,
match arms, `if let` / `while let` (and `let` chains) and `for`
patterns. An item inside a function sees none of the function's locals.

- **One name** looks in the scopes, then the items of the enclosing
  blocks and the module, the extern prelude, the prelude, and the
  built-in types. A generic argument read as a type may be a constant.
- **A longer path** follows modules, enums and traits. When it reaches a
  type (`Vec::new`, `T::Item`, `u32::MAX`, `Ordering::is_lt`), it stops
  with `Res::Partial`, leaving the rest for type checking. A primitive
  name shadowed by a module (`char` after `use core::char`) falls back to
  the primitive, as rustc does.
- **An identifier pattern** that names a unit struct, unit variant or
  constant in scope is that, not a new binding.
- **Results** go in a side table from the path's node to its `Res`; the
  tree does not change.

### 5.4 Hygiene

- **Items.** A path written in a macro 2.0's body resolves in the
  macro's module first (definition-site), then at the call site, for the
  items the expansion itself defines. `macro_rules!` expansions resolve
  items at the call site, as rustc's mixed-site hygiene does.
- **Local variables.** Every token has a syntax context: the macro body
  (`macro_rules!` or macro 2.0, as written in a file) whose text it is
  in, or none. The spans of the bodies are known, so a token's address
  gives its context. A local binding records its context, and a name
  sees only bindings of its own context. A name from a macro body falls
  back to bindings outside any macro (an approximation of the locals at
  the macro's definition). So `m!(x)` with `let x = 2; $e + x` in `m`
  sees the caller's `x` for `$e` and the macro's for its own `x`.
  Generic parameters are not hygienic.
- **Visibility.** `pub(in path)` names an ancestor module, which already
  exists when the item is collected, so it is resolved then.
- **Maps.** Side tables keyed by node are `Vec`s indexed by `NodeId`; the
  few hash maps use our own fast hasher (`src/hash.rs`), not the standard
  library's default.

### 5.5 Results on `core`, `alloc` and `std`

On mandelbrot, `core`, `alloc` and `std` resolve in 0.1 s: 54,278
definitions, 14,733 modules and 6,177 imports.

| Paths (336,574 in all) | Share |
|---|---|
| Resolved | 94.3% |
| Partial (finished in type checking) | 5.3% |
| Unresolved | 0.4% |

The 128 imports that fail and nearly all of the unresolved paths name
crates outside the session (`libc`, `hashbrown`, `std_detect`,
`unwind`, `cfg_if`).

## 6. Macro expansion

**Done** for `cfg`, `macro_rules!`, macros 2.0 and the built-ins listed
below (`src/cfg.rs`, `src/expand/`).

### 6.1 Changing the tree

An expansion is a new list of tokens: slices of the definition's text
with the call's arguments put in, so most expanded tokens still point
into real files. They are appended to `Ast::tokens`, with the position
of the call they came from (`Ast::origin_of`), and parsed as the
fragment the call's place needs (items, statements, an expression, a
type or a pattern). The new nodes are grafted into the file's arena
(`Ast::graft`) and the call's parent is given a new child list
(`Ast::set_children`). Nodes never change otherwise, so a `NodeId` stays
valid through expansion, and the arena is append-only.

An expansion in an expression's place is kept one expression, as rustc
keeps it one node: if it is not a single operand, it goes in a
parenthesis node of its own. The printer shows such parentheses only
where precedence needs them, as rustc's does.

### 6.2 `cfg`

`CfgSet::host()` is the configuration rustc uses for the machine we run
on, including what it prints only with `-Zunstable-options`; a test
compares it with `rustc --print cfg`. Stripping (`cfg::strip`) runs on
each file as it is parsed, before its `mod` items are followed, and again
on everything expansion makes. `cfg_attr` becomes the attributes it
gives.

### 6.3 `macro_rules!`

A definition's rules are compiled into matchers and transcribers
(`expand/mbe.rs`).

- **Matching** tries each rule in order and backtracks over repetition
  counts. Fragments (`expr`, `ty`, `pat`, `pat_param`, `path`, `block`,
  `stmt`, `item`, `meta`, `vis`, by edition) are read by the ordinary
  parser from where the matcher is (`FragmentParser`, one per delimited
  group of the input). `ident`, `lifetime`, `literal` and `tt` are read
  directly. Doc comments in the input become `#[doc = "..."]` first, as
  macros see them.
- **Transcription** copies tokens and handles `$(...) sep op` repetition
  by the depth of the metavariables in it. It also handles `$crate`
  (`crate` in the defining crate, `::name` elsewhere) and
  `${count()}`, `${index()}`, `${ignore()}` and `${concat()}`.
  - A transcribed `$e:expr` that is not a single operand is put in
    parentheses made of synthetic tokens (not slices of any source), so
    `$e * 2` keeps `$e` whole.
- **Macros 2.0** (`macro m(...) { ... }`, `macro m { ..., ... }`) are the
  same rules.

### 6.4 Rounds and scope

Expansion runs in rounds, each in parallel over every file of every
crate:

1. Collect the definitions.
2. Expand every call whose macro is found, and the calls in its output,
   up to the recursion limit of 128.
3. Load the files of any new `mod` items.

Rounds repeat until nothing changes. This handles macros that define
macros, and modules declared inside `cfg_select!`.

A definition's position is its file's position in the crate's text
(`ParsedFile::pos`, built from each `mod` item's place in its parent),
then its own. A call `m!` finds, in order:

- the last `macro_rules! m` before it in its module or an enclosing one
  (`#[macro_use]` modules pass their macros to their parent);
- a macro exported by a crate in its macro prelude (`#[macro_use] extern
  crate`, and `std` or `core`);
- a built-in.

Paths and macros brought in by `use` are found by name resolution's
module tree and imports (section 5), rebuilt at the start of each round,
so an import made by one round's expansions is seen by the next. A
macro 2.0's body resolves where the macro is defined (5.4). Only proc
macros of crates outside the session are still found by name.

### 6.5 Built-in macros and attributes

`assert!(c)` is expanded as rustc expands it: `if !(c) { ::core::panicking::panic("assertion failed: c") }`, or `::core::panic!(message)` with a message.
`panic!` and `unreachable!` (the built-ins `core_panic`, `std_panic` and
`unreachable`) become `core`'s macro for the edition of the crate they
are called in: `::core::panic::panic_2021!(..)`, or `panic_2015!` before
2021 (`std`'s own `panic_2015!` for `std`'s `panic!`, which takes any
payload).

Done in expansion: `cfg_select!`, `cfg!`, `include!`, `stringify!`,
`concat!`, `line!`, `column!`, `file!`, `module_path!`, `env!`,
`option_env!`, `compile_error!`. `concat!` expands the built-ins called
in its arguments first, as rustc does (`concat!(stringify!(u8),
"::unchecked_add")`, which `core`'s `assert_unsafe_precondition!`
writes).

`asm!` stays a call, and expansion adds to it what the later stages need
(`expand/asm.rs` reads its arguments): each template, worked out to a
string literal (a template may be a macro's call, `concat!` or a
`macro_rules!` that gives one, expanded now as rustc does), then each
operand's expressions, parsed. Name resolution and type checking see
those expressions as any others, and lowering reads what each is from the
call's tokens. A definition with
`#[rustc_builtin_macro]` dispatches to these by name.

`#[global_allocator]` (`expand/allocator.rs`) adds the allocator shim
after its static: the functions `alloc` declares and the compiler
supplies (`__rust_alloc`, `__rust_dealloc`, `__rust_realloc`,
`__rust_alloc_zeroed`), each calling the static's `GlobalAlloc` method,
with `__rust_no_alloc_shim_is_unstable_v2` (nothing) and
`__rust_alloc_error_handler` (an abort, as a panic would be) beside them,
all `#[no_mangle]`. Monomorphisation keeps a program's `#[no_mangle]`
functions with `main`, and lowering makes `alloc`'s declarations of
those names calls of these.

`format_args!` (`expand/format.rs`) is expanded to code that builds
`core::fmt::Arguments` as `core`'s own `fmt::write` reads it, so later
stages compile it as any other code. The format string (a literal, or
`concat!` and the like of literals) is parsed into literal pieces and
placeholders, each with its argument (next, by position, by name, or a
name it captures, `{x}`), its trait (`Display`, `Debug`, `LowerHex`...),
fill, alignment, sign, `#`, `0`, debug hex, width and precision (either
from an argument, `1$` and `.*`). These are encoded as the template
`core` documents on `Arguments` (pieces with their lengths, placeholders
as a byte of flags and the fields they say), and each placeholder (and
each width or precision from an argument) gets an `rt::Argument`:

```text
match (&a, &b,) {
    args => unsafe { ::core::fmt::Arguments::new(b"\xC0\x04 is \xC3...",
        &[::core::fmt::rt::Argument::new_display(args.0), ...]) },
}
```

The arguments are each evaluated once, by reference, as rustc does. A
string with no placeholders is `Arguments::from_str`. `fmt::rt` is
private to `core::fmt` (rustc reaches it through lang items): the
expansion's own tokens (not the arguments') resolve as if written in
`core::fmt`, the module of the `format_arguments` lang item, as a macro
2.0's body resolves at its definition (`Session::format_texts`). A
format string expansion cannot see is left as a call, which lowering
makes a trap.

Left as calls for type checking and lowering: `asm!`, `global_asm!`,
`include_str!`, `include_bytes!`, `offset_of!` and the like.

**Built-in derives** (`src/expand/derive.rs`, done): `Clone`, `Copy`,
`Debug`, `Default`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`.

- **What each gives.** Each reads the item's shape (name, generic
  parameters, `where` clause, fields or variants) and writes an `impl` as
  source text, which is parsed like any macro's output. The impls do
  what each trait's documentation says a derive does: fields in order,
  and variants compared by their order, then their fields.
- **Generics.** The impl keeps the item's generic parameters, without
  defaults, and bounds each type parameter by the trait.
- **Paths** start at `::core`, which every crate can name (`core` itself
  through `extern crate self as core`).
- **How they are found.** A derive is found as rustc finds it, through
  the prelude's `#[rustc_builtin_macro]` definitions, or by name when
  `core` is not in the session.
- **Results.** In `core`, `alloc` and `std`, 1,188 derives expand with no
  errors, and every path in them resolves.

### 6.6 Procedural macros

**Working as an experiment** (`src/proc_macro.rs`, `src/json.rs`). Proc-macro
libraries built by rustc run through the toolchain's
`libexec/rust-analyzer-proc-macro-srv`, a separate process. Its protocol
was learnt by running it (its error messages name the fields it wants),
and is written down at the top of `src/proc_macro.rs`.

- **Function-like macros** are found by name or path, like any macro.
- **Attribute macros** replace their item with their output.
- **Derives** add their output after the item. The item is passed
  `cfg`-stripped and without its `#[derive]`.
- **Test.** `tests/proc_macro/hello.rs` (a derive, a function-like and an
  attribute macro) expands `tests/proc_macro/use_hello.rs` to what rustc
  gives, including the exact tokens the macro receives.

This is not how rustc does it. rustc loads the library into its own
process and calls it through `proc_macro`'s bridge; the server and its
JSON are rust-analyzer's way round not being rustc. The server also
declares its API "highly unstable" and runs only with
`RUST_ANALYZER_INTERNALS_DO_NOT_USE` set. The alternative is to load the
library ourselves, which we will do once we compile proc-macro crates
(section 6.7); the token conversion and the expansion hooks stay.

### 6.7 Loading proc-macro libraries ourselves (later)

**Status (2026-12-17):** done for our own `proc_macro` crate: macro crates
are compiled by `epitome-rustc` against it and loaded into the compiler
(`jit.rs`: no process, no JSON, spans and hygiene kept), with a host
executable (`--proc-macro-exe`) as the other way (`docs/proc-macros.md`).
Macro crates still come from source (`--extern name=macros.rs`); loading
the toolchain's prebuilt libraries, which are built against rustc's bridge,
is not done and the server stays for them.

Decided (2026-11-05): the server stays until `epitome-rustc` can
compile proc-macro crates itself. Then we build both sides of the
bridge: the macro library, and the `proc_macro` crate it links against.
The bridge becomes an interface of our own, not the private one of each
rustc version, and libraries are loaded in-process with no JSON and no
second process. Until then, proc macros must come from the same
toolchain as the server.

## 7. Types

### 7.1 Definitions

**Done** (`src/ty/collect.rs`). Every item gets its signature, keyed by its
`DefId`, in one pass over the definitions (an item's parent, an impl or
trait, always comes before it). It records:

- **Generic parameters**, with a trait's `Self` as parameter 0, an impl's
  or trait's parameters first in its items' lists, and defaults (which
  may name `Self`).
- **Predicates** from bounds and `where` clauses. `Item = T` bindings
  become projection predicates; `?Sized` is dropped.
- **Fields and variants**, function signatures (the receiver first),
  impl headers, supertraits and auto traits.
- **The types of aliases, constants and statics.** An alias is expanded
  where it is used, worked out when first needed.

`--dump-sigs` prints every signature, one per line:

```text
fn core::option::{impl}::map<U, F>(Option<T>, F) -> Option<U> where <F as FnOnce<(T,)>>::Output == U, F: FnOnce<(T,), Output = U>
fn core::iter::traits::iterator::Iterator::next(&mut Self) -> Option<<Self as Iterator>::Item>
```

On `core`, `alloc` and `std`, the run takes 0.07 s and gives 54,523
signatures and 13,818 impls. 0.3% of them contain an error type, every
one naming a crate outside the session (`libc`, `hashbrown`, `unwind`).

### 7.2 The type table

**Done** (`src/ty/mod.rs`, `src/intern.rs`). A type is a `Ty(u32)`, an
index into an interned table of `TyKind`s, so equal types have equal ids.
Everything inside a `TyKind` is an id as well, so `TyKind` is `Copy`. The
kinds:

- **Primitives:** `bool`, `char`, `str`, the integers and floats, `!`.
- **Built-up types:** `Tuple(List)`, `Ref` and `Ptr` (with mutability),
  `Array(Ty, ConstId)`, `Slice`.
- **Items:** `Adt(DefId, List)`, `FnDef(DefId, List)`, `FnPtr(SigId)`,
  `Dyn(DynId)`, `Foreign(DefId)`.
- **Generic and associated:** `Param(ParamId)`, `Projection(assoc DefId,
  List)` with the self type first in the list, `Opaque(OpaqueId)` for
  `impl Trait`, and `ConstArg(ConstId)` for a constant in an argument
  list.
- **For checking:** `Infer(var)` and `Error`.

Lifetimes are not kept: they matter for borrow checking, not code
generation.

The interner is split into 16 shards by hash, each with its own locks,
so parallel jobs can add types; an id's low bits name its shard. Maps use
our own hasher (`src/hash.rs`).

Turning written types into `Ty`s (`src/ty/lower.rs`) uses name
resolution's results:

- Missing generic arguments take their defaults.
- `T::Item` and `Self::Item` become projections through a trait bounding
  `T`. The bounds searched are those of the current item and its
  parents, so a method's `where T: Deref` bounds its impl's `T`.
- `<T as Tr>::Item` is a projection directly.
- `Fn(A) -> B` becomes `Fn<(A,)>` with `Output = B`.
- A module never stands for a type: `u8` in `core` is the primitive,
  though a module `u8` is in scope.

### 7.3 Checking a function

Each function body is checked on its own, in parallel: inference
variables, unification, expected-type propagation, integer and float
fallback, coercions (deref, unsize, reborrow, never, closures to `fn`
pointers), auto-deref and auto-ref in method lookup, operator overloading
through the lang-item traits, closures' capture analysis and their `Fn*`
kind, and patterns' default binding modes. The results go in side tables
keyed by `NodeId`: `ty`, `adjustments` (the derefs, borrows and
coercions applied to an expression), `method` (the picked method and its
generic arguments), `field` indices, and pattern binding modes.

Trait solving is a goal-based search over impls and where clauses with
a cache, including associated type projection and normalisation, auto
traits, `Sized`, and the built-in impls (`Copy` for primitives, `Fn` for
closures, and so on).

So far (`src/typeck/`):

- `infer.rs` holds a body's variables: general, integer or float, bound
  by unification, with snapshots to undo a probe (trying an impl).
- `check.rs` checks expressions against the type expected of them, and
  patterns against the type they match, through references with default
  binding modes. The types go in a table by node. Method calls find
  inherent methods through `&` and `Box`, borrowing the receiver for
  `&self`, and record the method. Impls are indexed by the head of their
  self type (an ADT, a primitive, `[T]`, `&T`, ...), so lookup does not
  scan every impl.
- The coercions so far: `!` to anything, `&mut T` to `&T`, unsizing
  (`&[T; N]` to `&[T]`, `&T` and `Box<T>` to `dyn Trait`), deref
  coercion (`&String` to `&str`), `&T` to `*const T`, and function items
  and closures to `fn` pointers.
- Unsuffixed integers and floats left unknown become `i32` and `f64`.

Traits (`traits.rs`):

- **What a body may assume**: its item's and parents' `where` clauses,
  `Self: Trait` inside a trait, every supertrait, and the bounds a trait
  declares on its associated types (`type IntoIter: Iterator<Item =
  Self::Item>`) and that `Iterator<Item: Copy>` puts on them.
- **Selection** (`T: Trait<A>`): what the body assumes; the bounds of a
  `dyn` or `impl Trait`; obligations on a variable (from a generic
  function's bounds, or an `impl Trait` it returns); built-ins (`Sized`,
  `Tuple`, auto traits, `Fn` for closures, function items and pointers,
  `Future` for `async` blocks);
  then impls, found by trait and the head of the self type, each tried
  in a snapshot with its own `where` clauses checked a few levels deep.
  Missing trait arguments take their defaults (`Add` is `Add<Self>`).
  One impl is an answer; several is ambiguous, not an error.
- **Projections** (`<T as Iterator>::Item`) are normalised from what the
  body assumes, or from the selected impl's associated type. One that
  waits on a variable becomes a variable itself, with a pending
  obligation tried again as types become known. One with no variable
  and no impl stays a projection (rigid, in a generic body).
- **Method calls**: for each autoderef step (through `&`, `Box` and
  `Deref`, then an array's slice), the receiver by value, `&` and `&mut`,
  inherent methods before trait methods. Trait candidates come from an
  index of trait items by name, bounds first, then traits in scope.
- **Operators, `*`, `[]`, calls, `for`, `?` and `.await`** go through
  their lang-item traits when the types are not primitive.
- **Closures** passed to a generic function take their parameter and
  result types from its `F: FnMut(A) -> B` obligations. Closure
  arguments are checked after the others, so that those settle `A`.
- **`async` blocks** have a type of their own (`TyKind::AsyncBlock`,
  by where the block is written, as for a closure), whose `Output` is
  the block's value, or what a `return` in it gives. An `async fn`'s
  signature returns the same kind of future, written at the function's
  node, with the declared result type as its `Output` and the function's
  own generic parameters as its arguments; its body is checked against
  the declared result type. Lowering supports neither yet.

What lowering is told (`TypeckResults::tables`, per file, by node):

- `methods`: the function each method call, overloaded operator (`+`,
  `==`, `+=`, unary `-`, `!` and `*`, `[]`) and call through the `Fn`
  traits calls, with its generic arguments. A trait's method has `Self`
  first; monomorphisation picks the impl.
- `adjustments`: what is done to an expression's value before its use,
  in order: `Deref` (built in), `OverloadedDeref` (`Deref::deref`),
  `Borrow(m)` (autoref, or the end of a deref coercion), `Unsize`,
  `NeverToAny`, `ReifyFnPointer` and `ClosureFnPointer`. A method
  receiver, a field's base and an index's base carry their autoderef
  steps; coerced expressions carry their coercion.
- `pat_derefs` and `bindings`: how many references a pattern matched
  through (default binding modes), and whether each binding binds by
  value, `ref` or `ref mut`.

`--dump-types` shows them after each type: `[method]`, `{*, &}`,
`{through 1 &}`, `{by ref}`.

Const evaluation (array lengths, `const` items, const generics) is an
interpreter over the typed AST, the same walk as lowering but producing
values.

## 8. Lowering to Epitome IR

### 8.1 Layout (`src/layout.rs`) and constants (`src/consteval.rs`)

Done. A `LayoutCx` works out the layout of concrete types, once each,
from any thread: size, alignment, fields' offsets, the ABI (`Scalar`,
`ScalarPair`, or in memory), and the largest niche.

- Pointers to slices and `str` carry a length; to `dyn Trait`, a vtable.
- `repr(Rust)` fields go in order of decreasing alignment; `repr(C)`,
  `packed(n)`, `align(n)` and `transparent` are followed.
- Enums have a tag (the `repr`'s integer or the smallest that holds the
  discriminants), or, when all variants but one carry no data, use a
  niche in that one (`Option<&T>`, `Option<NonZero<u32>>`).
- Pattern types (`pattern_type!(u32 is 1..)`, `*const T is !null`, as
  `NonNull` and the `NonZero` integers are built) are `TyKind::Pat`, with
  their range; they narrow the scalar.
- The constant evaluator covers array lengths, discriminants, integer
  `const`s, `MIN`/`MAX`/`BITS`, `size_of`/`align_of`, other associated
  constants of the primitive types (`char::MAX_LEN_UTF8`, from their
  inherent impls), the integer methods `core`'s constants use
  (`u32::MAX.ilog10()`, `ilog`, `pow`, `count_ones` and the rest, each
  in its receiver's type, so `u128::MAX.ilog10()` is right), and `len`
  of a string or byte string constant. `core::fmt` sizes its buffers
  with these.
- An array length written `size_of::<T>()` (`[u8; size_of::<Self>()]`,
  the integers' `from_le_bytes`) is `Const::SizeOf(T)`, which
  substitution reaches, rather than an expression evaluated without its
  instance's types. A byte string literal's type has its length as a
  value.
- `--dump-layout` prints every non-generic type's layout;
  `tests/layout_vs_rustc.rs` checks 45 types' sizes and alignments
  against a program rustc builds.

### 8.2 Monomorphisation (`src/mono.rs`)

Done. Starting from `main` (or, with none or with `--lib`, every
function of the last crate that is not generic), it finds every function the program needs at
the generic arguments it is used with, and the closures, statics,
constants, vtables and drop glue. Each item is a job on the pool;
finding a new one adds a job.

- A body is walked with its arguments put in place of its parameters,
  and the types it mentions normalised. The calls come from type
  checking's tables: paths to functions, `methods` (method calls,
  overloaded operators, `*`, `[]`, calls through `Fn`), `implicit` (the
  `IntoIterator::into_iter` and `Iterator::next` of `for`, the
  `Try::branch` and `FromResidual::from_residual` of `?`), and
  `adjustments` (`Deref::deref`, and unsizing to `dyn`, which needs the
  type's vtable).
- A trait method resolves to the impl's method, or the trait's default,
  by the type checker's own selection. With concrete types, impls'
  `where` clauses are checked deeper than in bodies, and where several
  impls match (specialisation), the one more specific than all the
  others is taken: the others match its header, its `where` clauses
  assumed. Where that leaves several (headers that match each other,
  differing only in `Sized`: `impl<W: Write + ?Sized>` and `impl<W:
  Write>`, as `Write::write_fmt`'s `SpecWriteFmt` has), the one that does
  not relax `Sized` is taken, by the implicit `Sized` bounds the
  predicates do not record. An impl that leaves an item out takes it
  from the impl it specialises: the next most specific of those that
  match, and failing those the trait's default (`ZipImpl`'s impl for
  `TrustedRandomAccess` iterators has no `fold`, its impl for
  `TrustedRandomAccessNoCoerce` ones does). A `where` clause's
  supertraits take the trait's defaults for arguments not written
  (`T: BytewiseEq` brings `T: PartialEq<T>`).
- A vtable of a type for a `dyn` trait (from unsizing to `dyn`) needs
  each method of the trait and its supertraits, at the trait's arguments
  (`dyn FnMut(&str) -> bool`), a supertrait's put in terms of the
  trait's. `vtable_methods` fixes their order, which lowering's vtables
  and calls through `dyn` both follow: each trait's own methods in the
  order they are written, the trait first and then its supertraits.
  Methods with generic parameters of their own are left out.
- Calls the compiler implements need no item: a closure or function
  pointer called through `Fn` (a function item's own body runs), a `dyn`
  method, `Clone` of a tuple or a `Copy` type.
- Drop glue (`src/drops.rs`). A type needs dropping if it has a `Drop`
  impl, is a `Box` or a `dyn`, or holds by value something that needs
  it; `ManuallyDrop` and unions hold their contents without dropping
  them. A body may drop a value of any type its expressions and patterns
  have, so each such type's drop glue is an item (more than are used:
  most values are moved, not dropped). A type's glue needs its
  `Drop::drop` and the glue of each part it holds; a vtable needs its
  type's glue; and `core`'s `drop_glue` (which `drop_in_place` calls, and
  whose body the compiler replaces) needs its type's.
- `impl Trait` as a result is an opaque type with its owner's generic
  arguments (`TyKind::Opaque(id, args)`), as a closure's type carries the
  arguments of the item it is written in. Type checking records what
  each opaque type is (its hidden type), from its owner's body;
  monomorphisation puts that in its place. `impl Trait` as a parameter
  is a generic parameter of its own, after the written ones, so callers
  choose it as they do the others.
- **Only reachable bodies are type checked.** A build starts with no
  body checked, and monomorphisation checks bodies as it reaches them,
  in rounds: an item whose body (a function, constant or static) is not
  checked yet waits, as does one that needs an `impl Trait`'s hidden type
  from an owner not checked yet; the bodies the waiting items need are
  checked together on the pool, and those items are walked again. A
  `std` hello world checks 2,040 bodies of 40,093, in 0.1 s instead of
  2.9 s on a Mac, and builds in 2.9 s (13 s of CPU) instead of 5.1 s
  (38 s). `--typeck-stats` and `--dump-types` still check everything, as
  does a build with `EPITOME_TYPECK_ALL` set. (Checking everything also
  wrongly gives a closure in an item nested in a function, such as a
  `const _`, to the function, which makes items for it that are never
  used.)
- `--dump-mono` prints the items, `--mono-stats` counts them and what
  could not be resolved (all of it with `EPITOME_MONO_ALL` set), and how
  many bodies were type checked.

From every non-generic function of `core` with a body (on mandelbrot):
28,688 items from 54,624 uses, in 0.1 s. 43 uses (0.1%) are not
resolved: mostly calls whose arguments type checking left unknown
(`array::try_from_fn` with a `dyn` in its result).

### 8.3 Lowering bodies (`src/lower/`)

Done for the programs in `tests/run/`. Each function instance and
closure that monomorphisation finds becomes an IR function. Its body is
walked straight from the syntax tree with type checking's tables, the
instance's arguments put in place of its generic parameters as it goes.
Every function is declared first, in order of name, so any body can call
any other; then each is defined.

- **Values.** A type whose layout is one scalar is an SSA value: `iN` by
  size (`bool` is `i8`), `half` (`f16`), `float`, `double` or `fp128`
  (`f128`), or `ptr`, as rustc's IR has them. Epitome's code generator
  computes `half` in `float` where the machine has no half-precision
  instructions, and `fp128` by calling the runtime (`__addtf3` and the
  rest), as LLVM does. An `f128` literal is rounded to quad precision
  exactly (`quad.rs`), not through `f64`. A cast from a float to an integer saturates, as Rust's `as` does
  (`llvm.fptosi.sat`; for `f128`, comparisons and selects around a
  conversion through 128 bits): out-of-range values give the nearest the
  integer holds, and NaN gives 0. A type of size
  zero is no value. Everything else is kept in memory and handled by its
  address: structs, enums, tuples, arrays, and pointers to unsized types
  (an address and a length).
- **Places.** Every local is a stack slot, an `alloca` of its size and
  alignment in the entry block. A place (`a.b[i]`, `*p`) is an address: a
  byte offset for a field, from the layout, and `index * stride` for an
  element, checked against the length. Expressions give a place or a
  value, and type checking's adjustments are applied to it in order:
  `*`, `Deref::deref`, `&`, unsizing (`&[T; N]` to `&[T]`, and a struct
  ending in an array to one ending in a slice), function items made
  pointers.
- **Calls.** Between our own functions: a scalar argument is passed as
  itself, a zero-sized one not at all, and one in memory by the address of
  a copy the callee may change (the callee copies it into its own slot
  first, so a caller may pass the address of a place it still uses). A
  result in memory is written through a pointer passed first. A trait
  method resolves to the impl's by the same code monomorphisation uses.
- **The C convention.** Functions of the C ABI (declared in `extern`
  blocks, defined as `extern "C" fn`, and called through `extern "C" fn`
  pointers; `"C-unwind"` and `"system"` are the same here) pass scalars as
  ours do, and aggregates as C does, from the layout's scalars and their
  offsets (every variant's of an enum, every field's of a union):
  `Cx::c_pass` gives each argument and the result a `Pass`, as clang's IR
  has them, and the code generator turns those into registers and stack.
  - x86-64 (System V): an aggregate of up to 16 bytes, its fields at
    their alignment, has each eightbyte classed SSE if all it holds is
    floating-point, INTEGER otherwise, and is passed as one IR argument
    per eightbyte (`double`, or `float` for the last four bytes; an
    integer of the bytes left, rounded up to a power of two), and
    returned as one value, a struct of them (`{ i64, double }`) for two.
    One whose eightbytes do not fit in the integer and SSE registers
    still free (six and eight, less what the arguments before it took)
    goes on the stack whole, as a larger one does: a pointer with
    `byval`, whose bytes the code generator copies to the argument area.
    A larger result is written at an address passed first (`sret`),
    which the callee gives back (in `rax`).
  - AArch64 (AAPCS64, Apple's): a homogeneous floating-point aggregate
    (one to four of `f32` or of `f64`, filling it) is `[N x float]`, in
    floating-point registers; any other up to 16 bytes is `i64` or
    `[2 x i64]` (`i128` when 16-byte aligned), in integer registers; a
    larger one is passed by the address of a copy the caller makes, and
    a larger result written at an address passed in `x8` (`sret`).

  A value passed in pieces is copied to a slot with room for them (a
  3-byte struct passes as an `i32`), loaded from there piece by piece
  (arrays element by element, then `insertvalue`); one received in pieces
  is stored to such a slot and used from there. Aggregates of `f16` or
  `f128`, aggregates as variadic arguments, RISC-V's convention, and
  extending small integers to 32 bits as Apple's and System V's callers
  do are not done yet.
- **Control flow.** `if` (with `let` chains), `loop` and labelled blocks
  with `break` values, `while` and `while let`, `for` through
  `IntoIterator::into_iter` and `Iterator::next`, `?` through
  `Try::branch` and `FromResidual::from_residual`, `try` blocks (through
  `Try::from_output`, a `?` in one giving the block's value), `return`,
  `let else`.
- **Patterns.** A pattern is matched against a place: each test branches
  away when it fails, and bindings are made as the match goes. Enums are
  read and written through their layout's tag, directly or in a niche.
  Literals, ranges, constants, tuples, structs and variants, references,
  slices (with `rest @ ..`), or-patterns (each alternative binding into
  the same slots) and `@` bindings are lowered. A `match` tries its arms
  in order.
- **Closures.** Type checking records what each closure captures: every
  local of an enclosing body it uses, by value in a `move` closure or
  where the body moves a value that is not `Copy` out of it, by reference
  otherwise. Whole variables are captured, not the fields used (as in
  edition 2018), so a `move` closure that uses one field of a local
  drops all of it when it is dropped, where rustc's edition 2021 drops
  the other fields with the local. A closure's value is a tuple
  of its captures, and its function takes a pointer to that tuple first.
  Calls through the `Fn` traits go to the closure's function, the function
  item's own function, or through a function pointer. A closure taken by
  value by `FnOnce::call_once` is dropped after the call; one whose body
  moves out of what it captured is not lowered yet.
- **Constants.** One the evaluator can work out is an immediate; any other
  has its initialiser lowered where it is used. A `static` whose value
  the evaluator can work out (an integer, `bool` or `char`) is constant
  data. Any other (`AtomicU32::new(5)`) starts as zeros, and a function
  that runs its initialiser and stores the value is listed in
  `llvm.global_ctors`, to run before `main` (a static's initialiser is
  a constant expression, with no effects to run in another order). Before
  that, the function is run at compile time (`lower/image.rs`): an
  interpreter of the IR, with memory as bytes (stack slots, and globals as
  their initialisers give them) and the addresses of globals kept as
  relocations, follows it and the functions it calls (integer arithmetic,
  comparisons, casts, control flow, `llvm.memcpy` and `llvm.memset`).
  What it leaves in the static becomes the static's initialiser (a packed
  struct of bytes and addresses), and nothing runs at start-up; floating
  point, atomics, a function with no body or a spent budget leave the
  start-up function. Const generic arguments are values in bodies.
- **Thread locals.** A `#[thread_local]` static is a `thread_local` global,
  each thread's copy starting as its initialiser (worked out as above),
  and every use of its address is `llvm.threadlocal.address`, which
  Epitome's code generator makes TLV descriptors on macOS, descriptors
  (tlsdesc) on AArch64 ELF and initial-exec loads on x86-64. `thread_local!`
  is `std`'s macro over these, and works as written. A thread local whose
  initialiser cannot be worked out at compile time is initialised at
  start-up in the main thread only.
- **Intrinsics** (`#[rustc_intrinsic]` functions of `core`) are lowered at
  the call: sizes and alignments, `transmute`, the arithmetic ones
  (wrapping, unchecked, with overflow, saturating), bit counts and
  rotations, pointer offsets, metadata and `aggregate_raw_ptr`,
  `copy_nonoverlapping` and its kin, `compare_bytes` (libc's `memcmp`),
  `discriminant_value`, the float maths of `core`'s float methods
  (`sqrtf16`, `floorf32`, `fmaf64`, `copysign`, `round_ties_even`, the
  minimums and maximums, `powi`) and of the C library's (`sinf32`,
  `expf64`, `powf32`, `log10f16`) as LLVM's intrinsics of the same names,
  which the back end makes calls of the C library's functions,
  `float_to_int_unchecked`, the `*_algebraic` arithmetic as plain
  arithmetic, `const_eval_select` (the run-time function), the checks of a build
  without debug assertions (`ub_checks` is false), and the atomics:
  loads, stores, read-modify-writes (exchange, add, subtract, the bit
  operations, signed and unsigned maximum and minimum), compare-exchange
  (strong and weak) and fences, with the orderings their const arguments
  name (Rust's `Relaxed` is IR's `monotonic`). An atomic pointer is worked
  on as the integer of its size. Also: funnel shifts (`llvm.fshl` and
  `llvm.fshr`), `disjoint_bitor` as a plain `or`, `carrying_mul_add` at
  twice the width (from products of 64-bit halves for 128-bit integers,
  as the back end has no wider arithmetic), `carryless_mul` as a loop over
  the bits (one iteration a bit: correct, not fast), `raw_eq` as a
  `memcmp`, `typed_swap_nonoverlapping` through a temporary, `breakpoint`
  as x86-64's `int3`, and `type_id` as a 128-bit FNV-1a hash of the
  type's key (the paths of the items in it and where each is written,
  the key symbols use), equal only for the same type within one program;
  `type_id_eq` compares the two as integers. Not done: the intrinsics
  that only run at compile time (`type_of`, `size_of_type_id`,
  `type_id_vtable` and the other reflection ones), which need a constant
  evaluator, and `va_copy` and `va_end`, which need C variadics.
- **`asm!`** (x86-64) becomes an IR inline-assembly call, as rustc writes
  it (`lower/asm.rs`): templates joined by newlines with `{0}`, `{name}`
  and `{}` made `${k}` (outputs numbered first) and Rust's modifiers
  made LLVM's; `out` as `=&` and `lateout` as `=`, `inout` with a tied
  input, register classes and registers as constraints; `const`
  operands written in, `sym` operands as `s` inputs; and the flags,
  memory, side effects, stack alignment and syntax from its options,
  `clobber_abi("C")` as clobbers of the registers the C convention does
  not keep.
- **`builtin #` forms**, which `core`'s macros expand to, are parsed by
  name into nodes with their parts: `offset_of(T, a.b.0)` and
  `field_of(T, Variant.f)` with the container's type and the field path
  as tokens, `type_ascribe(e, T)` and `wrap_binder(e)` and
  `unwrap_binder(e, T)` with an expression and a type, and the pattern
  `deref(p)` with its pattern. `offset_of` is a `usize` constant, the
  sum of the offsets along the path in the layouts; `type_ascribe` is its
  expression, checked as the type written; the binder forms are their
  operand, as an unsafe binder type (`unsafe<'a> &'a T`) is the type it
  binds, lifetimes not being kept; `deref!(p)` matches `p` against what
  the value dereferences to, through `Deref::deref` (after the
  references default binding modes pass, as rustc does); and the type
  `field_of(T, f)` is `FieldRepresentingType<T, VARIANT, FIELD>` with the
  indices as const arguments. In `repr(Rust)` types (tuples among them)
  the offsets are this compiler's layout's, which may differ from
  rustc's: neither is promised.
- **`dyn`.** A pointer to a `dyn Trait` is the value's address and its
  vtable's. A vtable is a private constant made the first time it is
  needed: the type's drop glue (null if it needs none), size and
  alignment, then each method's address in `vtable_methods`' order (a
  closure's `call` and `call_mut`: its own function). Unsizing to `dyn`
  takes the vtable of the concrete type; from `dyn A + Send` to `dyn A`
  keeps it. A method of a `dyn` is called through its vtable entry, with
  the value's thin address as `self`; `Fn::call` and `FnMut::call_mut`
  (a call of a `&dyn Fn(A) -> B`) pass the arguments one by one, as the
  closure's function takes them. `size_of_val` and `align_of_val` of a
  `dyn`, and `vtable_size` and `vtable_align`, read the vtable.
- **Drops** (`lower/drop.rs`). Everything a body owns that needs
  dropping is a root: a local, a parameter, or a temporary (a value
  expression used as a place: borrowed, a method's receiver, a field's
  base, a `match` scrutinee). Each root is in a scope, dropped when
  control leaves it, the last made first: at its end, or on a `break`,
  `continue`, `return` or `?` past it. Blocks are scopes for their
  locals; statements, conditions, `match` arms, a block's last
  expression, and each iteration of `while` and `for`, for temporaries
  (as edition 2024 has them: the temporaries of a block's last
  expression go before its locals, those of an `if let`'s scrutinee
  before its `else`); the function for its parameters, which go after
  its body's locals. A `let` keeps the temporaries its initialiser
  borrows (`let r = &f();`, also through tuples, arrays, struct literals,
  casts and blocks) for its block.
  - **Flags.** Each root has a drop flag, a byte in the frame: set when
    it is initialised, cleared when it is moved out or dropped. A drop
    tests it, so a value moved on one path and not another is dropped
    once. A place expression used as a value moves out of what it names
    (a local, a field of one, a temporary); so do a `move` closure's
    captures, a struct literal's shorthand fields and its `..base`.
    Assigning to a place drops what it held first (a local's, if its
    flag says it holds a value).
  - **Parts.** Moving a field out of a root (`let a = p.a;`) or binding
    part of it by value in a pattern (`Some(x)`) gives that path a flag
    of its own. The root is then dropped part by part: each part not
    moved, and each moved part whose flag says it holds a value again.
    Which parts of a root move is only known at the end of the body, so
    a root that can have parts moved (a struct, tuple, enum or closure
    with no `Drop` impl) is dropped and initialised in blocks of their
    own, filled in once the body is lowered. A pattern's bindings move
    out only once it has matched, and a `match` arm's guard has held.
  - **Glue.** A type's drop glue is a function taking a `*mut T`: its
    `Drop::drop`, then each field in order (an enum's, for the variant it
    holds), each element of an array or slice, each capture of a closure;
    a `Box`'s pointee before the `Box`'s own `Drop` frees it; through the
    vtable's first entry for a `dyn`.
  - **Boxes.** Moving out of a box (`let x = *b;`) is a move path into
    what it holds; the box is then dropped as its own `Drop` (which frees
    it) and its allocator, without its contents. A box dereferenced as a
    value expression (`*Box::new(x)`) is a temporary, so it is freed.
  - **Not yet:** moving out of a closure's capture in its body, or out
    of an array by a pattern (`let [a, b] = arr;`), or-patterns that
    move what they bind. (A panic unwinds: see 8.5, "Unwinding".)
- **`Box` and allocation** are `alloc`'s own code, compiled from
  rust-src with `core` (a program with `extern crate alloc;` and a
  `#[global_allocator]`): `Box`, `Vec`, `String` and `Box<dyn Trait>`
  allocate through the allocator shim (section 6.5) and free when
  dropped. A `Box<T>` is dereferenced through the pointer in its
  `Unique<T>`; the compile-time allocation intrinsics give null and do
  nothing at run time, as rustc's build does.
- **Formatting** is `core::fmt` itself, compiled as any other code from
  the expansion of `format_args!` (section 6.5): `write!`, `Display` and
  `Debug` of integers, floats, strings and derived types, `{:#?}`, and
  user `Display` impls all run as rustc's build does.
- **Panics** run `core`'s and `std`'s own code, as with rustc's
  `panic=abort`: `core::panicking` builds the `PanicInfo` and calls
  `panic_impl`, which is the program's `#[panic_handler]` (`std`'s prints
  the message and where, then aborts). The checks lowering makes call
  `core`'s lang items: an index out of bounds `panic_bounds_check`, and a
  division by zero or `MIN / -1` the `panic_const_*` ones (monomorphisation
  keeps them as roots). Arithmetic wraps, as in a release build.
  With `-C panic=immediate-abort`, a call of a panic function is a trap
  instead: each aborts before anything else.
- **`#[track_caller]`** functions (those with the attribute, or a trait
  impl's method whose trait method has it, as `SliceIndex::index`) take
  their caller's `&'static Location` as a last, unseen argument.
  A caller that is `#[track_caller]` itself passes its own on; any other
  passes a constant `Location` of the call (a method call's name, an
  overloaded index's `[`, the start of anything else; in code a macro
  made, the macro's call), which `Location::caller()`
  (`caller_location`) gives back. rust-src's paths are named as rustc's
  prebuilt `std` names them (`/rustc/<commit>/library/...`). Not yet: a
  `#[track_caller]` function as a function pointer or in a vtable.
- **Inlining and coldness.** `#[inline(never)]` gives a function
  `noinline`, `#[inline(always)]` `alwaysinline` and `#[cold]` `cold`, as
  rustc gives them, whether written directly or through `cfg_attr` (std's
  `#[cfg_attr(not(panic = "immediate-abort"), inline(never), cold)]`);
  a closure has its own (`#[inline(never)] |x| ...`), not its function's.
  A direct call of a cold function is `cold` too. epitome-opt's inliner
  honours all three: so `panic_fmt`, `unwrap_failed`, `slice_error_fail`
  and the other panic entry points stay out of line. A plain `#[inline]`
  gives nothing, where rustc gives `inlinehint`: it is there to make a
  body available to other crates, which a whole-program build has
  anyway (generic or not), and the inliner's bonus for the hint made
  `std` formatting 12% slower on the Mac and a hello world 3 KB bigger.
  A `std` hello world's code went from 136,824 to 133,156 bytes on the
  Mac and from 112,351 to 111,159 on x86-64, its build time unchanged.
- **`unnamed_addr`.** Every function defined, and every private
  constant (string literals, vtables, promoted constants), is
  `unnamed_addr`, as rustc makes them: Rust promises neither a unique
  address. epitome-opt then merges identical ones
  (`docs/design/merge.md`): `<u64 as Display>::fmt` and `<usize as
  Display>::fmt`, `drop_in_place` of types that drop the same way, and
  string literals and vtables with the same contents. `static`s are not
  private and stay without it. A `std` hello world's code went from
  133,156 to 131,956 bytes on the Mac and from 111,159 to 109,983 on
  x86-64, its constants from 10,500 to 8,775 and 7,617 to 6,606.
- **Symbols** are the item's path and arguments, made safe for an
  assembler, and a hash of where the item is written and of its
  arguments in full; `#[no_mangle]`, `#[export_name]` and foreign items
  keep their own names.

A function whose body uses something not supported yet gets a body that
traps, and `--lower-stats` lists each with why. Where what is not
supported is only reached on the way to a panic (upcasting a `dyn` to a
supertrait's, a `format_args!` whose string expansion cannot see), the
function is lowered with a trap there instead, and `--lower-stats` lists
those too. `--dump-ir` prints the
module, each function headed by the item it is and each statement's
source quoted before its first instruction:

```text
define internal void @_Rbasics.swap.51a8c55a7a6ca9f4(ptr %0) {
start:
  ; fn basics::swap (basics.rs)
  %1 = alloca [8 x i8], align 8
  %2 = alloca [8 x i8], align 8
  br label %body
body:
  store ptr %0, ptr %1, align 8
  ; 69: let t = p.x;
  %3 = load ptr, ptr %1, align 8
  %4 = load i64, ptr %3, align 8
  store i64 %4, ptr %2, align 8
  ; 70: p.x = p.y;
  ...
```

From every non-generic function of `core` with a body (on mandelbrot):
22,797 functions in 3.7 s (57 of them drop glue, and what it calls), of
which 4,234 (19%) are not lowered, and
one more traps where it upcasts a `dyn` (244 trapped at `dyn` and
formatting before they were done). 3,937 of those not lowered are SIMD
(`core::arch` and `core::simd`), which is not attempted: `simd_*`
intrinsics, `asm!` with vector operands, and constant arguments such as
`_MM_CMPINT_EQ` that the evaluator cannot work out. Among them are about
1,000 that call an LLVM intrinsic of vectors or aggregates, `core::arch`'s
by `link_name` (`llvm.x86.aesni.aesdec`): Rust's ABI passes those in
memory, where the intrinsic takes them as values, so such a call is not
lowered (the intrinsic is not declared). They were lowered as calls
passing pointers, which is wrong IR, until the code generator stopped at
them. Of the functions that are not SIMD, 297 are not lowered (about 400
before `dyn` and formatting, and the fixes they needed). The most common
reasons: `Option`s with no layout (34), arrays whose length the evaluator
cannot work out (20 of `[u8; _]`, 13 for `DecimalSeq`), and
`array::try_from_fn` with a type type checking left unknown (16).

#### Vector intrinsics (`lower/simd.rs`, `target_simd.rs`, `target_x86b.rs`, `target_avx512.rs`, `target_arm.rs`)

A `repr(simd)` struct is kept in memory, and every vector operation is
worked out lane by lane from scalar IR (the optimiser and the code
generator see no vector instructions):

- `simd_*` (`core::simd`, and the generic half of `core::arch`) are in
  `simd.rs`.
- `llvm.x86.*` (`core::arch::x86_64`) are in `target_simd.rs` and
  `target_x86b.rs`. The family (`sse2`, `avx2`...) and the width (`128`,
  `256`) are taken off the name, as they are the same operation at
  another size. Covered: the integer and float arithmetic that is more
  than one lane-wise operation (`pmadd`, `pmulhrs`, `psadbw`, packs,
  shifts by a vector, `cmp`, rounding, conversions, `pshufb`, `ptest`,
  `movmsk`), CRC32C, AES, `pclmulqdq`, `dpps`, string compares
  (`pcmpestri` and kin), BMI2 `pdep`/`pext`, gathers and masked moves.
- AVX-512 and the later extensions are in `target_avx512.rs` (the `avx512`
  family prefix is taken off as well). Its integer masks are one bit a
  lane, and a lane whose bit is clear keeps the lane of `src`. Covered:
  compares into masks, compress and expand (and their stores and loads),
  the narrowing moves (`pmov`, `pmovs`, `pmovus`), the masked float and
  integer conversions with their rounding modes, `getexp`, `scalef`,
  `rcp14` and `rsqrt14` (exact, where the hardware gives an
  approximation), `permvar` and `vpermi2var`, VNNI, IFMA, BF16, GFNI,
  `conflict`, `multishift`, SHA-1 and SHA-256, SSE4A, `addcarry`,
  `subborrow` and `rdtscp`. The `asm!` streaming moves and masked scalar
  moves are done as the plain moves they mean (`asm.rs`).
- `llvm.aarch64.*` and the generic vector ones (`llvm.roundeven`,
  `llvm.fptosi.sat`) are in `target_arm.rs`: NEON arithmetic with
  saturation and rounding, widening and narrowing, pairwise and
  across-vector reductions, table lookups, structure loads and stores
  (`ld2`...`st4`), fixed point conversions, complex numbers, the
  reciprocal and square root estimates (the architecture's tables, not
  an approximation), dot products and matrix multiplies, AES, SHA-1,
  SHA-256, the SHA-3 operations, CRC32.

An intrinsic's immediate operands are read through the casts that made
them (`const_arg`), so a `const IMM: i32` reaches the lowering as a
number.

The results are checked against the machines they are for. The x86 ones
by `tests/run/x86_*.rs`, which `run_vs_rustc` runs under rustc and
epitome-rustc and compares. The Arm ones by `tests/arm_intrinsics.rs`:
`tests/arm/*.rs` are built with `EPITOME_TEST_ARCH=aarch64`, which makes
the library's `cfg` say AArch64 (so `core::arch::aarch64` is used)
while the code is still made for this machine, and the output is
compared with `*.expected`. Those files are the output of the same
program built by rustc for `aarch64-unknown-linux-musl` and run under
`qemu-aarch64 -cpu max`, so the lanes are compared with the
architecture's, not with this compiler's idea of it. To make one:

```
rustup target add aarch64-unknown-linux-musl
SC=$(rustc --print sysroot)/lib/rustlib/aarch64-unknown-linux-musl/lib/self-contained
RUSTC_BOOTSTRAP=1 rustc --edition 2024 --target aarch64-unknown-linux-musl \
  -C panic=abort -C linker=rust-lld -C link-self-contained=yes \
  -C link-arg=-L$SC -C link-arg=-lc -C link-arg=--defsym=rust_eh_personality=0 \
  prog.rs -o prog_a64
qemu-aarch64 -cpu max ./prog_a64 > prog.expected
```

Not done: on x86, AVX-512 FP16, AMX, Key Locker, SHA-512, SM3, SM4,
`rdrand` and `rdseed` (there is no source of entropy to lower them to),
and the AVX-VNNI-INT8 and INT16 forms (no machine here to check them
on); on Arm, SVE and SME
(scalable vectors, which have no lane count to work out), the 32-bit
`llvm.arm.*` names, SHA-512, SM3, SM4, the half-precision widening
multiply-adds (`fmlal`), memory tagging, `urecpe` and `ursqrte`, and the
look-up table instructions (`luti`).

The counts, the list and the IR are the same for any number of threads.
Results do not depend on the order in which bodies are checked and
lowered, though types are interned in that order: caches shared between
threads mark an item being worked out for their own thread only (a
constant as having no value, a type as recursive), and an instance's
symbol keys each constant argument by its value, or by where it is
written when the evaluator cannot work it out, never by how it prints.
Instances of one symbol share one declaration.

`--lib` compiles the last crate as a library: monomorphisation starts
from all its non-generic functions (even if it has a `main`), and those
functions are external, so that the optimiser keeps them. Without it,
every function is internal and nothing calls them, so the optimiser
deleted nearly all of `core` (the object was 319 KB).

Timings for all of `core` as a library, on mandelbrot (64 cores): each
stage is its own program, timed by `/usr/bin/time` (CPU time is user
plus system; memory is the peak resident size). One run each; the first
stage's wall time varied from 4.4 s to 4.9 s over five runs.

| Stage | Wall | CPU | Memory | Gives |
|---|---|---|---|---|
| `epitome-rustc --lib --dump-ir`: parsing to lowering | 4.7 s | 28 s (16 + 12) | 530 MB | 26 MB of IR |
| `epitome-opt` | 11 s | 140 s | 380 MB | 17 MB of IR |
| `epitome-llc --filetype=obj` on the optimised IR | 65 s | 459 s (441 + 18) | 2.1 GB | 4.2 MB object |
| `epitome-llc --filetype=obj` on the IR not optimised | 84 s | 568 s (552 + 15) | 2.7 GB | 5.6 MB object |

(With `dyn` and formatting lowered, there is more code than when this
was first measured: 3.9 MB and 5.4 MB objects, the code generator 55 s
and 78 s.) The code generator's time on the optimised IR, summed over
functions
(`--stats`, as first measured): preparation 174 s, selection 23 s, register allocation
61 s, frames 54 s and layout 24 s. It keeps only about seven of the 64
cores busy (its wall time is an eighth of its CPU time); why (a part
that runs alone, or a few large functions finishing last) is not looked
into yet.

Getting `core` through the code generator needed, besides `--lib`:

- x86-64's runtime description to name functions for `fp128`'s
  `minimum`, `maximum`, `minimumnum` and `maximumnum` (glibc's
  `fminimumf128` and the rest, from glibc 2.35) and to convert between
  `fp128` and `i8` or `i16` (through `i32`). llc fails on the first two
  for x86-64, so the test checks each against clang's build of the same
  operation on doubles.
- A function whose only `half` is a constant (`ret half 0xH0000`, from
  `<f16 as Default>::default`) to have its halves made integers, as any
  other function's are.
- Each `#[target_feature(enable = "...")]` as the function's
  `"target-features"`, in LLVM's names and with the features each
  implies, as rustc gives them (`src/lower/x86_64_features.txt`, made by
  `gen_target_features.py` from rustc's own builds; x86-64 only so far).
  Without them the code generator may not use an instruction the
  function's intrinsics need (`aesdec` needs `aes`).
- The calls of LLVM intrinsics of vectors not lowered, as above.
- x86-64 entries for the intrinsics `core::arch` uses that the generated
  ones lack (`crates/codegen/targets/x86_64/11-intrinsics.ll`): `crc32`,
  `fxsave` and `fxrstor`, `xbegin` and `xtest`, and `movrs` (as a plain
  load) and `prefetchrs` (as nothing), which are newer than the
  `llvm-mc` the encodings are checked with.

Lowering found and fixed these in type checking: it records which
constant a path names (`tables.consts`, for `u64::MAX` and `T::ZERO`) and
what each closure captures; const parameters are inferred through array
lengths (`Const::Infer`); `<T as Pointee>::Metadata` is worked out; a
`where T: PartialEq` bound takes its default `Rhs`; casts to `*const _`
infer the pointee; structs unsize; and inherent methods of a type further
along the autoderef chain come before trait methods when their receiver
fits (`self.len()` in `impl ExactSizeIterator for IndexRange` calls the
inherent `len`, not itself); only functions that take `self` are methods
(`Sum::sum(iter)` is not); an inherent impl whose self type has a
projection among its arguments (`impl<R: Try> ControlFlow<R,
R::Output>`) is matched argument by argument; an impl's default trait
arguments are normalised (`FromResidual<<Self as Try>::Residual>`); and
`<E as DiscriminantKind>::Discriminant` is worked out. A projection
whose impl is ambiguous with every type known is selected again with
impls' `where` clauses checked deeper (`u8: TryFrom<u16>` has core's
impl, and the blanket one through `u16: Into<u8>`, which fails two levels
down); and const generic arguments written in a path (`swap_chunk::<4>`,
`atomic_xadd::<T, U, { AO::Relaxed }>`) are arguments in their places,
where they were skipped and the arguments after them shifted. These two
took `core`'s unresolved uses in monomorphisation from 1,242 to 62. Type
arguments written on an associated function's path (`TypeId::of::<u32>`,
`T::f::<u8>`) are its arguments, where they were left to inference.
Expansion now expands `assert!` as rustc does. On `core`, `alloc` and
`std`, 97% of bodies now type completely, from 93%.

For `alloc`, two more. A trait's method called by path (`From::from(x)`)
records its trait predicate (`NonNull<u8>: From<Unique<?T>>`) while its
arguments are unknown; once its type is known, the one impl that
matches settles them (`?T = u8`), as for `self.1.deallocate(From::from(
ptr.cast()), layout)` in `Box`'s `Drop`. Such predicates are kept apart
from the obligations on variables, which selection assumes. And a field
autoderef finds that the body cannot see (`Box`'s own `.0` from outside
`alloc::boxed`) is passed over for one further along: `b.0` of a
`Box<Pair>` is `Pair`'s.

Gaps in type checking that the test programs work around, for later:
an integer literal is not inferred through a bound such as `S:
Sum<Self::Item>` (`(1..=5).map(..).sum::<i64>()` takes `i32` for the
range, and lowering then finds no impl); and in some bodies `.min()` is not found on an iterator
whose item waits on an operator in a closure (`.map(|(a, b)| a * b)`).
Lowering reports each of these rather than compiling something wrong.

Not done yet: the moves drops do not handle yet (above),
upcasting a `dyn` to a supertrait's, function items and pointers as
`dyn Fn` (closures are done),
unwinding, closures made function pointers, string
patterns, SIMD, `async`, and v0 symbol mangling.

**Correct but slow or bloated**, to improve later:

- Functions are lowered one after another, not in parallel as section
  10 plans: the IR builder holds the module mutably. Each function could
  be built into a module of its own and the results joined.
- Every value that is not a scalar lives in memory, including pairs (a
  slice's pointer and length), which SSA could hold. Results in memory
  go through a fresh slot at every call, aggregates are copied with
  `memcpy` where they are built (a struct literal is built in a slot,
  then copied into its place), and every parameter is copied into a slot
  on entry. Epitome's SROA and `mem2reg` remove much of this.
- A `match` tests its arms one after another, testing the same tag again
  for each arm; a decision tree would test each column once.
- `bool` is an `i8` everywhere, and every condition compares it with 0.
- A function that cannot be lowered still gets a body (a trap), and
  every function monomorphisation finds is lowered whether or not it is
  called (panic paths, say).

### 8.4 Running programs

`-o PATH` lowers, optimises the module with Epitome's optimiser, compiles
it for the host with Epitome's code generator, and links the object with
`cc` and libm (the code generator calls `floorf`, `fma` and their kin
where the machine has no instruction for them, as LLVM does; rustc's
builds get these from `compiler-builtins`). `-O0` leaves out the optimiser, and `--emit=obj` writes the object
file instead of linking. It fails if any function of the program's own
crate could not be lowered (one of `core`'s only traps if it is reached).

The link also takes the native libraries the crates name
(`Session::native_libs`): each `#[link(name = "..")]` on an `extern`
block of the expanded trees (so after `cfg` and `cfg_attr`), unless its
own `cfg(..)` is false, the program's crate's first and each once.
`kind = "framework"` is `-framework NAME` on macOS, `kind = "static"` is
`-l` between `-Bstatic` and `-Bdynamic` on Linux, `raw-dylib` (Windows)
is left out, and anything else is `-lNAME`; macOS's `System` and libm,
which `cc` links anyway, are not repeated. As for rustc, `-l
[KIND=]NAME` adds a library after those, `-L [KIND=]DIR` a directory to
look in (`-F` for `framework`), and `-C link-arg=ARG` (or `-C
link-args="A B"`) an argument for `cc` after everything else.

`tests/c_vs_rustc.rs` builds each C file of `tests/c/` (`NAME.c` into
`libcNAME.a` and `NAME.o`) and each program there with
`epitome-rustc --std` (optimised and not) and rustc, with `-L` for that
directory and any arguments a `//@ link:` line gives, and compares their
output: `structs.rs` passes and returns structs of sixteen shapes to C,
several at once until they spill to the stack, has C call back into
`extern "C" fn`s, by pointer and by name, and calls them through
`extern "C" fn` pointers; `link.rs` links with `-l static=`, `-L
native=`, `-C link-arg=` and (on macOS) a framework. It runs on x86-64
Linux and AArch64 macOS.

```sh
$B -o prog $L/core/src/lib.rs prog.rs && ./prog
```

`tests/run_vs_rustc.rs` compiles each program in `tests/run/` this way,
with the optimiser and without, and with rustc, runs all three, and
compares their output and exit status. The programs are `#![no_std]` with
a C `main`, writing through libc's `putchar`; rustc links them against
libc, with a stub for `rust_eh_personality` (the precompiled `core`
refers to it, though nothing unwinds), and `RUSTC_BOOTSTRAP=1` lets it
take the features a program uses (`f16`). The test runs on x86-64 Linux with
rust-src installed.

The programs, which each print what rustc's build prints:

| Program | What it covers |
|---|---|
| `basics.rs` | Integers, structs, enums with data, references, slices, a generic function over a trait, `match`, `while`, `for` over a slice, `if let`. |
| `generics.rs` | Generic structs and impls, derived `Clone`, `Copy` and `PartialEq`, trait default methods, associated types, const generics, methods taking `self` every way. |
| `control.rs` | Labelled loops and blocks with values, `while let`, guards, ranges, or-patterns and `@` bindings, slice patterns, `let else`, `if let` chains, `?` on `Option` and `Result`, `assert!`, associated constants as patterns (`Self::MASK`), and a variant's constructor passed as a function. |
| `numbers.rs` | Signed and unsigned arithmetic, shifts, casts, `u128`, floats, `char`, constants, statics, associated constants, and integer methods of `core`. |
| `iter.rs` | `for` over ranges, `rev`, `enumerate`, `zip`, `iter_mut`, user iterators, `count`, `sum`, `last`. |
| `closures.rs` | Closures capturing by reference and by value, `FnMut` state, `impl Fn` arguments and results, function pointers, iterator adapters (`map`, `filter`, `fold`, `max`, `position`, `any`, `all`, `skip`, `take_while`), and `Option` and `Result` combinators. |
| `floats.rs` | `f16`: arithmetic, comparisons, rounding to half precision, bits, conversions to and from other floats and integers, and its methods in `core` (`abs`, `floor`, `round`, `sqrt`, `mul_add`, `min`, `max`); the `f32` and `f64` methods in `core`; and float-to-integer casts saturating, with NaN giving 0. |
| `quad.rs` | `f128`: literals rounded exactly (checked by their bits: `0.1`, `PI`, `MAX`, `EPSILON`, the least normal, a subnormal), arithmetic beyond `f64`'s precision, comparisons with NaN, conversions to and from every float and integer width (`u128::MAX` included), saturating casts, and its methods in `core`. |
| `asm.rs` | `asm!`: outputs, inputs, `inout` (with `=>` and `_`), named, numbered and implicit operands, modifiers, registers, `const` and `sym` operands, `clobber_abi`, AT&T syntax, options; and `core::arch::x86_64`'s `_bittest64` family, `_mm_stream_si32` and `__cpuid_count`, written with it. |
| `atomics.rs` | `core::sync::atomic`: loads and stores, `fetch_add` and the other read-modify-writes, `compare_exchange` (and `_weak` in a loop), `fetch_update`, `AtomicBool`, `AtomicPtr`, fences, every ordering, and an atomic in a `static`. |
| `dyn.rs` | Trait objects: `&dyn` and `&mut dyn` of several types, in slices and struct fields; default and supertraits' methods through `dyn`; a generic trait; large results; `size_of_val` and `align_of_val`; `dyn Tr + Send` to `dyn Tr`; `dyn Any` downcasts; closures as `dyn Fn` and `dyn FnMut`. |
| `fmt.rs` | `core::fmt` through `write!` to a `fmt::Write`: integers in every base with widths, fill, alignment, signs, `#` and `0`; widths and precisions from arguments; strings, chars, bools; `Debug` of tuples, arrays, `Option` and derived types, `{:#?}` and `{:x?}`; a user `Display`; positional, named and captured arguments; nested `format_args!`; a `Write` that fails; and `f32` and `f64` every way. |

### 8.5 The standard library

`--std` compiles a program with `std` from the toolchain's rust-src
(`src/sysroot.rs`): `core`, `alloc`, `std`, and the crates `std` is built
from (`std_detect`, `unwind`, `panic_unwind` (`panic_abort` for `-C panic=abort`), and from `library/vendor/`
`libc`, `cfg-if`, `hashbrown` and `rustc-demangle`), each named and in the
edition its `Cargo.toml` gives, with what rustc's bootstrap gives them:
the `rustc-dep-of-std` feature (for every crate, as `cfg` is one set
for the session), and `STD_ENV_ARCH` for `env!` (`Options::env`, which
`env!` and `option_env!` read before the process's environment).

```sh
$B --std -o hello hello.rs && ./hello
```

What a program with `std` needs beyond its code:

- **The entry point.** With `std`, monomorphisation keeps
  `lang_start::<T>` (the `start` lang item, `T` what `main` returns) with
  `main`, and lowering adds the C `main(argc, argv)`, which calls it with
  the address of the program's `main`, `argc`, `argv` and the default
  `SIGPIPE` handling, and gives its result as the exit status.
- **The default allocator.** With no `#[global_allocator]`, each of
  `alloc`'s allocation functions (`__rust_alloc` and the rest) calls
  `std`'s own (`__rdl_alloc` and the rest), as rustc's allocator shim
  does.
- **Functions one crate defines for another by name**
  (`#[rustc_std_internal_symbol]`: `__rust_start_panic` of `panic_abort`,
  `__rdl_alloc` of `std`) are named by their names, not mangled, and kept
  with `main` where something declares them (an `extern` block's item of
  that name) or the allocator shim calls them. One nothing names is left
  out, as a linker would leave it: `std`'s `__isPlatformVersionAtLeast`
  (for C code's `@available` on macOS, which reads the OS version through
  CoreFoundation) was 17% of a hello world's code.
- **Panic strategies.** `-C panic=immediate-abort` builds `std` and
  `core` with `cfg(panic = "immediate-abort")` (their own option) in place
  of `unwind`: a panic aborts at once, and the code that formats and prints
  its message (`Debug` for `str` and `io::Error`, `stderr`, the panic hook)
  is left out. A hello world (`println!` of a constant) on a Mac:

  | | code | file |
  |---|---|---|
  | before | 151 KB | 282 KB |
  | internal symbols only where named | 120 KB | 229 KB |
  | and `-C panic=immediate-abort` | 61 KB | 147 KB |
  | panics with messages (default) | 262 KB | 490 KB |
  | and `std` without `debug_assertions` | 245 KB | 443 KB |
  | the same with `-O0` (`std` still optimised) | 245 KB | 443 KB |
  | and `-C panic=immediate-abort` | 47 KB | 109 KB |
  | rustc (`-O`, its precompiled `std`) | | 458 KB |

  With panics that print their messages, the panic hook and what it
  reaches (formatting, `Debug`, `std`'s backtrace printing and symbol
  demangling, kept although `std` is built without backtraces) are in
  every program. With immediate-abort, what remains is `std`'s runtime
  (the main thread's handle, `Once`s, the stack overflow guard's setup),
  stdout's lock and line buffer, and `fmt::write`; much of the file is
  page padding and the symbol table.
- **Optimisation levels by crate.** Each crate has its own level: the
  standard library's crates (those from rust-src) 2, the others
  `-C opt-level` (`-O0` is 0), and any crate `--crate-opt name=level`.
  The standard library's crates are also built without
  `debug_assertions`, as rustc's prebuilt `std` is, while the program
  keeps them. Lowering gives each function the level of the crate its
  code is written in (`"epitome-opt-level"`): a generic function of `std`
  is optimised as `std` is at whatever types the program uses it, where
  rustc optimises an instance as the crate that uses it is (so its debug
  builds run `Vec<T>` unoptimised). Drop glue and shims get the program's
  level (2 if that is 0). epitome-opt takes a function at level 0 out of
  the module while it optimises the rest, with what it refers to treated
  as visible to other modules meanwhile (so nothing it calls is deleted
  or changed); the other levels set the inliner's limits for that
  function as a caller. The whole module is still one object: a `-O0`
  hello world builds in 2.8 s, with `std` optimised, where it took 2.75 s
  and was twice the size with nothing optimised.
- **Weak symbols.** `#[linkage = "extern_weak"] static f: Option<fn ...>`
  (`std`'s `weak!`, for `gettid`) is the address of the symbol `f`, null
  if nothing defines it, not a load from it.
- **Panics** unwind, as rustc's default build does (see "Unwinding"):
  an uncaught one in `main` exits with status 101, and with `-C
  panic=abort` it aborts (134). `std` is built with `backtrace_in_libstd`,
  as its build script sets, so that without its `backtrace` feature it
  symbolizes nothing (and there is no `RUST_BACKTRACE` note).
- **Unwinding.** `std` gets `panic_unwind`, which raises the exception
  with `_Unwind_RaiseException` and finds the handlers with `std`'s own
  `rust_eh_personality` (pure Rust, reading the tables the code generator
  writes: the Itanium LSDA of `crates/codegen/src/eh.rs` and the CFI of
  `unwind.rs`). In the lowering (`lower/drop.rs`, "unwinding"):
  - Every call made with something to drop is an `invoke` whose unwind
    edge is a *cleanup pad*: one per set of live roots, which lands, drops
    the roots (each behind its drop flag, cleared before the drop runs so
    that a drop that unwinds is not run again), and resumes. A pad is made
    lazily; the deferred drops at the end of a function make more of them,
    so `finish_cleanups` repeats until neither queue has work.
  - A call made in a pad (a destructor that panics while a panic unwinds)
    goes to a *terminate pad*, which calls core's `panic_in_cleanup`: the
    message and the abort are rustc's. So does every call in an `extern
    "C"` function (`"C-unwind"` is its own `Abi::CUnwind` and lets a panic
    through), with `panic_cannot_unwind`.
  - Drop glue runs on after a panic: each step (`Drop::drop`, each field,
    each variant's fields, a box's contents) has a cleanup that runs the
    steps after it (`protected`), and an array or slice's elements a
    cleanup loop over the rest (`elem_loop`); a panic in those aborts.
  - `catch_unwind` (the intrinsic) is an `invoke` of its function whose pad
    is a landing pad catching everything, which calls the catch function
    with the exception.
  - The proc-macro JIT hosts unwind too, on x86-64 Linux: the loader
    (`crates/codegen/src/load.rs`) loads the unwind and exception tables and
    registers them with libgcc's `__register_frame`, the host is built
    with `panic_unwind`, and its entry point catches a panic and returns a
    status (the macro is then an error, its guards dropped). Elsewhere a
    macro that panics is abandoned where it is.
  - A backtrace is the frames' addresses (`std`'s `backtrace` and
    `backtrace-trace-only` features, `sysroot::std_cfg`): the unwinder walks
    the generated code. There are no names or lines (`std`'s symbolizer,
    `addr2line` and `object`, is not built, and the code has no DWARF), so
    the harness leaves a backtrace's frames out of the comparison. Not
    done: those, and the lowering of the symbolizer's own code (the `{error}`
    entries `--lower-stats` lists).
- **Closures as function pointers.** One that captures nothing (as
  `thread_local!`'s are) becomes a function of its signature that calls
  it with no captures.
- **`FnOnce` closures.** A closure whose body moves out of what it
  captured owns its captures: it drops what it did not move out at its
  end, and its callers do not drop it after `call_once`. Whether a
  closure does is known once its body is lowered, so closures are lowered
  before the functions that call them, each first as one that does not
  own its captures, and again (owning them) if it moved out of one.
- **C strings** (`c"main"`) are `&CStr`: the bytes and a NUL.

Type checking needed these for `std`:

- An `impl Trait` inside a result type (`Option<impl Write>`) has its
  hidden type recorded, as one at the top does.
- The two branches of an `if` that are different closures, where a
  function pointer is wanted (`thread_local!`'s
  `if needs_drop::<T>() { |_| ... } else { |_| ... }`), are each made one.
- A method call looks along the whole autoderef chain with the traits in
  scope (and those the body assumes) before trying any other trait:
  `self.inner.borrow_mut()` of a `ReentrantLockGuard<RefCell<_>>` is
  `RefCell`'s, not `BorrowMut`'s on the guard.
- A call's expected result hints at its arguments (`let v:
  Vec<Box<dyn Shape>> = vec![...]` makes the array's elements `Box<dyn
  Shape>`, so each is unsized).
- A tuple's fields are coerced to the expected tuple's (`(self, &[],
  &[])` as `(&[T], &[U], &[T])`; `*mut` to `*const`), and `*mut T` and
  `*const T` branches join as `*const T`.
- A trait's arguments are settled when every impl that matches agrees
  on them (`SpecExtend`'s family), and a `Box`'s allocator is unified in
  coercion.

Threads: `std::thread::spawn` and `join` work (`tests/run/std_threads.rs`:
`thread_local!` per thread, `Arc<Mutex<_>>`, results from `join`), as do
threads made with `pthread_create` (`tests/run/tls.rs`). What spawning
needed:

- **Calls of things with `Fn` impls of their own** (`AssertUnwindSafe<F>`,
  `Box<F>`): the impl's method, the arguments as a tuple.
- **A `dyn` taken by value.** `Box<dyn FnOnce()>`'s `call_once` is
  `<dyn FnOnce() as FnOnce<()>>::call_once(*self, args)`: the `dyn` is
  moved out of the box (which is then freed without dropping it) and
  passed by address to its vtable's `call_once`. For a closure that is a
  shim: the closure's function, then the closure's drop glue unless the
  closure drops its own captures.
- **Moves out of what a box holds through autoderef** (`self.rust_start`
  of a `self: Box<Self>`): a path through the box.
- **Type checking**: a `dyn` type's auto traits in one order (`dyn Send +
  FnOnce()` is `dyn FnOnce() + Send`); an inherent impl's `where` clauses
  as its methods' obligations (`DropGuard::new`'s closure takes what `F:
  FnOnce(T)` says); and a method's receiver taken by value (`hooks.run()`
  in a closure) captured by value.

On macOS (Apple silicon) every function is compiled for the `apple-m1`
CPU (`"target-cpu"`, as rustc's `aarch64-apple-darwin` target has it), so
atomics are LSE instructions (`ldadd`, `swp`, `cas`), not calls of the
outlined helpers (`__aarch64_ldadd8_relax`) that macOS's C library does
not have; `std_hello` and `std_threads` run there as rustc's builds do.
macOS's `std` also needed the `ptr_mask` intrinsic, and an `if` whose
branches are two different functions (`RwLock`'s `write_lock` and
`read_lock`) made a function pointer.

Not yet: backtraces, and the rest of what `std`
reaches. On
mandelbrot, `tests/run/std_hello.rs` (formatting, `Vec`, iterators,
`String`, `Box<dyn Trait>`, drops and `env::args`) prints what rustc's
build prints, optimised and not.

### 8.6 Kernels for other machines (`src/device.rs`)

One source file can hold code for more than one machine. A function marked
`#[epitome::target("riscv64")]` is a kernel: it, and everything it calls,
is compiled for that machine, and a call of it from the host launches it
there.

- **A pass for each machine.** The kernels are compiled in a session of
  their own over the same file: `core` and `alloc` from rust-src with the
  machine's `cfg` (a bare-metal RV64, `target_os = "none"`, as rustc
  prints for `riscv64gc-unknown-none-elf`, with `panic =
  "immediate-abort"`), then the program's crate again. Monomorphisation
  starts from the kernels, and type checking only checks what it reaches,
  so the host's code (`std`'s `println!`, which this pass does not have)
  is never looked at there. Everything a kernel calls is compiled for the
  machine, at the machine's layout: a helper both sides call is compiled
  twice. This is CUDA's model (one source, a pass for each machine), with
  the device functions found from the kernels rather than marked.
- **Naming.** A kernel is named by its path (`kernel.prog.squares`) in
  both passes, and is external in the machine's module.
- **The image.** The machine's module is optimised and compiled with the
  built-in RISC-V description into an object (`PATH.riscv64.o`), which
  `epitome_codegen::flat` links at one base address into a flat image:
  code, data, zeroed space and every global symbol's address. A function
  nothing defines (`putchar`, `memcpy`) gets a stub address. The image is
  written into the host's module as the constant `epitome.image.riscv64`.
- **Launching.** On the host, a call of a kernel is not a call: each
  argument goes in a `u64` with its kind (integer, `f32`, `f64`), and
  `__epitome_launch(image, kernel name, args, kinds, n, result kind)`
  runs it and gives its result back. A `&[T]`, `&mut [T]` or `&str` of
  plain numbers (and arrays of them, laid out alike on both machines) is
  passed as its address, length and element size: the runtime copies the
  elements into the machine's memory and gives the kernel the slice there,
  and copies a `&mut [T]`'s back after the run. Monomorphisation does not
  walk a kernel's body on the host, but adds the hook. `--lower-stats`
  also lists what the kernels' pass could not lower.
- **The runtime.** `runtime/rv64.rs` is a `#![no_std]` RV64 interpreter
  (I, M, A, and F and D but for square roots and fused operations) that
  defines `__epitome_launch`. It is compiled into a program that has
  kernels, by epitome-rustc, as a crate before the program's, at
  optimisation level 2. It loads the image into memory of its own each
  launch, puts the arguments where the LP64D convention has them, runs
  the kernel to its return, and serves the stubs (`putchar` is the
  host's). A program for real hardware gives its own `__epitome_launch`
  and leaves the runtime out (`--launch-runtime none`).
- `--emit=kernels` writes only the machines' objects (`tests/kernels.rs`
  runs one on codegen's RV64 test machine).

Next: a GPU (gfx1151, which so far only assembles). Not yet: pointers
other than slices, structs, and kernels that are generic or methods.

## 9. Crates and Cargo

Libraries are written as `.rlib` archives holding the object and a
metadata file in our own format: the crate's public definitions (as
collected in 7.1), and the AST of every generic and `#[inline]` function,
so a dependent crate can monomorphise them. The simplest form of the
latter is the source text of those items plus their resolved paths.

`epitome-rustc` accepts rustc's command line as far as Cargo uses it
(`--crate-name`, `--crate-type`, `--edition`, `--cfg`, `--extern`, `-L`,
`--emit`, `-C`, `--out-dir`, `--error-format=json` messages), so it can
stand in for `RUSTC`.

`core` from `rust-src` uses many unstable features, intrinsics and lang
items; it is the main test of completeness. Until it compiles, programs
are tested with `#![no_std]` and a small `core` of our own in `tests/`.

## 10. Parallelism

Every stage is split into jobs small enough to keep all cores busy and
large enough that handing them out costs little: a file, a module, an
item, a function body, an instance. All the crates of a run share one
pool (`src/pool.rs`), so a small crate's jobs fill the gaps in a large
one's.

### 10.1 Rules

- **One writer per piece of data.** Each file's AST, each body's
  inference tables and each instance's IR belong to the job that makes
  them. Nothing is shared and written at once except a few append-only or
  insert-only tables (the source map, interners, caches), which are
  behind locks split into shards.
- **Rounds where a stage needs a fixed point.** Name resolution and
  macro expansion need what other modules define. They run in rounds:
  in each round every module's job reads only what the previous round
  published, and the round's results are published together at its end.
  Inside a round, jobs never see each other's work, so the order they
  run in cannot matter.
- **Output does not depend on scheduling.** Results are placed by a key
  that comes from the input (a file's place in the module tree, an item's
  path, an instance's symbol name), not by the order jobs finished. Ids
  handed out by a shared interner can differ between runs; nothing may
  depend on their order, and anything printed or emitted is sorted by
  content. A test runs the same input on 1 and on many threads and
  compares.
- **No global state.** All of a run's state is in a `Session`, so two
  sessions in one process do not interact.

### 10.2 Stage by stage

| Stage | Job | Shared state | Done |
|---|---|---|---|
| Read and parse | a file; finding `mod foo;` queues `foo.rs` | source map (append-only) | yes |
| `cfg` stripping | a file | none (the cfg set is read-only) | |
| Expansion | a module, per round | macro tables, published per round | |
| Resolution | a module, per round | per-module name tables, published per round | |
| Item collection | an item | definition table (insert-only) | |
| Type checking | a function body | type interner and trait cache (sharded) | |
| Const evaluation | a constant, on demand, once | results (one cell per constant, with cycle detection) | |
| Lowering | an instance; finding a call queues its callee | instance set (insert-only) | |
| Optimisation, code generation | a function | none | (Epitome's own) |

Expansion adds AST to the file that held the macro call, and that file
belongs to one job per round, so its arenas need no locks. Type checking
of a body needs only signatures, which are fixed before any body is
checked; bodies are checked in any order. Closures are checked with the
body they are in.

### 10.3 Crates

In one process, a crate's dependents need its signatures, not its code.
A dependency's collected items (what its metadata holds) are the only
barrier: once they are published, dependents start type checking while
the dependency is still lowering and generating code. Crates with no
path between them in the dependency graph run side by side.

### 10.4 How far this goes

On this machine (12 cores), loading `core`, `alloc` and `std` from
`rust-src` (849 files, every module followed) takes 0.40 s on one thread
and 0.06 s on twelve. Lexing and parsing use no shared state at all, so
they scale until reading the files becomes the limit.

## 11. The library

`epitome_rustc` is a library crate; the program is `src/main.rs` over
it. The entry point is a `Session` (`src/session.rs`):

```rust
use epitome_rustc::lexer::Edition;
use epitome_rustc::session::{CrateRoot, Options, Session};

let session = Session::new(Options { threads: 0 }); // 0: one per core
let crates = session.parse_crates(vec![
    CrateRoot::new("app", "app/src/main.rs").edition(Edition::E2021),
    CrateRoot::new("util", "util/src/lib.rs"),
]);
for c in &crates {
    for e in &c.errors {
        eprint!("{}", e.render_in(&session.sources));
    }
    for f in &c.files {
        // f.module is the module path, f.ast the tree, f.parent the file
        // and `mod` item that declared it.
    }
}
```

Each later stage is a method on the session that takes the previous
stage's results and returns its own, which a host can inspect or print:
`parse_crates`, then `expand`, `resolve`, `check`, `lower` (to an
`epitome_ir::Module` per crate), `compile` (to object files). A host
that wants only part of the pipeline (an IDE wanting types, a tool
wanting the expanded AST) stops where it likes. Results borrow from the
session (tokens are slices of its source map), so a session lives as long
as anything taken from it.

Errors are values, not output: every stage returns them with its
results, and the program decides how to print them. A stage carries on
past an error in one file or body where it can, so that one run reports
everything it can find.

The library has no dependencies besides Epitome's own crates; the pool
is plain `std` threads.

## 12. Testing

- **Unit tests** in each module, on small strings, comparing `sexp`.
- **Parse corpus:** every `.rs` file in the toolchain's `rust-src`
  (`core`, `alloc`, `std`, ...) and in `~/.cargo/registry/src` must
  parse; `--pretty` output must parse again to the same tree. Files that
  rustc rejects are skipped by a list.
- **Expansion:** `-Zunpretty=expanded` from the real rustc (run as a
  program) against our `--pretty` after expansion, compared as token
  streams.
- **Run tests:** programs in `crates/compilers/epitome-rustc/tests/run/`, compiled by
  both rustc and us and run; the outputs must match (section 8.4).
- **rustc's UI tests:** `tests/ui_check_pass.rs` takes the `check-pass`
  tests of rust-lang/rust's `tests/ui` (programs rustc accepts; used as
  input, like the standard library) and checks that they parse, expand,
  resolve and type check without errors. Set `EPITOME_RUST` to a
  checkout with `tests/ui`, `tests/auxiliary` and `library` (`library/backtrace` is a
  submodule: copy it from `rust-src`). `tests/ui_check_pass_todo.txt`
  is the work left, to bring to zero: each test that does not pass yet,
  with the stage and first error where it fails, or what it needs where
  the runner leaves it out (`--test`, `--extern`). Proc-macro crates are
  built by rustc and run through its proc-macro server. Flags that
  change the configuration (`--target`, `-C`, `-Z`) go to `rustc --print
  cfg`, run as a program, and the test gets the configuration it prints. Each
  revision of a test is a test of its own (`path#rev`), with its own
  `--cfg` (`CrateRoot::cfg`); test crates may use only `core`, `alloc`
  and `std` and their own auxiliary crates (`CrateRoot::deps`, which the
  extern prelude follows), so that they cannot see each other. A test
  that defines lang items, or whose auxiliary crates do (`minicore`),
  runs in a session of its own, since lang items are the session's. Its
  first line names the commit and host. A test that stops passing, or
  one on the list that passes, fails the test; `EPITOME_UI_BLESS=1`
  writes the list again, in the same commit as the change. On 2026-11-15,
  of the 3,800 check-pass tests for aarch64-macos, 2,539 pass, 435 fail
  and 826 are left out; with revisions counted one by one, 3,357 of
  4,296 pass. A run takes about a minute on 12 cores.
- **Crates:** `cargo test` of crates with `RUSTC=epitome-rustc`,
  compared with `RUSTC_WRAPPER=epitome-rustc-wrapper`.

Every test has a tight time limit, and everything is built `--release`.
Tests of parallel stages run on one thread and on several, and compare.

## 13. Clean room

- No rustc code is read or copied: not the lexer (`rustc_lexer`), parser,
  AST, resolver, type checker, trait solver, MIR, or codegen. Knowing
  rustc's overall stages (as in this document) is fine; its data
  structures are not copied, and there is no HIR or MIR here.
- Sources: the Rust Reference, the rustc book (command line, v0 symbol
  mangling), the standard library's documentation, and the behaviour of
  `rustc` and `rust-analyzer-proc-macro-srv` run as programs.
- The standard library's source is compiled by us (it is the input, not
  a reference for how to write a compiler).

## 14. Order of work

1. Lexer, parser, AST dump and pretty printer (done; `rust-src` and the
   crates.io cache parse and round-trip). The session and pool: whole
   crates, several at once, loaded in parallel (done).
2. `cfg`, `macro_rules!`, built-in macros and derives; expansion matches
   rustc's (done).
3. Proc macros (working through the toolchain's server; in-process
   loading once we compile proc-macro crates, section 6.7).
4. Name resolution and item collection (done).
5. Type checking: signatures and the type table (done); then bodies, for
   `#![no_std]` programs: integers, structs, enums, references, generics,
   traits, methods, closures (done; 93% of the bodies of `core`, `alloc`
   and `std` type completely).
6. Lowering of those to Epitome IR; first run tests pass (done for the
   programs in `tests/run/`).
7. `dyn` and formatting through `core::fmt` (done); drops (done but for
   the moves listed in 8.3); `Box` and allocation through `alloc`
   (working: `Box`, `Vec`, `String`); slices and strings.
8. `core`, then `alloc` and `std` from `rust-src` (`std`: working, for
   programs on one thread, section 8.5); Cargo builds.
9. Unwinding, `async`, and the long tail.
