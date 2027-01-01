//! BERT's tokenizer for an *uncased* vocabulary: clean the text, put spaces round CJK
//! characters, split on white space, lower-case and strip accents, split on
//! punctuation, then WordPiece (greedy longest match, `##` for the pieces after the
//! first). `[CLS]` and `[SEP]` go round the result.
//!
//! What counts as punctuation, a control character or an accent comes from the Unicode
//! database; `std` has no such tables, so `unicode_tables.rs` (made by `gen_unicode.py`)
//! has them as sorted ranges.

use crate::unicode_tables::{CONTROL, DECOMP, MARKS, PUNCT};
use std::collections::HashMap;

pub struct Tokenizer {
    vocab: HashMap<String, u32>,
    pub unk: u32,
    pub cls: u32,
    pub sep: u32,
    pub pad: u32,
}

/// A word of more than this many characters is `[UNK]`.
const MAX_WORD: usize = 100;

impl Tokenizer {
    /// From the text of `vocab.txt`: one token a line, its id the line number.
    pub fn from_vocab(text: &str) -> Result<Tokenizer, String> {
        let mut vocab = HashMap::new();
        for (i, line) in text.lines().enumerate() {
            vocab.insert(line.trim_end_matches(['\r', '\n']).to_string(), i as u32);
        }
        let id = |t: &str| vocab.get(t).copied().ok_or(format!("the vocabulary has no {t}"));
        Ok(Tokenizer { unk: id("[UNK]")?, cls: id("[CLS]")?, sep: id("[SEP]")?, pad: id("[PAD]")?, vocab })
    }

    pub fn load(path: &str) -> Result<Tokenizer, String> {
        Tokenizer::from_vocab(&std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?)
    }

    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }

    /// The tokens of `text` (no `[CLS]` or `[SEP]`), as words and `##` pieces.
    pub fn tokens(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for word in basic(text) {
            self.wordpiece(&word, &mut out);
        }
        out
    }

    /// The ids of `text` with `[CLS]` first and `[SEP]` last, cut to `max` ids.
    pub fn encode(&self, text: &str, max: usize) -> Vec<u32> {
        let mut ids = vec![self.cls];
        ids.extend(self.tokens(text).iter().map(|t| self.vocab.get(t).copied().unwrap_or(self.unk)));
        ids.truncate(max.saturating_sub(1));
        ids.push(self.sep);
        ids
    }

    /// The token of an id, for printing.
    pub fn token(&self, id: u32) -> String {
        self.vocab.iter().find(|(_, v)| **v == id).map(|(k, _)| k.clone()).unwrap_or_default()
    }

    fn wordpiece(&self, word: &str, out: &mut Vec<String>) {
        let chars: Vec<char> = word.chars().collect();
        if chars.len() > MAX_WORD {
            out.push("[UNK]".to_string());
            return;
        }
        let mut pieces = Vec::new();
        let mut start = 0;
        while start < chars.len() {
            let mut end = chars.len();
            let mut found = None;
            while start < end {
                let mut piece: String = chars[start..end].iter().collect();
                if start > 0 {
                    piece.insert_str(0, "##");
                }
                if self.vocab.contains_key(&piece) {
                    found = Some(piece);
                    break;
                }
                end -= 1;
            }
            match found {
                Some(p) => {
                    pieces.push(p);
                    start = end;
                }
                None => {
                    out.push("[UNK]".to_string());
                    return;
                }
            }
        }
        out.extend(pieces);
    }
}

/// The words of BERT's basic tokenizer: lower-cased, accents stripped, punctuation split off.
pub fn basic(text: &str) -> Vec<String> {
    // Clean: drop NUL, U+FFFD and control characters; any white space is a space; CJK
    // characters get spaces round them.
    let mut cleaned = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '\0' || c == '\u{fffd}' || is_control(c) {
            continue;
        }
        if is_space(c) {
            cleaned.push(' ');
        } else if is_cjk(c) {
            cleaned.push(' ');
            cleaned.push(c);
            cleaned.push(' ');
        } else {
            cleaned.push(c);
        }
    }
    let mut words = Vec::new();
    for tok in cleaned.split_whitespace() {
        // Lower-case the word (as a whole: a Greek capital sigma ends a word as ς), then
        // strip accents, then split on punctuation.
        let mut cur = String::new();
        let mut base = Vec::new();
        for c in tok.to_lowercase().chars() {
            base.clear();
            decompose(c, &mut base);
            for &c in &base {
                if is_punctuation(c) {
                    if !cur.is_empty() {
                        words.push(std::mem::take(&mut cur));
                    }
                    words.push(c.to_string());
                } else {
                    cur.push(c);
                }
            }
        }
        if !cur.is_empty() {
            words.push(cur);
        }
    }
    words
}

