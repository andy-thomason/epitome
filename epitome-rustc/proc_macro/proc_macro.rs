//! Epitome's own `proc_macro` crate.
//!
//! rustc's `proc_macro` is a client of rustc's bridge: a `TokenStream` is a
//! handle into the compiler, reached through RPC. Epitome compiles the
//! macro and runs it itself, so none of that is needed. Here a
//! `TokenStream` is a plain `Vec<TokenTree>`, a `Span` is a number the
//! compiler gave the token, and a stream enters and leaves a macro as
//! a flat buffer (`__wire`), with each token's `Span` the number the
//! compiler gave it; `docs/proc-macros.md` follows one through.
//!
//! The public API is the one macros are written against: `TokenStream`,
//! `TokenTree`, `Group`, `Ident`, `Punct`, `Literal`, `Span`, `Delimiter`,
//! `Spacing` and `LexError`.

use std::fmt;
use std::iter::FromIterator;
use std::str::FromStr;

/// Where a token came from, and how its names resolve (its hygiene).
///
/// The low 30 bits are a place: 0 for tokens made here, else the number the
/// compiler gave a token it handed over (its place in the macro's input,
/// from 1), which it maps back to the user's source. The top two are the
/// hygiene: 0 resolves like code written at the call site, 1 (`mixed_site`)
/// like a `macro_rules!` body (a local the macro names is its own, whatever
/// the user has called theirs; items are the user's), 2 (`def_site`, which
/// rustc keeps unstable) as `mixed_site` for locals.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct Span(u32);

const PLACE: u32 = (1 << 30) - 1;
const HYGIENE: u32 = !PLACE;

impl Span {
    pub fn call_site() -> Span {
        Span(0)
    }
    pub fn mixed_site() -> Span {
        Span(1 << 30)
    }
    pub fn def_site() -> Span {
        Span(2 << 30)
    }
    /// A span with `other`'s hygiene and `self`'s place.
    pub fn resolved_at(&self, other: Span) -> Span {
        Span((other.0 & HYGIENE) | (self.0 & PLACE))
    }
    /// A span with `self`'s hygiene and `other`'s place.
    pub fn located_at(&self, other: Span) -> Span {
        Span((self.0 & HYGIENE) | (other.0 & PLACE))
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0 & PLACE)
    }
}

/// `quote!(..)` is an expression for a `TokenStream` of its tokens, where `$x`
/// is the tokens of `x` (a `ToTokens`) and `$$` a `$`. The compiler does it
/// (`expand::builtin`). Repetitions are not done yet.
#[rustc_builtin_macro]
pub macro quote($($t:tt)*) {
    /* compiler built-in */
}

/// What `quote!` can put in a stream.
pub trait ToTokens {
    fn to_tokens(&self, tokens: &mut TokenStream);
    fn into_token_stream(self) -> TokenStream
    where
        Self: Sized,
    {
        let mut ts = TokenStream::new();
        self.to_tokens(&mut ts);
        ts
    }
}

impl ToTokens for TokenTree {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend([self.clone()]);
    }
}
impl ToTokens for TokenStream {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.clone());
    }
}
impl ToTokens for Group {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend([TokenTree::Group(self.clone())]);
    }
}
impl ToTokens for Ident {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend([TokenTree::Ident(self.clone())]);
    }
}
impl ToTokens for Punct {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend([TokenTree::Punct(self.clone())]);
    }
}
impl ToTokens for Literal {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend([TokenTree::Literal(self.clone())]);
    }
}
impl<T: ToTokens + ?Sized> ToTokens for &T {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        (**self).to_tokens(tokens);
    }
}
impl<T: ToTokens> ToTokens for Option<T> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        if let Some(t) = self {
            t.to_tokens(tokens);
        }
    }
}
impl ToTokens for str {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        Literal::string(self).to_tokens(tokens);
    }
}
impl ToTokens for String {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        Literal::string(self).to_tokens(tokens);
    }
}
impl ToTokens for char {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        Literal::character(*self).to_tokens(tokens);
    }
}
impl ToTokens for bool {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        Ident::new(if *self { "true" } else { "false" }, Span::call_site()).to_tokens(tokens);
    }
}
macro_rules! int_to_tokens {
    ($($t:ident $f:ident),*) => {$(
        impl ToTokens for $t {
            fn to_tokens(&self, tokens: &mut TokenStream) {
                Literal::$f(*self).to_tokens(tokens);
            }
        }
    )*};
}
int_to_tokens!(u8 u8_suffixed, u16 u16_suffixed, u32 u32_suffixed, u64 u64_suffixed, usize usize_suffixed,
    i8 i8_suffixed, i16 i16_suffixed, i32 i32_suffixed, i64 i64_suffixed, isize isize_suffixed);

