//! The C lexer: source text to simple tokens.
//!
//! A token is a slice of the source, as in `epitome-rustc` and Epitome's other
//! lexers: `Token<'a>(&'a str)` is `Copy`, its kind is worked out from its
//! characters when asked, and its position from where the slice sits in the
//! source text (`SourceText::line`). Whether it touches the previous token is
//! known from the two slices' addresses (`touches`).
//!
//! C differs from Rust in two ways. Punctuators are the longest match (`>>=`,
//! `->`, `##`), since the preprocessor needs them whole. And line ends are
//! tokens (`Newline`), because a directive ends at the end of its line.
//! Comments are skipped. Line splices (backslash-newline) and, in ISO C
//! before C23, trigraphs are removed first, so `SourceText` holds the text
//! after those phases and tokens are slices of it.
//!
//! The preprocessor builds its own richer token (`pp::PpToken`) from these.

/// What a token is, found from its characters. `Placemarker` and `Pragma` are
/// made by the preprocessor, never by the lexer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Ident,
    /// A preprocessing number: `1`, `0x1p-3`, `1.5e+10f`, `1'000`.
    Number,
    /// `'a'`, `L'a'`, `u8'a'`.
    Char,
    /// `"s"`, `L"s"`, `u8"s"`.
    Str,
    Punct,
    /// `<stdio.h>`, only where a header name can appear.
    HeaderName,
    /// A character that starts no other token: `\`, `` ` ``, `@`, a lone quote.
    Other,
    Newline,
    /// What an empty macro argument becomes around `##`.
    Placemarker,
    /// A whole `#pragma` line.
    Pragma,
    /// On the preprocessor's stack, after the tokens of a macro's expansion: the
    /// macro (the spelling) may be expanded again. Never in the output.
    EndMacro,
}

/// A token: a slice of the source text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Token<'a>(pub &'a str);

impl<'a> Token<'a> {
    pub fn text(self) -> &'a str {
        self.0
    }

    /// The kind, found by scanning the slice.
    pub fn kind(self) -> Kind {
        classify(self.0)
    }

    pub fn is_ident(self) -> bool {
        self.kind() == Kind::Ident
    }

    pub fn is_number(self) -> bool {
        self.kind() == Kind::Number
    }

    pub fn is_string(self) -> bool {
        self.kind() == Kind::Str
    }

    pub fn is_char(self) -> bool {
        self.kind() == Kind::Char
    }

    pub fn is_punct(self) -> bool {
        self.kind() == Kind::Punct
    }

    pub fn is_newline(self) -> bool {
        self.0 == "\n"
    }

    /// Is this the punctuator `p`?
    pub fn is(self, p: &str) -> bool {
        self.0 == p && self.is_punct()
    }

    /// Does `next` start exactly where this token ends (no space or comment between)?
    pub fn touches(self, next: Token) -> bool {
        self.0.as_ptr() as usize + self.0.len() == next.0.as_ptr() as usize
    }
}

/// The kind of a token's text.
pub fn classify(s: &str) -> Kind {
    if s.is_empty() {
        return Kind::Placemarker;
    }
    if s == "\n" {
        return Kind::Newline;
    }
    let (k, len) = scan_token(s.as_bytes(), 0, true, true);
    if len == s.len() {
        k
    } else if s.starts_with("#pragma") || s.starts_with("#ident") {
        Kind::Pragma
    } else {
        Kind::Other
    }
}

/// The text of a file after translation phases 1 and 2 (trigraphs, line
/// splices), with line numbers recoverable for slices of it.
pub struct SourceText {
    text: String,
    newlines: Vec<u32>,
    splices: Vec<u32>,
}

