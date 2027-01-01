//! Built-in macros: those expansion does itself (`cfg_select!`, `cfg!`,
//! `include!`, `stringify!`, `concat!`, `line!`, `column!`, `file!`,
//! `module_path!`, `env!`, `option_env!`, `compile_error!`, `assert!`,
//! `format_args!` in `format.rs`), and those it leaves as calls for later
//! stages (`asm!`, ...).

use crate::error::ErrorKind;
use super::{lex_builtin_text, lex_text};
use crate::ast::NodeId;
use crate::cfg::string_value;
use crate::lexer::Token;
use crate::session::{ParsedFile, Session};
use crate::source::Error;

/// Built-ins expansion does itself.
const EXPANDED: &[&str] = &[
    "cfg_select",
    "cfg",
    "include",
    "stringify",
    "quote",
    "concat",
    "line",
    "column",
    "file",
    "module_path",
    "env",
    "option_env",
    "compile_error",
    "pattern_type",
    "view_type",
    "direct_const_arg",
    "assert",
    "core_panic",
    "std_panic",
    "unreachable",
    "format_args",
    "format_args_nl",
    "const_format_args",
];

/// Built-ins left as calls, for type checking or lowering to handle.
const LEFT: &[&str] = &[
    "asm",
    "global_asm",
    "naked_asm",
    "concat_idents",
    "concat_bytes",
    "include_str",
    "include_bytes",
    "trace_macros",
    "log_syntax",
    "offset_of",
    "type_ascribe",
    "deref",
    "derive",
    "derive_const",
    "test",
    "bench",
    "test_case",
    "global_allocator",
    "cfg_accessible",
    "cfg_eval",
    "alloc_error_handler",
    "contract_requires",
    "contract_ensures",
    "autodiff_forward",
    "autodiff_reverse",
    "define_opaque",
    "iter",
    "unsafe_binder",
];

/// Whether `name` is a built-in macro.
pub fn is_builtin(name: &str) -> bool {
    EXPANDED.contains(&name) || LEFT.contains(&name)
}

/// What a built-in may need to know about its call.
pub struct Context<'c, 's> {
    pub session: &'s Session,
    pub file: &'c ParsedFile<'s>,
    pub call: NodeId,
    pub crate_name: &'c str,
    /// The crate's index in the session.
    pub krate: usize,
    /// The edition the call is written in.
    pub edition: crate::lexer::Edition,
    /// Whether the call is where items go (an `include!` there keeps a
    /// file's frontmatter as one).
    pub items: bool,
}

impl<'c, 's> Context<'c, 's> {
    /// The token in the file's own text that the call stands at (the
    /// outermost call, for one made by a macro).
    fn site(&self) -> Token<'s> {
        let ast = &self.file.ast;
        let i = ast.origin_of(ast.node(self.call).first as usize) as usize;
        ast.tokens[i]
    }

    pub(super) fn error(&self, kind: impl Into<ErrorKind>) -> Error<'s> {
        Error::new(self.site().0, kind)
    }

    pub(super) fn text(&self, name: &str, text: String) -> Result<Vec<Token<'s>>, Error<'s>> {
        lex_builtin_text(self.session, name, text)
    }
}

