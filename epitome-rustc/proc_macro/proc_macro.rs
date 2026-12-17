//! Epitome's own `proc_macro` crate.
//!
//! rustc's `proc_macro` is a client of rustc's bridge: a `TokenStream` is a
//! handle into the compiler, reached through RPC. Epitome compiles the
//! macro and runs it itself, so none of that is needed. Here a
//! `TokenStream` is a plain `Vec<TokenTree>`, a `Span` is a number the
//! compiler gave the token, and a stream enters and leaves a macro as
//! source text (`FromStr` and `Display`); `docs/proc-macros.md` follows
//! one through.
//!
//! The public API is the one macros are written against: `TokenStream`,
//! `TokenTree`, `Group`, `Ident`, `Punct`, `Literal`, `Span`, `Delimiter`,
//! `Spacing` and `LexError`.

use std::fmt;
use std::iter::FromIterator;
use std::str::FromStr;

/// Where a token came from: a number the compiler chose when it handed the
/// token over. `Span::call_site()` is 0.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct Span(u32);

impl Span {
    pub fn call_site() -> Span {
        Span(0)
    }
    pub fn mixed_site() -> Span {
        Span(0)
    }
    pub fn def_site() -> Span {
        Span(0)
    }
    pub fn resolved_at(&self, _other: Span) -> Span {
        *self
    }
    pub fn located_at(&self, other: Span) -> Span {
        other
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// The brackets round a group.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Delimiter {
    Parenthesis,
    Brace,
    Bracket,
    None,
}

/// Whether a punctuation character is followed at once by another.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Spacing {
    Alone,
    Joint,
}

/// A token or a bracketed group of them.
#[derive(Clone)]
pub enum TokenTree {
    Group(Group),
    Ident(Ident),
    Punct(Punct),
    Literal(Literal),
}

impl TokenTree {
    pub fn span(&self) -> Span {
        match self {
            TokenTree::Group(t) => t.span(),
            TokenTree::Ident(t) => t.span(),
            TokenTree::Punct(t) => t.span(),
            TokenTree::Literal(t) => t.span(),
        }
    }
    pub fn set_span(&mut self, span: Span) {
        match self {
            TokenTree::Group(t) => t.set_span(span),
            TokenTree::Ident(t) => t.set_span(span),
            TokenTree::Punct(t) => t.set_span(span),
            TokenTree::Literal(t) => t.set_span(span),
        }
    }
}

impl From<Group> for TokenTree {
    fn from(t: Group) -> TokenTree {
        TokenTree::Group(t)
    }
}
impl From<Ident> for TokenTree {
    fn from(t: Ident) -> TokenTree {
        TokenTree::Ident(t)
    }
}
impl From<Punct> for TokenTree {
    fn from(t: Punct) -> TokenTree {
        TokenTree::Punct(t)
    }
}
impl From<Literal> for TokenTree {
    fn from(t: Literal) -> TokenTree {
        TokenTree::Literal(t)
    }
}

impl fmt::Display for TokenTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenTree::Group(t) => fmt::Display::fmt(t, f),
            TokenTree::Ident(t) => fmt::Display::fmt(t, f),
            TokenTree::Punct(t) => fmt::Display::fmt(t, f),
            TokenTree::Literal(t) => fmt::Display::fmt(t, f),
        }
    }
}

impl fmt::Debug for TokenTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenTree::Group(t) => fmt::Debug::fmt(t, f),
            TokenTree::Ident(t) => fmt::Debug::fmt(t, f),
            TokenTree::Punct(t) => fmt::Debug::fmt(t, f),
            TokenTree::Literal(t) => fmt::Debug::fmt(t, f),
        }
    }
}

/// A sequence of tokens.
#[derive(Clone, Default)]
pub struct TokenStream {
    trees: Vec<TokenTree>,
}

impl TokenStream {
    pub fn new() -> TokenStream {
        TokenStream { trees: Vec::new() }
    }
    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }
}

