//! Directives: `#define`, conditionals, `#include`, `#line`, `#pragma`.

use super::eval;
use super::sym::Sym;
use super::{Cond, Frame, Macro, Preprocessor};
use super::token::{PpToken, lex};
use crate::lexer::Kind;
use crate::source::Loc;
use std::path::{Path, PathBuf};
use std::rc::Rc;

impl Preprocessor {
    /// The rest of the line after the directive's `#`, with its `Newline` consumed.
    fn read_line(&mut self) -> Vec<PpToken> {
        let fr = self.frames.last_mut().unwrap();
        let mut v = Vec::new();
        while fr.pos < fr.toks.len() {
            let t = fr.toks[fr.pos];
            fr.pos += 1;
            if t.kind() == Kind::Newline {
                fr.last_nl = t.loc().line;
                break;
            }
            v.push(t);
        }
        v
    }

    /// Carry out the directive whose `#` is `hash`. A `#pragma` that is
    /// passed on comes back as a token.
    pub(crate) fn directive(&mut self, hash: PpToken) -> Option<PpToken> {
        let line = self.read_line();
        let loc = hash.loc();
        let first = line.first()?;
        if first.kind() == Kind::Number {
            self.linemarker(&line, loc);
            return None;
        }
        if first.kind() != Kind::Ident {
            self.error(loc, format!("invalid preprocessing directive #{}", first.text()));
            return None;
        }
        let name = first.text();
        let rest = &line[1..];
        match name {
            "define" => self.define_macro(rest, loc),
            "undef" => match rest.first() {
                Some(t) if t.kind() == Kind::Ident => {
                    self.remove_macro(t.sym());
                }
                _ => self.error(loc, "macro names must be identifiers"),
            },
            "include" | "include_next" | "import" => self.do_include(rest, name == "include_next", loc),
            "if" => {
                let v = self.eval_if(rest, loc);
                self.begin_group(v, loc);
            }
            "ifdef" | "ifndef" => {
                let v = match rest.first() {
                    Some(t) if t.kind() == Kind::Ident => self.is_defined(t.text()) == (name == "ifdef"),
                    _ => {
                        self.error(loc, format!("no macro name given in #{} directive", name));
                        false
                    }
                };
                self.begin_group(v, loc);
            }
            "elif" | "else" | "endif" => self.active_branch(name, loc),
            "elifdef" | "elifndef" if self.opts.std.elifdef() => self.active_branch(name, loc),
            "line" => self.do_line(rest, loc),
            "error" => {
                let msg = join(rest);
                self.error(loc, format!("#error {}", msg));
            }
            "warning" => {
                let msg = join(rest);
                self.warn(loc, format!("#warning {}", msg));
            }
            "pragma" => return self.do_pragma(rest, loc),
            "ident" | "sccs" => {
                let mut t = PpToken::new(Kind::Pragma, &format!("#ident {}", join(rest)), loc);
                t.set_bol(true);
                return Some(t);
            }
            "assert" | "unassert" => self.warn(loc, format!("#{} is not supported", name)),
            "embed" if self.opts.std.embed() => self.do_embed(rest, loc),
            "embed" => self.error(loc, "#embed is a C23 directive (not in this mode)"),
            _ => self.error(loc, format!("invalid preprocessing directive #{}", name)),
        }
        None
    }

    // ---- #define ----

