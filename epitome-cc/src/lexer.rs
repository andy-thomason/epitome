//! The C lexer: source text to preprocessing tokens.
//!
//! Line splices (backslash-newline) are removed first, then the text is
//! split into tokens. Comments are whitespace. A `Newline` token ends each
//! logical line, which is how the preprocessor finds the end of a
//! directive. A token knows whether whitespace came before it (`space`) and
//! whether it is the first on its line (`bol`).

use crate::source::{FileId, Loc};
use std::collections::BTreeSet;
use std::sync::Arc;

/// The macros a token must not expand again (Prosser's hide set).
pub type HideSet = Option<Arc<BTreeSet<Arc<str>>>>;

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
    /// A whole `#pragma` line, from the lexer's point of view one token.
    Pragma,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    pub text: Arc<str>,
    pub space: bool,
    pub bol: bool,
    pub hide: HideSet,
    pub loc: Loc,
}

impl Token {
    pub fn new(kind: Kind, text: &str, loc: Loc) -> Token {
        Token { kind, text: text.into(), space: false, bol: false, hide: None, loc }
    }

    pub fn is(&self, p: &str) -> bool {
        self.kind == Kind::Punct && &*self.text == p
    }

    /// `#`, or its digraph `%:`.
    pub fn is_hash(&self) -> bool {
        self.kind == Kind::Punct && (&*self.text == "#" || &*self.text == "%:")
    }

    /// `##`, or its digraph `%:%:`.
    pub fn is_hashhash(&self) -> bool {
        self.kind == Kind::Punct && (&*self.text == "##" || &*self.text == "%:%:")
    }

    pub fn is_ident(&self, s: &str) -> bool {
        self.kind == Kind::Ident && &*self.text == s
    }
}

const PUNCTS: &[&str] = &[
    "%:%:", "...", "<<=", ">>=", "->", "++", "--", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "*=", "/=", "%=", "+=", "-=", "&=", "^=", "|=", "##", "<:", ":>", "<%", "%>", "%:",
];
const PUNCT1: &[u8] = b"[](){}.&*+-~!/%<>^|?:;=,#";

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
    if is_ident_start(c) {
        let mut j = i + 1;
        while j < n && is_ident_cont(b[j]) {
            j += 1;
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

/// The parts of the language that change how text is split into tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dialect {
    /// C23: digit separators (`1'000`) and `::` as a token.
    pub c23: bool,
    /// ISO C before C23 (`-std=c11`): `??=` and the other trigraphs are replaced.
    pub trigraphs: bool,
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

/// Lex a whole file. Every line, including the last, ends in a `Newline`.
pub fn lex(src: &str, file: FileId, dialect: Dialect) -> Vec<Token> {
    let c23 = dialect.c23;
    let tri;
    let raw: &[u8] = if dialect.trigraphs {
        tri = replace_trigraphs(src.as_bytes());
        &tri
    } else {
        src.as_bytes()
    };
    // Phase 2: splice lines.
    let mut b: Vec<u8> = Vec::with_capacity(raw.len() + 1);
    let mut splices: Vec<usize> = Vec::new();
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
                splices.push(b.len());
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
    let newlines: Vec<usize> = b.iter().enumerate().filter(|(_, c)| **c == b'\n').map(|(k, _)| k).collect();
    let (mut ni, mut si) = (0usize, 0usize);
    let mut line_at = |off: usize| -> u32 {
        while ni < newlines.len() && newlines[ni] < off {
            ni += 1;
        }
        while si < splices.len() && splices[si] <= off {
            si += 1;
        }
        (1 + ni + si) as u32
    };

    let n = b.len();
    let mut out: Vec<Token> = Vec::new();
    let mut space = false;
    let mut bol = true;
    let mut i = 0;
    while i < n {
        let c = b[i];
        match c {
            b'\n' => {
                let mut t = Token::new(Kind::Newline, "\n", Loc { file, line: line_at(i) });
                t.bol = bol;
                out.push(t);
                bol = true;
                space = false;
                i += 1;
            }
            b' ' | b'\t' | 0x0b | 0x0c | b'\r' => {
                space = true;
                i += 1;
            }
            b'/' if i + 1 < n && b[i + 1] == b'/' => {
                while i < n && b[i] != b'\n' {
                    i += 1;
                }
                space = true;
            }
            b'/' if i + 1 < n && b[i + 1] == b'*' => {
                i += 2;
                while i + 1 < n && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(n);
                space = true;
            }
            _ => {
                let k = out.len();
                let header_ok = k >= 2
                    && ((out[k - 1].kind == Kind::Ident
                        && matches!(&*out[k - 1].text, "include" | "include_next" | "import" | "embed")
                        && out[k - 2].is_hash()
                        && out[k - 2].bol)
                        || (out[k - 1].is("(") && matches!(&*out[k - 2].text, "__has_include" | "__has_include_next" | "__has_embed") && out[k - 2].kind == Kind::Ident));
                let (kind, end) = scan_token(&b, i, header_ok, c23);
                let text = String::from_utf8_lossy(&b[i..end]);
                let mut t = Token::new(kind, &text, Loc { file, line: line_at(i) });
                t.space = space;
                t.bol = bol;
                out.push(t);
                bol = false;
                space = false;
                i = end;
            }
        }
    }
    out
}

/// Lex a short piece of text (a `-D` value, a pasted token, a `_Pragma`
/// string) as a single line, without the final `Newline`.
pub fn lex_line(src: &str, file: FileId, dialect: Dialect) -> Vec<Token> {
    let mut v = lex(src, file, dialect);
    while v.last().map(|t| t.kind == Kind::Newline).unwrap_or(false) {
        v.pop();
    }
    v.retain(|t| t.kind != Kind::Newline);
    v
}