impl SourceText {
    pub fn new(src: &str, dialect: Dialect) -> SourceText {
        let tri;
        let raw: &[u8] = if dialect.trigraphs {
            tri = replace_trigraphs(src.as_bytes());
            &tri
        } else {
            src.as_bytes()
        };
        let mut b: Vec<u8> = Vec::with_capacity(raw.len() + 1);
        let mut splices: Vec<u32> = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let c = raw[i];
            if c == b'\\' {
                let mut j = i + 1;
                while j < raw.len() && (raw[j] == b' ' || raw[j] == b'\t') {
                    j += 1;
                }
                if j + 1 < raw.len() && raw[j] == b'\r' && raw[j + 1] == b'\n' {
                    j += 1;
                }
                if j < raw.len() && raw[j] == b'\n' {
                    splices.push(b.len() as u32);
                    i = j + 1;
                    continue;
                }
            }
            if c == b'\r' && i + 1 < raw.len() && raw[i + 1] == b'\n' {
                i += 1;
                continue;
            }
            b.push(c);
            i += 1;
        }
        if b.last() != Some(&b'\n') {
            b.push(b'\n');
        }
        let newlines = b.iter().enumerate().filter(|(_, c)| **c == b'\n').map(|(k, _)| k as u32).collect();
        // Non-UTF-8 bytes become U+FFFD; the text is then valid for slicing.
        let text = match String::from_utf8(b) {
            Ok(s) => s,
            Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
        };
        SourceText { text, newlines, splices }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Where `t` starts in the text.
    pub fn offset(&self, t: Token) -> usize {
        t.0.as_ptr() as usize - self.text.as_ptr() as usize
    }

    /// The 1-based physical line `t` starts on (counting spliced lines).
    pub fn line(&self, t: Token) -> u32 {
        let off = self.offset(t) as u32;
        (1 + self.newlines.partition_point(|n| *n < off) + self.splices.partition_point(|s| *s <= off)) as u32
    }
}

/// The parts of the language that change how text is split into tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dialect {
    /// C23: digit separators (`1'000`) and `::` as a token.
    pub c23: bool,
    /// ISO C before C23 (`-std=c11`): `??=` and the other trigraphs are replaced.
    pub trigraphs: bool,
}

const PUNCTS: &[&str] = &[
    "%:%:", "...", "<<=", ">>=", "->", "++", "--", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "*=", "/=", "%=", "+=", "-=", "&=", "^=", "|=", "##", "<:", ":>", "<%", "%>", "%:",
];
const PUNCT1: &[u8] = b"[](){}.&*+-~!/%<>^|?:;=,#";

/// The length of a universal character name (`\\uXXXX` or `\\UXXXXXXXX`) at the start of `b`, or 0.
fn ucn_len(b: &[u8]) -> usize {
    let n = match b.get(1) {
        Some(b'u') => 6,
        Some(b'U') => 10,
        _ => return 0,
    };
    if b.len() >= n && b[0] == b'\\' && b[2..n].iter().all(|c| c.is_ascii_hexdigit()) { n } else { 0 }
}

/// An identifier's spelling with its universal character names replaced by the characters, so that
/// `caf\u00e9` and `café` are one name.
pub fn canonical_ident(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('\\') {
        return text.into();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        let n = ucn_len(rest[at..].as_bytes());
        let hex = &rest[at + 2..at + n.max(2)];
        match u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) {
            Some(c) if n > 0 => out.push(c),
            _ => out.push_str(&rest[at..at + n.max(1)]),
        }
        rest = &rest[at + n.max(1)..];
    }
    out.push_str(rest);
    out.into()
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80
}

fn is_ident_cont(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80
}