    pub(crate) fn define_macro(&mut self, line: &[PpToken], loc: Loc) {
        let Some(nt) = line.first() else {
            self.error(loc, "no macro name given in #define directive");
            return;
        };
        if nt.kind() != Kind::Ident {
            self.error(loc, "macro names must be identifiers");
            return;
        }
        if nt.text() == "defined" || nt.text().starts_with("__has_") && self.is_defined(nt.text()) {
            self.error(loc, format!("\"{}\" cannot be used as a macro name", nt.text()));
            return;
        }
        let name = nt.sym();
        let mut i = 1;
        let mut func = false;
        let mut params: Vec<Sym> = Vec::new();
        let mut variadic = false;
        let mut va_name: Sym = Sym::new("__VA_ARGS__");
        if line.get(1).map_or(false, |t| t.is("(") && !t.space()) {
            func = true;
            i = 2;
            if line.get(i).map_or(false, |t| t.is(")")) {
                i += 1;
            } else {
                loop {
                    let Some(t) = line.get(i) else {
                        self.error(loc, "missing ')' in macro parameter list");
                        return;
                    };
                    if t.is("...") {
                        variadic = true;
                        i += 1;
                        if !line.get(i).map_or(false, |x| x.is(")")) {
                            self.error(loc, "missing ')' in macro parameter list");
                            return;
                        }
                        i += 1;
                        break;
                    }
                    if t.kind() != Kind::Ident {
                        self.error(loc, format!("\"{}\" may not appear in macro parameter list", t.text()));
                        return;
                    }
                    let pname = t.sym();
                    i += 1;
                    if line.get(i).map_or(false, |x| x.is("...")) {
                        variadic = true;
                        va_name = pname;
                        i += 1;
                        if !line.get(i).map_or(false, |x| x.is(")")) {
                            self.error(loc, "missing ')' in macro parameter list");
                            return;
                        }
                        i += 1;
                        break;
                    }
                    if params.contains(&pname) {
                        self.error(loc, format!("duplicate macro parameter \"{}\"", pname.as_str()));
                        return;
                    }
                    params.push(pname);
                    match line.get(i) {
                        Some(x) if x.is(",") => i += 1,
                        Some(x) if x.is(")") => {
                            i += 1;
                            break;
                        }
                        _ => {
                            self.error(loc, "expected comma in macro parameter list");
                            return;
                        }
                    }
                }
            }
        }
        let mut body: Vec<PpToken> = line[i..].to_vec();
        for t in body.iter_mut() {
            t.set_bol(false);
        }
        if let Some(f) = body.first_mut() {
            f.set_space(false);
        }
        let has_va_opt = variadic && body.iter().any(|t| t.is_ident("__VA_OPT__"));
        let m = Macro { name, func, params, variadic, va_name, has_va_opt, body, builtin: None };
        if func {
            for k in 0..m.body.len() {
                if m.body[k].is_hash() && !m.body.get(k + 1).map_or(false, |t| m.param_index(t).is_some()) {
                    self.error(loc, "'#' is not followed by a macro parameter");
                    return;
                }
            }
        }
        if m.body.first().map_or(false, |t| t.is_hashhash()) || m.body.last().map_or(false, |t| t.is_hashhash()) {
            self.error(loc, "'##' cannot appear at either end of a macro expansion");
            return;
        }
        if let Some(old) = self.macro_of(name) {
            let same = old.builtin.is_none()
                && old.func == m.func
                && old.params == m.params
                && old.variadic == m.variadic
                && old.body.len() == m.body.len()
                && old.body.iter().zip(&m.body).all(|(a, b)| a.sym() == b.sym() && a.space() == b.space());
            if !same {
                // A constraint of 6.10.4: an error in ISO C, a warning in GNU C.
                if self.opts.std.gnu() {
                    self.warn(loc, format!("\"{}\" redefined", name.as_str()));
                } else {
                    self.error(loc, format!("\"{}\" redefined", name.as_str()));
                }
            }
        }
        self.set_macro(name, Rc::new(m));
    }

    // ---- conditionals ----

    fn eval_if(&mut self, line: &[PpToken], loc: Loc) -> bool {
        self.in_if = true;
        let toks = self.expand_list(line.to_vec());
        self.in_if = false;
        match eval::evaluate(&toks, self.opts.std.c23()) {
            Ok(v) => v.v != 0,
            Err(msg) => {
                self.error(loc, msg);
                false
            }
        }
    }