/// The error of `TokenStream::from_str` and `Literal::from_str`.
#[derive(Debug)]
pub struct LexError {
    message: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LexError {}

impl FromStr for TokenStream {
    type Err = LexError;
    fn from_str(src: &str) -> Result<TokenStream, LexError> {
        let mut lexer = Lexer { chars: src.chars().collect(), at: 0, line_spans: true };
        let trees = lexer.trees(None)?;
        Ok(TokenStream { trees })
    }
}

impl fmt::Display for TokenStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut after_joint = true;
        for (i, t) in self.trees.iter().enumerate() {
            if i > 0 && !after_joint {
                f.write_str(" ")?;
            }
            fmt::Display::fmt(t, f)?;
            after_joint = matches!(t, TokenTree::Punct(p) if p.spacing == Spacing::Joint);
        }
        Ok(())
    }
}

impl fmt::Debug for TokenStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenStream ")?;
        f.debug_list().entries(self.trees.iter()).finish()
    }
}

impl From<TokenTree> for TokenStream {
    fn from(t: TokenTree) -> TokenStream {
        TokenStream { trees: vec![t] }
    }
}

impl FromIterator<TokenTree> for TokenStream {
    fn from_iter<I: IntoIterator<Item = TokenTree>>(trees: I) -> TokenStream {
        TokenStream { trees: trees.into_iter().collect() }
    }
}

impl FromIterator<TokenStream> for TokenStream {
    fn from_iter<I: IntoIterator<Item = TokenStream>>(streams: I) -> TokenStream {
        let mut all = TokenStream::new();
        for s in streams {
            all.trees.extend(s.trees);
        }
        all
    }
}

impl Extend<TokenTree> for TokenStream {
    fn extend<I: IntoIterator<Item = TokenTree>>(&mut self, trees: I) {
        self.trees.extend(trees);
    }
}

impl Extend<TokenStream> for TokenStream {
    fn extend<I: IntoIterator<Item = TokenStream>>(&mut self, streams: I) {
        for s in streams {
            self.trees.extend(s.trees);
        }
    }
}

/// An iterator over a stream's top-level trees.
#[derive(Clone)]
pub struct IntoIter {
    trees: std::vec::IntoIter<TokenTree>,
}

impl Iterator for IntoIter {
    type Item = TokenTree;
    fn next(&mut self) -> Option<TokenTree> {
        self.trees.next()
    }
}

impl IntoIterator for TokenStream {
    type Item = TokenTree;
    type IntoIter = IntoIter;
    fn into_iter(self) -> IntoIter {
        IntoIter { trees: self.trees.into_iter() }
    }
}

/// A group of tokens in brackets.
#[derive(Clone)]
pub struct Group {
    delimiter: Delimiter,
    stream: TokenStream,
    span: Span,
}

impl Group {
    pub fn new(delimiter: Delimiter, stream: TokenStream) -> Group {
        Group { delimiter, stream, span: Span::call_site() }
    }
    pub fn delimiter(&self) -> Delimiter {
        self.delimiter
    }
    pub fn stream(&self) -> TokenStream {
        self.stream.clone()
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn span_open(&self) -> Span {
        self.span
    }
    pub fn span_close(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

impl fmt::Display for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (open, close) = match self.delimiter {
            Delimiter::Parenthesis => ("(", ")"),
            Delimiter::Brace => ("{", "}"),
            Delimiter::Bracket => ("[", "]"),
            Delimiter::None => ("", ""),
        };
        f.write_str(open)?;
        if self.delimiter == Delimiter::Brace && !self.stream.is_empty() {
            write!(f, " {} ", self.stream)?;
        } else {
            write!(f, "{}", self.stream)?;
        }
        f.write_str(close)
    }
}

impl fmt::Debug for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Group")
            .field("delimiter", &self.delimiter)
            .field("stream", &self.stream)
            .field("span", &self.span)
            .finish()
    }
}