/// The length and kind of the token starting at `b[i]`. `header_ok` says a
/// `<...>` is a header name; `c23` makes `::` one token.
pub fn scan_token(b: &[u8], i: usize, header_ok: bool, c23: bool) -> (Kind, usize) {
    let n = b.len();
    let c = b[i];
    if is_ident_start(c) || ucn_len(&b[i..]) > 0 {
        let mut j = i + 1;
        if c == b'\\' {
            j = i + ucn_len(&b[i..]);
        }
        loop {
            if j < n && is_ident_cont(b[j]) {
                j += 1;
            } else if j < n && b[j] == b'\\' && ucn_len(&b[j..]) > 0 {
                j += ucn_len(&b[j..]);
            } else {
                break;
            }
        }
        if j < n && (b[j] == b'"' || b[j] == b'\'') && matches!(&b[i..j], b"u8" | b"u" | b"U" | b"L") {
            return scan_quoted(b, j, i);
        }
        return (Kind::Ident, j);
    }
    if c.is_ascii_digit() || (c == b'.' && i + 1 < n && b[i + 1].is_ascii_digit()) {
        let mut j = i + 1;
        while j < n {
            let d = b[j];
            if matches!(d, b'e' | b'E' | b'p' | b'P') && j + 1 < n && matches!(b[j + 1], b'+' | b'-') {
                j += 2;
            } else if is_ident_cont(d) || d == b'.' {
                j += 1;
            } else if d == b'\'' && c23 && j + 1 < n && (b[j + 1].is_ascii_alphanumeric() || b[j + 1] == b'_') {
                j += 2;
            } else {
                break;
            }
        }
        return (Kind::Number, j);
    }
    if c == b'"' || c == b'\'' {
        return scan_quoted(b, i, i);
    }
    if c == b'<' && header_ok {
        let mut j = i + 1;
        while j < n && b[j] != b'\n' && b[j] != b'>' {
            j += 1;
        }
        if j < n && b[j] == b'>' {
            return (Kind::HeaderName, j + 1);
        }
    }
    if c23 && c == b':' && i + 1 < n && b[i + 1] == b':' {
        return (Kind::Punct, i + 2);
    }
    for p in PUNCTS {
        if b[i..].starts_with(p.as_bytes()) {
            return (Kind::Punct, i + p.len());
        }
    }
    if PUNCT1.contains(&c) {
        return (Kind::Punct, i + 1);
    }
    (Kind::Other, i + 1)
}

/// A string or character literal whose quote is at `b[q]` and whose prefix
/// starts at `start`. An unterminated one is just its opening quote.
fn scan_quoted(b: &[u8], q: usize, start: usize) -> (Kind, usize) {
    let n = b.len();
    let quote = b[q];
    let mut j = q + 1;
    while j < n && b[j] != b'\n' {
        if b[j] == b'\\' && j + 1 < n && b[j + 1] != b'\n' {
            j += 2;
        } else if b[j] == quote {
            return (if quote == b'"' { Kind::Str } else { Kind::Char }, j + 1);
        } else {
            j += 1;
        }
    }
    if start < q { (Kind::Ident, q) } else { (Kind::Other, q + 1) }
}

/// Translation phase 1: `??=` is `#`, and so on.
fn replace_trigraphs(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'?' && i + 2 < b.len() && b[i + 1] == b'?' {
            let r = match b[i + 2] {
                b'=' => Some(b'#'),
                b'(' => Some(b'['),
                b'/' => Some(b'\\'),
                b')' => Some(b']'),
                b'\'' => Some(b'^'),
                b'<' => Some(b'{'),
                b'!' => Some(b'|'),
                b'>' => Some(b'}'),
                b'-' => Some(b'~'),
                _ => None,
            };
            if let Some(c) = r {
                out.push(c);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// Lex the text: every line, including the last, ends in a `Newline` token.
pub fn lex_tokens(src: &SourceText, dialect: Dialect) -> Vec<Token<'_>> {
    let b = src.text.as_bytes();
    let n = b.len();
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = b[i];
        match c {
            b'\n' => {
                out.push(Token(&src.text[i..i + 1]));
                i += 1;
            }
            b' ' | b'\t' | 0x0b | 0x0c | b'\r' => i += 1,
            b'/' if i + 1 < n && b[i + 1] == b'/' => {
                while i < n && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < n && b[i + 1] == b'*' => {
                i += 2;
                while i + 1 < n && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(n);
            }
            _ => {
                let k = out.len();
                let at_bol_hash = |t: Token| t.is_hash() && (k < 3 || out[k - 3].is_newline());
                let header_ok = k >= 2
                    && ((matches!(out[k - 1].0, "include" | "include_next" | "import" | "embed") && at_bol_hash(out[k - 2]))
                        || (out[k - 1].is("(") && matches!(out[k - 2].0, "__has_include" | "__has_include_next" | "__has_embed")));
                let (_, end) = scan_token(b, i, header_ok, dialect.c23);
                out.push(Token(&src.text[i..end]));
                i = end;
            }
        }
    }
    out
}

impl Token<'_> {
    /// `#`, or its digraph `%:`.
    pub fn is_hash(self) -> bool {
        matches!(self.0, "#" | "%:")
    }
}
