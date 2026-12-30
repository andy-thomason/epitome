//! Printing a token stream as text, as `-E` does.

use super::token::PpToken;
use crate::lexer::{Kind, scan_token};

/// Would `a` followed by `b` with no space between them lex differently?
fn needs_space(a: &PpToken, b: &PpToken, c23: bool) -> bool {
    let s = format!("{}{}", a.text(), b.text());
    let (_, len) = scan_token(s.as_bytes(), 0, false, c23);
    len != a.text().len()
}

pub fn render(toks: &[PpToken], c23: bool) -> String {
    let mut s = String::new();
    let mut prev: Option<&PpToken> = None;
    for t in toks {
        if t.kind() == Kind::Placemarker {
            continue;
        }
        if t.kind() == Kind::Pragma {
            if prev.is_some() {
                s.push('\n');
            }
            s.push_str(&t.text());
            s.push('\n');
            prev = None;
            continue;
        }
        if t.bol() && prev.is_some() {
            s.push('\n');
            prev = None;
        }
        if let Some(p) = prev {
            if t.space() || needs_space(p, t, c23) {
                s.push(' ');
            }
        }
        s.push_str(&t.text());
        prev = Some(t);
    }
    if prev.is_some() {
        s.push('\n');
    }
    s
}