    fn begin_group(&mut self, taken: bool, loc: Loc) {
        self.conds.push(Cond { taken, seen_else: false, frame: self.frames.len(), loc });
        if !taken {
            self.skip_to_branch();
        }
    }

    /// Skip lines until the directive that ends the group: an `#elif` or
    /// `#else` if `branches`, or the `#endif`. Nested conditionals are
    /// skipped whole.
    fn skip_group(&mut self, branches: bool) -> Option<(&'static str, Vec<PpToken>)> {
        let mut depth = 0;
        let elifdef = self.opts.std.elifdef();
        loop {
            let fr = self.frames.last_mut()?;
            if fr.pos >= fr.toks.len() {
                return None;
            }
            let t = &fr.toks[fr.pos];
            let is_dir = t.bol() && t.is_hash();
            fr.pos += 1;
            if !is_dir {
                continue;
            }
            let line = self.read_line();
            let Some(name) = line.first().filter(|x| x.kind() == Kind::Ident).map(|x| x.text()) else { continue };
            match name {
                "if" | "ifdef" | "ifndef" => depth += 1,
                "endif" => {
                    if depth == 0 {
                        return Some((name, line));
                    }
                    depth -= 1;
                }
                "else" | "elif" if depth == 0 && branches => return Some((name, line)),
                "elifdef" | "elifndef" if depth == 0 && branches && elifdef => return Some((name, line)),
                _ => {}
            }
        }
    }

    /// The current group was false: find the branch to take, if any.
    fn skip_to_branch(&mut self) {
        loop {
            let Some((name, line)) = self.skip_group(true) else { return };
            let loc = line.first().map(|t| t.loc()).unwrap_or_default();
            match &*name {
                "endif" => {
                    self.conds.pop();
                    return;
                }
                "else" => {
                    let c = self.conds.last_mut().unwrap();
                    if c.seen_else {
                        self.error(loc, "#else after #else");
                    }
                    let c = self.conds.last_mut().unwrap();
                    c.seen_else = true;
                    c.taken = true;
                    return;
                }
                _ => {
                    if self.conds.last().map_or(false, |c| c.seen_else) {
                        self.error(loc, format!("#{} after #else", name));
                        continue;
                    }
                    let rest = &line[1..];
                    let v = match name {
                        "elif" => self.eval_if(rest, loc),
                        _ => match rest.first() {
                            Some(t) if t.kind() == Kind::Ident => self.is_defined(t.text()) == (name == "elifdef"),
                            _ => false,
                        },
                    };
                    if v {
                        self.conds.last_mut().unwrap().taken = true;
                        return;
                    }
                }
            }
        }
    }

    /// An `#elif`, `#else` or `#endif` met while the current group was active.
    fn active_branch(&mut self, name: &str, loc: Loc) {
        let depth = self.frames.len();
        if !self.conds.last().map_or(false, |c| c.frame == depth) {
            self.error(loc, format!("#{} without #if", name));
            return;
        }
        if name == "endif" {
            self.conds.pop();
            return;
        }
        if name == "else" {
            let c = self.conds.last_mut().unwrap();
            if c.seen_else {
                self.error(loc, "#else after #else");
            }
            self.conds.last_mut().unwrap().seen_else = true;
        } else if self.conds.last().map_or(false, |c| c.seen_else) {
            self.error(loc, format!("#{} after #else", name));
        }
        // A branch was taken, so skip the rest of the conditional, checking that
        // no `#elif` or second `#else` follows the `#else`.
        loop {
            let Some((n, line)) = self.skip_group(true) else { return };
            let l = line.first().map(|t| t.loc()).unwrap_or(loc);
            if n == "endif" {
                self.conds.pop();
                return;
            }
            if self.conds.last().map_or(false, |c| c.seen_else) {
                self.error(l, format!("#{} after #else", n));
            }
            if n == "else" {
                self.conds.last_mut().unwrap().seen_else = true;
            }
        }
    }

    // ---- #include ----