/// A literal as it is written, for `quote!`.
#[doc(hidden)]
pub fn __quote_literal(text: &str) -> TokenTree {
    match Literal::from_str(text) {
        Ok(l) => TokenTree::Literal(l),
        Err(_) => panic!("`{}` is not a literal", text),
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

impl TokenTree {
    /// What a macro sees of a token it takes from a stream: not whether the
    /// next one followed it with no space (but a punctuation character's
    /// `Spacing`), so a stream put back together prints with the usual spaces.
    fn unglued(mut self) -> TokenTree {
        match &mut self {
            TokenTree::Group(g) => {
                g.glued = false;
                g.open_glued = false;
            }
            TokenTree::Ident(i) => i.glued = false,
            TokenTree::Punct(p) => p.glued = false,
            TokenTree::Literal(l) => l.glued = false,
        }
        self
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
pub struct LexError {
    message: String,
}

impl fmt::Debug for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LexError").field(&self.message).finish()
    }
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
        let mut lexer = Lexer { chars: src.chars().collect(), at: 0 };
        let trees = lexer.trees(None)?;
        Ok(TokenStream { trees })
    }
}

impl fmt::Display for TokenStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&pretty::print(self))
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
        self.trees.next().map(TokenTree::unglued)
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
    open: Span,
    close: Span,
    /// Whether the next token followed it with no space in the source.
    glued: bool,
    /// Whether its first token followed the open bracket with no space.
    open_glued: bool,
}

impl Group {
    pub fn new(delimiter: Delimiter, stream: TokenStream) -> Group {
        Group { delimiter, stream, open: Span::call_site(), close: Span::call_site(), glued: false, open_glued: false }
    }
    pub fn delimiter(&self) -> Delimiter {
        self.delimiter
    }
    pub fn stream(&self) -> TokenStream {
        self.stream.clone()
    }
    /// The group's span: its open bracket's (the compiler keeps one place
    /// for the whole group).
    pub fn span(&self) -> Span {
        self.open
    }
    pub fn span_open(&self) -> Span {
        self.open
    }
    pub fn span_close(&self) -> Span {
        self.close
    }
    pub fn set_span(&mut self, span: Span) {
        self.open = span;
        self.close = span;
    }
}

impl fmt::Display for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&pretty::print(&TokenStream { trees: vec![TokenTree::Group(self.clone())] }))
    }
}

impl fmt::Debug for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Group")
            .field("delimiter", &self.delimiter)
            .field("stream", &self.stream)
            .field("span", &self.open)
            .finish()
    }
}

/// An identifier or keyword.
#[derive(Clone)]
pub struct Ident {
    name: String,
    raw: bool,
    span: Span,
    glued: bool,
}

/// Panics, as rustc's `Ident::new` does, if `string` is not an identifier.
fn check_ident(string: &str) {
    let mut chars = string.chars();
    let ok = match chars.next() {
        Some(c) => (c == '_' || c.is_alphabetic()) && chars.all(|c| c == '_' || c.is_alphanumeric()),
        None => false,
    };
    if !ok {
        panic!("`{:?}` is not a valid identifier", string);
    }
}