/// Splits macro input at top-level commas.
pub(super) fn args<'t, 's>(input: &'t [Token<'s>]) -> Vec<&'t [Token<'s>]> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, t) in input.iter().enumerate() {
        match t.0 {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            "," if depth == 0 => {
                out.push(&input[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < input.len() {
        out.push(&input[start..]);
    }
    out
}

/// A single string literal argument, without quotes.
fn string_arg<'s>(input: &[Token<'s>]) -> Option<&'s str> {
    match args(input).as_slice() {
        [[t]] if t.is_string() && !t.0.starts_with('b') && !t.0.starts_with('c') => Some(string_value(t.0)),
        _ => None,
    }
}

/// `"text"` with `\` and `"` escaped.
pub(crate) fn quote_text(text: &str) -> String {
    quote(text)
}

/// `"text"` with `\` and `"` escaped.
fn quote(text: &str) -> String {
    let mut s = String::with_capacity(text.len() + 2);
    s.push('"');
    for c in text.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// The tokens, with a space between any two that did not touch.
fn joined(input: &[Token]) -> String {
    let mut s = String::new();
    for (i, t) in input.iter().enumerate() {
        if i > 0 && !input[i - 1].touches(*t) {
            s.push(' ');
        }
        s.push_str(t.0);
    }
    s
}

/// `proc_macro::quote!`: an expression that builds the `TokenStream` of
/// `input`, where `$name` is the tokens of the value `name` (a `ToTokens`)
/// and `$$` is a `$`; `$( .. ) sep *` repeats over the names in it.
fn quote_stream(input: &[Token]) -> Result<String, &'static str> {
    if input.is_empty() {
        return Ok("::proc_macro::TokenStream::new()".to_string());
    }
    let mut out = String::from("{ let mut __quote_ts = ::proc_macro::TokenStream::new(); ");
    quote_tokens(input, &mut out)?;
    out.push_str(" __quote_ts }");
    Ok(out)
}

fn quote_tokens(input: &[Token], out: &mut String) -> Result<(), &'static str> {
    let mut i = 0;
    let push = |out: &mut String, tree: &str| {
        out.push_str(&format!("::proc_macro::ToTokens::to_tokens(&{tree}, &mut __quote_ts); "));
    };
    while i < input.len() {
        let t = input[i];
        // A group: its tokens quoted, inside.
        if matches!(t.0, "(" | "[" | "{") {
            let close = matching(input, i).ok_or("an unclosed delimiter in `quote!`")?;
            let delim = match t.0 {
                "(" => "Parenthesis",
                "[" => "Bracket",
                _ => "Brace",
            };
            let mut inner = String::from("{ let mut __quote_ts = ::proc_macro::TokenStream::new(); ");
            quote_tokens(&input[i + 1..close], &mut inner)?;
            inner.push_str(" __quote_ts }");
            push(out, &format!("::proc_macro::TokenTree::Group(::proc_macro::Group::new(::proc_macro::Delimiter::{delim}, {inner}))"));
            i = close + 1;
            continue;
        }
        if matches!(t.0, ")" | "]" | "}") {
            return Err("an unexpected closing delimiter in `quote!`");
        }
        if t.0 == "$" {
            let Some(&next) = input.get(i + 1) else { return Err("a trailing `$` in `quote!`") };
            if next.0 == "$" {
                push(out, "::proc_macro::TokenTree::Punct(::proc_macro::Punct::new('$', ::proc_macro::Spacing::Alone))");
            } else if next.is_ident() {
                push(out, next.0);
                // (Only the ident: `$x.y` is `x`'s tokens, then `.y`.)
            } else if next.0 == "(" {
                // `$( CONTENTS ) SEP_OPT *`, as the library expands it.
                let close = matching(input, i + 1).ok_or("an unclosed delimiter in `quote!`")?;
                let contents = &input[i + 2..close];
                let (sep, end) = match (input.get(close + 1), input.get(close + 2)) {
                    (Some(s), Some(star)) if s.is_punct() && !matches!(s.0, "(" | "[" | "{") && star.0 == "*" && s.touches(*star) => {
                        (Some(s.0.chars().next().unwrap()), close + 2)
                    }
                    (Some(star), _) if star.0 == "*" => (None, close + 1),
                    _ => return Err("`$(...)` must be followed by `*` in `quote!`"),
                };
                // The names interpolated in it, in order (repeats too).
                let mut vars: Vec<&str> = Vec::new();
                for (k, t) in contents.iter().enumerate() {
                    if t.0 == "$"
                        && let Some(n) = contents.get(k + 1)
                        && n.is_ident()
                    {
                        vars.push(n.0);
                    }
                }
                out.push_str("{ use ::proc_macro::ext::*; ");
                if sep.is_some() {
                    out.push_str("let mut __quote_i = 0usize; ");
                }
                out.push_str("let __quote_has = ::proc_macro::ThereIsNoIteratorInRepetition; ");
                for v in &vars {
                    out.push_str(&format!("#[allow(unused_mut)] let (mut {v}, __quote_j) = {v}.quote_into_iter(); let __quote_has = __quote_has | __quote_j; "));
                }
                out.push_str("let _: ::proc_macro::HasIterator = __quote_has; while true { ");
                for v in &vars {
                    out.push_str(&format!("let {v} = match {v}.next() {{ Some(__quote_x) => ::proc_macro::RepInterp(__quote_x), None => break }}; "));
                }
                if let Some(c) = sep {
                    out.push_str(&format!(
                        "if __quote_i > 0 {{ ::proc_macro::ToTokens::to_tokens(&::proc_macro::TokenTree::Punct(::proc_macro::Punct::new({c:?}, ::proc_macro::Spacing::Alone)), &mut __quote_ts); }} __quote_i += 1; "
                    ));
                }
                quote_tokens(contents, out)?;
                out.push_str("} } ");
                i = end + 1;
                continue;
            } else {
                return Err("`$` must be followed by an ident, `$` or a repetition in `quote!`");
            }
            i += 2;
            continue;
        }
        if t.is_lifetime() {
            push(out, "::proc_macro::TokenTree::Punct(::proc_macro::Punct::new('\\'', ::proc_macro::Spacing::Joint))");
            push(out, &format!("::proc_macro::TokenTree::Ident(::proc_macro::Ident::new({:?}, ::proc_macro::Span::def_site()))", &t.0[1..]));
        } else if t.is_literal() {
            push(out, &format!("::proc_macro::__quote_literal({:?})", t.0));
        } else if t.is_ident() {
            match t.0.strip_prefix("r#") {
                Some(n) => push(out, &format!("::proc_macro::TokenTree::Ident(::proc_macro::Ident::new_raw({n:?}, ::proc_macro::Span::def_site()))")),
                None => push(out, &format!("::proc_macro::TokenTree::Ident(::proc_macro::Ident::new({:?}, ::proc_macro::Span::def_site()))", t.0)),
            }
        } else {
            let ch = t.0.chars().next().unwrap();
            let joint = input.get(i + 1).is_some_and(|n| n.is_punct() && !matches!(n.0, "(" | "[" | "{" | ")" | "]" | "}") && t.touches(*n));
            let spacing = if joint { "Joint" } else { "Alone" };
            push(out, &format!("::proc_macro::TokenTree::Punct(::proc_macro::Punct::new({ch:?}, ::proc_macro::Spacing::{spacing}))"));
        }
        i += 1;
    }
    Ok(())
}

