//! Prints what a macro can see of its input, to compare Epitome's
//! `proc_macro` with rustc's.

extern crate proc_macro;
use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};
use std::str::FromStr;

fn walk(ts: TokenStream, depth: usize) {
    let pad = " ".repeat(depth * 2);
    for tt in ts {
        match tt {
            TokenTree::Group(g) => {
                println!("{pad}GROUP {:?} display={:?}", g.delimiter(), g.to_string());
                walk(g.stream(), depth + 1);
            }
            TokenTree::Ident(i) => println!("{pad}IDENT {} {:?} display={:?}", i, i.to_string(), i.to_string()),
            TokenTree::Punct(p) => println!(
                "{pad}PUNCT {:?} {}",
                p.as_char(),
                if p.spacing() == Spacing::Joint { "joint" } else { "alone" }
            ),
            TokenTree::Literal(l) => println!("{pad}LITERAL {} {:?}", l, l.to_string()),
        }
    }
    let _ = Delimiter::None;
}

#[proc_macro]
pub fn show(input: TokenStream) -> TokenStream {
    println!("DISPLAY: {}", input);
    println!("DEBUG: {:?}", input);
    println!("PRETTY: {:#?}", input);
    walk(input, 0);
    println!("----");
    TokenStream::new()
}

#[proc_macro]
pub fn api(_: TokenStream) -> TokenStream {
    println!("{}", Literal::string("a\"b\n\u{e9}\\ \t'"));
    println!("{}", Literal::character('\''));
    println!("{}", Literal::character('"'));
    println!("{}", Literal::character('\n'));
    println!("{}", Literal::character('\u{e9}'));
    println!("{}", Literal::byte_string(b"a\"\n\xff\\"));
    println!("{} {} {}", Literal::u8_suffixed(1), Literal::u16_suffixed(2), Literal::u32_suffixed(3));
    println!("{} {} {}", Literal::u64_suffixed(4), Literal::u128_suffixed(5), Literal::usize_suffixed(6));
    println!("{} {} {}", Literal::i8_suffixed(-1), Literal::i16_suffixed(-2), Literal::i32_suffixed(-3));
    println!("{} {} {}", Literal::i64_suffixed(-4), Literal::i128_suffixed(-5), Literal::isize_suffixed(-6));
    println!("{} {} {}", Literal::u8_unsuffixed(1), Literal::i32_unsuffixed(-3), Literal::usize_unsuffixed(7));
    println!("{} {}", Literal::f32_suffixed(1.0), Literal::f64_suffixed(1.5));
    println!("{} {}", Literal::f32_unsuffixed(1.0), Literal::f64_unsuffixed(1.5e10));
    println!("{} {}", Literal::f64_unsuffixed(0.1), Literal::f64_unsuffixed(-0.0));
    println!("{:?}", Literal::string("x"));
    println!("{:?}", Literal::u8_suffixed(7));
    println!("{:?}", Literal::f64_unsuffixed(2.5));
    println!("{:?}", Ident::new("foo", Span::call_site()));
    println!("{}", Ident::new("foo", Span::call_site()));
    println!("{:?}", Punct::new('+', Spacing::Joint));
    println!("{} {:?} {:?}", Punct::new('+', Spacing::Alone), Punct::new('+', Spacing::Alone).as_char(), Punct::new('+', Spacing::Joint).spacing());
    for src in ["a + b", "a+b", "fn f() {}", "'a: loop {}", "1 + ", "(", ")", "// c\n x", "/* c */ y", "x . y", "a ..= b", "", " ", "a b c", "1.5 'x' \"s\"", "x -> y", "#[a] fn f() {}", "{ }", "{x}", "{ x }", "{x y }"] {
        match TokenStream::from_str(src) {
            Ok(ts) => println!("OK {:?} => {} | {:?}", src, ts, ts),
            Err(e) => println!("ERR {:?} => {} | {:?}", src, e, e),
        }
    }
    for src in ["1", "-1", "1u8", "\"s\"", "'c'", "a", "1 2", "", "1.5e3", "r#\"x\"#", "b\"x\"", "0x1f", "1_000", "'a"] {
        match Literal::from_str(src) {
            Ok(l) => println!("OKL {:?} => {} | {:?}", src, l, l),
            Err(e) => println!("ERRL {:?} => {}", src, e),
        }
    }
    let mut ts = TokenStream::new();
    println!("{} {}", ts.is_empty(), ts);
    ts.extend([TokenTree::from(Ident::new("a", Span::call_site())), TokenTree::from(Punct::new('+', Spacing::Alone)), Literal::u8_suffixed(2).into()]);
    println!("{} {}", ts.is_empty(), ts);
    let g = Group::new(Delimiter::Brace, ts.clone());
    println!("{} | {:?} | {:?}", g, g.delimiter(), g.stream());
    println!("{}", Group::new(Delimiter::None, ts.clone()));
    println!("{}", Group::new(Delimiter::Parenthesis, ts.clone()));
    println!("{}", Group::new(Delimiter::Bracket, TokenStream::new()));
    println!("{}", Group::new(Delimiter::Brace, TokenStream::new()));
    let all: TokenStream = vec![TokenStream::from(TokenTree::Group(g.clone())), ts.clone()].into_iter().collect();
    println!("{}", all);
    let mut more = TokenStream::new();
    more.extend(vec![ts.clone(), all.clone()]);
    println!("{}", more);
    let tt: TokenTree = g.clone().into();
    println!("{} | {:?}", tt, tt);
    println!("{}", Literal::from_str("1").unwrap().to_string());
    println!("{:?}", TokenStream::default().is_empty());
    let nested = Group::new(Delimiter::Parenthesis, Group::new(Delimiter::Bracket, ts.clone()).to_string().parse().unwrap());
    println!("{} | {:?}", nested, nested);
    TokenStream::new()
}

fn deep(input: TokenStream) -> TokenStream {
    input
        .into_iter()
        .map(|tree| match tree {
            TokenTree::Group(group) => {
                let inner = deep(group.stream());
                let mut new_group = TokenTree::Group(Group::new(group.delimiter(), inner));
                new_group.set_span(group.span());
                new_group
            }
            _ => tree,
        })
        .collect()
}

/// What a macro that takes its input apart and puts it together sees.
#[proc_macro]
pub fn recollect(input: TokenStream) -> TokenStream {
    let recollected: TokenStream = input.clone().into_iter().collect();
    println!("INPUT: {}", input);
    println!("RECOLLECTED: {}", recollected);
    println!("DEEP: {}", deep(input.clone()));
    println!("RECOLLECTED DEBUG: {:?}", recollected);
    TokenStream::new()
}
