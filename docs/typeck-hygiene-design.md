# Hygiene: syntax contexts per expansion

## What exists

`Resolver::ctx_of(token)` gives a token a context number from where its text lives:

- `0`: written in a file, or copied from the call site.
- `1..` (`macro_bodies`): the body of a `macro_rules!` / `macro` written in a file. Locals and labels that a body introduces or uses are looked up only among those of the same context (PR #581).
- `PROC_CTX + n` (`proc_hygiene`): tokens of one proc-macro expansion that carry a `Span::mixed_site` / `def_site` span.

Only locals and labels are hygienic. Items, globs and macro names are keyed by `(name, Ns)` alone.

## What is missing

1. **Macros a proc macro wrote** (`macro_rules! generated` in `gen-macro-rules-hygiene`) had no body context of their own, because only macros written in a file were registered. Done: a `macro_rules!` whose tokens come from proc-macro output (`Resolver::proc_output`) and form one piece of text registers its body like a written one.
2. **Items of macros 2.0** (`hygiene/globs`): `pub fn $i()` and `pub fn f()` in one expansion are different names when `$i` is `f`, because the second is from the macro's definition (context `c`) and the first from the call site (context `0`). The module's `names` map must key on `(name, ctx, Ns)` for names whose defining token has a non-zero macro-2.0 context.
3. **Glob imports** (`cross-crate-glob-hygiene`, `extern-prelude-from-opaque-fail`): a glob import written by an expansion of context `c` only makes names visible to uses with the same context (and to context `0` only for names that came from `$` parameters).
4. **Macro names inside an expansion** (`n!(f)` inside the `mod foo` that `n!` made): the macro defined by the expansion in the same module has to win over the outer one of the same name. Without this the expansion recurses to the limit.

## Plan

- Item contexts: `Binding` gains `ctx: u32`, taken from `ctx_of` of the defining name token when the defining macro is a macro 2.0 (`opaque_bodies`). `Module::names` stays keyed by `(name, Ns)` but holds a small vector of bindings per key; a lookup from a token of context `c` picks the binding of context `c`, else (for `c == 0`) the one of context `0`.
- Imports carry the context of their `use` token. A glob contributes names with that context. A `Single` import binds its name with the context of the *name* token (an `$i` keeps the call site's).
- Macro 2.0 paths resolve in the context of the macro definition; macro_rules use the existing local-only scheme.
- Errors are reported where the first token was written (`diagnostic_at`), so a use in an expansion that fails to resolve is placed at the call.

Steps 2 to 4 are not implemented: they change the shape of `Module::names`, which every resolver stage reads, and need a pass of the whole `tests/ui/hygiene` directory to stay safe.