/// The index of the delimiter that closes the one at `open`.
fn matching(input: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0;
    for (k, t) in input.iter().enumerate().skip(open) {
        match t.0 {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// Expands built-in `name`. `Ok(None)` leaves the call as it is.
pub fn expand<'s>(cx: &Context<'_, 's>, name: &str, input: &[Token<'s>]) -> Result<Option<Vec<Token<'s>>>, Error<'s>> {
    match name {
        "cfg_select" => cfg_select(cx, input),
        "cfg" => {
            let Some(cfg) = cx.session.cfg_of(cx.krate) else { return Ok(None) };
            let v = cfg.eval(input, cx.site())?;
            Ok(Some(vec![Token(if v { "true" } else { "false" })]))
        }
        "stringify" => cx.text("<stringify!>", quote(&joined(input))).map(Some),
        "quote" => {
            let text = match quote_stream(input) {
                Ok(t) => t,
                Err(why) => return Err(cx.error(ErrorKind::BadTokenTree(why))),
            };
            cx.text("<quote!>", text).map(Some)
        }
        "concat" => concat(cx, input),
        "line" | "column" => {
            let site = cx.site();
            let Some(src) = cx.session.sources.find(site.0) else { return Ok(None) };
            let loc = src.locate(site.0);
            let n = if name == "line" { loc.line } else { loc.col };
            cx.text("<line!>", format!("{n}u32")).map(Some)
        }
        // (As panic locations name it: a file of rust-src is its `/rustc/<commit>/library` path.)
        "file" => cx.text("<file!>", quote(&crate::sysroot::remap(&cx.file.source.name))).map(Some),
        "module_path" => {
            let mut path = vec![cx.crate_name.to_string()];
            path.extend(cx.file.module.iter().cloned());
            cx.text("<module_path!>", quote(&path.join("::"))).map(Some)
        }
        "env" | "option_env" => {
            let Some(var) = args(input).first().and_then(|a| string_arg(a)) else { return Ok(None) };
            let given = cx.session.options.env.iter().find(|(k, _)| k == var).map(|(_, v)| v.clone());
            let value = given.or_else(|| std::env::var(var).ok());
            let text = match (name, value) {
                ("env", Some(v)) => quote(&v),
                ("env", None) => return Err(cx.error(ErrorKind::EnvNotSet(var.to_string()))),
                (_, Some(v)) => format!("::core::option::Option::Some({})", quote(&v)),
                (_, None) => "::core::option::Option::None::<&'static str>".to_string(),
            };
            cx.text("<env!>", text).map(Some)
        }
        "compile_error" => {
            let msg = string_arg(input).unwrap_or("compile_error!");
            Err(cx.error(ErrorKind::CompileError(msg.to_string())))
        }
        "include" => include(cx, input),
        // `include_bytes!("file")`: a byte string of the file's bytes
        // (`&[u8; N]`); left as a call if it cannot be read.
        "include_bytes" => {
            let Some(rel) = string_arg(input) else { return Ok(None) };
            let path = cx.file.path.parent().unwrap_or(std::path::Path::new("")).join(rel);
            let Ok(bytes) = std::fs::read(&path) else { return Ok(None) };
            cx.session.included.lock().unwrap().push(path);
            let mut s = String::from("b\"");
            for b in bytes {
                s.push_str(&format!("\\x{b:02x}"));
            }
            s.push('"');
            cx.text("<include_bytes!>", s).map(Some)
        }
        "format_args" | "const_format_args" | "format_args_nl" => {
            super::format::format_args(cx, input, name == "format_args_nl")
        }
        // `panic!` and `unreachable!`: `core`'s macro for the edition of
        // the call (`panic_2015!` or `panic_2021!`), as rustc expands them.
        // `std`'s `panic_2015!` is its own (any payload, through
        // `begin_panic`); its `panic_2021!` is `core`'s.
        "core_panic" | "std_panic" | "unreachable" => {
            let old = cx.edition < crate::lexer::Edition::E2021;
            let path = match (name, old) {
                ("core_panic", true) => "::core::panic::panic_2015!",
                ("std_panic", true) => "::std::panic::panic_2015!",
                ("unreachable", true) => "::core::panic::unreachable_2015!",
                ("unreachable", false) => "::core::panic::unreachable_2021!",
                _ => "::core::panic::panic_2021!",
            };
            let mut out = cx.text("<panic!>", path.to_string())?;
            out.push(Token("("));
            out.extend_from_slice(input);
            out.push(Token(")"));
            Ok(Some(out))
        }
        // `assert!(c)`: `if !(c) { ::core::panicking::panic("assertion
        // failed: c") }`, as rustc expands it; with a message,
        // `::core::panic!(message)` instead. The condition keeps its own
        // tokens, so its names resolve where it was written.
        "assert" => {
            // The condition: the shortest run up to a comma at the top
            // level that is an expression (`Simd<u16, N>` has a comma in
            // it, which is not the end of the condition).
            let close = super::mbe_delims(input);
            let mut end = input.len();
            let mut i = 0;
            while i < input.len() {
                if close[i] != usize::MAX {
                    i = close[i];
                } else if input[i].0 == "," {
                    let part = &input[..i];
                    let eof = part.last().map_or(Token(""), |t| Token(&t.0[t.0.len()..]));
                    if crate::parse::parse_fragment(part.to_vec(), eof, Default::default(), crate::parse::Fragment::Expr).is_ok() {
                        end = i;
                        break;
                    }
                }
                i += 1;
            }
            let cond = &input[..end];
            if cond.is_empty() {
                return Ok(None);
            }
            let rest = &input[end..];
            let rest = rest.strip_prefix(&[Token(",")][..]).unwrap_or(rest);
            let mut out = vec![Token("if"), Token("!"), Token("(")];
            out.extend_from_slice(cond);
            out.push(Token(")"));
            out.push(Token("{"));
            if rest.is_empty() {
                let msg = quote(&format!("assertion failed: {}", joined(cond)));
                out.extend(cx.text("<assert!>", format!("::core::panicking::panic({msg})"))?);
            } else {
                out.extend(cx.text("<assert!>", "::core::panic!".to_string())?);
                out.push(Token("("));
                out.extend_from_slice(rest);
                out.push(Token(")"));
            }
            out.push(Token("}"));
            Ok(Some(out))
        }
        // `pattern_type!(u32 is 1..)`: `(u32 is 1..)`, a type form only
        // this makes, which the parser reads as a `PatternType`.
        // `direct_const_arg!(N)` (`min_generic_const_args`): the argument
        // itself, as an expression.
        "direct_const_arg" => Ok(Some(input.to_vec())),
        // `view_type!(Base.{ a, b })`: the type `Base`, the view's fields checked by the caller.
        "view_type" => {
            let Some(at) = view_split(input) else { return Ok(None) };
            Ok(Some(input[..at].to_vec()))
        }
        "pattern_type" => {
            let mut out = vec![Token("(")];
            out.extend_from_slice(input);
            out.push(Token(")"));
            Ok(Some(out))
        }
        _ => Ok(None),
    }
}

/// `cfg_select! { pred => { tokens } ... _ => { tokens } }`: the tokens of
/// the first arm whose predicate holds. An arm may also be `pred =>
/// expression,`.
fn cfg_select<'s>(cx: &Context<'_, 's>, input: &[Token<'s>]) -> Result<Option<Vec<Token<'s>>>, Error<'s>> {
    let Some(cfg) = cx.session.cfg_of(cx.krate) else { return Ok(None) };
    let close = super::mbe_delims(input);
    let mut i = 0;
    while i < input.len() {
        // The predicate runs to `=>` at the top level.
        let start = i;
        while i < input.len() && !(input[i].0 == "=" && input.get(i + 1).is_some_and(|t| t.0 == ">")) {
            if close[i] != usize::MAX {
                i = close[i];
            }
            i += 1;
        }
        if i >= input.len() {
            return Err(cx.error(ErrorKind::CfgSelectArrow));
        }
        let pred = &input[start..i];
        i += 2;
        let (body, next) = if input.get(i).is_some_and(|t| t.0 == "{") && close[i] != usize::MAX {
            (&input[i + 1..close[i]], close[i] + 1)
        } else {
            let s = i;
            while i < input.len() && input[i].0 != "," {
                if close[i] != usize::MAX {
                    i = close[i];
                }
                i += 1;
            }
            (&input[s..i], i)
        };
        i = next;
        if input.get(i).is_some_and(|t| t.0 == ",") {
            i += 1;
        }
        let holds = match pred {
            [t] if t.0 == "_" => true,
            _ => cfg.eval(pred, cx.site())?,
        };
        if holds {
            return Ok(Some(body.to_vec()));
        }
    }
    Err(cx.error(ErrorKind::CfgSelectNoArm))
}

