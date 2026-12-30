//! The preprocessor's token: a lexer token plus what macro expansion needs.
//!
//! The lexer's `Token` is a slice of the source. Macro expansion makes text
//! that is in no source (a pasted `a##b`, a stringized argument, a `__LINE__`),
//! and needs to know whether it was painted (see `noexpand`), whether a space came before, and the line `__LINE__`
//! should say. So the preprocessor works on `PpToken`: 12 bytes, `Copy`, made
//! of integers (an interned spelling, a place) and three flags, with no allocation
//! when it is copied, put through a macro or compared.

use super::sym::Sym;
use crate::lexer::{Dialect, Kind, SourceText, classify, lex_tokens};
use crate::source::{FileId, Loc};

const SPACE: u8 = 1;
const BOL: u8 = 2;
const NOEXPAND: u8 = 4;

#[derive(Clone, Copy, Debug)]
pub struct PpToken {
    sym: Sym,
    line: u32,
    file: u16,
    kind: Kind,
    flags: u8,
}

const _: () = assert!(std::mem::size_of::<PpToken>() == 12);

impl PpToken {
    pub fn new(kind: Kind, text: &str, loc: Loc) -> PpToken {
        // An identifier written with a universal character name is the same as one written with the character.
        if kind == Kind::Ident && text.contains('\\') {
            return PpToken::from_sym(kind, Sym::new(&crate::lexer::canonical_ident(text)), loc);
        }
        PpToken::from_sym(kind, Sym::new(text), loc)
    }

    pub fn from_sym(kind: Kind, sym: Sym, loc: Loc) -> PpToken {
        debug_assert!(loc.file <= u16::MAX as FileId, "file number does not fit in a token");
        PpToken { sym, line: loc.line, file: loc.file as u16, kind, flags: 0 }
    }

    pub fn text(&self) -> &'static str {
        self.sym.as_str()
    }

    pub fn sym(&self) -> Sym {
        self.sym
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Painted: this identifier was met while its macro was being expanded, so
    /// it is never expanded, wherever it ends up.
    pub fn noexpand(&self) -> bool {
        self.flags & NOEXPAND != 0
    }

    pub fn set_noexpand(&mut self) {
        self.flags |= NOEXPAND;
    }

    /// Space or a comment came before it.
    pub fn space(&self) -> bool {
        self.flags & SPACE != 0
    }

    pub fn set_space(&mut self, b: bool) {
        self.flags = (self.flags & !SPACE) | if b { SPACE } else { 0 };
    }

    /// It is the first token on its line.
    pub fn bol(&self) -> bool {
        self.flags & BOL != 0
    }

    pub fn set_bol(&mut self, b: bool) {
        self.flags = (self.flags & !BOL) | if b { BOL } else { 0 };
    }

    pub fn loc(&self) -> Loc {
        Loc { file: self.file as FileId, line: self.line }
    }

    pub fn set_loc(&mut self, l: Loc) {
        self.line = l.line;
        self.file = l.file as u16;
    }

    pub fn is(&self, p: &str) -> bool {
        self.kind == Kind::Punct && self.text() == p
    }

    /// `#`, or its digraph `%:`.
    pub fn is_hash(&self) -> bool {
        self.kind == Kind::Punct && matches!(self.text(), "#" | "%:")
    }

    /// `##`, or its digraph `%:%:`.
    pub fn is_hashhash(&self) -> bool {
        self.kind == Kind::Punct && matches!(self.text(), "##" | "%:%:")
    }

    pub fn is_ident(&self, s: &str) -> bool {
        self.kind == Kind::Ident && self.text() == s
    }
}

/// Lex a file into preprocessing tokens. Every line ends in a `Newline`.
/// The file number must fit in 16 bits; `Preprocessor::new_file` sees to that.
pub fn lex(src: &str, file: FileId, dialect: Dialect) -> Vec<PpToken> {
    let text = SourceText::new(src, dialect);
    let toks = lex_tokens(&text, dialect);
    let mut out = Vec::with_capacity(toks.len());
    let mut prev_end: Option<usize> = None;
    let mut bol = true;
    for t in toks {
        let off = text.offset(t);
        let kind = classify(t.0);
        let mut p = PpToken::new(kind, t.0, Loc { file, line: text.line(t) });
        p.set_space(prev_end.map_or(false, |e| e != off));
        p.set_bol(bol);
        out.push(p);
        bol = kind == Kind::Newline;
        prev_end = Some(off + t.0.len());
    }
    out
}

/// Lex a short piece of text (a `-D` value, a `_Pragma` string) as one line,
/// without the `Newline`.
pub fn lex_line(src: &str, file: FileId, dialect: Dialect) -> Vec<PpToken> {
    let mut v = lex(src, file, dialect);
    v.retain(|t| t.kind != Kind::Newline);
    v
}