    /// The file named by the operands of `#include`: its name and whether
    /// it was written `<...>`.
    pub(crate) fn include_target(&mut self, toks: &[PpToken]) -> Option<(String, bool)> {
        let first = toks.first()?;
        let direct = |t: &PpToken| -> Option<(String, bool)> {
            match t.kind() {
                Kind::HeaderName => Some((t.text()[1..t.text().len() - 1].to_string(), true)),
                Kind::Str if t.text().starts_with('"') => Some((t.text()[1..t.text().len() - 1].to_string(), false)),
                _ => None,
            }
        };
        if let Some(r) = direct(first) {
            return Some(r);
        }
        let ex = self.expand_list(toks.to_vec());
        let f = ex.first()?;
        if let Some(r) = direct(f) {
            return Some(r);
        }
        if f.is("<") {
            let mut s = String::new();
            for t in &ex[1..] {
                if t.is(">") {
                    return Some((s, true));
                }
                if t.space() && !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(&t.text());
            }
        }
        None
    }

    /// Search for an include file. Returns the path as found and the index of
    /// the search directory it was found in.
    pub(crate) fn resolve_include(&self, name: &str, angled: bool, next: bool) -> Option<(PathBuf, Option<usize>)> {
        let p = Path::new(name);
        if p.is_absolute() {
            return p.is_file().then(|| (p.to_path_buf(), None));
        }
        let dirs: Vec<&PathBuf> = self.opts.include.iter().chain(self.opts.system.iter()).collect();
        let cur = self.frames.last();
        let mut start = 0;
        if next && cur.map_or(false, |f| f.dir_idx.is_some()) {
            start = cur.unwrap().dir_idx.unwrap() + 1;
        } else if !angled {
            if let Some(fr) = cur {
                if let Some(parent) = Path::new(&*fr.name).parent() {
                    let c = parent.join(name);
                    if c.is_file() {
                        // The includer's directory counts as the search directory it is, so
                        // that an `#include_next` in the file goes on from there.
                        let here = std::fs::canonicalize(if parent.as_os_str().is_empty() { Path::new(".") } else { parent }).ok();
                        let idx = here.and_then(|h| self.canon_dirs.iter().position(|d| *d == h));
                        return Some((c, idx));
                    }
                }
            }
            for d in &self.opts.iquote {
                let c = d.join(name);
                if c.is_file() {
                    return Some((c, None));
                }
            }
        }
        for (k, d) in dirs.iter().enumerate().skip(start) {
            let c = d.join(name);
            if c.is_file() {
                return Some((c, Some(k)));
            }
        }
        // A header of C23 the system's compiler does not have yet: ours.
        if !next && builtin_header(name).is_some() {
            return Some((PathBuf::from(BUILTIN_DIR).join(name), None));
        }
        None
    }

    fn do_include(&mut self, rest: &[PpToken], next: bool, loc: Loc) {
        let Some((name, angled)) = self.include_target(rest) else {
            self.error(loc, "#include expects \"FILENAME\" or <FILENAME>");
            return;
        };
        let Some((path, idx)) = self.resolve_include(&name, angled, next) else {
            self.error(loc, format!("{}: No such file or directory", name));
            return;
        };
        if self.frames.len() >= 200 {
            self.error(loc, "#include nested depth 200 exceeds maximum");
            return;
        }
        let shown = path.to_string_lossy().into_owned();
        self.push_file(path, idx, loc, &shown);
    }

