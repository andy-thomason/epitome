# Proc macros built by Epitome: how tokens flow

Besides the toolchain's proc-macro server (design 6.6), a proc-macro crate
can be built by Epitome itself, against Epitome's own `proc_macro` crate
(`proc_macro/proc_macro.rs`). The build gives a **host**: the macros, and
one entry point that runs one when asked. By default the compiler compiles
the host and **loads it into its own process** (`jit.rs`), and a macro is a
function call on the thread that expands, with no process, no pipe and no
file. The host can also be built as an executable (`--proc-macro-exe`),
which runs once for each call; that is the way described first below.

```
 macro crate  ─┐
 proc_macro.rs ├─ epitome-rustc ─►  host: loaded into the compiler
 host source  ─┘   (proc_macro::host_source)   or an executable
```

Everything the host does is one function, `expand(name, attr, body) ->
Vec<u8>`, bytes in and bytes out, which the loaded host also exports to C
(`epitome_pm_expand`); `main` is only the command line round it.

## One expansion

Take `hello::echo!(1 + missing_name)` on line 2 of `use_span.rs`, where
`echo` is `pub fn echo(input: TokenStream) -> TokenStream { input }`.

1. **The compiler** has the call's tokens `1`, `+`, `missing_name`: three
   slices of `use_span.rs`. `to_wire` numbers them 1, 2, 3 and writes the
   buffer (a `+` is joint if the next token touches it in the source):

   ```text
   literal 1 #1    punct '+' alone #2    ident missing_name #3
   ```
2. **It runs the host.** (Loaded: it calls `epitome_pm_expand` with the
   buffers, and gets the result through a callback. As an executable:
   `hello-host echo /tmp/epitome-pm-1234-0`.) The
   executable's buffers go on stdin (the attribute's length, the attribute's
   buffer, the item's), the result goes to the file named. Either way the
   host shares the compiler's stdout and stderr, so what a macro prints
   appears at once.
3. **The host's `main`** calls `expand`, which decodes the buffers into
   `TokenStream`s, each token with its span, and calls `hello::echo(body)`:

   ```text
   TokenStream [
       Literal { lit: "1", span: #1 },
       Punct   { ch: '+', spacing: Alone, span: #2 },
       Ident   { ident: "missing_name", span: #3 },
   ]
   ```
4. **The macro runs.** It may reuse tokens (keeping their spans), make new
   ones (`Ident::new("x", Span::call_site())`, span 0), or parse text
   (`"fn f() {}".parse()`, also span 0).
5. **The host writes** the output stream's buffer: here the same three
   records, spans 1, 2, 3.
6. **The compiler** (`from_wire`) turns the buffer into text and lexes it
   (`lex_text`), then looks at each token's span: where it is 1 or more and
   names an input token with the same text, the token is *that input token*,
   a slice of `use_span.rs`, not the lexed copy. So the error for the unknown
   name is reported at `use_span.rs:2:22`, where the user wrote it, not in the
   macro's output. Tokens the macro made (span 0) stay in the output text.

The same path carries a derive (the item is the input) and an attribute
macro (`#[twice] fn f() {}`: the arguments' buffer, then the item's).

## Using it

The compiler builds the host itself, once per macro crate and edition, and
keeps it in `$TMPDIR/epitome-hosts/<hash>` (the hash covers the compiler,
our `proc_macro` crate and the macro crate's files, so a changed crate is
built again and an unchanged one is not): `host.obj` for loading, `host` for
the executable. Loading a kept one takes a few milliseconds; the first
build, a few seconds (the standard library is compiled with it).

```sh
# a crate that uses a macro crate, given as source
epitome-rustc --extern hello=hello.rs use_hello.rs --pretty

# the same, with a host executable run for each call
epitome-rustc --proc-macro-exe --extern hello=hello.rs use_hello.rs --pretty

# the host as a file of its own
epitome-rustc --crate-type proc-macro hello.rs -o hello-host
epitome-rustc --extern-host hello=./hello-host use_hello.rs --pretty
```

`--crate-edition hello=2024` gives the macro crate its own edition (our
`proc_macro` crate and the generated `main` are 2024). A macro crate with no
`#[proc_macro]` function is an error. `proc_macro::build_host` and
`jit::JitHost::build` are the same from a program.

## Running in the compiler

`jit::JitHost::build` runs a session of its own on the macro crate, our
`proc_macro` crate and the host's entry point, with the standard library
from rust-src: expanded, resolved, type checked as monomorphisation reaches
it, lowered, optimised and compiled for this machine, then laid out in
memory by `codegen::load` (no linker, no `dlopen`). The compiled object is
kept as `host.obj` (`Object::to_bytes`), so the next run only loads it.
Loaded code is the standard library compiled by Epitome, with its own copy
of every global; what it needs of the system (`malloc`, `write`,
`pthread_*`) it finds in the process. What a program's `main` and a
linker would give it, the compiler gives it (`jit.rs`, `runtime_symbol`):

- **Allocation.** `__rust_alloc` and the rest, which use `malloc`.
- **Thread-local variables.** The code generator can compile a
  thread-local access as a call of a function (`Options::tls_call`) given
  the address of the variable's initial value; the loader keeps the
  initial values together (`load_tls`), and the compiler's `tls_get` gives
  each thread its own copy of them, made the first time that thread asks.
- **Constructors.** `llvm.global_ctors` (statics that are not constants)
  are run once after loading (`Loaded::run_constructors`).
- **Panics.** Loaded code has no unwind tables, so nothing can unwind
  through it. A macro runs on a stack of its own (`makecontext`) in the
  thread that calls it; the standard library's panic hook prints the
  message as rustc's does, and `__rust_start_panic` switches back to the
  caller and abandons the macro's frames, which are never run again. The
  call is an error, "the macro panicked", and the thread, the host and the
  compiler carry on. What the macro held at the time (a lock on stdout, if
  it panicked while printing) stays held. On targets without that
  (anything but x86-64 Linux), the macro runs on a thread of its own, which
  a panic ends.

