//! A procedural macro crate that exercises the whole of `proc_macro` and
//! reports what it saw as a string. `tests/proc_macro_api.rs` builds it with
//! rustc and with epitome-rustc, and the two reports must be the same: it is
//! the one test of Epitome's `proc_macro` against rustc's.
#![feature(proc_macro_span, proc_macro_diagnostic, proc_macro_value, proc_macro_expand)]
#![feature(proc_macro_tracked_env, proc_macro_tracked_path, proc_macro_quote, proc_macro_def_site)]
#![feature(proc_macro_internals)]

extern crate proc_macro;

use proc_macro::{
    Delimiter, Diagnostic, Group, Ident, Level, LexError, Literal, Punct, Spacing, Span, TokenStream, TokenTree, quote,
};
use std::fmt::Write;
use std::str::FromStr;

/// The line `name: value` of the report.
macro_rules! show {
    ($out:expr, $name:expr, $value:expr) => {
        writeln!($out, "{}: {:?}", $name, $value).unwrap()
    };
}

/// A stream as its trees, one a line, nested by indentation, with spans left out.
fn tree_dump(out: &mut String, ts: TokenStream, depth: usize) {
    for t in ts {
        let pad = "  ".repeat(depth);
        match t {
            TokenTree::Group(g) => {
                writeln!(out, "{pad}Group {:?}", g.delimiter()).unwrap();
                tree_dump(out, g.stream(), depth + 1);
            }
            TokenTree::Ident(i) => writeln!(out, "{pad}Ident {i}").unwrap(),
            TokenTree::Punct(p) => writeln!(out, "{pad}Punct {:?} {:?}", p.as_char(), p.spacing()).unwrap(),
            TokenTree::Literal(l) => writeln!(out, "{pad}Literal {l}").unwrap(),
        }
    }
}

