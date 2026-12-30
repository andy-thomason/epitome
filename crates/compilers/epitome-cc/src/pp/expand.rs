//! Macro expansion.
//!
//! A macro is *disabled* while its expansion is being read: the end of the
//! expansion is a marker on the stack (`EndMacro`), and the macro is enabled
//! again when the marker is reached. An identifier met while its macro is
//! disabled is painted (`noexpand`) for good, so it is never expanded
//! wherever it ends up. This is the way GCC does it. Tokens carry one flag,
//! not a set of macro names, and nothing is allocated for a token.
//!
//! The buffers used for arguments and replacements are kept and reused.

use super::sym::Sym;
use super::token::{PpToken, lex_line};
use super::{Builtin, Macro, Preprocessor};
use crate::lexer::{Kind, scan_token};
use crate::source::Loc;
use std::rc::Rc;

/// The arguments of a macro call, or the expansions of them: one buffer of
/// tokens and a range of it for each.
#[derive(Default)]
pub(crate) struct Args {
    toks: Vec<PpToken>,
    /// `(start, end)` in `toks`; `UNSET` for an expansion not yet made.
    ranges: Vec<(u32, u32)>,
}

const UNSET: (u32, u32) = (u32::MAX, 0);

impl Args {
    fn clear(&mut self) {
        self.toks.clear();
        self.ranges.clear();
    }

    fn get(&self, i: usize) -> &[PpToken] {
        match self.ranges.get(i) {
            Some(&(a, b)) if (a, b) != UNSET => &self.toks[a as usize..b as usize],
            _ => &[],
        }
    }
}

fn placemarker(like: &PpToken) -> PpToken {
    let mut t = PpToken::new(Kind::Placemarker, "", like.loc());
    t.set_space(like.space());
    t
}

/// `#x`: the argument's spelling as a string literal.
fn stringize(toks: &[PpToken], hash: &PpToken) -> PpToken {
    let mut s = String::from("\"");
    let mut first = true;
    for t in toks.iter().filter(|t| t.kind() != Kind::Placemarker) {
        if !first && t.space() {
            s.push(' ');
        }
        first = false;
        if t.kind() == Kind::Str || t.kind() == Kind::Char {
            for ch in t.text().chars() {
                if ch == '"' || ch == '\\' {
                    s.push('\\');
                }
                s.push(ch);
            }
        } else {
            s.push_str(t.text());
        }
    }
    s.push('"');
    let mut t = PpToken::new(Kind::Str, &s, hash.loc());
    t.set_space(hash.space());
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
                let first = out.len();
                out.extend_from_slice(&body[i + 2..j.min(body.len())]);
                out[first].set_space(t.space());
            } else {
                out.push(placemarker(t));
            }
            i = j + 1;
            continue;
        }
        out.push(*t);
        i += 1;
    }
    out
}

impl Preprocessor {
    fn disable(&mut self, s: Sym) {
        let i = s.index();
        if self.disabled.len() <= i {
            self.disabled.resize(i + 1, 0);
        }
        self.disabled[i] += 1;
    }

    fn enable(&mut self, s: Sym) {
        if let Some(c) = self.disabled.get_mut(s.index()) {
            *c = c.saturating_sub(1);
        }
    }

    fn is_disabled(&self, s: Sym) -> bool {
        self.disabled.get(s.index()).map_or(false, |c| *c > 0)
    }

    /// The next pending token, passing the ends of expansions on the way.
    pub(crate) fn pop_pending(&mut self) -> Option<PpToken> {
        while let Some(t) = self.pending.pop() {
            if t.kind() == Kind::EndMacro {
                self.enable(t.sym());
                continue;
            }
            return Some(t);
        }
        None
    }

    /// The next token of the output, with macros expanded.
    pub(crate) fn next_output(&mut self) -> Option<PpToken> {
        let mut t = self.next_expanded()?;
        if std::mem::take(&mut self.carry_space) {
            t.set_space(true);
        }
        if std::mem::take(&mut self.carry_bol) {
            t.set_bol(true);
        }
        Some(t)
    }

