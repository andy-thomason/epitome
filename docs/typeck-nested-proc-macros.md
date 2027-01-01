# A macro crate that calls another macro crate's macros

`//@ proc-macro: a.rs` then `//@ proc-macro: b.rs`, where `b.rs` calls `a`'s
bang macro (`custom_quote!`), is built in this order:

1. `batch::aux_crates` gives each macro crate the source of the macro crates built before it
   (`pm_srcs`) as `libs`, next to the ordinary auxiliary crates.
2. `jit::compile` (the host build of `b`) builds a host for each lib that has `#[proc_macro`
   (`JitHost::build_with`, without libs of its own) and lists it in the session's
   `proc_macro_jit` under the key `<path>#nested`. The crate `b` is given
   `CrateRoot::proc_macro(a, key)`, so `a::mac!` in `b` is a call of a macro whose host is that one.
3. Expansion then runs `a`'s host while `b` is compiled, as it does for a user crate.

Spans a macro saves (`quote_span` keeps an id into the expansion's table) are not kept for the run
of the compiled host; `recover_proc_macro_span` gives the call site for an id it does not know.
