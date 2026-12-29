//! Macro expansion: Prosser's algorithm with hide sets.

use super::{Builtin, Macro, Preprocessor};
use super::token::{HideSet, PpToken, lex_line};
use crate::lexer::{Kind, scan_token};
use crate::source::Loc;
use std::collections::BTreeSet;
use std::sync::Arc;

fn hs_add(h: &HideSet, name: &Arc<str>) -> HideSet {
    let mut s = h.as_ref().map(|a| (**a).clone()).unwrap_or_default();
    s.insert(name.clone());
    Some(Arc::new(s))
}

fn hs_union(a: &HideSet, b: &HideSet) -> HideSet {
    match (a, b) {
        (None, x) | (x, None) => x.clone(),
        (Some(x), Some(y)) => {
            if Arc::ptr_eq(x, y) {
                return a.clone();
            }
            let s: BTreeSet<Arc<str>> = x.union(y).cloned().collect();
            Some(Arc::new(s))
        }
    }
}

fn hs_intersect(a: &HideSet, b: &HideSet) -> HideSet {
    match (a, b) {
        (Some(x), Some(y)) => {
            let s: BTreeSet<Arc<str>> = x.intersection(y).cloned().collect();
            if s.is_empty() { None } else { Some(Arc::new(s)) }
        }
        _ => None,
    }
}

fn placemarker(like: &PpToken) -> PpToken {
    let mut t = PpToken::new(Kind::Placemarker, "", like.loc);
    t.space = like.space;
    t
}

/// `#x`: the argument's spelling as a string literal.
fn stringize(toks: &[PpToken], hash: &PpToken) -> PpToken {
    let mut s = String::from("\"");
    let mut first = true;
    for t in toks.iter().filter(|t| t.kind != Kind::Placemarker) {
        if !first && t.space {
            s.push(' ');
        }
        first = false;
        if t.kind == Kind::Str || t.kind == Kind::Char {
            for ch in t.text.chars() {
                if ch == '"' || ch == '\\' {
                    s.push('\\');
                }
                s.push(ch);
            }
        } else {
            s.push_str(&t.text);
        }
    }
    s.push('"');
    let mut t = PpToken::new(Kind::Str, &s, hash.loc);
    t.space = hash.space;
    t
}

