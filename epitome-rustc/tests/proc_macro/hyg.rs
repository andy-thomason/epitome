//! Macros whose output has a chosen hygiene, for `proc_macro_hygiene.rs`.

extern crate proc_macro;

use proc_macro::{Span, TokenStream, TokenTree};

fn respan(ts: TokenStream, span: Span) -> TokenStream {
    ts.into_iter()
        .map(|mut tree| {
            if let TokenTree::Group(g) = &tree {
                let mut new = proc_macro::Group::new(g.delimiter(), respan(g.stream(), span));
                new.set_span(span);
                tree = TokenTree::Group(new);
            } else {
                tree.set_span(span);
            }
            tree
        })
        .collect()
}

fn with(src: &str, span: Span) -> TokenStream {
    respan(src.parse().unwrap(), span)
}

#[proc_macro]
pub fn local_call(_: TokenStream) -> TokenStream {
    with("let x: u8 = 1;", Span::call_site())
}
#[proc_macro]
pub fn local_mixed(_: TokenStream) -> TokenStream {
    with("let x: u8 = 1;", Span::mixed_site())
}
/// `let NAME: u8 = 1;` with the name the user wrote, the rest mixed.
#[proc_macro]
pub fn local_named(input: TokenStream) -> TokenStream {
    let mut out = with("let", Span::mixed_site());
    out.extend(input);
    out.extend(with(": u8 = 1;", Span::mixed_site()));
    out
}
#[proc_macro]
pub fn shadow_call(_: TokenStream) -> TokenStream {
    with("let a = \"s\";", Span::call_site())
}
#[proc_macro]
pub fn shadow_mixed(_: TokenStream) -> TokenStream {
    with("let a = \"s\";", Span::mixed_site())
}
#[proc_macro]
pub fn tmp_mixed(_: TokenStream) -> TokenStream {
    with("{ let t = 5u8; t + 1 }", Span::mixed_site())
}
#[proc_macro]
pub fn use_a_call(_: TokenStream) -> TokenStream {
    with("a", Span::call_site())
}
#[proc_macro]
pub fn use_a_mixed(_: TokenStream) -> TokenStream {
    with("a", Span::mixed_site())
}
#[proc_macro]
pub fn call_helper_mixed(_: TokenStream) -> TokenStream {
    with("helper()", Span::mixed_site())
}
/// `let x: u8 = 1;` with a span that is the call site's, located at the
/// mixed site's: still hygienic.
#[proc_macro]
pub fn local_located(_: TokenStream) -> TokenStream {
    with("let x: u8 = 1;", Span::mixed_site().located_at(Span::call_site()))
}
/// A call site's place, resolved as the mixed site: hygienic.
#[proc_macro]
pub fn local_resolved_mixed(_: TokenStream) -> TokenStream {
    with("let x: u8 = 1;", Span::call_site().resolved_at(Span::mixed_site()))
}
/// The mixed site's place, resolved as the call site: visible.
#[proc_macro]
pub fn local_resolved_call(_: TokenStream) -> TokenStream {
    with("let x: u8 = 1;", Span::mixed_site().resolved_at(Span::call_site()))
}
/// Two expansions each write a mixed `t`; they do not see each other's.
#[proc_macro]
pub fn set_t(_: TokenStream) -> TokenStream {
    with("let t: u8 = 1;", Span::mixed_site())
}
#[proc_macro]
pub fn get_t(_: TokenStream) -> TokenStream {
    with("t", Span::mixed_site())
}