/// `concat!("a", 1, 'c', true)`: one string literal. Arguments that are not
/// literals (yet) leave the call.
fn concat<'s>(cx: &Context<'_, 's>, input: &[Token<'s>]) -> Result<Option<Vec<Token<'s>>>, Error<'s>> {
    let mut out = String::new();
    for arg in args(input) {
        // A built-in macro called in an argument is expanded first, as
        // rustc does (`concat!(stringify!(u8), "::unchecked_add")`).
        let expanded;
        let arg = match eager_literal(cx, arg)? {
            Eager::Literal(t) => {
                expanded = t;
                &expanded[..]
            }
            Eager::NotACall => arg,
            Eager::Left => return Ok(None),
        };
        match arg {
            [t] if t.is_string() && !t.0.starts_with('b') && !t.0.starts_with('c') => {
                if t.0.starts_with('r') {
                    // A raw string's text has no escapes; escape it.
                    let q = quote(string_value(t.0));
                    out.push_str(&q[1..q.len() - 1]);
                } else {
                    out.push_str(string_value(t.0));
                }
            }
            [t] if t.0.starts_with('\'') => out.push_str(&t.0[1..t.0.len() - 1]),
            [t] if t.is_number() => out.push_str(t.0.trim_end_matches(|c: char| c.is_ascii_alphabetic() && c != 'e')),
            [t] if t.0 == "true" || t.0 == "false" => out.push_str(t.0),
            [m, t] if m.0 == "-" && t.is_number() => {
                out.push('-');
                out.push_str(t.0);
            }
            _ => return Ok(None),
        }
    }
    cx.text("<concat!>", format!("\"{out}\"")).map(Some)
}

