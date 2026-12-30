//! The preprocessor's token: a lexer token plus what macro expansion needs.
//!
//! The lexer's `Token` is a slice of the source. Macro expansion makes text
//! that is in no source (a pasted `a##b`, a stringized argument, a `__LINE__`),
//! and needs a hide set, whether a space came before, and the line `__LINE__`
//! should say. So the preprocessor works on `PpToken`, which owns its text.

use crate::lexer::{Dialect, Kind, SourceText, Token, classify, lex_tokens};
use crate::source::{FileId, Loc};
use std::collections::BTreeSet;
use std::sync::Arc;

/// The macros a token must not expand again (Prosser's hide set).
pub type HideSet = Option<Arc<BTreeSet<Arc<str>>>>;

#[derive(Clone, Debug)]
pub struct PpToken {
    pub kind: Kind,
    pub text: Arc<str>,
    /// Space or a comment came before it.
    pub space: bool,
    /// It is the first token on its line.
    pub bol: bool,
    pub hide: HideSet,
    pub loc: Loc,
}

impl PpToken {
    pub fn new(kind: Kind, text: &str, loc: Loc) -> PpToken {
        PpToken { kind, text: text.into(), space: false, bol: false, hide: None, loc }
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

/// Lex a file into preprocessing tokens. Every line ends in a `Newline`.
pub fn lex(src: &str, file: FileId, dialect: Dialect) -> Vec<PpToken> {
    let text = SourceText::new(src, dialect);
    let toks: Vec<Token> = lex_tokens(&text, dialect);
    let mut out = Vec::with_capacity(toks.len());
    let mut prev_end: Option<usize> = None;
    let mut bol = true;
    for t in toks {
        let off = text.offset(t);
        let kind = classify(t.0);
        out.push(PpToken {
            kind,
            text: t.0.into(),
            space: prev_end.map_or(false, |e| e != off),
            bol,
            hide: None,
            loc: Loc { file, line: text.line(t) },
        });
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