impl Ident {
    pub fn new(string: &str, span: Span) -> Ident {
        check_ident(string);
        Ident { name: string.to_string(), raw: false, span, glued: false }
    }
    pub fn new_raw(string: &str, span: Span) -> Ident {
        check_ident(string);
        Ident { name: string.to_string(), raw: true, span, glued: false }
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
    glued: bool,
}

impl Punct {
    pub fn new(ch: char, spacing: Spacing) -> Punct {
        if !"=<>!~+-*/%^&|@.,;:#$?'".contains(ch) {
            panic!("unsupported character `{:?}`", ch);
        }
        Punct { ch, spacing, span: Span::call_site(), glued: false }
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
    glued: bool,
}

macro_rules! suffixed_int {
    ($($name:ident $ty:ident),*) => {$(
        pub fn $name(n: $ty) -> Literal {
            Literal { text: format!("{}{}", n, stringify!($ty)), span: Span::call_site(), glued: false }
        }
    )*};
}

macro_rules! unsuffixed_int {
    ($($name:ident $ty:ident),*) => {$(
        pub fn $name(n: $ty) -> Literal {
            Literal { text: format!("{}", n), span: Span::call_site(), glued: false }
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
        Literal { text: format!("{}f32", n), span: Span::call_site(), glued: false }
    }
    pub fn f64_suffixed(n: f64) -> Literal {
        Literal { text: format!("{}f64", n), span: Span::call_site(), glued: false }
    }
    pub fn f32_unsuffixed(n: f32) -> Literal {
        Literal { text: format!("{:?}", n), span: Span::call_site(), glued: false }
    }
    pub fn f64_unsuffixed(n: f64) -> Literal {
        Literal { text: format!("{:?}", n), span: Span::call_site(), glued: false }
    }
    pub fn string(s: &str) -> Literal {
        Literal { text: format!("{:?}", s), span: Span::call_site(), glued: false }
    }
    pub fn character(c: char) -> Literal {
        Literal { text: format!("{:?}", c), span: Span::call_site(), glued: false }
    }
    pub fn byte_string(bytes: &[u8]) -> Literal {
        let mut text = String::from("b\"");
        for &b in bytes {
            match b {
                b'\t' => text.push_str("\\t"),
                b'\r' => text.push_str("\\r"),
                b'\n' => text.push_str("\\n"),
                b'\\' => text.push_str("\\\\"),
                b'\'' => text.push_str("\\'"),
                b'"' => text.push_str("\\\""),
                0x20..=0x7e => text.push(b as char),
                _ => text.push_str(&format!("\\x{:02x}", b)),
            }
        }
        text.push('"');
        Literal { text, span: Span::call_site(), glued: false }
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
        let err = |m: &str| Err(LexError { message: m.to_string() });
        // A literal, with a `-` before a number.
        let (neg, rest) = match src.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, src),
        };
        let mut lexer = Lexer { chars: rest.chars().collect(), at: 0 };
        let mut trees = match lexer.trees(None) {
            Ok(t) => t,
            Err(_) => return err("failed to parse to literal"),
        };
        if !matches!(trees.first(), Some(TokenTree::Literal(_))) {
            return err("not a literal");
        }
        if trees.len() > 1 || (neg && rest.starts_with(char::is_whitespace)) {
            return err("comment or whitespace around literal");
        }
        match trees.pop() {
            Some(TokenTree::Literal(mut l)) if !(neg && !l.text.starts_with(|c: char| c.is_ascii_digit())) => {
                if neg {
                    l.text.insert(0, '-');
                }
                l.glued = false;
                Ok(l)
            }
            _ => err("not a literal"),
        }
    }
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// What kind of literal, as `Debug` shows it.
enum LitKind {
    Byte,
    Char,
    Integer,
    Float,
    Str,
    StrRaw(u8),
    ByteStr,
    ByteStrRaw(u8),
    CStr,
    CStrRaw(u8),
}

impl fmt::Debug for LitKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LitKind::Byte => f.write_str("Byte"),
            LitKind::Char => f.write_str("Char"),
            LitKind::Integer => f.write_str("Integer"),
            LitKind::Float => f.write_str("Float"),
            LitKind::Str => f.write_str("Str"),
            LitKind::StrRaw(n) => write!(f, "StrRaw({})", n),
            LitKind::ByteStr => f.write_str("ByteStr"),
            LitKind::ByteStrRaw(n) => write!(f, "ByteStrRaw({})", n),
            LitKind::CStr => f.write_str("CStr"),
            LitKind::CStrRaw(n) => write!(f, "CStrRaw({})", n),
        }
    }
}