Macros run on the thread that expands, which is a worker of the session's
pool when it expands files in parallel; one host serves every thread.

`tests/proc_macro_jit.rs` runs a macro in the test's own process, checks
that a panicking one does not take it down and that four threads can use
one host at once, and that the compiler loads the host (`host.obj`) without
making an executable. `tests/proc_macro_fidelity.rs` and
`tests/proc_macro_hygiene.rs` compare what macros see and do with rustc's,
through the loaded host. `tests/proc_macro_host.rs` builds a host executable
and checks that the expansion of `tests/proc_macro/use_hello.rs` is the one
the server gives (`tests/proc_macro_server.rs`), that what a macro prints
reaches our stdout and stderr, and that a token a macro hands back is at
its place in the user's file.

The UI harness (`tests/ui_check_pass.rs`) uses it with `EPITOME_UI_HOSTS=1`
(`=exe` for executables).

## What is missing

- **Group spans.** A group has an open and a close span; `Group::span` is
  the open one, not a span over the whole group.
- **A reused token next to a made one.** Whether two tokens are joint
  (`>>`) is whether they touch in memory; a reused token and a made one
  never touch, so a macro cannot join them.
- **`quote!`, `Diagnostic` and `proc_macro::tracked_*`.**
- **Loading elsewhere.** Loading code is done on x86-64 Linux and (by the
  loader's own tests) AArch64 macOS; the panic path on other targets, and
  `syscall`'s numbers there, are untested. A second compiler process can
  build a host while another loads it (the cache is renamed into place),
  but two builds of one crate at once do the work twice.
- **Startup.** A compiled host is not shared between compiler runs but its
  object is kept, so the first run with a new compiler pays for compiling
  the standard library again (about 3 s).

## Matching rustc's API

The crate is checked against rustc itself. `tests/proc_macro/fidelity.rs` is
a macro crate whose macros print what they are given: `Display`, `Debug` and
a walk of the tokens; and what the API does: literal constructors,
`FromStr`, groups, `extend` and `collect`. `use_fidelity.rs` calls them on a
corpus of token streams. `tests/proc_macro_fidelity.rs` builds the macro
crate with the toolchain's rustc, expands the corpus with rustc and with
Epitome, and compares the output, spans apart (the test is skipped without a
working `rustc`).

What that fixed:

- **`Display`.** rustc prints tokens with the spaces of the source where it
  had none (`a+b` stays `a+b`) and Rust's usual layout where it had them: no
  space before `,` or `;` or around a lone `.`, none inside `()` or `[]`,
  `{ x }` with spaces and `{}` empty, `f(x)` but `if (x)`, `#[a]`, `$x`,
  `x!`. Long streams are wrapped at 78 columns by a pretty-printer whose
  blocks are the contents of a group, and a `{}` group's contents go on
  lines of their own, indented four spaces. A token carries a bit saying
  that the next token followed it with no space (bit 8 of its wire `kind`),
  set by the compiler from the source and by `FromStr` from its text; a
  macro that takes tokens out of a stream and puts them back, as `collect`
  does, loses it, as in rustc.
- **`Debug`.** `Literal` shows its `kind`, `symbol` and `suffix` (`Str`,
  `StrRaw(1)`, `Integer` ..., `suffix: Some("u8")`), as rustc's does.
- **Literals.** `Literal::byte_string` escapes as rustc does; the
  float constructors print `1f32`, `1.5f64`; `Literal::from_str` takes a
  leading `-`; the lexer's errors say what rustc's do. `Ident::new` and
  `Punct::new` panic on bad input.
- **Doc comments** reach a macro as `#[doc = "text"]`, with an ordinary
  string.

Not matched yet: `Display` of a doc comment a macro leaves alone (rustc
prints it as `///`, Epitome as `#[doc = ..]`), `quote!`, `Diagnostic` and
`tracked_*`.

## Hygiene

A `Span` carries its hygiene in its top two bits (the place, the token's
number in the macro's input, is the low 30): `Span::call_site()` is 0,
`mixed_site()` is 1, `def_site()` is 2. `resolved_at(other)` is `other`'s
hygiene at `self`'s place and `located_at(other)` is `self`'s hygiene at
`other`'s place, as in rustc. The span crosses the wire whole.

What the compiler does with it, when it reads a host's output:

- A token with the call site's hygiene is written where the macro was
  called: it sees the user's locals and the user's locals see it. If it
  came from the input it is the input's own text again.
- A token with `mixed_site` or `def_site` hygiene is given a syntax context
  of its own, shared by all such tokens of one expansion
  (`Session::proc_hygiene`, found by the token's address, as the contexts of
  `macro_rules!` bodies are, `Resolver::ctx_of`). A local it binds is seen
  only by names of the same expansion; and it sees none of the user's
  locals (a `macro_rules!` body sees those before the macro, but a
  procedural macro has no definition site among the user's code). Items
  are still the user's: a `mixed_site` `helper()` calls the user's
  `helper`. Two expansions do not share their locals.

`tests/proc_macro_hygiene.rs` checks 13 cases against rustc: each is a
function using the macros of `tests/proc_macro/hyg.rs`, and rustc and
Epitome must agree whether it is accepted.

Not done: `def_site` resolving items where the macro crate is (it is
unstable in rustc, and has the mixed site's hygiene here), labels and
lifetimes (the contexts apply to them as to locals, but they are not
tested), the server path (which carries no spans), and hygiene of the code
`macro_rules!` makes out of a procedural macro's output.