    /// The parts of an `#embed` or `__has_embed`: the resource, and the embed parameters
    /// (`limit(n)`, `prefix(...)`, `suffix(...)`, `if_empty(...)`, each with its tokens).
    fn embed_parts(&mut self, toks: &[PpToken], loc: Loc) -> Option<(PathBuf, EmbedParams)> {
        let first = toks.first()?;
        // The resource name is the first token (a string or header name), or a macro that gives one.
        let (name, angled, used) = match first.kind() {
            Kind::HeaderName | Kind::Str => match self.include_target(&toks[..1]) {
                Some((n, a)) => (n, a, 1),
                None => return None,
            },
            _ => {
                self.error(loc, "#embed expects \"FILENAME\" or <FILENAME>");
                return None;
            }
        };
        let mut params = EmbedParams::default();
        let mut i = used;
        while i < toks.len() {
            if toks[i].kind() != Kind::Ident {
                self.error(loc, format!("unexpected `{}` in the embed parameters", toks[i].text()));
                return None;
            }
            let mut pname = toks[i].text().to_string();
            i += 1;
            let mut vendor = false;
            if i + 1 < toks.len() && toks[i].is("::") && toks[i + 1].kind() == Kind::Ident {
                vendor = true;
                pname = format!("{}::{}", pname, toks[i + 1].text());
                i += 2;
            }
            // The tokens between the parentheses, if there are any.
            let mut body: Vec<PpToken> = Vec::new();
            let mut has_parens = false;
            if i < toks.len() && toks[i].is("(") {
                has_parens = true;
                let mut depth = 0;
                while i < toks.len() {
                    if toks[i].is("(") {
                        depth += 1;
                        if depth == 1 {
                            i += 1;
                            continue;
                        }
                    } else if toks[i].is(")") {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    body.push(toks[i]);
                    i += 1;
                }
            }
            let plain = pname.trim_start_matches("__").trim_end_matches("__");
            match (vendor, plain) {
                (false, "limit") => {
                    let ex = self.expand_list(body);
                    match eval::evaluate(&ex, true) {
                        Ok(v) if v.v >= 0 => params.limit = Some(v.v as u64),
                        _ => {
                            self.error(loc, "the limit of #embed is a non-negative constant expression");
                            return None;
                        }
                    }
                }
                (false, "prefix") => params.prefix = body,
                (false, "suffix") => params.suffix = body,
                (false, "if_empty") => params.if_empty = body,
                (false, _) => {
                    self.error(loc, format!("unknown #embed parameter `{}`", pname));
                    return None;
                }
                // A parameter of an implementation we do not know: it is ignored.
                (true, _) => {
                    let _ = has_parens;
                }
            }
        }
        let path = self.resolve_include(&name, angled, false).map(|p| p.0).unwrap_or_default();
        params.found = !path.as_os_str().is_empty();
        Some((path, params))
    }

    /// The bytes of the resource an `#embed` reads: at most `limit` of the file.
    fn embed_bytes(&mut self, path: &Path, params: &EmbedParams, loc: Loc) -> Option<Vec<u8>> {
        match std::fs::read(path) {
            Ok(mut b) => {
                if let Some(n) = params.limit {
                    b.truncate(n as usize);
                }
                Some(b)
            }
            Err(e) => {
                self.error(loc, format!("{}: {}", path.display(), e));
                None
            }
        }
    }

    /// `#embed "file" parameters`: the bytes of the file as `a, b, c`, with the `prefix` and `suffix`
    /// if there are any, or the `if_empty` tokens if there are none.
    fn do_embed(&mut self, rest: &[PpToken], loc: Loc) {
        let Some((path, params)) = self.embed_parts(rest, loc) else { return };
        if !params.found {
            self.error(loc, "#embed: No such file or directory");
            return;
        }
        let Some(bytes) = self.embed_bytes(&path, &params, loc) else { return };
        let mut out: Vec<PpToken> = Vec::new();
        if bytes.is_empty() {
            out.extend(params.if_empty.iter().copied());
        } else {
            out.extend(params.prefix.iter().copied());
            for (k, b) in bytes.iter().enumerate() {
                if k > 0 {
                    out.push(PpToken::new(Kind::Punct, ",", loc));
                }
                out.push(PpToken::new(Kind::Number, &b.to_string(), loc));
            }
            out.extend(params.suffix.iter().copied());
        }
        // Read before anything else, and macro-expanded as they are read.
        self.pending.extend(out.into_iter().rev());
    }

    /// `__has_embed`: 0 if there is no such resource, 2 if it is empty (or `limit(0)`), else 1.
    pub(crate) fn has_embed(&mut self, group: &[PpToken], loc: Loc) -> u8 {
        let Some((path, params)) = self.embed_parts(group, loc) else { return 0 };
        if !params.found {
            return 0;
        }
        match std::fs::metadata(&path) {
            Ok(m) if m.len() == 0 || params.limit == Some(0) => 2,
            Ok(_) => 1,
            Err(_) => 0,
        }
    }

    /// Start reading `path`, which was found in search directory `idx`.
    pub(crate) fn push_file(&mut self, path: PathBuf, idx: Option<usize>, loc: Loc, shown: &str) {
        let canon = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if self.once.contains(&canon) {
            return;
        }
        if let Some(Some(g)) = self.guards.get(&canon) {
            if self.macro_of(*g).is_some() {
                return;
            }
        }
        let (_, toks) = if let Some(c) = self.cache.get(&canon) {
            c.clone()
        } else {
            let own = path.strip_prefix(BUILTIN_DIR).ok().and_then(|n| builtin_header(&n.to_string_lossy()));
            let bytes = match own.map(|t| Ok(t.as_bytes().to_vec())).unwrap_or_else(|| std::fs::read(&path)) {
                Ok(b) => b,
                Err(e) => {
                    self.error(loc, format!("{}: {}", shown, e));
                    return;
                }
            };
            let Some(id) = self.new_file(shown, loc) else { return };
            let toks = Rc::new(lex(&String::from_utf8_lossy(&bytes), id, self.opts.std.dialect()));
            self.guards.insert(canon.clone(), detect_guard(&toks));
            self.cache.insert(canon.clone(), (id, toks.clone()));
            (id, toks)
        };
        self.frames.push(Frame { toks, pos: 0, name: shown.into(), canon: Some(canon), dir_idx: idx, line_delta: 0, last_nl: 0 });
    }

    // ---- #line ----

    fn do_line(&mut self, rest: &[PpToken], loc: Loc) {
        self.in_if = false;
        let toks = self.expand_list(rest.to_vec());
        let Some(n) = toks.first().filter(|t| t.kind() == Kind::Number).and_then(|t| t.text().parse::<i64>().ok()) else {
            self.error(loc, "#line directive requires a simple digit sequence");
            return;
        };
        if (n == 0 || n > 2147483647) && !self.opts.std.gnu() {
            self.error(loc, "line number out of range");
            return;
        }
        let name = toks.get(1).filter(|t| t.kind() == Kind::Str).map(|t| unquote(&t.text()));
        self.set_line(n, name);
    }

    /// `# 33 "file" flags`, as in preprocessed output.
    fn linemarker(&mut self, line: &[PpToken], loc: Loc) {
        let Some(n) = line[0].text().parse::<i64>().ok() else {
            self.error(loc, format!("\"{}\" after # is not a positive integer", line[0].text()));
            return;
        };
        let name = line.get(1).filter(|t| t.kind() == Kind::Str).map(|t| unquote(&t.text()));
        self.set_line(n, name);
    }

    fn set_line(&mut self, n: i64, name: Option<String>) {
        let fr = self.frames.last_mut().unwrap();
        fr.line_delta = n - (fr.last_nl as i64 + 1);
        if let Some(nm) = name {
            fr.name = nm.as_str().into();
        }
    }

    // ---- #pragma ----

    pub(crate) fn pragma_token(&mut self, toks: &[PpToken], loc: Loc) -> PpToken {
        let mut s = String::from("#pragma");
        for (i, t) in toks.iter().enumerate() {
            if i == 0 || t.space() {
                s.push(' ');
            }
            s.push_str(&t.text());
        }
        let mut p = PpToken::new(Kind::Pragma, &s, loc);
        p.set_bol(true);
        p
    }

    fn do_pragma(&mut self, rest: &[PpToken], loc: Loc) -> Option<PpToken> {
        let first = rest.first();
        match first.map(|t| t.text()) {
            Some("once") => {
                if let Some(c) = self.frames.last().and_then(|f| f.canon.clone()) {
                    self.once.insert(c);
                }
                return None;
            }
            // Accepted and not passed on, as `gcc -E` does.
            Some("GCC") if matches!(rest.get(1).map(|t| t.text()), Some("system_header") | Some("poison") | Some("dependency")) => return None,
            Some("push_macro") | Some("pop_macro") => {
                let push = first.unwrap().text() == "push_macro";
                let arg = rest.get(2).filter(|t| t.kind() == Kind::Str).map(|t| unquote(&t.text()));
                if let Some(n) = arg {
                    let key = Sym::new(&n);
                    if push {
                        let cur = self.macro_of(key);
                        self.pushed.entry(key).or_default().push(cur);
                    } else if let Some(old) = self.pushed.get_mut(&key).and_then(|v| v.pop()) {
                        match old {
                            Some(m) => self.set_macro(key, m),
                            None => {
                                self.remove_macro(key);
                            }
                        }
                    }
                }
                return None;
            }
            _ => {}
        }
        Some(self.pragma_token(rest, loc))
    }
}

fn join(toks: &[PpToken]) -> String {
    let mut s = String::new();
    for (i, t) in toks.iter().enumerate() {
        if i > 0 && t.space() {
            s.push(' ');
        }
        s.push_str(&t.text());
    }
    s
}

fn unquote(s: &str) -> String {
    let inner = s.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(s);
    let mut out = String::new();
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            if let Some(n) = it.next() {
                out.push(n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// If the whole file is `#ifndef X ... #endif` with nothing outside, return
/// `X`: including the file again is a no-op while `X` is defined.
fn detect_guard(toks: &[PpToken]) -> Option<Sym> {
    let mut i = 0;
    let mut state = 0; // 0: before #ifndef, 1: inside, 2: after the matching #endif
    let mut depth = 0;
    let mut guard: Option<Sym> = None;
    while i < toks.len() {
        let t = &toks[i];
        if t.kind() == Kind::Newline {
            i += 1;
            continue;
        }
        if t.bol() && t.is_hash() {
            let mut j = i + 1;
            let mut line = Vec::new();
            while j < toks.len() && toks[j].kind() != Kind::Newline {
                line.push(&toks[j]);
                j += 1;
            }
            i = j;
            let name = line.first().filter(|x| x.kind() == Kind::Ident).map(|x| x.text());
            match (state, name) {
                (0, Some("ifndef")) if line.len() == 2 && line[1].kind() == Kind::Ident => {
                    guard = Some(line[1].sym());
                    state = 1;
                    depth = 1;
                }
                (0, _) => return None,
                (1, Some("if")) | (1, Some("ifdef")) | (1, Some("ifndef")) => depth += 1,
                (1, Some("endif")) => {
                    depth -= 1;
                    if depth == 0 {
                        state = 2;
                    }
                }
                (2, _) => return None,
                _ => {}
            }
            continue;
        }
        if state != 1 {
            return None;
        }
        i += 1;
    }
    if state == 2 { guard } else { None }
}

/// Where the headers of our own are said to be.
const BUILTIN_DIR: &str = "<epitome>";

/// The text of the headers the compiler has itself: C23's `<stdbit.h>` and `<stdckdint.h>`, which
/// GCC 13's library does not have.
fn builtin_header(name: &str) -> Option<&'static str> {
    match name {
        "stdbit.h" => Some(include_str!("../include/stdbit.h")),
        "stdckdint.h" => Some(include_str!("../include/stdckdint.h")),
        _ => None,
    }
}

/// What the parameters of an `#embed` say.
#[derive(Default)]
struct EmbedParams {
    limit: Option<u64>,
    prefix: Vec<PpToken>,
    suffix: Vec<PpToken>,
    if_empty: Vec<PpToken>,
    found: bool,
}