/// An identifier or keyword.
#[derive(Clone)]
pub struct Ident {
    name: String,
    raw: bool,
    span: Span,
}

impl Ident {
    pub fn new(string: &str, span: Span) -> Ident {
        Ident { name: string.to_string(), raw: false, span }
    }
    pub fn new_raw(string: &str, span: Span) -> Ident {
        Ident { name: string.to_string(), raw: true, span }
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

impl fmt::Display for Ident {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.raw {
            f.write_str("r#")?;
        }
        f.write_str(&self.name)
    }
}

impl fmt::Debug for Ident {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ident").field("ident", &self.to_string()).field("span", &self.span).finish()
    }
}

/// One punctuation character.
#[derive(Clone)]
pub struct Punct {
    ch: char,
    spacing: Spacing,
    span: Span,
}

impl Punct {
    pub fn new(ch: char, spacing: Spacing) -> Punct {
        Punct { ch, spacing, span: Span::call_site() }
    }
    pub fn as_char(&self) -> char {
        self.ch
    }
    pub fn spacing(&self) -> Spacing {
        self.spacing
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

impl fmt::Display for Punct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.ch)
    }
}

impl fmt::Debug for Punct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Punct")
            .field("ch", &self.ch)
            .field("spacing", &self.spacing)
            .field("span", &self.span)
            .finish()
    }
}

/// A literal: its source text, as written.
#[derive(Clone)]
pub struct Literal {
    text: String,
    span: Span,
}

macro_rules! suffixed_int {
    ($($name:ident $ty:ident),*) => {$(
        pub fn $name(n: $ty) -> Literal {
            Literal { text: format!("{}{}", n, stringify!($ty)), span: Span::call_site() }
        }
    )*};
}

macro_rules! unsuffixed_int {
    ($($name:ident $ty:ident),*) => {$(
        pub fn $name(n: $ty) -> Literal {
            Literal { text: format!("{}", n), span: Span::call_site() }
        }
    )*};
}

impl Literal {
    suffixed_int!(
        u8_suffixed u8, u16_suffixed u16, u32_suffixed u32, u64_suffixed u64,
        u128_suffixed u128, usize_suffixed usize, i8_suffixed i8, i16_suffixed i16,
        i32_suffixed i32, i64_suffixed i64, i128_suffixed i128, isize_suffixed isize
    );
    unsuffixed_int!(
        u8_unsuffixed u8, u16_unsuffixed u16, u32_unsuffixed u32, u64_unsuffixed u64,
        u128_unsuffixed u128, usize_unsuffixed usize, i8_unsuffixed i8, i16_unsuffixed i16,
        i32_unsuffixed i32, i64_unsuffixed i64, i128_unsuffixed i128, isize_unsuffixed isize
    );

    pub fn f32_suffixed(n: f32) -> Literal {
        Literal { text: format!("{:?}f32", n), span: Span::call_site() }
    }
    pub fn f64_suffixed(n: f64) -> Literal {
        Literal { text: format!("{:?}f64", n), span: Span::call_site() }
    }
    pub fn f32_unsuffixed(n: f32) -> Literal {
        Literal { text: format!("{:?}", n), span: Span::call_site() }
    }
    pub fn f64_unsuffixed(n: f64) -> Literal {
        Literal { text: format!("{:?}", n), span: Span::call_site() }
    }
    pub fn string(s: &str) -> Literal {
        Literal { text: format!("{:?}", s), span: Span::call_site() }
    }
    pub fn character(c: char) -> Literal {
        Literal { text: format!("{:?}", c), span: Span::call_site() }
    }
    pub fn byte_string(bytes: &[u8]) -> Literal {
        let mut text = String::from("b\"");
        for &b in bytes {
            match b {
                b'"' => text.push_str("\\\""),
                b'\\' => text.push_str("\\\\"),
                0x20..=0x7e => text.push(b as char),
                _ => text.push_str(&format!("\\x{:02x}", b)),
            }
        }
        text.push('"');
        Literal { text, span: Span::call_site() }
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

impl FromStr for Literal {
    type Err = LexError;
    fn from_str(src: &str) -> Result<Literal, LexError> {
        let mut lexer = Lexer { chars: src.chars().collect(), at: 0, line_spans: false };
        let mut trees = lexer.trees(None)?;
        match (trees.pop(), trees.is_empty()) {
            (Some(TokenTree::Literal(l)), true) => Ok(l),
            _ => Err(LexError { message: format!("`{}` is not a literal", src) }),
        }
    }
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl fmt::Debug for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Literal").field("lit", &self.text).field("span", &self.span).finish()
    }
}

/// Source text to trees. Spans are the token's number in the text, from 1.
struct Lexer {
    chars: Vec<char>,
    at: usize,
    line_spans: bool,
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

impl Lexer {
    fn peek(&self, n: usize) -> Option<char> {
        self.chars.get(self.at + n).copied()
    }