/// A literal's text as its kind, the symbol (the digits, or what is
/// between the quotes, as written) and the suffix.
fn split_literal(t: &str) -> (LitKind, &str, Option<&str>) {
    // A negative number: the `-` is part of the symbol.
    if let Some(rest) = t.strip_prefix('-') {
        let (kind, symbol, suffix) = split_literal(rest);
        return (kind, &t[..symbol.len() + 1], suffix);
    }
    let b = t.as_bytes();
    let (prefix_len, raw) = match b {
        [b'b' | b'c', b'r', ..] => (2, true),
        [b'r', ..] => (1, true),
        [b'b' | b'c', b'"' | b'\'', ..] => (1, false),
        _ => (0, false),
    };
    if matches!(b.get(prefix_len), Some(b'"' | b'\'' | b'#')) || raw {
        let hashes = t[prefix_len..].bytes().take_while(|&c| c == b'#').count();
        let open = prefix_len + hashes;
        let quote = b[open];
        let close = if quote == b'"' {
            if raw {
                let mut pat = String::from("\"");
                for _ in 0..hashes {
                    pat.push('#');
                }
                t[open + 1..].find(pat.as_str()).map_or(t.len(), |k| open + 1 + k)
            } else {
                t.rfind('"').unwrap_or(t.len())
            }
        } else {
            t.rfind('\'').unwrap_or(t.len())
        };
        let content = &t[open + 1..close];
        let after = (close + 1 + if raw { hashes } else { 0 }).min(t.len());
        let suffix = if after < t.len() { Some(&t[after..]) } else { None };
        let n = hashes as u8;
        let kind = match (&t[..prefix_len], quote, raw) {
            ("", b'\'', _) => LitKind::Char,
            ("b", b'\'', _) => LitKind::Byte,
            ("", _, false) => LitKind::Str,
            ("r", _, true) => LitKind::StrRaw(n),
            ("b", _, false) => LitKind::ByteStr,
            ("br", _, true) => LitKind::ByteStrRaw(n),
            ("c", _, false) => LitKind::CStr,
            _ => LitKind::CStrRaw(n),
        };
        return (kind, content, suffix);
    }
    // A number: the digits, then any suffix.
    let radix_prefix = t.len() > 1 && b[0] == b'0' && matches!(b[1], b'x' | b'o' | b'b');
    let end = if radix_prefix {
        let suffixes = ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];
        let mut end = t.len();
        for s in suffixes {
            if t.ends_with(s) {
                end = t.len() - s.len();
                break;
            }
        }
        end
    } else {
        let mut i = 0;
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
            i += 1;
        }
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                i += 1;
            }
        }
        if i < b.len() && matches!(b[i], b'e' | b'E') {
            let mut j = i + 1;
            if j < b.len() && matches!(b[j], b'+' | b'-') {
                j += 1;
            }
            if j < b.len() && b[j].is_ascii_digit() {
                i = j;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                    i += 1;
                }
            }
        }
        i
    };
    let digits = &t[..end];
    let suffix = if end < t.len() { Some(&t[end..]) } else { None };
    let float_suffix = matches!(suffix, Some("f32" | "f64" | "f16" | "f128"));
    let float = !radix_prefix && (digits.contains('.') || digits.contains(['e', 'E'])) || float_suffix;
    (if float { LitKind::Float } else { LitKind::Integer }, digits, suffix)
}

/// A suffix, which `Debug` shows on one line even when pretty-printing.
struct Suffix<'a>(Option<&'a str>);

impl fmt::Debug for Suffix<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            None => f.write_str("None"),
            Some(s) => write!(f, "Some({:?})", s),
        }
    }
}

impl fmt::Debug for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, symbol, suffix) = split_literal(&self.text);
        let suffix = Suffix(suffix);
        f.debug_struct("Literal")
            .field("kind", &kind)
            .field("symbol", &symbol)
            .field("suffix", &suffix)
            .field("span", &self.span)
            .finish()
    }
}