fn is_space(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n' || c == '\r' || c.is_whitespace()
}

/// Control characters (Unicode Cc, Cf and Co), but not tab, newline, return.
fn is_control(c: char) -> bool {
    in_ranges(CONTROL, c as u32)
}

/// What BERT calls punctuation: every ASCII symbol, and Unicode's punctuation (P*).
fn is_punctuation(c: char) -> bool {
    let u = c as u32;
    matches!(u, 33..=47 | 58..=64 | 91..=96 | 123..=126) || in_ranges(PUNCT, u)
}

fn in_ranges(table: &[(u32, u32)], u: u32) -> bool {
    match table.binary_search_by(|&(lo, hi)| {
        if u < lo {
            std::cmp::Ordering::Greater
        } else if u > hi {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(_) => true,
        Err(_) => false,
    }
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x4e00..=0x9fff | 0x3400..=0x4dbf | 0x20000..=0x2a6df | 0x2a700..=0x2b73f
        | 0x2b740..=0x2b81f | 0x2b820..=0x2ceaf | 0xf900..=0xfaff | 0x2f800..=0x2fa1f)
}

/// Combining marks (Unicode Mn): the ones that follow a letter as an accent.
fn is_combining(c: char) -> bool {
    in_ranges(MARKS, c as u32)
}

/// What NFD followed by removing the combining marks leaves of `c`, pushed on `out`.
/// A combining mark is nothing; a Hangul syllable is its jamo.
fn decompose(c: char, out: &mut Vec<char>) {
    let u = c as u32;
    if is_combining(c) {
        return;
    }
    if (0xac00..=0xd7a3).contains(&u) {
        let s = u - 0xac00;
        out.push(char::from_u32(0x1100 + s / 588).unwrap());
        out.push(char::from_u32(0x1161 + (s % 588) / 28).unwrap());
        if s % 28 != 0 {
            out.push(char::from_u32(0x11a7 + s % 28).unwrap());
        }
        return;
    }
    if u >= 0xc0 {
        if let Ok(i) = DECOMP.binary_search_by(|&(k, _)| k.cmp(&u)) {
            out.extend(DECOMP[i].1.chars());
            return;
        }
    }
    out.push(c);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok() -> Tokenizer {
        let words = [
            "[PAD]", "[UNK]", "[CLS]", "[SEP]", "hello", "world", ",", "!", "un", "##want", "##ed", "cafe", "e", "##x", "a", "$", "東", "京", "て", "##す", "ᄒ", "##ᅡ", "##ᆫ", "οδος",
        ];
        Tokenizer::from_vocab(&words.join("\n")).unwrap()
    }

    #[test]
    fn words_punctuation_and_case() {
        let t = tok();
        assert_eq!(t.tokens("Hello, WORLD!"), ["hello", ",", "world", "!"]);
        assert_eq!(t.encode("hello world", 512), [2, 4, 5, 3]);
        assert_eq!(t.encode("hello world hello world", 4), [2, 4, 5, 3]);
        assert_eq!(t.tokens("$a"), ["$", "a"]);
    }

    #[test]
    fn wordpiece_is_greedy_and_unknown_words_are_unk() {
        let t = tok();
        assert_eq!(t.tokens("unwanted"), ["un", "##want", "##ed"]);
        assert_eq!(t.tokens("unwantedx"), ["un", "##want", "##ed", "##x"]);
        assert_eq!(t.tokens("zzz"), ["[UNK]"]);
        assert_eq!(t.tokens(&"a".repeat(101)), ["[UNK]"]);
        assert_eq!(t.encode("zzz hello", 512), [2, 1, 4, 3]);
    }

    #[test]
    fn accents_cjk_kana_hangul() {
        let t = tok();
        assert_eq!(t.tokens("Café"), ["cafe"]);
        assert_eq!(t.tokens("c\u{0061}f\u{0065}\u{0301}"), ["cafe"]); // e + combining acute
        assert_eq!(t.tokens("東京"), ["東", "京"]);
        assert_eq!(t.tokens("で"), ["て"]); // de: te and a voicing mark
        assert_eq!(t.tokens("すで"), ["[UNK]"]);
        assert_eq!(t.tokens("한"), ["ᄒ", "##ᅡ", "##ᆫ"]); // a Hangul syllable is its jamo
        assert_eq!(t.tokens("ΟΔΟΣ"), ["οδος"]); // a word-final capital sigma is ς
    }

    #[test]
    fn controls_and_white_space() {
        let t = tok();
        assert_eq!(t.tokens("hel\u{0000}lo\u{200b} \u{00a0}\tworld\u{fffd}"), ["hello", "world"]);
    }
}