/// What an argument of `concat!` is, as far as eager expansion goes.
pub(super) enum Eager<'s> {
    /// A built-in's call that expanded to one literal.
    Literal(Vec<Token<'s>>),
    /// Not a macro call.
    NotACall,
    /// A call that cannot be expanded here (yet).
    Left,
}

/// Expands `arg` if it is a call of a built-in that gives a literal:
/// `path!(..)`, `path![..]` or `path!{..}`, the path's last name one of
/// `concat`, `stringify`, `line`, `column`, `file`, `module_path`, `env`.
pub(super) fn eager_literal<'s>(cx: &Context<'_, 's>, arg: &[Token<'s>]) -> Result<Eager<'s>, Error<'s>> {
    let Some(bang) = arg.iter().position(|t| t.0 == "!") else { return Ok(Eager::NotACall) };
    let path = &arg[..bang];
    let is_path = !path.is_empty() && path.iter().all(|t| t.0 == "::" || t.0 == ":" || t.0 == "$crate" || t.is_ident());
    let delimited = matches!(
        (arg.get(bang + 1).map(|t| t.0), arg.last().map(|t| t.0)),
        (Some("("), Some(")")) | (Some("["), Some("]")) | (Some("{"), Some("}"))
    );
    if !is_path || !delimited || arg.len() < bang + 3 {
        return Ok(Eager::NotACall);
    }
    let name = path.iter().rev().find(|t| t.is_ident()).map_or("", |t| t.0);
    if !matches!(name, "concat" | "stringify" | "line" | "column" | "file" | "module_path" | "env") {
        return Ok(Eager::Left);
    }
    let inner = &arg[bang + 2..arg.len() - 1];
    Ok(match expand(cx, name, inner)? {
        Some(t) if t.len() == 1 => Eager::Literal(t),
        _ => Eager::Left,
    })
}