/// Replace `__VA_OPT__ ( ... )` by its contents if there are variable
/// arguments, and by a placemarker if not.
fn apply_va_opt(body: &[PpToken], present: bool) -> Vec<PpToken> {
    let mut out = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        let t = &body[i];
        if t.is_ident("__VA_OPT__") && body.get(i + 1).map_or(false, |x| x.is("(")) {
            let mut depth = 1;
            let mut j = i + 2;
            while j < body.len() {
                if body[j].is("(") {
                    depth += 1;
                } else if body[j].is(")") {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            if present && j > i + 2 {
                let mut inner: Vec<PpToken> = body[i + 2..j.min(body.len())].to_vec();
                inner[0].space = t.space;
                out.extend(inner);
            } else {
                out.push(placemarker(t));
            }
            i = j + 1;
            continue;
        }
        out.push(t.clone());
        i += 1;
    }
    out
}

impl Preprocessor {
    /// The next token of the output, with macros expanded.
    pub(crate) fn next_output(&mut self) -> Option<PpToken> {
        let mut t = self.next_expanded()?;
        if std::mem::take(&mut self.carry_space) {
            t.space = true;
        }
        if std::mem::take(&mut self.carry_bol) {
            t.bol = true;
        }
        Some(t)
    }

    fn next_expanded(&mut self) -> Option<PpToken> {
        loop {
            let t = match self.pending.pop() {
                Some(t) => t,
                None => {
                    if !self.file_enabled {
                        return None;
                    }
                    self.read_file(false)?
                }
            };
            match t.kind {
                Kind::Newline => continue,
                Kind::Ident => {}
                _ => return Some(t),
            }
            let name = t.text.clone();
            if self.in_if {
                if &*name == "defined" {
                    return Some(self.do_defined(&t));
                }
                if let Some(v) = self.do_has(&t) {
                    return Some(v);
                }
            }
            if &*name == "_Pragma" {
                if let Some(p) = self.do_pragma_op(&t) {
                    return Some(p);
                }
                return Some(t);
            }
            if t.hide.as_ref().map_or(false, |h| h.contains(&name)) {
                return Some(t);
            }
            let Some(m) = self.macros.get(&name).cloned() else { return Some(t) };
            if let Some(b) = m.builtin {
                let mut r = self.builtin(b, &t);
                r.space = t.space;
                r.bol = t.bol;
                self.pending.push(r);
                continue;
            }
            if !m.func {
                let hs = hs_add(&t.hide, &name);
                let body = self.substitute(&m, &t, Vec::new(), &hs);
                self.push_expansion(body, &t);
                continue;
            }
            match self.invocation(&t, &m) {
                Some((args, rp)) => {
                    let hs = hs_add(&hs_intersect(&t.hide, &rp.hide), &name);
                    let body = self.substitute(&m, &t, args, &hs);
                    self.push_expansion(body, &t);
                }
                None => return Some(t),
            }
        }
    }

    fn push_expansion(&mut self, mut body: Vec<PpToken>, name: &PpToken) {
        if body.is_empty() {
            self.carry_space |= name.space;
            self.carry_bol |= name.bol;
        }
        if let Some(f) = body.first_mut() {
            f.space = name.space;
            f.bol = name.bol;
        }
        self.pending.extend(body.into_iter().rev());
    }

    /// Expand a list of tokens on their own, as for a macro argument.
    pub(crate) fn expand_list(&mut self, toks: Vec<PpToken>) -> Vec<PpToken> {
        let saved = std::mem::take(&mut self.pending);
        let fe = std::mem::replace(&mut self.file_enabled, false);
        self.pending = toks.into_iter().rev().collect();
        let mut out = Vec::new();
        while let Some(t) = self.next_output() {
            out.push(t);
        }
        self.pending = saved;
        self.file_enabled = fe;
        out
    }

    /// A token from what is pending or the file, with no directives.
    pub(crate) fn read_raw(&mut self) -> Option<PpToken> {
        if let Some(t) = self.pending.pop() {
            return Some(t);
        }
        if !self.file_enabled {
            return None;
        }
        self.read_file(true)
    }

    fn peek_lparen(&self) -> bool {
        if let Some(t) = self.pending.last() {
            return t.is("(");
        }
        if !self.file_enabled {
            return false;
        }
        let Some(fr) = self.frames.last() else { return false };
        let mut p = fr.pos;
        while p < fr.toks.len() && fr.toks[p].kind == Kind::Newline {
            p += 1;
        }
        p < fr.toks.len() && fr.toks[p].is("(")
    }

    /// If the function-like macro `name` is followed by `(`, read the
    /// arguments, as raw token lists, and the closing parenthesis.
    fn invocation(&mut self, name: &PpToken, m: &Macro) -> Option<(Vec<Vec<PpToken>>, PpToken)> {
        if !self.peek_lparen() {
            return None;
        }
        while let Some(t) = self.read_raw() {
            if t.kind != Kind::Newline {
                break;
            }
        }
        let np = m.params.len();
        let mut args: Vec<Vec<PpToken>> = vec![Vec::new()];
        let mut depth = 1;
        let mut newline = false;
        let rp;
        loop {
            let Some(mut t) = self.read_raw() else {
                self.error(name.loc, format!("unterminated argument list invoking macro \"{}\"", name.text));
                return None;
            };
            if t.kind == Kind::Newline {
                newline = true;
                continue;
            }
            if newline {
                t.space = true;
                newline = false;
            }
            t.bol = false;
            if t.is("(") {
                depth += 1;
            } else if t.is(")") {
                depth -= 1;
                if depth == 0 {
                    rp = t;
                    break;
                }
            } else if t.is(",") && depth == 1 && (!m.variadic || args.len() <= np) {
                args.push(Vec::new());
                continue;
            }
            args.last_mut().unwrap().push(t);
        }
        if m.variadic {
            if args.len() == np {
                args.push(Vec::new());
            }
            if args.len() < np {
                self.error(name.loc, format!("macro \"{}\" requires at least {} arguments, but only {} given", name.text, np, args.len()));
                return None;
            }
        } else {
            if np == 0 && args.len() == 1 && args[0].is_empty() {
                args.clear();
            }
            if args.len() != np {
                let msg = if args.len() < np {
                    format!("macro \"{}\" requires {} arguments, but only {} given", name.text, np, args.len())
                } else {
                    format!("macro \"{}\" passed {} arguments, but takes just {}", name.text, args.len(), np)
                };
                self.error(name.loc, msg);
                return None;
            }
        }
        Some((args, rp))
    }

    /// One operand of the body at `i`: a stringized or substituted
    /// parameter, or the token itself. `raw` leaves the argument unexpanded
    /// (next to `##`). Returns the tokens and the index after the operand.
    fn item(&mut self, m: &Macro, body: &[PpToken], i: usize, args: &[Vec<PpToken>], cache: &mut Vec<Option<Vec<PpToken>>>, raw: bool) -> (Vec<PpToken>, usize) {
        let t = &body[i];
        if m.func {
            if t.is_hash() && i + 1 < body.len() {
                if let Some(p) = m.param_index(&body[i + 1]) {
                    let a: &[PpToken] = args.get(p).map(|v| v.as_slice()).unwrap_or(&[]);
                    return (vec![stringize(a, t)], i + 2);
                }
            }
            if let Some(p) = m.param_index(t) {
                let a: &[PpToken] = args.get(p).map(|v| v.as_slice()).unwrap_or(&[]);
                let mut v = if raw {
                    if a.is_empty() { vec![placemarker(t)] } else { a.to_vec() }
                } else {
                    if cache.len() <= p {
                        cache.resize(p + 1, None);
                    }
                    if cache[p].is_none() {
                        let e = self.expand_list(a.to_vec());
                        cache[p] = Some(e);
                    }
                    cache[p].clone().unwrap()
                };
                if let Some(f) = v.first_mut() {
                    f.space = t.space;
                }
                return (v, i + 1);
            }
        }
        (vec![t.clone()], i + 1)
    }

    fn paste(&mut self, mut lhs: Vec<PpToken>, rhs: Vec<PpToken>, at: &PpToken) -> Vec<PpToken> {
        if lhs.is_empty() {
            return rhs;
        }
        if rhs.is_empty() {
            return lhs;
        }
        let l = lhs.pop().unwrap();
        let mut r = rhs.into_iter();
        let r0 = r.next().unwrap();
        if l.kind == Kind::Placemarker {
            lhs.push(r0);
        } else if r0.kind == Kind::Placemarker {
            lhs.push(l);
        } else {
            let text = format!("{}{}", l.text, r0.text);
            let (kind, len) = scan_token(text.as_bytes(), 0, false, self.opts.std.c23());
            if len == text.len() {
                let mut t = PpToken::new(kind, &text, l.loc);
                t.space = l.space;
                t.hide = hs_intersect(&l.hide, &r0.hide);
                lhs.push(t);
            } else {
                self.error(at.loc, format!("pasting \"{}\" and \"{}\" does not give a valid preprocessing token", l.text, r0.text));
                let mut r0 = r0;
                r0.space = false;
                lhs.push(l);
                lhs.push(r0);
            }
        }
        lhs.extend(r);
        lhs
    }

    /// The replacement of macro `m`: parameters replaced, `#` and `##` done.
    /// The result is not yet rescanned.
    fn substitute(&mut self, m: &Arc<Macro>, name: &PpToken, args: Vec<Vec<PpToken>>, hs: &HideSet) -> Vec<PpToken> {
        let np = m.params.len();
        let va_present = m.variadic && args.get(np).map_or(false, |a| !a.is_empty());
        let mut body: Vec<PpToken> = if m.variadic { apply_va_opt(&m.body, va_present) } else { m.body.clone() };
        // Tokens of the body are, for `__LINE__`, at the place the macro was used.
        for t in body.iter_mut() {
            t.loc = name.loc;
        }
        let n = body.len();
        let mut cache: Vec<Option<Vec<PpToken>>> = Vec::new();
        let mut out: Vec<PpToken> = Vec::with_capacity(n);
        let mut i = 0;
        while i < n {
            let extent = if m.func && body[i].is_hash() && i + 1 < n && m.param_index(&body[i + 1]).is_some() { i + 2 } else { i + 1 };
            let follows_paste = extent < n && body[extent].is_hashhash();
            let (mut cur, mut j) = self.item(m, &body, i, &args, &mut cache, follows_paste);
            while j < n && body[j].is_hashhash() {
                let hh = body[j].clone();
                j += 1;
                if j >= n {
                    break;
                }
                let rhs_is_va = m.variadic && m.param_index(&body[j]) == Some(np);
                let (rhs, j2) = self.item(m, &body, j, &args, &mut cache, true);
                j = j2;
                if rhs_is_va && cur.last().map_or(false, |t| t.is(",")) {
                    if va_present {
                        cur.extend(rhs);
                    } else {
                        cur.pop();
                    }
                    continue;
                }
                cur = self.paste(cur, rhs, &hh);
            }
            out.extend(cur);
            i = j;
        }
        out.retain(|t| t.kind != Kind::Placemarker);
        for t in out.iter_mut() {
            t.hide = hs_union(&t.hide, hs);
            t.bol = false;
        }
        if let Some(f) = out.first_mut() {
            f.space = name.space;
        }
        out
    }

    fn builtin(&mut self, b: Builtin, t: &PpToken) -> PpToken {
        let loc = t.loc;
        match b {
            Builtin::Line => PpToken::new(Kind::Number, &t.loc.line.to_string(), loc),
            Builtin::Counter => {
                let v = self.counter;
                self.counter += 1;
                PpToken::new(Kind::Number, &v.to_string(), loc)
            }
            Builtin::IncludeLevel => PpToken::new(Kind::Number, &(self.frames.len().saturating_sub(1)).to_string(), loc),
            Builtin::File | Builtin::BaseFile => {
                let name: String = if b == Builtin::File { self.frames.last().map(|f| f.name.to_string()).unwrap_or_default() } else { self.base_file.to_string() };
                let mut s = String::from("\"");
                for ch in name.chars() {
                    if ch == '"' || ch == '\\' {
                        s.push('\\');
                    }
                    s.push(ch);
                }
                s.push('"');
                PpToken::new(Kind::Str, &s, loc)
            }
            Builtin::Date | Builtin::Time => {
                let secs = std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0));
                let (y, mo, d, h, mi, s) = civil(secs);
                const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
                let text = if b == Builtin::Date { format!("\"{} {:2} {}\"", MONTHS[(mo - 1) as usize], d, y) } else { format!("\"{:02}:{:02}:{:02}\"", h, mi, s) };
                PpToken::new(Kind::Str, &text, loc)
            }
        }
    }

    /// `defined X` or `defined(X)`, in an `#if`.
    pub(crate) fn do_defined(&mut self, at: &PpToken) -> PpToken {
        let mut t = self.pending.pop();
        let paren = t.as_ref().map_or(false, |x| x.is("("));
        if paren {
            t = self.pending.pop();
        }
        let v = match &t {
            Some(x) if x.kind == Kind::Ident => self.is_defined(&x.text),
            _ => {
                self.error(at.loc, "operator \"defined\" requires an identifier");
                false
            }
        };
        if paren && !self.pending.pop().map_or(false, |x| x.is(")")) {
            self.error(at.loc, "missing ')' after \"defined\"");
        }
        PpToken::new(Kind::Number, if v { "1" } else { "0" }, at.loc)
    }

    /// The tokens inside a parenthesis group that starts the pending tokens.
    fn paren_group(&mut self, at: &PpToken) -> Option<Vec<PpToken>> {
        let first = self.pending.pop();
        if !first.as_ref().map_or(false, |t| t.is("(")) {
            self.error(at.loc, format!("missing '(' after \"{}\"", at.text));
            return None;
        }
        let mut depth = 1;
        let mut v = Vec::new();
        loop {
            let Some(t) = self.pending.pop() else {
                self.error(at.loc, format!("missing ')' after \"{}\"", at.text));
                return None;
            };
            if t.is("(") {
                depth += 1;
            } else if t.is(")") {
                depth -= 1;
                if depth == 0 {
                    return Some(v);
                }
            }
            v.push(t);
        }
    }

    /// `__has_include(...)`, `__has_attribute(...)` and friends, in an `#if`.
    pub(crate) fn do_has(&mut self, at: &PpToken) -> Option<PpToken> {
        let kind = match &*at.text {
            "__has_include" | "__has_include_next" => "include",
            "__has_attribute" | "__has_cpp_attribute" => "attribute",
            "__has_c_attribute" => "c_attribute",
            "__has_builtin" => "builtin",
            _ => return None,
        };
        let group = self.paren_group(at)?;
        let value: String = if kind == "include" {
            match self.include_target(&group) {
                Some((name, angled)) => {
                    let next = &*at.text == "__has_include_next";
                    if self.resolve_include(&name, angled, next).is_some() { "1".into() } else { "0".into() }
                }
                None => {
                    self.error(at.loc, format!("operator \"{}\" requires a header-name", at.text));
                    "0".into()
                }
            }
        } else {
            let name: String = group.iter().map(|t| &*t.text).collect::<String>();
            self.has_value(kind, &name)
        };
        Some(PpToken::new(Kind::Number, &value, at.loc))
    }

    /// What `__has_attribute`, `__has_c_attribute` or `__has_builtin` says of `name`,
    /// from the table of GCC 13's answers.
    fn has_value(&self, kind: &str, name: &str) -> String {
        let get = |k: &str, n: &str| self.has.get(&(k.to_string(), n.to_string())).cloned();
        // `__noreturn__` is `noreturn`.
        let plain = |n: &str| -> String { n.strip_prefix("__").and_then(|x| x.strip_suffix("__")).filter(|x| !x.is_empty()).unwrap_or(n).to_string() };
        if kind == "builtin" {
            return get("builtin", name).unwrap_or_else(|| "0".into());
        }
        let (scope, attr) = match name.split_once("::") {
            Some((s, a)) => (Some(plain(s)), plain(a)),
            None => (None, plain(name)),
        };
        match (kind, scope.as_deref()) {
            // Without a scope, `__has_attribute` knows GNU attributes and the standard ones.
            ("attribute", None) => get("attribute", &attr),
            // `__has_c_attribute` knows only the standard ones without a scope.
            (_, None) => get("c_attribute", &attr),
            // `gnu::name` is 1 if GCC has a GNU attribute of that name.
            (_, Some("gnu")) if self.opts.std.scoped_attributes() => get("attribute", &attr).map(|_| "1".to_string()),
            _ => None,
        }
        .unwrap_or_else(|| "0".into())
    }

    /// The `_Pragma("...")` operator: a pragma line in the output.
    fn do_pragma_op(&mut self, at: &PpToken) -> Option<PpToken> {
        // `_Pragma` must be followed by `( string )`; otherwise it is an identifier.
        let mut got = Vec::new();
        let mut ok = false;
        while let Some(t) = self.read_raw() {
            if t.kind == Kind::Newline {
                continue;
            }
            got.push(t);
            if got.len() == 3 {
                ok = got[0].is("(") && got[1].kind == Kind::Str && got[2].is(")");
                break;
            }
            let k = got.len() - 1;
            if (k == 0 && !got[0].is("(")) || (k == 1 && got[1].kind != Kind::Str) {
                break;
            }
        }
        if !ok {
            for t in got.into_iter().rev() {
                self.pending.push(t);
            }
            return None;
        }
        let s = &got[1].text;
        let body = s.trim_start_matches(|c| c == 'L' || c == 'u' || c == 'U' || c == '8');
        let inner = &body[1..body.len() - 1];
        let mut text = String::new();
        let mut it = inner.chars().peekable();
        while let Some(c) = it.next() {
            if c == '\\' && matches!(it.peek(), Some('"') | Some('\\')) {
                text.push(it.next().unwrap());
            } else {
                text.push(c);
            }
        }
        let toks = lex_line(&text, at.loc.file, self.opts.std.dialect());
        let mut p = self.pragma_token(&toks, at.loc);
        p.bol = true;
        Some(p)
    }
}

/// Seconds since the epoch as (year, month, day, hour, minute, second), UTC.
fn civil(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, (rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32)
}

#[allow(dead_code)]
fn _unused(_: Loc) {}