/// Source text to trees, every token at the call site.
struct Lexer {
    chars: Vec<char>,
    at: usize,
}

fn set_glued(t: &mut TokenTree, glued: bool) {
    match t {
        TokenTree::Group(g) => g.glued = glued,
        TokenTree::Ident(i) => i.glued = glued,
        TokenTree::Punct(p) => p.glued = glued,
        TokenTree::Literal(l) => l.glued = glued,
    }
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

    /// Whether the next character follows with no space or comment between.
    fn next_glued(&self) -> bool {
        match self.peek(0) {
            None => false,
            Some(c) => !c.is_whitespace() && !(c == '/' && matches!(self.peek(1), Some('/' | '*'))),
        }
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
                            (None, _) => return self.error("failed to parse to tokenstream"),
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
            // The token before this has no space after it if the text goes
            // straight on.
            let glued = self.next_glued();
            if let Some(last) = out.last_mut() {
                set_glued(last, glued);
            }
            self.skip_space_and_comments()?;
            let Some(c) = self.peek(0) else {
                return match close {
                    None => Ok(out),
                    Some(_) => self.error("this file contains an unclosed delimiter"),
                };
            };
            let span = Span::call_site();
            if Some(c) == close {
                self.at += 1;
                return Ok(out);
            }
            if matches!(c, ')' | ']' | '}') {
                return self.error(&format!("unexpected closing delimiter: `{}`", c));
            }
            if let Some((delimiter, end)) = match c {
                '(' => Some((Delimiter::Parenthesis, ')')),
                '[' => Some((Delimiter::Bracket, ']')),
                '{' => Some((Delimiter::Brace, '}')),
                _ => None,
            } {
                self.at += 1;
                let open_glued = self.next_glued();
                let inner = self.trees(Some(end))?;
                let mut g = Group::new(delimiter, TokenStream { trees: inner });
                g.set_span(span);
                g.open_glued = open_glued;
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
            if c == 'r' && self.peek(1) == Some('#') && !self.peek(2).is_some_and(is_ident_start) {
                return self.error("failed to parse to tokenstream");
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
        // (`r#` not followed by a name is checked by the caller.)
        let raw = self.peek(0) == Some('r') && self.peek(1) == Some('#') && self.peek(2).is_some_and(is_ident_start);
        if raw {
            self.at += 2;
        }
        let start = self.at;
        while self.peek(0).is_some_and(is_ident_continue) {
            self.at += 1;
        }
        let name = self.text(start, self.at);
        Ident { name, raw, span, glued: false }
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
                    None => return self.error("failed to parse to tokenstream"),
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
        Ok(Literal { text, span, glued: false })
    }
}

/// The buffers a stream crosses in: to a macro, the compiler's tokens; from
/// it, its output. The same layout whether the macro runs in a host
/// process (the buffers go through a pipe and a file) or in the compiler's
/// own (they are passed as they are).
///
/// Little-endian `u32` words: the number of records `n`, the number of
/// text bytes `m`; then `n` records of four words `[kind, span, a, b]`;
/// then `m` bytes of text. A record is, by `kind`:
///
/// - 0, an open bracket: `a` is 0 (none), 1 `()`, 2 `{}` or 3 `[]`; `span`
///   is the open bracket's. Bit 8 is set if the first token inside followed it
///   with no space.
/// - 1, the close bracket of the nearest open one; `span` is its own.
///
/// Bit 8 of `kind` (256) is set on a close bracket, identifier, punctuation
/// character or literal that the next token followed with no space in the
/// source.
/// - 2, an identifier; 5, a raw one (`r#x`): `a`, `b` are the offset and
///   length in the text of its name.
/// - 3, a punctuation character: `a` is the character, `b` is 1 if it is
///   joint with the next.
/// - 4, a literal: `a`, `b` are the offset and length of its text as
///   written, suffix and all.
#[doc(hidden)]
pub mod __wire {
    use super::*;

    fn word(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    }

    fn push(out: &mut Vec<u8>, w: u32) {
        out.extend_from_slice(&w.to_le_bytes());
    }

    fn encode_into(ts: &TokenStream, recs: &mut Vec<u32>, text: &mut String) {
        for t in &ts.trees {
            match t {
                TokenTree::Group(g) => {
                    let code = match g.delimiter {
                        Delimiter::None => 0,
                        Delimiter::Parenthesis => 1,
                        Delimiter::Brace => 2,
                        Delimiter::Bracket => 3,
                    };
                    recs.extend_from_slice(&[0 | (g.open_glued as u32) << 8, g.open.0, code, 0]);
                    encode_into(&g.stream, recs, text);
                    recs.extend_from_slice(&[1 | (g.glued as u32) << 8, g.close.0, 0, 0]);
                }
                TokenTree::Ident(i) => {
                    let at = text.len() as u32;
                    text.push_str(&i.name);
                    recs.extend_from_slice(&[(if i.raw { 5 } else { 2 }) | (i.glued as u32) << 8, i.span.0, at, i.name.len() as u32]);
                }
                TokenTree::Punct(p) => {
                    recs.extend_from_slice(&[3 | (p.glued as u32) << 8, p.span.0, p.ch as u32, (p.spacing == Spacing::Joint) as u32]);
                }
                TokenTree::Literal(l) => {
                    let at = text.len() as u32;
                    text.push_str(&l.text);
                    recs.extend_from_slice(&[4 | (l.glued as u32) << 8, l.span.0, at, l.text.len() as u32]);
                }
            }
        }
    }

    /// A stream as a buffer.
    pub fn encode(ts: &TokenStream) -> Vec<u8> {
        let mut recs = Vec::new();
        let mut text = String::new();
        encode_into(ts, &mut recs, &mut text);
        let mut out = Vec::new();
        push(&mut out, (recs.len() / 4) as u32);
        push(&mut out, text.len() as u32);
        for w in recs {
            push(&mut out, w);
        }
        out.extend_from_slice(text.as_bytes());
        out
    }

    /// A buffer as a stream.
    pub fn decode(bytes: &[u8]) -> TokenStream {
        let n = word(bytes, 0) as usize;
        let text_at = 8 + n * 16;
        let mut stack: Vec<(Delimiter, Span, bool, Vec<TokenTree>)> = Vec::new();
        let mut cur: Vec<TokenTree> = Vec::new();
        for r in 0..n {
            let at = 8 + r * 16;
            let (kind, span, a, b) = (word(bytes, at), Span(word(bytes, at + 4)), word(bytes, at + 8), word(bytes, at + 12));
            let glued = kind & 0x100 != 0;
            let kind = kind & 0xff;
            let name = |a: u32, b: u32| {
                let start = text_at + a as usize;
                String::from_utf8_lossy(&bytes[start..start + b as usize]).into_owned()
            };
            match kind {
                0 => {
                    let delimiter = match a {
                        1 => Delimiter::Parenthesis,
                        2 => Delimiter::Brace,
                        3 => Delimiter::Bracket,
                        _ => Delimiter::None,
                    };
                    stack.push((delimiter, span, glued, std::mem::take(&mut cur)));
                }
                1 => {
                    let (delimiter, open, open_glued, mut outer) = stack.pop().unwrap();
                    let stream = TokenStream { trees: std::mem::take(&mut cur) };
                    outer.push(TokenTree::Group(Group { delimiter, stream, open, close: span, glued, open_glued }));
                    cur = outer;
                }
                2 | 5 => cur.push(TokenTree::Ident(Ident { name: name(a, b), raw: kind == 5, span, glued })),
                3 => {
                    let ch = char::from_u32(a).unwrap_or('?');
                    cur.push(TokenTree::Punct(Punct { ch, spacing: if b == 1 { Spacing::Joint } else { Spacing::Alone }, span, glued }));
                }
                _ => cur.push(TokenTree::Literal(Literal { text: name(a, b), span, glued })),
            }
        }
        TokenStream { trees: cur }
    }
}

/// Printing a stream as rustc does: tokens run together where the source
/// had them together, with the spaces of Rust's usual layout (none before a
/// `,` or `;`, none inside `()` or `[]`, spaces inside a non-empty `{}`)
/// where it did not; and lines kept to 78 columns by a pretty-printer
/// (Oppen's), whose blocks are a bracketed group's contents.
mod pretty {
    use super::*;

    /// The characters of `t`. (Not `chars().count()`, whose version for long
    /// strings Epitome cannot lower yet.)
    fn width(t: &str) -> isize {
        let mut n = 0;
        for _ in t.chars() {
            n += 1;
        }
        n
    }

    const MARGIN: isize = 78;
    const INDENT: isize = 4;

    enum Item {
        Text(String),
        /// A box: its indent from the line's, and whether every break in it
        /// breaks when any does.
        Begin(isize, bool),
        End,
        /// A space that may be a newline, at `offset` from the box's indent.
        Break(isize),
    }

    const KEYWORDS: [&str; 51] = [
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "for", "if", "impl", "in",
        "let", "loop", "match", "mod", "move", "mut", "ref", "return", "self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
        "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen", "union",
        "auto",
    ];

    fn is_punct(t: &TokenTree) -> bool {
        matches!(t, TokenTree::Punct(_))
    }

    fn glued(t: &TokenTree) -> bool {
        match t {
            TokenTree::Group(g) => g.glued,
            TokenTree::Ident(i) => i.glued,
            TokenTree::Punct(p) => p.glued || p.spacing == Spacing::Joint,
            TokenTree::Literal(l) => l.glued,
        }
    }

    /// Whether the token at `i` is a `.` on its own, not part of `..`, `...`
    /// or `..=` (rustc's tokens are those, where a macro's are characters).
    fn lone_dot(trees: &[TokenTree], i: usize) -> bool {
        let is_dot = |t: Option<&TokenTree>| matches!(t, Some(TokenTree::Punct(p)) if p.ch == '.');
        let joint = |t: Option<&TokenTree>| matches!(t, Some(TokenTree::Punct(p)) if p.spacing == Spacing::Joint);
        if !is_dot(trees.get(i)) {
            return false;
        }
        let before = i > 0 && is_dot(trees.get(i - 1)) && joint(trees.get(i - 1));
        let after = joint(trees.get(i)) && is_dot(trees.get(i + 1));
        !before && !after
    }

    /// Whether a space goes between the tokens at `i` and `i + 1`.
    fn space_between(trees: &[TokenTree], i: usize) -> bool {
        let (a, b) = (&trees[i], &trees[i + 1]);
        if glued(a) {
            return false;
        }
        let ch = |t: &TokenTree| if let TokenTree::Punct(p) = t { Some(p.ch) } else { None };
        // `x,` `x;` `x.y`
        if !is_punct(a) && (matches!(ch(b), Some(',' | ';')) || lone_dot(trees, i + 1)) {
            return false;
        }
        // `.y` `.0`
        if lone_dot(trees, i) && !is_punct(b) {
            return false;
        }
        // `#[attr]`
        if ch(a) == Some('#') && matches!(b, TokenTree::Group(g) if g.delimiter == Delimiter::Bracket) {
            return false;
        }
        // `$x`
        if ch(a) == Some('$') && !is_punct(b) {
            return false;
        }
        if let TokenTree::Ident(i) = a {
            // `f(x)`, `fn(u8)`, `Self(x)`, `pub(crate)`; not `if (x)`
            if matches!(b, TokenTree::Group(g) if g.delimiter == Delimiter::Parenthesis) {
                let reserved = !i.raw && KEYWORDS.contains(&i.name.as_str());
                return reserved;
            }
            // `foo!`, but `a != b`
            if let TokenTree::Punct(p) = b {
                if p.ch == '!' && p.spacing == Spacing::Alone {
                    return false;
                }
            }
        }
        true
    }

    fn stream(ts: &TokenStream, out: &mut Vec<Item>) {
        out.push(Item::Begin(0, false));
        for (i, t) in ts.trees.iter().enumerate() {
            token(t, out);
            if i + 1 < ts.trees.len() {
                if space_between(&ts.trees, i) {
                    out.push(Item::Break(0));
                }
            }
        }
        out.push(Item::End);
    }

    fn token(t: &TokenTree, out: &mut Vec<Item>) {
        match t {
            TokenTree::Ident(i) => out.push(Item::Text(i.to_string())),
            TokenTree::Punct(p) => out.push(Item::Text(p.ch.to_string())),
            TokenTree::Literal(l) => out.push(Item::Text(l.text.clone())),
            TokenTree::Group(g) => match g.delimiter {
                Delimiter::None => stream(&g.stream, out),
                Delimiter::Parenthesis | Delimiter::Bracket => {
                    let (open, close) = if g.delimiter == Delimiter::Parenthesis { ("(", ")") } else { ("[", "]") };
                    out.push(Item::Text(open.to_string()));
                    stream(&g.stream, out);
                    out.push(Item::Text(close.to_string()));
                }
                Delimiter::Brace => {
                    if g.stream.is_empty() {
                        out.push(Item::Text("{}".to_string()));
                    } else if g.open_glued {
                        out.push(Item::Text("{".to_string()));
                        stream(&g.stream, out);
                        out.push(Item::Text("}".to_string()));
                    } else {
                        out.push(Item::Text("{".to_string()));
                        out.push(Item::Begin(INDENT, true));
                        out.push(Item::Break(0));
                        stream(&g.stream, out);
                        out.push(Item::Break(-INDENT));
                        out.push(Item::End);
                        out.push(Item::Text("}".to_string()));
                    }
                }
            },
        }
    }

    /// The width of what follows each item, as Oppen's algorithm wants it: a
    /// box's contents; a break and what follows up to the next break of its
    /// own box (or the box's end).
    fn sizes(items: &[Item]) -> Vec<isize> {
        let mut size = vec![0isize; items.len()];
        // Each open box: where it began, and the break last seen in it.
        let mut open: Vec<(usize, Option<usize>)> = Vec::new();
        let mut total: Vec<isize> = vec![0; items.len() + 1];
        for (i, it) in items.iter().enumerate() {
            let w = match it {
                Item::Text(t) => width(t),
                Item::Break(_) => 1,
                _ => 0,
            };
            total[i + 1] = total[i] + w;
        }
        for (i, it) in items.iter().enumerate() {
            match it {
                Item::Begin(..) => open.push((i, None)),
                Item::End => {
                    let (begin, last) = open.pop().unwrap();
                    size[begin] = total[i] - total[begin];
                    if let Some(b) = last {
                        size[b] = total[i] - total[b];
                    }
                }
                Item::Break(_) => {
                    if let Some(top) = open.last_mut() {
                        if let Some(b) = top.1 {
                            size[b] = total[i] - total[b];
                        }
                        top.1 = Some(i);
                    }
                }
                Item::Text(_) => {}
            }
        }
        size
    }

    pub fn print(ts: &TokenStream) -> String {
        let mut items = Vec::new();
        stream(ts, &mut items);
        let size = sizes(&items);
        // Each open box: its indent, and 0 if it fits on the line, 1 if
        // its breaks all break, 2 if each breaks as it needs to.
        let mut frames: Vec<(isize, u8)> = Vec::new();
        let mut out = String::new();
        let mut col: isize = 0;
        let mut line_indent: isize = 0;
        for (i, it) in items.iter().enumerate() {
            match it {
                Item::Text(t) => {
                    out.push_str(t);
                    col += width(t);
                }
                Item::Begin(offset, consistent) => {
                    let kind = if size[i] <= MARGIN - col { 0 } else if *consistent { 1 } else { 2 };
                    frames.push((line_indent + offset, kind));
                }
                Item::End => {
                    frames.pop();
                }
                Item::Break(offset) => {
                    let (indent, kind) = frames.last().copied().unwrap_or((0, 0));
                    let newline = match kind {
                        0 => false,
                        1 => true,
                        _ => size[i] > MARGIN - col,
                    };
                    if newline {
                        let to = (indent + offset).max(0);
                        out.push('\n');
                        for _ in 0..to {
                            out.push(' ');
                        }
                        col = to;
                        line_indent = to;
                    } else {
                        out.push(' ');
                        col += 1;
                    }
                }
            }
        }
        out
    }
}
