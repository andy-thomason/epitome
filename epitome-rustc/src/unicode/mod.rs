//! Normalization Form C, which identifiers are compared in (UAX #15).

mod tables;
use tables::{CLASSES, COMPOSITIONS, DECOMPOSITIONS};

/// The canonical combining class of `c`.
pub fn combining_class(c: char) -> u8 {
    CLASSES.binary_search_by_key(&c, |x| x.0).map_or(0, |i| CLASSES[i].1)
}

// Hangul syllables, which are composed by arithmetic.
const S: u32 = 0xac00;
const L: u32 = 0x1100;
const V: u32 = 0x1161;
const T: u32 = 0x11a7;
const LS: u32 = 19;
const VS: u32 = 21;
const TS: u32 = 28;

fn decompose(c: char, out: &mut Vec<char>) {
    let s = (c as u32).wrapping_sub(S);
    if s < LS * VS * TS {
        let jamo = [L + s / (VS * TS), V + s % (VS * TS) / TS, T + s % TS];
        let n = if s % TS == 0 { 2 } else { 3 };
        out.extend(jamo[..n].iter().filter_map(|&j| char::from_u32(j)));
    } else if let Ok(i) = DECOMPOSITIONS.binary_search_by_key(&c, |x| x.0) {
        let (_, a, b) = DECOMPOSITIONS[i];
        decompose(a, out);
        if b != '\0' {
            decompose(b, out);
        }
    } else {
        out.push(c);
    }
}

fn compose(a: char, b: char) -> Option<char> {
    let (x, y) = (a as u32, b as u32);
    if x.wrapping_sub(L) < LS && y.wrapping_sub(V) < VS {
        return char::from_u32(S + ((x - L) * VS + y - V) * TS);
    }
    if x.wrapping_sub(S) < LS * VS * TS && (x - S) % TS == 0 && y.wrapping_sub(T + 1) < TS - 1 {
        return char::from_u32(x + y - T);
    }
    COMPOSITIONS.binary_search_by_key(&(a, b), |x| (x.0, x.1)).ok().map(|i| COMPOSITIONS[i].2)
}

/// `s` in Normalization Form C.
pub fn nfc(s: &str) -> String {
    let mut d = Vec::new();
    for c in s.chars() {
        decompose(c, &mut d);
    }
    // Marks in the order of their classes.
    for run in d.split_mut(|&c| combining_class(c) == 0) {
        run.sort_by_key(|&c| combining_class(c));
    }
    let mut out: Vec<char> = Vec::with_capacity(d.len());
    // The last starter, and the class of the last mark kept after it.
    let (mut starter, mut last): (Option<usize>, u8) = (None, 0);
    for c in d {
        let class = combining_class(c);
        if let Some(i) = starter
            && (i + 1 == out.len() || last < class)
            && let Some(p) = compose(out[i], c)
        {
            out[i] = p;
            continue;
        }
        if class == 0 {
            starter = Some(out.len());
        }
        last = class;
        out.push(c);
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::nfc;

    #[test]
    fn composes() {
        assert_eq!(nfc("\u{212a}"), "K");
        assert_eq!(nfc("e\u{301}"), "\u{e9}");
        assert_eq!(nfc("a\u{301}\u{323}"), "\u{1ea1}\u{301}");
        assert_eq!(nfc("\u{1100}\u{1161}\u{11a8}"), "\u{ac01}");
    }
}