/// The part of a file name after the last `/`.
fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[proc_macro]
pub fn report(input: TokenStream) -> TokenStream {
    let mut o = String::new();

    // The input, as a macro sees it.
    writeln!(o, "== input").unwrap();
    writeln!(o, "{input}").unwrap();
    tree_dump(&mut o, input.clone(), 0);
    show!(o, "is_empty", input.is_empty());
    show!(o, "is_empty(new)", TokenStream::new().is_empty());
    show!(o, "is_available", proc_macro::is_available());

    // Building trees.
    writeln!(o, "== build").unwrap();
    let mut ts = TokenStream::new();
    ts.extend([TokenTree::Ident(Ident::new("let", Span::call_site()))]);
    ts.extend([TokenTree::Ident(Ident::new_raw("type", Span::call_site()))]);
    ts.extend([TokenTree::Punct(Punct::new('=', Spacing::Alone))]);
    ts.extend([TokenTree::Literal(Literal::u8_suffixed(7))]);
    ts.extend([TokenTree::Punct(Punct::new('+', Spacing::Joint)), TokenTree::Punct(Punct::new('=', Spacing::Alone))]);
    ts.extend([TokenTree::Group(Group::new(Delimiter::Brace, "a, b; c".parse().unwrap()))]);
    ts.extend([TokenTree::Group(Group::new(Delimiter::None, "x y".parse().unwrap()))]);
    ts.extend(TokenStream::from_iter([TokenTree::Punct(Punct::new(';', Spacing::Alone))]));
    show!(o, "display", ts.to_string());
    tree_dump(&mut o, ts, 0);

    let g = Group::new(Delimiter::Bracket, "1 2".parse().unwrap());
    show!(o, "group delimiter", g.delimiter());
    show!(o, "group stream", g.stream().to_string());
    show!(o, "group display", g.to_string());
    show!(o, "group none", Group::new(Delimiter::None, "a b".parse().unwrap()).to_string());
    show!(o, "group paren", Group::new(Delimiter::Parenthesis, TokenStream::new()).to_string());
    show!(o, "group brace", Group::new(Delimiter::Brace, TokenStream::new()).to_string());
    let mut g2 = g.clone();
    g2.set_span(Span::mixed_site());
    show!(o, "group span_open eq", g2.span_open().eq(&g2.span_close()));

    let p = Punct::new('+', Spacing::Joint);
    show!(o, "punct", (p.as_char(), p.spacing(), p == '+', '+' == p, p == '-'));
    let mut p2 = p.clone();
    p2.set_span(Span::call_site());
    show!(o, "punct display", p2.to_string());

    let i = Ident::new("foo", Span::call_site());
    show!(o, "ident", (i.to_string(), format!("{:?}", i.to_string())));
    show!(o, "ident raw", Ident::new_raw("match", Span::call_site()).to_string());
    show!(o, "ident nfc", Ident::new("\u{212a}", Span::call_site()).to_string() == "K");
    show!(o, "ident dot", Ident::new("L\u{387}L", Span::call_site()).to_string());
    show!(o, "ident unicode", Ident::new("héllo_wörld", Span::call_site()).to_string());
    show!(o, "ident underscore", Ident::new("_", Span::call_site()).to_string());

    // Literals made, and read back.
    writeln!(o, "== literals").unwrap();
    let lits: Vec<Literal> = vec![
        Literal::u8_suffixed(1),
        Literal::u16_suffixed(2),
        Literal::u32_suffixed(3),
        Literal::u64_suffixed(4),
        Literal::u128_suffixed(5),
        Literal::usize_suffixed(6),
        Literal::i8_suffixed(-1),
        Literal::i16_suffixed(-2),
        Literal::i32_suffixed(-3),
        Literal::i64_suffixed(-4),
        Literal::i128_suffixed(-5),
        Literal::isize_suffixed(-6),
        Literal::u8_unsuffixed(1),
        Literal::u128_unsuffixed(u128::MAX),
        Literal::i128_unsuffixed(i128::MIN),
        Literal::isize_unsuffixed(-10),
        Literal::f32_suffixed(1.5),
        Literal::f64_suffixed(-2.25),
        Literal::f32_unsuffixed(3.0),
        Literal::f64_unsuffixed(1e100),
        Literal::f64_unsuffixed(0.1),
        Literal::f32_unsuffixed(16777216.0),
        Literal::string("a\tb\n\"q\" 'x' \\ \u{1} \u{7f} ❤ \u{333}"),
        Literal::character('\''),
        Literal::character('"'),
        Literal::character('\n'),
        Literal::character('é'),
        Literal::byte_character(b'a'),
        Literal::byte_character(b'\''),
        Literal::byte_character(b'\n'),
        Literal::byte_character(0xff),
        Literal::byte_string(b"a\t\"'\\\x00\x01\xff"),
        Literal::c_string(c"hi \"there\" ' \u{e9}"),
    ];
    for l in &lits {
        show!(o, "lit", l.to_string());
    }
    show!(o, "u8 ok", Literal::u8_suffixed(13).u8_value());
    show!(o, "u8 wrong suffix", Literal::u32_suffixed(13).u8_value().is_err());
    show!(o, "u8 overflow", Literal::u32_unsuffixed(400).u8_value().is_err());
    show!(o, "u16 unsuffixed", Literal::u32_unsuffixed(401).u16_value());
    show!(o, "i16 negative", Literal::i32_unsuffixed(-403).i16_value());
    show!(o, "u16 negative", Literal::i32_unsuffixed(-402).u16_value().is_err());
    show!(o, "u128", Literal::u128_unsuffixed(u128::MAX).u128_value());
    show!(o, "i128", Literal::i128_unsuffixed(i128::MIN).i128_value());
    show!(o, "i64", Literal::i64_suffixed(-9).i64_value());
    for src in ["0xff", "0b101", "0o17", "1_000", "0xff_u8"] {
        let l = Literal::from_str(src).unwrap();
        show!(o, src, (l.u64_value(), l.u8_value()));
    }
    show!(o, "f32", Literal::f32_suffixed(12.0).f32_value().map(|f| f.to_string()));
    show!(o, "f32 unsuffixed as f64", Literal::f32_unsuffixed(14.0).f64_value().map(|f| f.to_string()));
    show!(o, "f64 wrong suffix", Literal::f32_suffixed(10.0).f64_value().is_err());
    show!(o, "f from int", Literal::u32_suffixed(11).f32_value().is_err());
    show!(o, "str", Literal::string("a\"b\n").str_value());
    show!(o, "str raw", Literal::from_str("r#\"a\\b\"#").unwrap().str_value());
    show!(o, "str escapes", Literal::from_str("\"\\x41\\u{e9}\\n\\\\\"").unwrap().str_value());
    show!(o, "str wrong", Literal::u8_suffixed(1).str_value().is_err());
    show!(o, "char", Literal::character('é').character_value());
    show!(o, "char escape", Literal::from_str("'\\u{41}'").unwrap().character_value());
    show!(o, "byte char", Literal::byte_character(b'B').byte_character_value());
    show!(o, "byte char wrong", Literal::character('A').byte_character_value().is_err());
    show!(o, "byte str", Literal::from_str("b\"a\\xffb\"").unwrap().byte_str_value());
    show!(o, "byte str raw", Literal::from_str("br#\"a\\\"#").unwrap().byte_str_value());
    show!(o, "c str", Literal::from_str("c\"a\\xffb\"").unwrap().cstr_value());
    show!(o, "c str raw", Literal::from_str("cr\"ab\"").unwrap().cstr_value());
    let invalid: Result<u8, _> = Literal::string("x").u8_value();
    show!(o, "invalid kind", invalid.is_err());

    // Parsing.
    writeln!(o, "== parse").unwrap();
    for src in ["1", "1.0", "'a'", "b'a'", "\"\n\"", "b\"\"", "c\"\"", "r##\"\"##", "10ulong", "-10ulong", "-1.5e3f32", "0x1p"] {
        show!(o, src, Literal::from_str(src).map(|l| l.to_string()).map_err(|_| "error"));
    }
    for src in ["true", ".8", "0 1", "'a", " 0", "0 ", "/* c */0", "0/* c */", "0// c", "- 10", "-'x'", ""] {
        show!(o, src, Literal::from_str(src).is_err());
    }
    for src in ["", "a b c", "fn f() { 1 + 2 }", "a :: b", "x >>= 1", "'a 'b", "r#type", "/* c */ a // d\n b", "#[a] struct S;", "$x", "a = \"s\"", "(", ")", "'a"] {
        match TokenStream::from_str(src) {
            Ok(ts) => {
                let mut d = String::new();
                tree_dump(&mut d, ts.clone(), 0);
                show!(o, format!("stream {src:?}"), (ts.to_string(), d.lines().count()))
            }
            Err(_) => show!(o, format!("stream {src:?}"), "error"),
        }
    }
    let e: LexError = TokenStream::from_str("(").unwrap_err();
    show!(o, "lex error is an error", format!("{e}").is_empty());

    // Display of a stream: spacing, joint punctuation, nested groups.
    writeln!(o, "== display").unwrap();
    for src in [
        "a+b", "a + b", "a+=b", "a >> b", "a>>b", "x.y(z)", "f(a, b)", "f(a,b)", "[1,2,3]", "{a;b}", "{ }", "( )", "a::b::<c>", "&&x", "&mut y",
        "-1", "- 1", "!x", "a.0.1", "..=", "a..b", "'a: loop {}", "#[derive(Debug)] struct S { a: u8, b: String }", "if a { b } else { c }",
        "fn f<T: Clone>(x: &T) -> T where T: Copy { x.clone() }", "\"s\" b\"b\" 'c' b'd' 1u8 2.5f64",
    ] {
        show!(o, src, TokenStream::from_str(src).map(|t| t.to_string()).unwrap_or_default());
    }

    // Spans.
    writeln!(o, "== spans").unwrap();
    let trees: Vec<TokenTree> = input.clone().into_iter().collect();
    if let Some(first) = trees.first() {
        let s = first.span();
        show!(o, "first line/col", (s.line(), s.column(), s.start().line(), s.end().column()));
        show!(o, "first file", base(&s.file()));
        show!(o, "first local_file", s.local_file().map(|p| base(&p.to_string_lossy()).to_string()));
        show!(o, "first source_text", s.source_text());
        show!(o, "first byte_range len", s.byte_range().len());
        if let Some(last) = trees.last() {
            let j = s.join(last.span());
            show!(o, "join", j.map(|j| (j.line(), j.column(), j.source_text().map(|t| t.len()))));
            show!(o, "join eq", s.join(s).map(|j| j.eq(&s)));
        }
        show!(o, "eq self", s.eq(&s));
        show!(o, "eq call_site", s.eq(&Span::call_site()));
        show!(o, "parent", s.parent().is_some());
        show!(o, "source eq", s.source().eq(&s));
        let id = s.save_span();
        let _ = Span::recover_proc_macro_span(id);
    }
    for t in &trees {
        if let TokenTree::Literal(l) = t {
            show!(o, format!("subspan {l}"), (l.subspan(1..2).and_then(|s| s.source_text()), l.subspan(..).and_then(|s| s.source_text()), l.subspan(0..100).is_none()));
            break;
        }
    }
    let call = Span::call_site();
    show!(o, "call_site", (call.eq(&Span::call_site()), call.eq(&Span::mixed_site())));
    show!(o, "mixed_site", Span::mixed_site().eq(&Span::mixed_site()));
    show!(o, "def_site", Span::def_site().eq(&Span::def_site()));
    show!(o, "resolved_at", Span::mixed_site().resolved_at(call).eq(&call));
    show!(o, "located_at", Span::mixed_site().located_at(call).eq(&call));

    // Diagnostics: built, read back, and some emitted (not errors, so the build goes on).
    writeln!(o, "== diagnostics").unwrap();
    let d = Diagnostic::spanned(call, Level::Warning, "w")
        .span_note(call, "n")
        .help("h")
        .span_error(vec![call, call], "e")
        .warning("w2")
        .note("n2")
        .span_help(&[call][..], "h2");
    show!(o, "diag", (format!("{:?}", d.level()), d.message().to_string(), d.spans().len(), d.children().count()));
    let kinds: Vec<String> = d.children().map(|c| format!("{:?}:{}:{}", c.level(), c.message(), c.spans().len())).collect();
    show!(o, "children", kinds);
    let mut d2 = Diagnostic::new(Level::Note, "m");
    d2.set_level(Level::Help);
    d2.set_message("m2");
    d2.set_spans(call);
    show!(o, "set", (format!("{:?}", d2.level()), d2.message().to_string(), d2.spans().len()));
    call.warning("api test warning").emit();
    call.note("api test note").emit();
    call.help("api test help").emit();
    Diagnostic::new(Level::Warning, "api test emitted").span_note(call, "child").emit();

    // Tracking and expansion.
    writeln!(o, "== misc").unwrap();
    show!(o, "env_var", proc_macro::tracked::env_var("EPITOME_PM_API_TEST"));
    show!(o, "env_var unset", proc_macro::tracked::env_var("EPITOME_PM_API_UNSET").is_err());
    proc_macro::tracked::path("Cargo.toml");
    let lit_stream: TokenStream = "42".parse().unwrap();
    show!(o, "expand_expr literal", lit_stream.expand_expr().map(|t| t.to_string()).map_err(|e| e.to_string()));

    // `quote!`.
    writeln!(o, "== quote").unwrap();
    let name = Ident::new("answer", Span::call_site());
    let n = 42u32;
    let words = vec![Ident::new("a", Span::call_site()), Ident::new("b", Span::call_site())];
    let s1 = quote! { fn $name() -> u32 { $n } };
    show!(o, "quote ident+number", s1.to_string());
    let s2 = quote! { $$ x $$ };
    show!(o, "quote dollar", s2.to_string());
    let lit = "text";
    let ch = 'c';
    let b = true;
    let s3 = quote! { ($lit, $ch, $b, $n, 1.5f32) };
    show!(o, "quote values", s3.to_string());
    let s4 = quote! { $( $words ),* };
    show!(o, "quote repeat comma", s4.to_string());
    let s5 = quote! { $( let $words = $n; )* };
    show!(o, "quote repeat stmt", s5.to_string());
    let s6 = quote! { [ $( $words )|* ] };
    show!(o, "quote repeat sep", s6.to_string());
    let nested = vec![vec![1u8, 2], vec![3]];
    let s7 = quote! { $( [ $( $nested ),* ] );* };
    show!(o, "quote nested", s7.to_string());
    let opt: Option<Ident> = Some(Ident::new("some", Span::call_site()));
    let s8 = quote! { $opt };
    show!(o, "quote option", s8.to_string());
    let s9 = quote! { $( $words $n ),* };
    show!(o, "quote repeat two", s9.to_string());
    let ts: TokenStream = "x + y".parse().unwrap();
    let s10 = quote! { { $ts } };
    show!(o, "quote stream", s10.to_string());
    let s11 = quote! { #[derive(Debug)] struct S; 'a: loop {} "s" b'x' };
    show!(o, "quote tokens", s11.to_string());
    let strs = vec!["p", "q"];
    let s12 = quote! { $( $strs ),* };
    show!(o, "quote strs", s12.to_string());

    TokenTree::Literal(Literal::string(&o)).into()
}

/// An error, which must stop the build, with the message and the span.
#[proc_macro]
pub fn fail(input: TokenStream) -> TokenStream {
    let span = input.into_iter().next().map_or(Span::call_site(), |t| t.span());
    span.error("api test failure: this macro always fails").emit();
    TokenStream::new()
}

/// A macro that panics, whose message the compiler shows.
#[proc_macro]
pub fn explode(_: TokenStream) -> TokenStream {
    panic!("api test explosion")
}

/// An attribute macro: the attribute's arguments and the item, as text.
#[proc_macro_attribute]
pub fn describe(attr: TokenStream, item: TokenStream) -> TokenStream {
    let text = format!("attr=[{attr}] item=[{item}]");
    let mut out = item;
    out.extend(TokenStream::from_str(&format!("const DESCRIPTION: &str = {:?};", text)).unwrap());
    out
}

/// A derive macro, with a helper attribute: an `impl` naming the type.
#[proc_macro_derive(Named, attributes(named))]
pub fn derive_named(item: TokenStream) -> TokenStream {
    let mut name = String::new();
    let mut seen_struct = false;
    for t in item.clone() {
        match t {
            TokenTree::Ident(i) if seen_struct && name.is_empty() => name = i.to_string(),
            TokenTree::Ident(i) if i.to_string() == "struct" || i.to_string() == "enum" => seen_struct = true,
            _ => {}
        }
    }
    let text = format!("impl {name} {{ pub fn derived() -> &'static str {{ {:?} }} }}", item.to_string());
    TokenStream::from_str(&text).unwrap()
}