/// `include!("file")`: the file's tokens, relative to the including file.
fn include<'s>(cx: &Context<'_, 's>, input: &[Token<'s>]) -> Result<Option<Vec<Token<'s>>>, Error<'s>> {
    let Some(rel) = string_arg(input) else { return Ok(None) };
    let dir = cx.file.path.parent().unwrap_or(std::path::Path::new(""));
    let path = dir.join(rel);
    let text =
        std::fs::read_to_string(&path).map_err(|e| cx.error(ErrorKind::CannotRead { path: path.display().to_string(), error: e.to_string() }))?;
    cx.session.included.lock().unwrap().push(path.clone());
    // Source like the including file's, not code of the macro's own.
    if cx.items {
        lex_text(cx.session, &path.display().to_string(), text).map(Some)
    } else {
        super::lex_included_text(cx.session, &path.display().to_string(), text).map(Some)
    }
}

/// Where `.{` starts the view list of `Base.{ a, b }`, outside any brackets.
pub(super) fn view_split(input: &[Token<'_>]) -> Option<usize> {
    let mut depth = 0i32;
    let mut at = None;
    for (i, t) in input.iter().enumerate() {
        match t.0 {
            "(" | "[" | "{" => {
                if depth == 0 && t.0 == "{" && i > 0 && input[i - 1].0 == "." {
                    at = Some(i - 1);
                }
                depth += 1;
            }
            ")" | "]" | "}" => depth -= 1,
            _ => {}
        }
    }
    at
}