    fn next_expanded(&mut self) -> Option<PpToken> {
        loop {
            let mut t = match self.pending.pop() {
                Some(t) => t,
                None => {
                    if !self.file_enabled {
                        return None;
                    }
                    self.read_file(false)?
                }
            };
            match t.kind() {
                Kind::EndMacro => {
                    self.enable(t.sym());
                    continue;
                }
                Kind::Newline => continue,
                Kind::Ident => {}
                _ => return Some(t),
            }
            if t.noexpand() {
                return Some(t);
            }
            let sym = t.sym();
            if self.in_if {
                match t.text() {
                    "defined" => return Some(self.do_defined(&t)),
                    _ => {
                        if let Some(v) = self.do_has(&t) {
                            return Some(v);
                        }
                    }
                }
            }
            if sym == self.sym_pragma {
                if let Some(p) = self.do_pragma_op(&t) {
                    return Some(p);
                }
                return Some(t);
            }
            let Some(m) = self.macro_of(sym) else { return Some(t) };
            if self.is_disabled(sym) {
                t.set_noexpand();
                return Some(t);
            }
            if let Some(b) = m.builtin {
                let mut r = self.builtin(b, &t);
                r.set_space(t.space());
                r.set_bol(t.bol());
                self.pending.push(r);
                continue;
            }
            if !m.func {
                let mut out = self.take_buf();
                self.substitute(&m, &t, &Args::default(), &mut out);
                self.push_expansion(&out, &t, sym);
                self.give_buf(out);
                continue;
            }
            let mut args = self.take_args();
            if self.invocation(&t, &m, &mut args) {
                let mut out = self.take_buf();
                self.substitute(&m, &t, &args, &mut out);
                self.push_expansion(&out, &t, sym);
                self.give_buf(out);
                self.give_args(args);
            } else {
                self.give_args(args);
                return Some(t);
            }
        }
    }

    /// Put an expansion on the stack, with the marker that ends it under it.
    fn push_expansion(&mut self, body: &[PpToken], name: &PpToken, sym: Sym) {
        if body.is_empty() {
            self.carry_space |= name.space();
            self.carry_bol |= name.bol();
        }
        self.disable(sym);
        self.pending.push(PpToken::from_sym(Kind::EndMacro, sym, name.loc()));
        self.pending.extend(body.iter().rev());
        if !body.is_empty() {
            let f = self.pending.last_mut().unwrap();
            f.set_space(name.space());
            f.set_bol(name.bol());
        }
    }

    fn take_buf(&mut self) -> Vec<PpToken> {
        self.buf_pool.pop().unwrap_or_default()
    }

    fn give_buf(&mut self, mut v: Vec<PpToken>) {
        v.clear();
        self.buf_pool.push(v);
    }

    fn take_args(&mut self) -> Args {
        self.args_pool.pop().unwrap_or_default()
    }

    fn give_args(&mut self, mut a: Args) {
        a.clear();
        self.args_pool.push(a);
    }

    /// Expand a list of tokens on their own, as for a macro argument, adding
    /// the result to `out`.
    pub(crate) fn expand_into(&mut self, input: &[PpToken], out: &mut Vec<PpToken>) {
        let mut stack = self.take_buf();
        stack.extend(input.iter().rev());
        std::mem::swap(&mut self.pending, &mut stack);
        let fe = std::mem::replace(&mut self.file_enabled, false);
        while let Some(t) = self.next_output() {
            out.push(t);
        }
        self.file_enabled = fe;
        std::mem::swap(&mut self.pending, &mut stack);
        self.give_buf(stack);
    }

    /// `expand_into`, for the callers that want a new vector.
    pub(crate) fn expand_list(&mut self, toks: Vec<PpToken>) -> Vec<PpToken> {
        let mut out = Vec::new();
        self.expand_into(&toks, &mut out);
        out
    }

    /// A token from what is pending or the file, with no directives.
    pub(crate) fn read_raw(&mut self) -> Option<PpToken> {
        if let Some(t) = self.pop_pending() {
            return Some(t);
        }
        if !self.file_enabled {
            return None;
        }
        self.read_file(true)
    }

    /// Is the next token `(`? Ends of expansions in the way are passed.
    fn peek_lparen(&mut self) -> bool {
        while let Some(t) = self.pending.last() {
            if t.kind() == Kind::EndMacro {
                let s = t.sym();
                self.pending.pop();
                self.enable(s);
                continue;
            }
            return t.is("(");
        }
        if !self.file_enabled {
            return false;
        }
        let Some(fr) = self.frames.last() else { return false };
        let mut p = fr.pos;
        while p < fr.toks.len() && fr.toks[p].kind() == Kind::Newline {
            p += 1;
        }
        p < fr.toks.len() && fr.toks[p].is("(")
    }

