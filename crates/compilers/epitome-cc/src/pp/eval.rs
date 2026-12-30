//! The expression of `#if`: integer arithmetic in `intmax_t` and
//! `uintmax_t` (64 bits).

use super::token::PpToken;
use crate::lexer::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Val {
    pub v: u64,
    pub uns: bool,
}

impl Val {
    fn int(v: i64) -> Val {
        Val { v: v as u64, uns: false }
    }

    fn bool(b: bool) -> Val {
        Val::int(b as i64)
    }
}

pub fn evaluate(toks: &[PpToken], c23: bool) -> Result<Val, String> {
    if toks.is_empty() {
        return Err("#if with no expression".into());
    }
    let mut p = Parser { t: toks, pos: 0, c23 };
    let v = p.comma(false)?;
    if p.pos != toks.len() {
        return Err(format!("missing binary operator before token \"{}\"", toks[p.pos].text()));
    }
    Ok(v)
}

struct Parser<'a> {
    t: &'a [PpToken],
    pos: usize,
    c23: bool,
}

fn prec(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | ">" | "<=" | ">=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a PpToken> {
        self.t.get(self.pos)
    }

    fn eat(&mut self, p: &str) -> bool {
        if self.peek().map_or(false, |t| t.is(p)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// `skip`: this part is not evaluated, so division by zero is no error.
    fn comma(&mut self, skip: bool) -> Result<Val, String> {
        let mut v = self.cond(skip)?;
        while self.eat(",") {
            v = self.cond(skip)?;
        }
        Ok(v)
    }

    fn cond(&mut self, skip: bool) -> Result<Val, String> {
        let c = self.binary(1, skip)?;
        if !self.eat("?") {
            return Ok(c);
        }
        let truth = c.v != 0;
        let a = self.comma(skip || !truth)?;
        if !self.eat(":") {
            return Err("'?' without following ':'".into());
        }
        let b = self.cond(skip || truth)?;
        let uns = a.uns || b.uns;
        Ok(Val { v: if truth { a.v } else { b.v }, uns })
    }

    fn binary(&mut self, min: u8, skip: bool) -> Result<Val, String> {
        let mut lhs = self.unary(skip)?;
        loop {
            let Some(t) = self.peek() else { break };
            if t.kind() != Kind::Punct {
                break;
            }
            let Some(p) = prec(&t.text()) else { break };
            if p < min {
                break;
            }
            let op = t.text();
            self.pos += 1;
            lhs = match &*op {
                "||" => {
                    let r = self.binary(p + 1, skip || lhs.v != 0)?;
                    Val::bool(lhs.v != 0 || r.v != 0)
                }
                "&&" => {
                    let r = self.binary(p + 1, skip || lhs.v == 0)?;
                    Val::bool(lhs.v != 0 && r.v != 0)
                }
                _ => {
                    let r = self.binary(p + 1, skip)?;
                    apply(&op, lhs, r, skip)?
                }
            };
        }
        Ok(lhs)
    }

    fn unary(&mut self, skip: bool) -> Result<Val, String> {
        let Some(t) = self.peek() else { return Err("#if expression ends unexpectedly".into()) };
        if t.kind() == Kind::Punct {
            match &*t.text() {
                "+" => {
                    self.pos += 1;
                    return self.unary(skip);
                }
                "-" => {
                    self.pos += 1;
                    let v = self.unary(skip)?;
                    return Ok(Val { v: (v.v as i64).wrapping_neg() as u64, uns: v.uns });
                }
                "~" => {
                    self.pos += 1;
                    let v = self.unary(skip)?;
                    return Ok(Val { v: !v.v, uns: v.uns });
                }
                "!" => {
                    self.pos += 1;
                    let v = self.unary(skip)?;
                    return Ok(Val::bool(v.v == 0));
                }
                "(" => {
                    self.pos += 1;
                    let v = self.comma(skip)?;
                    if !self.eat(")") {
                        return Err("missing ')' in expression".into());
                    }
                    return Ok(v);
                }
                _ => {}
            }
        }
        self.pos += 1;
        match t.kind() {
            Kind::Number => parse_int(&t.text()),
            Kind::Char => char_value(&t.text()),
            Kind::Ident => {
                if self.c23 && t.text() == "true" {
                    Ok(Val::int(1))
                } else {
                    Ok(Val::int(0))
                }
            }
            _ => Err(format!("token \"{}\" is not valid in preprocessor expressions", t.text())),
        }
    }
}

fn apply(op: &str, a: Val, b: Val, skip: bool) -> Result<Val, String> {
    let uns = a.uns || b.uns;
    let (x, y) = (a.v, b.v);
    let (sx, sy) = (x as i64, y as i64);
    Ok(match op {
        "+" => Val { v: x.wrapping_add(y), uns },
        "-" => Val { v: x.wrapping_sub(y), uns },
        "*" => Val { v: x.wrapping_mul(y), uns },
        "/" | "%" => {
            if y == 0 {
                if skip {
                    return Ok(Val { v: 0, uns });
                }
                return Err("division by zero in #if".into());
            }
            let v = if uns {
                if op == "/" { x / y } else { x % y }
            } else if op == "/" {
                sx.wrapping_div(sy) as u64
            } else {
                sx.wrapping_rem(sy) as u64
            };
            Val { v, uns }
        }
        "<<" | ">>" => {
            // The result has the type of the left operand; a negative count shifts the other way.
            let (left, n) = if b.uns || sy >= 0 { (op == "<<", y) } else { (op != "<<", (sy as i128).unsigned_abs() as u64) };
            let v = if left {
                if n >= 64 { 0 } else { x << n }
            } else if a.uns {
                if n >= 64 { 0 } else { x >> n }
            } else if n >= 64 {
                if sx < 0 { u64::MAX } else { 0 }
            } else {
                (sx >> n) as u64
            };
            Val { v, uns: a.uns }
        }
        "<" | ">" | "<=" | ">=" => {
            let r = if uns {
                match op {
                    "<" => x < y,
                    ">" => x > y,
                    "<=" => x <= y,
                    _ => x >= y,
                }
            } else {
                match op {
                    "<" => sx < sy,
                    ">" => sx > sy,
                    "<=" => sx <= sy,
                    _ => sx >= sy,
                }
            };
            Val::bool(r)
        }
        "==" => Val::bool(x == y),
        "!=" => Val::bool(x != y),
        "&" => Val { v: x & y, uns },
        "^" => Val { v: x ^ y, uns },
        "|" => Val { v: x | y, uns },
        _ => return Err(format!("unknown operator {}", op)),
    })
}

fn parse_int(text: &str) -> Result<Val, String> {
    let s: String = text.chars().filter(|c| *c != '\'').collect();
    let lower = s.to_ascii_lowercase();
    let (radix, digits) = if let Some(r) = lower.strip_prefix("0x") {
        (16, r.to_string())
    } else if let Some(r) = lower.strip_prefix("0b") {
        (2, r.to_string())
    } else if lower.len() > 1 && lower.starts_with('0') {
        (8, lower[1..].to_string())
    } else {
        (10, lower.clone())
    };
    if (radix == 10 && (lower.contains('.') || lower.contains('e'))) || (radix == 16 && (lower.contains('.') || lower.contains('p'))) {
        return Err("floating constant in preprocessor expression".into());
    }
    let body = digits.trim_end_matches(|c| c == 'u' || c == 'l');
    let suffix = &digits[body.len()..];
    let body = body.strip_suffix("wb").unwrap_or(body);
    if suffix.chars().filter(|c| *c == 'u').count() > 1 || suffix.len() > 3 {
        return Err(format!("invalid suffix \"{}\" on integer constant", suffix));
    }
    if body.is_empty() && radix != 8 {
        return Err(format!("invalid integer constant \"{}\"", text));
    }
    let mut v: u128 = 0;
    for c in body.chars() {
        let d = c.to_digit(radix).ok_or_else(|| format!("invalid digit \"{}\" in {} constant", c, if radix == 8 { "octal" } else if radix == 2 { "binary" } else { "integer" }))?;
        v = v * radix as u128 + d as u128;
        if v > u64::MAX as u128 {
            return Err("integer constant is too large for its type".into());
        }
    }
    let v = v as u64;
    Ok(Val { v, uns: suffix.contains('u') || v > i64::MAX as u64 })
}

fn char_value(text: &str) -> Result<Val, String> {
    let q = text.find('\'').unwrap();
    let prefix = &text[..q];
    let body = &text[q + 1..text.len() - 1];
    let wide = matches!(prefix, "L" | "u" | "U");
    let mut units: Vec<u32> = Vec::new();
    let mut it = body.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            if wide {
                units.push(c as u32);
            } else {
                let mut buf = [0u8; 4];
                units.extend(c.encode_utf8(&mut buf).bytes().map(|b| b as u32));
            }
            continue;
        }
        let Some(e) = it.next() else { return Err("missing terminating ' character".into()) };
        let v = match e {
            'n' => 10,
            't' => 9,
            'r' => 13,
            'a' => 7,
            'b' => 8,
            'f' => 12,
            'v' => 11,
            'e' | 'E' => 27,
            '\\' | '\'' | '"' | '?' => e as u32,
            '0'..='7' => {
                let mut v = e.to_digit(8).unwrap();
                for _ in 0..2 {
                    match it.peek().and_then(|c| c.to_digit(8)) {
                        Some(d) => {
                            v = v * 8 + d;
                            it.next();
                        }
                        None => break,
                    }
                }
                v
            }
            'x' => {
                let mut v = 0u32;
                let mut any = false;
                while let Some(d) = it.peek().and_then(|c| c.to_digit(16)) {
                    v = v.wrapping_mul(16).wrapping_add(d);
                    it.next();
                    any = true;
                }
                if !any {
                    return Err("\\x used with no following hex digits".into());
                }
                v
            }
            'u' | 'U' => {
                let n = if e == 'u' { 4 } else { 8 };
                let mut v = 0u32;
                for _ in 0..n {
                    let d = it.next().and_then(|c| c.to_digit(16)).ok_or("incomplete universal character name")?;
                    v = v * 16 + d;
                }
                if !wide {
                    let mut buf = [0u8; 4];
                    if let Some(ch) = char::from_u32(v) {
                        units.extend(ch.encode_utf8(&mut buf).bytes().map(|b| b as u32));
                        continue;
                    }
                }
                v
            }
            other => other as u32,
        };
        units.push(v);
    }
    if units.is_empty() {
        return Err("empty character constant".into());
    }
    Ok(match prefix {
        "L" => Val::int(units[0] as i32 as i64),
        "u" => Val::int(units[0] as u16 as i64),
        "U" => Val { v: units[0] as u64, uns: true },
        "u8" => Val::int(units[0] as u8 as i64),
        _ => {
            if units.len() == 1 {
                Val::int(units[0] as u8 as i8 as i64)
            } else {
                let mut v: u32 = 0;
                for u in &units {
                    v = (v << 8) | (*u & 0xff);
                }
                Val::int(v as i32 as i64)
            }
        }
    })
}