    /// The characters from `start` to `end`, as a string.
    fn text(&self, start: usize, end: usize) -> String {
        let mut s = String::new();
        for &c in &self.chars[start..end] {
            s.push(c);
        }
        s
    }

    fn error<T>(&self, message: &str) -> Result<T, LexError> {
        Err(LexError { message: message.to_string() })
    }

    fn skip_space_and_comments(&mut self) -> Result<(), LexError> {
        loop {
            match (self.peek(0), self.peek(1)) {
                (Some(c), _) if c.is_whitespace() => self.at += 1,
                (Some('/'), Some('/')) => {
                    while self.peek(0).is_some_and(|c| c != '\n') {
                        self.at += 1;
                    }
                }
                (Some('/'), Some('*')) => {
                    let mut depth = 0;
                    loop {
                        match (self.peek(0), self.peek(1)) {
                            (Some('/'), Some('*')) => {
                                depth += 1;
                                self.at += 2;
                            }
                            (Some('*'), Some('/')) => {
                                depth -= 1;
                                self.at += 2;
                                if depth == 0 {
                                    break;
                                }
                            }
                            (Some(_), _) => self.at += 1,
                            (None, _) => return self.error("unterminated block comment"),
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    /// Trees up to the close bracket `close` (or the end of the text).
    fn trees(&mut self, close: Option<char>) -> Result<Vec<TokenTree>, LexError> {
        let mut out = Vec::new();
        loop {
            self.skip_space_and_comments()?;
            let Some(c) = self.peek(0) else {
                return match close {
                    None => Ok(out),
                    Some(_) => self.error("unclosed delimiter"),
                };
            };
            let span = Span(if self.line_spans { self.at as u32 + 1 } else { 0 });
            if Some(c) == close {
                self.at += 1;
                return Ok(out);
            }
            if matches!(c, ')' | ']' | '}') {
                return self.error("unexpected closing delimiter");
            }
            if let Some((delimiter, end)) = match c {
                '(' => Some((Delimiter::Parenthesis, ')')),
                '[' => Some((Delimiter::Bracket, ']')),
                '{' => Some((Delimiter::Brace, '}')),
                _ => None,
            } {
                self.at += 1;
                let inner = self.trees(Some(end))?;
                let mut g = Group::new(delimiter, TokenStream { trees: inner });
                g.span = span;
                out.push(TokenTree::Group(g));
                continue;
            }
            if c == '"' || c == '\'' || c.is_ascii_digit() || self.starts_prefixed_literal() {
                if c == '\'' && self.is_lifetime() {
                    self.at += 1;
                    let mut p = Punct::new('\'', Spacing::Joint);
                    p.span = span;
                    out.push(TokenTree::Punct(p));
                    out.push(TokenTree::Ident(self.ident(span)));
                    continue;
                }
                out.push(TokenTree::Literal(self.literal(span)?));
                continue;
            }
            if is_ident_start(c) {
                out.push(TokenTree::Ident(self.ident(span)));
                continue;
            }
            self.at += 1;
            // Joint when the next character is punctuation too.
            let joint = self.peek(0).is_some_and(|n| {
                !n.is_whitespace() && !n.is_alphanumeric() && !matches!(n, '_' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}')
            });
            let mut p = Punct::new(c, if joint { Spacing::Joint } else { Spacing::Alone });
            p.span = span;
            out.push(TokenTree::Punct(p));
        }
    }

    /// `r"`, `r#"`, `b"`, `b'`, `br"`, `c"`, `cr"`: a literal's prefix.
    fn starts_prefixed_literal(&self) -> bool {
        let mut n = 0;
        if matches!(self.peek(0), Some('b' | 'c')) {
            n = 1;
        }
        let raw = self.peek(n) == Some('r');
        if raw {
            n += 1;
            while self.peek(n) == Some('#') {
                n += 1;
            }
        }
        (n > 0) && (self.peek(n) == Some('"') || (!raw && self.peek(0) == Some('b') && self.peek(n) == Some('\'')))
    }

    fn is_lifetime(&self) -> bool {
        // `'a` not followed by a closing quote.
        self.peek(1).is_some_and(is_ident_start) && self.peek(2) != Some('\'')
    }

    fn ident(&mut self, span: Span) -> Ident {
        let raw = self.peek(0) == Some('r') && self.peek(1) == Some('#') && self.peek(2).is_some_and(is_ident_start);
        if raw {
            self.at += 2;
        }
        let start = self.at;
        while self.peek(0).is_some_and(is_ident_continue) {
            self.at += 1;
        }
        let name = self.text(start, self.at);
        Ident { name, raw, span }
    }

    fn literal(&mut self, span: Span) -> Result<Literal, LexError> {
        let start = self.at;
        let c = self.peek(0).unwrap();
        if c.is_ascii_digit() {
            // A number: digits, letters (radix, exponent, suffix) and `_`,
            // a `.` that begins a fraction, and a sign after an exponent.
            while let Some(d) = self.peek(0) {
                let exponent = matches!(d, '+' | '-')
                    && matches!(self.chars.get(self.at.wrapping_sub(1)), Some('e' | 'E'))
                    && !self.chars[start..self.at].iter().any(|c| *c == 'x' || *c == 'X');
                let fraction = d == '.' && self.peek(1).is_some_and(|n| n.is_ascii_digit());
                if d.is_alphanumeric() || d == '_' || exponent || fraction {
                    self.at += 1;
                } else if d == '.' && !self.peek(1).is_some_and(|n| n == '.' || is_ident_start(n)) {
                    // `1.` is a float.
                    self.at += 1;
                    break;
                } else {
                    break;
                }
            }
        } else {
            // A quoted form, after any `b`, `c`, `r` and `#`s.
            while matches!(self.peek(0), Some('b' | 'c' | 'r')) {
                self.at += 1;
            }
            let hashes = {
                let mut n = 0;
                while self.peek(n) == Some('#') {
                    n += 1;
                }
                n
            };
            self.at += hashes;
            let quote = self.peek(0).unwrap();
            self.at += 1;
            let raw = hashes > 0 || self.chars[start..self.at].contains(&'r');
            loop {
                match self.peek(0) {
                    None => return self.error("unterminated literal"),
                    Some('\\') if !raw => self.at += 2,
                    Some(q) if q == quote => {
                        self.at += 1;
                        let mut n = 0;
                        while n < hashes && self.peek(0) == Some('#') {
                            self.at += 1;
                            n += 1;
                        }
                        if n == hashes {
                            break;
                        }
                    }
                    Some(_) => self.at += 1,
                }
            }
            // A suffix.
            while self.peek(0).is_some_and(is_ident_continue) {
                self.at += 1;
            }
        }
        let text = self.text(start, self.at.min(self.chars.len()));
        Ok(Literal { text, span })
    }
}