    /// If the function-like macro `name` is followed by `(`, read the
    /// arguments into `args` and say so.
    fn invocation(&mut self, name: &PpToken, m: &Macro, args: &mut Args) -> bool {
        if !self.peek_lparen() {
            return false;
        }
        while let Some(t) = self.read_raw() {
            if t.kind() != Kind::Newline {
                break;
            }
        }
        let np = m.params.len();
        let mut start = 0u32;
        let mut count = 0usize;
        let mut depth = 1;
        let mut newline = false;
        loop {
            let Some(mut t) = self.read_raw() else {
                self.error(name.loc(), format!("unterminated argument list invoking macro \"{}\"", name.text()));
                return false;
            };
            if t.kind() == Kind::Newline {
                newline = true;
                continue;
            }
            if newline {
                t.set_space(true);
                newline = false;
            }
            t.set_bol(false);
            if t.is("(") {
                depth += 1;
            } else if t.is(")") {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            } else if t.is(",") && depth == 1 && (!m.variadic || count < np) {
                args.ranges.push((start, args.toks.len() as u32));
                start = args.toks.len() as u32;
                count += 1;
                continue;
            }
            args.toks.push(t);
        }
        args.ranges.push((start, args.toks.len() as u32));
        count += 1;
        if m.variadic {
            if count == np {
                let e = args.toks.len() as u32;
                args.ranges.push((e, e));
                count += 1;
            }
            if count < np {
                self.error(name.loc(), format!("macro \"{}\" requires at least {} arguments, but only {} given", name.text(), np, count));
                return false;
            }
        } else {
            if np == 0 && count == 1 && args.ranges[0].0 == args.ranges[0].1 {
                args.ranges.clear();
                count = 0;
            }
            if count != np {
                let msg = if count < np {
                    format!("macro \"{}\" requires {} arguments, but only {} given", name.text(), np, count)
                } else {
                    format!("macro \"{}\" passed {} arguments, but takes just {}", name.text(), count, np)
                };
                self.error(name.loc(), msg);
                return false;
            }
        }
        true
    }

    /// Append the operand of the body at `i`: a stringized or substituted
    /// parameter, or the token itself. `raw` leaves the argument unexpanded
    /// (next to `##`). Returns the index after the operand.
    fn operand(&mut self, m: &Macro, body: &[PpToken], i: usize, args: &Args, ex: &mut Args, raw: bool, at: Loc, out: &mut Vec<PpToken>) -> usize {
        let t = &body[i];
        if m.func {
            if t.is_hash() && i + 1 < body.len() {
                if let Some(p) = m.param_index(&body[i + 1]) {
                    let mut s = stringize(args.get(p), t);
                    s.set_loc(at);
                    out.push(s);
                    return i + 2;
                }
            }
            if let Some(p) = m.param_index(t) {
                let first = out.len();
                if raw {
                    let a = args.get(p);
                    if a.is_empty() {
                        out.push(placemarker(t));
                    } else {
                        out.extend_from_slice(a);
                    }
                } else {
                    if ex.ranges.len() <= p {
                        ex.ranges.resize(p + 1, UNSET);
                    }
                    if ex.ranges[p] == UNSET {
                        let s = ex.toks.len() as u32;
                        let a = args.get(p);
                        self.expand_into(a, &mut ex.toks);
                        ex.ranges[p] = (s, ex.toks.len() as u32);
                    }
                    let (a, b) = ex.ranges[p];
                    out.extend_from_slice(&ex.toks[a as usize..b as usize]);
                }
                if out.len() > first {
                    out[first].set_space(t.space());
                }
                return i + 1;
            }
        }
        let mut c = *t;
        c.set_loc(at);
        out.push(c);
        i + 1
    }

    /// Paste `out[at]` onto `out[at - 1]`.
    fn paste_at(&mut self, out: &mut Vec<PpToken>, at: usize, op: &PpToken) {
        let (l, r) = (out[at - 1], out[at]);
        if l.kind() == Kind::Placemarker {
            out[at - 1] = r;
            out.remove(at);
        } else if r.kind() == Kind::Placemarker {
            out.remove(at);
        } else {
            let text = format!("{}{}", l.text(), r.text());
            let (kind, len) = scan_token(text.as_bytes(), 0, false, self.opts.std.c23());
            if len == text.len() {
                let mut t = PpToken::new(kind, &text, l.loc());
                t.set_space(l.space());
                out[at - 1] = t;
                out.remove(at);
            } else {
                self.error(op.loc(), format!("pasting \"{}\" and \"{}\" does not give a valid preprocessing token", l.text(), r.text()));
                out[at].set_space(false);
            }
        }
    }

    /// The replacement of macro `m`, in `out`: parameters replaced, `#` and
    /// `##` done. It is not yet rescanned.
    fn substitute(&mut self, m: &Rc<Macro>, name: &PpToken, args: &Args, out: &mut Vec<PpToken>) {
        let np = m.params.len();
        let va_present = m.variadic && !args.get(np).is_empty();
        let tmp;
        let body: &[PpToken] = if m.has_va_opt {
            tmp = apply_va_opt(&m.body, va_present);
            &tmp
        } else {
            &m.body
        };
        let n = body.len();
        // Tokens of the body are, for `__LINE__`, at the place the macro was used.
        let at = name.loc();
        let mut ex = self.take_args();
        let mut i = 0;
        while i < n {
            let extent = if m.func && body[i].is_hash() && i + 1 < n && m.param_index(&body[i + 1]).is_some() { i + 2 } else { i + 1 };
            let follows_paste = extent < n && body[extent].is_hashhash();
            let mut j = self.operand(m, body, i, args, &mut ex, follows_paste, at, out);
            while j < n && body[j].is_hashhash() {
                let hh = body[j];
                j += 1;
                if j >= n {
                    break;
                }
                let rhs_is_va = m.variadic && m.param_index(&body[j]) == Some(np);
                let mark = out.len();
                j = self.operand(m, body, j, args, &mut ex, true, at, out);
                if rhs_is_va && mark > 0 && out[mark - 1].is(",") {
                    if !va_present {
                        out.truncate(mark);
                        out.pop();
                    }
                    continue;
                }
                if mark > 0 && mark < out.len() {
                    self.paste_at(out, mark, &hh);
                }
            }
            i = j;
        }
        self.give_args(ex);
        out.retain(|t| t.kind() != Kind::Placemarker);
        if let Some(f) = out.first_mut() {
            f.set_space(name.space());
        }
        for t in out.iter_mut() {
            t.set_bol(false);
        }
    }

    fn builtin(&mut self, b: Builtin, t: &PpToken) -> PpToken {
        let loc = t.loc();
        match b {
            Builtin::Line => PpToken::new(Kind::Number, &t.loc().line.to_string(), loc),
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
        let mut t = self.pop_pending();
        let paren = t.as_ref().map_or(false, |x| x.is("("));
        if paren {
            t = self.pop_pending();
        }
        let v = match &t {
            Some(x) if x.kind() == Kind::Ident => self.is_defined(&x.text()),
            _ => {
                self.error(at.loc(), "operator \"defined\" requires an identifier");
                false
            }
        };
        if paren && !self.pop_pending().map_or(false, |x| x.is(")")) {
            self.error(at.loc(), "missing ')' after \"defined\"");
        }
        PpToken::new(Kind::Number, if v { "1" } else { "0" }, at.loc())
    }

    /// The tokens inside a parenthesis group that starts the pending tokens.
    fn paren_group(&mut self, at: &PpToken) -> Option<Vec<PpToken>> {
        let first = self.pop_pending();
        if !first.as_ref().map_or(false, |t| t.is("(")) {
            self.error(at.loc(), format!("missing '(' after \"{}\"", at.text()));
            return None;
        }
        let mut depth = 1;
        let mut v = Vec::new();
        loop {
            let Some(t) = self.pop_pending() else {
                self.error(at.loc(), format!("missing ')' after \"{}\"", at.text()));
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
        let kind = match &*at.text() {
            "__has_include" | "__has_include_next" => "include",
            "__has_attribute" | "__has_cpp_attribute" => "attribute",
            "__has_c_attribute" => "c_attribute",
            "__has_builtin" => "builtin",
            "__has_embed" if self.opts.std.embed() => "embed",
            _ => return None,
        };
        let group = self.paren_group(at)?;
        let value: String = if kind == "embed" {
            self.has_embed(&group, at.loc()).to_string()
        } else if kind == "include" {
            match self.include_target(&group) {
                Some((name, angled)) => {
                    let next = at.text() == "__has_include_next";
                    if self.resolve_include(&name, angled, next).is_some() { "1".into() } else { "0".into() }
                }
                None => {
                    self.error(at.loc(), format!("operator \"{}\" requires a header-name", at.text()));
                    "0".into()
                }
            }
        } else {
            let name: String = group.iter().map(|t| &*t.text()).collect::<String>();
            self.has_value(kind, &name)
        };
        Some(PpToken::new(Kind::Number, &value, at.loc()))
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
            if t.kind() == Kind::Newline {
                continue;
            }
            got.push(t);
            if got.len() == 3 {
                ok = got[0].is("(") && got[1].kind() == Kind::Str && got[2].is(")");
                break;
            }
            let k = got.len() - 1;
            if (k == 0 && !got[0].is("(")) || (k == 1 && got[1].kind() != Kind::Str) {
                break;
            }
        }
        if !ok {
            for t in got.into_iter().rev() {
                self.pending.push(t);
            }
            return None;
        }
        let s = &got[1].text();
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
        let toks = lex_line(&text, at.loc().file, self.opts.std.dialect());
        let mut p = self.pragma_token(&toks, at.loc());
        p.set_bol(true);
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
