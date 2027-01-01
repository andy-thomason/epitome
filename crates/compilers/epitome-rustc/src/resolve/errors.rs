//! The errors of names that do not resolve: a path (E0425, E0423, E0433)
//! or an import (E0432).

use super::paths::segments;
use super::{DefKind, ImportKind, ModId, Ns, Res, Resolver};
use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::{FastMap, FastSet};
use crate::lexer::Edition;
use crate::session::{ParsedCrate, Session};

impl Session {
    /// The lines `impl` items start on, per file of `only`.
    pub fn impl_lines(&self, crates: &[ParsedCrate<'_>], only: &[u32]) -> FastMap<(u32, String), Vec<usize>> {
        let mut lines: FastMap<(u32, String), Vec<usize>> = FastMap::default();
        for &k in only {
            for file in &crates[k as usize].files {
                let ast = &file.ast;
                let mut stack = vec![ast.root];
                while let Some(n) = stack.pop() {
                    stack.extend_from_slice(ast.children(n));
                    if ast.kind(n) != Kind::Impl || !ast.is_original(n) {
                        continue;
                    }
                    let Some(a) = ast.tokens_of(n).first() else { continue };
                    if let Some(x) = self.sources.find(a.0).map(|s| s.locate(a.0)) {
                        lines.entry((k, x.name)).or_default().push(x.line as usize);
                    }
                }
            }
        }
        lines
    }

    /// The line spans of the functions written in each file of crates `only`
    /// (an error in another function does not spoil a body's inference).
    pub fn fn_spans(&self, crates: &[ParsedCrate<'_>], only: &[u32]) -> FastMap<(u32, String), Vec<(usize, usize)>> {
        let mut spans: FastMap<(u32, String), Vec<(usize, usize)>> = FastMap::default();
        for &k in only {
            for file in &crates[k as usize].files {
                let ast = &file.ast;
                let mut stack = vec![ast.root];
                while let Some(n) = stack.pop() {
                    stack.extend_from_slice(ast.children(n));
                    if ast.kind(n) != Kind::Fn || !ast.is_original(n) {
                        continue;
                    }
                    let toks = ast.tokens_of(n);
                    let (Some(a), Some(b)) = (toks.first(), toks.last()) else { continue };
                    if let (Some(x), Some(y)) = (self.sources.find(a.0).map(|s| s.locate(a.0)), self.sources.find(b.0).map(|s| s.locate(b.0))) {
                        spans.entry((k, x.name)).or_default().push((x.line as usize, y.line as usize));
                    }
                }
            }
        }
        spans
    }

    /// `found` (type checking's errors) with the names of the crates
    /// `only` that do not resolve. Where a name does not, what type
    /// checking makes of that line is not reported.
    pub fn with_name_diagnostics(&self, mut found: Vec<Diagnostic>, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, only: &[u32]) -> Vec<Diagnostic> {
        let names = self.name_diagnostics(crates, r, only);
        // The last column of a name that fails on each line: what type checking
        // finds from there on (the arguments of a call to it) stands.
        let mut last: FastMap<(u32, &str, usize), usize> = FastMap::default();
        for d in &names {
            let e = last.entry((d.krate, d.file.as_str(), d.line)).or_insert(0);
            *e = (*e).max(d.col as usize);
        }
        // (The first: what is said before it on its line does not depend on it.)
        let mut first: FastMap<(u32, &str, usize), usize> = FastMap::default();
        for d in &names {
            let e = first.entry((d.krate, d.file.as_str(), d.line)).or_insert(usize::MAX);
            *e = (*e).min(d.col as usize);
        }
        // (What is said before a name, and not of a type or path that holds it: only an
        // `=` or `;` lies between, as in `static S: Sync = Name::new();`.)
        let apart = |crates: &[ParsedCrate<'_>], d: &Diagnostic, f: usize| -> bool {
            let Some(file) = crates[d.krate as usize].files.iter().find(|x| x.path.to_string_lossy() == d.file.as_str()) else { return true };
            let Some(line) = file.source.text.lines().nth(d.line.saturating_sub(1) as usize) else { return true };
            let (a, b) = (d.col as usize - 1, f.saturating_sub(1));
            line.get(a..b.min(line.len())).is_none_or(|mid| mid.contains(['=', ';']) && !mid.contains(['<', '[', '(', ',']) || mid.contains(" where ") || mid.trim_end().ends_with('(') && mid.contains("::"))
        };
        // (And it is the resolver that says what does not resolve.)
        found.retain(|d| {
            d.kind != ErrorKind::UnresolvedPath
                && last.get(&(d.krate, d.file.as_str(), d.line)).is_none_or(|&c| d.code == crate::error::Code::E0061 || d.kind == ErrorKind::CondNotBool || d.code == crate::error::Code::E0308 && d.col as usize > c + 3 || d.code == crate::error::Code::E0599 && d.col as usize > c || d.code == crate::error::Code::E0277 && first.get(&(d.krate, d.file.as_str(), d.line)).is_some_and(|&f| (d.col as usize) < f && apart(crates, d, f)))
        });
        let named: FastSet<u32> = names.iter().map(|d| d.krate).collect();
        found.extend(names);
        // "Type annotations needed" is not said once something else is
        // wrong: a name that does not resolve (found before any body is
        // checked), or an error earlier in the file.
        let others: Vec<(u32, String, usize, u32)> =
            found.iter().filter(|d| !matches!(d.code, crate::error::Code::E0282 | crate::error::Code::E0061 | crate::error::Code::E0530)).map(|d| (d.krate, d.file.clone(), d.line, d.col as u32)).collect();
        let spans = self.fn_spans(crates, only);
        let all = found.clone();
        found.retain(|d| {
            if d.code != crate::error::Code::E0282 {
                return true;
            }
            // (A type found unknown where it must be known is said when met.)
            if matches!(d.kind, ErrorKind::FieldOfUnknown | ErrorKind::IndexOfUnknown | ErrorKind::TupleRestOfUnknown | ErrorKind::DerefOfUnknown) {
                return !named.contains(&d.krate);
            }
            let line = d.line as usize;
            let inner = spans.get(&(d.krate, d.file.clone())).and_then(|v| v.iter().filter(|s| s.0 <= line && line <= s.1).min_by_key(|s| s.1 - s.0));
            match inner {
                Some(&(a, b)) => {
                    !others.iter().any(|o| o.0 == d.krate && o.1 == d.file && a <= o.2 && o.2 <= b)
                        && !all.iter().any(|o| o.krate == d.krate && o.file == d.file && o.line <= line && !(a <= o.line && o.line <= b)
                            // (What is wrong in another function is not this one's.)
                            && !(o.code == crate::error::Code::E0277 && spans.get(&(o.krate, o.file.clone())).is_some_and(|v| v.iter().any(|s| s.0 <= o.line && o.line <= s.1 && !(s.0 <= line && line <= s.1))))
                            && !matches!(o.code, crate::error::Code::E0308 | crate::error::Code::E0282 | crate::error::Code::E0658) && o.kind != ErrorKind::UnresolvedPath && !crate::typeck::is_name_error(o.code))
                }
                None => !named.contains(&d.krate) && !others.iter().any(|o| o.0 == d.krate && o.1 == d.file && (o.2, o.3) <= (d.line, d.col as u32)),
            }
        });
        found
    }

    /// E0601: a program (not a library, a test harness or a `no_main` crate)
    /// with no `main` at its root.
    pub fn main_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for &k in only {
            let Some(file) = crates[k as usize].files.first() else { continue };
            let text = std::fs::read_to_string(&file.path).unwrap_or_default();
            let special = ["crate_type", "crate-type", "no_main", "no_core", "no_std", "#[start]", "--test", "proc-macro", "no_mangle", "rustc_main", "lang = \"start\"", "-Zcrate-attr", "#![test_runner", "#[test]", "extern \"C\" fn main"];
            if special.iter().any(|s| text.contains(s)) {
                continue;
            }
            let root = r.roots[k as usize];
            if r.lookup(root, "main", Ns::Value, root).is_none() {
                // (At the end of the crate.)
                let ast = &file.ast;
                let len = ast.tokens_of(ast.root).len();
                let tok = len.checked_sub(1).map(|j| ast.token_origin(ast.node(ast.root).first as usize + j).0);
                match tok.and_then(|t| self.sources.find(t).map(|s| s.locate(t))) {
                    Some(at) => {
                        let kind = ErrorKind::MainNotFound;
                        out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                    }
                    // (A crate with no tokens: after its last comment.)
                    None => {
                        let at = file.source.locate(&file.source.text[file.source.text.trim_end().len()..]);
                        let kind = ErrorKind::MainNotFound;
                        out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                    }
                }
            }
        }
        out
    }

    /// The names of the crates `only` that do not resolve. A name an import
    /// that failed would have bound is not reported again.
    pub fn name_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        // Those of a macro's body: one for each time it is expanded.
        let mut expanded = Vec::new();
        for &k in only {
            // What failed imports would have bound; whether a glob failed.
            let mut unbound: FastSet<&str> = FastSet::default();
            // (Those of a function's own `use`, which a path through a module does not see.)
            let mut unbound_local: FastSet<(u32, &str)> = FastSet::default();
            // (And where: a module's own names are not those of another.)
            let mut unbound_in: FastSet<(usize, &str)> = FastSet::default();
            let mut glob = false;
            let mut failed: Vec<usize> = r.failed_imports.iter().copied().filter(|&i| r.imports[i].krate == k).collect();
            failed.sort_unstable();
            // `use self::*;` fails too (typeck says so): what it might have bound is unknown.
            for imp in r.imports.iter().filter(|imp| imp.krate == k && matches!(imp.kind, ImportKind::Glob)) {
                if let Some((mut at, used)) = r.path_start(&imp.path, imp.rooted, imp.module, k, imp.edition) {
                    let mut found = true;
                    for &s in imp.path.get(used..).unwrap_or_default() {
                        match r.lookup(at, s, Ns::Type, imp.module).and_then(|x| r.module_of_res(&x)) {
                            Some(m) => at = m,
                            None => found = false,
                        }
                    }
                    glob |= found && at == imp.module;
                }
            }
            for &i in &failed {
                match r.imports[i].kind {
                    ImportKind::Single(n) => {
                        if r.modules[r.imports[i].module.0 as usize].block {
                            unbound_local.insert((r.imports[i].module.0, n));
                        } else {
                            unbound.insert(n);
                            unbound_in.insert((r.modules[r.imports[i].module.0 as usize].normal.0 as usize, n));
                        }
                    }
                    // (One of a module that is not there says that, and leaves no names unknown.)
                    ImportKind::Glob => {
                        let imp = &r.imports[i];
                        let first = imp.path.first().copied().unwrap_or("");
                        let lost = imp.path.len() > 1
                            && !matches!(first, "crate" | "self" | "super" | "Self" | "")
                            && !imp.rooted
                            && r.path_start(&imp.path, imp.rooted, imp.module, k, imp.edition).is_none_or(|(_, used)| used == 0)
                            && r.lookup(imp.module, first, Ns::Type, imp.module).is_none();
                        glob |= !lost;
                    }
                }
            }
            for &i in &failed {
                let imp = &r.imports[i];
                // One through another that failed says nothing new.
                let first = imp.path.first().copied().unwrap_or("");
                let own = matches!(imp.kind, ImportKind::Single(n) if n == first);
                // (Nothing else has the name, and it is not a cycle
                // of which this is the first.)
                let binds = |j: usize, n: &str| matches!(r.imports[j].kind, ImportKind::Single(x) if x == n);
                if !own
                    && unbound.contains(first)
                    && r.lookup(imp.module, first, Ns::Type, imp.module).is_none()
                    && !failed.iter().any(|&j| {
                        j > i && binds(j, first) && r.imports[j].path.first().is_some_and(|&f| binds(i, f))
                    })
                {
                    continue;
                }
                // `use y::x` where `y`'s own import of `x` failed.
                // (`a` and `b` importing each other's `x` is a cycle: said
                // once, of the first.)
                let goes_through = |i: usize, j: usize| {
                    let (imp, other) = (&r.imports[i], &r.imports[j]);
                    let module = r.modules[other.module.0 as usize].def;
                    j != i
                        && matches!(other.kind, ImportKind::Single(n) if Some(&n) == imp.path.last())
                        && if imp.path.len() > 1 {
                            module.is_some_and(|d| r.defs[d.0 as usize].name == imp.path[imp.path.len() - 2])
                        } else {
                            imp.edition == Edition::E2015 && other.module == r.roots[k as usize] && imp.module != other.module
                        }
                };
                let through = failed.iter().any(|&j| goes_through(i, j) && (j < i || !goes_through(j, i)));
                if through {
                    continue;
                }
                // More `super`s than there are modules around.
                let mut depth = 0;
                let mut m = r.modules[imp.module.0 as usize].parent;
                while let Some(id) = m {
                    depth += !r.modules[id.0 as usize].block as usize;
                    m = r.modules[id.0 as usize].parent;
                }
                let supers = imp.path.iter().take_while(|&&s| s == "super" || s == "self").filter(|&&s| s == "super").count();
                let lead = usize::from(imp.path.first() == Some(&"crate"));
                let misplaced = imp.path.iter().skip(lead).skip_while(|&&s| s == "super" || s == "self").any(|&s| s == "super" || s == "crate");
                let unknown = imp.path.len() > 2
                    && !matches!(first, "crate" | "self" | "super" | "Self")
                    && match r.path_start(&imp.path, imp.rooted, imp.module, k, imp.edition) {
                        None => r.lookup(imp.module, first, Ns::Type, imp.module).is_none(),
                        // (2015: from the crate root, the first segment not yet taken.)
                        Some((start, 0)) => r.lookup(start, first, Ns::Type, imp.module).is_none() && r.lookup(imp.module, first, Ns::Type, imp.module).is_none(),
                        Some(_) => false,
                    };
                let global = imp.rooted && imp.path.iter().any(|&s| s == "super" || s == "self" || s == "crate");
                let kind = if supers > depth || misplaced || unknown || global {
                    ErrorKind::UnresolvedPrefix
                } else if private(r, k, imp.module, imp.rooted, &imp.path, imp.edition) {
                    ErrorKind::PrivateName
                } else {
                    ErrorKind::UnresolvedImport
                };
                let ast = &crates[k as usize].files[imp.file as usize].ast;
                // (Where the path is, not the attributes before the `use`.)
                let mut at = if ast.kind(imp.node) == Kind::Use { ast.child(imp.node, Kind::UseTree).unwrap_or(imp.node) } else { imp.node };
                // A private module on the way, written before the `{`: said where that is.
                if kind == ErrorKind::PrivateName && ast.kind(at) == Kind::UseTree {
                    let own = ast.child(at, Kind::Path).map_or(0, |p| ast.children(p).iter().filter(|&&sg| ast.token(sg).0 != "self").count());
                    let names: Vec<&str> = imp.path.clone();
                    let first = (1..=names.len()).find(|&j| private(r, k, imp.module, imp.rooted, &names[..j], imp.edition));
                    if let Some(j) = first
                        && j + own <= names.len()
                        && own < names.len()
                    {
                        // The tree of the group this one is in.
                        let mut parent = None;
                        for x in 0..ast.nodes.len() as u32 {
                            if ast.children(NodeId(x)).contains(&at) {
                                parent = Some(NodeId(x));
                                break;
                            }
                        }
                        if let Some(g) = parent
                            && ast.kind(g) == Kind::UseGroup
                        {
                            for x in 0..ast.nodes.len() as u32 {
                                if ast.children(NodeId(x)).contains(&g) {
                                    at = NodeId(x);
                                    break;
                                }
                            }
                        }
                    }
                }
                let prefix = kind == ErrorKind::UnresolvedPrefix;
                out.push(self.diagnostic_at(ast, at, k, kind));
                // The name it would bind, used by an import inside the module: the
                // resolution of that is found inconsistent with this.
                if prefix
                    && let ImportKind::Single(n) = imp.kind
                    && r.imports.iter().any(|o| o.krate == k && o.module != imp.module && o.path.first() == Some(&n) && r.modules[o.module.0 as usize].block && r.modules[o.module.0 as usize].normal == imp.module)
                {
                    out.push(self.diagnostic_at(ast, at, k, ErrorKind::UnresolvedImport));
                }
            }
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let ast = &file.ast;
                let mut missing = Vec::new();
                let top = r.file_modules[k as usize][f];
                find(r, ast, (k, f as u32), ast.root, top, &mut missing);
                // `S { y }` with no `y` in scope.
                let mut stack = vec![ast.root];
                while let Some(n) = stack.pop() {
                    let kind = ast.kind(n);
                    if matches!(kind, Kind::Use | Kind::Visibility | Kind::Attribute | Kind::InnerAttribute | Kind::TokenTree | Kind::MacroRules | Kind::MacroDef) {
                        continue;
                    }
                    // `const M: u32 = u8`: a primitive type is no value.
                    if kind == Kind::ConstParam && ast.is_original(n) {
                        let kids: Vec<NodeId> = ast.children(n).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment)).collect();
                        if let [_, _, def] = kids[..]
                            && ast.kind(def) == Kind::PathType
                            && let Some(path) = ast.child(def, Kind::Path)
                            && let segs = ast.children(path).iter().copied().filter(|&c| ast.kind(c) == Kind::Segment).collect::<Vec<_>>()
                            && segs.len() == 1
                            && ast.child(segs[0], Kind::GenericArgs).is_none()
                            && ast.child(segs[0], Kind::Name).is_some_and(|x| {
                                matches!(ast.token(x).ident_name(), "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "f16" | "f32" | "f64" | "f128" | "bool" | "char" | "str")
                            })
                        {
                            out.push(self.diagnostic_at(ast, path, k, ErrorKind::TypeAsValue));
                        }
                    }
                    if kind == Kind::FieldInit && ast.is_original(n) {
                        let kids: Vec<NodeId> = ast.children(n).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment)).collect();
                        if let [name] = kids[..]
                            && ast.kind(name) == Kind::Name
                            && r.res_of(k as usize, f, name).is_none()
                        {
                            // (A built-in attribute's name is a name, though no value.)
                            let attribute = matches!(ast.token(name).ident_name(), "path" | "derive" | "inline" | "test" | "cfg" | "allow" | "deny" | "warn" | "forbid" | "doc" | "repr" | "must_use" | "no_mangle" | "cold" | "macro_use");
                            out.push(self.diagnostic_at(ast, name, k, if attribute { ErrorKind::TypeAsValue } else { ErrorKind::UnresolvedPath }));
                        }
                    }
                    stack.extend_from_slice(ast.children(n));
                }
                let mut parents = FastMap::default();
                let mut stack = vec![ast.root];
                while let Some(n) = stack.pop() {
                    for &c in ast.children(n) {
                        parents.insert(c, n);
                        stack.push(c);
                    }
                }
                let edition = crates[k as usize].edition;
                for (&n, _) in parents.iter().filter(|&(&n, _)| ast.kind(n) == Kind::Visibility) {
                    let Some(path) = ast.child(n, Kind::Path) else { continue };
                    let mut at = n;
                    let mut module = top;
                    let mut chain = vec![n];
                    while let Some(&up) = parents.get(&at) {
                        chain.push(up);
                        at = up;
                    }
                    for &x in chain.iter().rev() {
                        module = r.module_of.get(&(k, f as u32, x)).copied().unwrap_or(module);
                    }
                    let (_, _, segs) = segments(ast, path);
                    let mut cur = Some(r.roots[k as usize]);
                    for (i, &(name, ..)) in segs.iter().enumerate() {
                        cur = match name {
                            "crate" if i == 0 => cur,
                            "self" if i == 0 => Some(r.modules[module.0 as usize].normal),
                            "super" => cur.and_then(|m| {
                                let from = if i == 0 { r.modules[module.0 as usize].normal } else { m };
                                r.modules[from.0 as usize].parent
                            }),
                            // From 2018 it starts with one of those.
                            _ if i == 0 && edition > Edition::E2015 => break,
                            _ => cur.and_then(|m| r.lookup(m, name, Ns::Type, module)).and_then(|res| r.module_of_res(&res)),
                        };
                        if cur.is_none() {
                            out.push(self.diagnostic_at(ast, path, k, ErrorKind::UnresolvedPrefix));
                            break;
                        }
                    }
                }
                // A local named in an array length, a const block or a `const`
                // item, bound outside it (`[0; x]`).
                for (&n, _) in parents.iter() {
                    if ast.kind(n) != Kind::Path {
                        continue;
                    }
                    let Some(Res::Local(b)) = r.res_of(k as usize, f, n) else { continue };
                    let mut bound_in = FastSet::default();
                    let mut x = *b;
                    bound_in.insert(x);
                    while let Some(&u) = parents.get(&x) {
                        bound_in.insert(u);
                        x = u;
                    }
                    let mut at = n;
                    while let Some(&up) = parents.get(&at) {
                        let boundary = match ast.kind(up) {
                            Kind::Const | Kind::Static | Kind::ConstBlock => true,
                            Kind::ArrayRepeat | Kind::ArrayType => ast.children(up).last() == Some(&at),
                            _ => false,
                        };
                        if boundary && !bound_in.contains(&up) {
                            out.push(self.diagnostic_at(ast, n, k, ErrorKind::LocalInConstant));
                            break;
                        }
                        at = up;
                    }
                }
                // `let self = ..`: `self` is a keyword and cannot be bound.
                for (&n, _) in parents.iter() {
                    if ast.kind(n) == Kind::PathPat
                        && ast.child(n, Kind::Path).is_some_and(|p| matches!(ast.children(p), [s] if ast.token(*s).ident_name() == "self"))
                    {
                        out.push(self.diagnostic_at(ast, n, k, ErrorKind::SelfOutside));
                    }
                }
                // `#[existent::nonexistent]`: a module in scope shadows a tool
                // (`#[rustfmt::skip]` with a `mod rustfmt`), and has to have it.
                for (&n, &up) in parents.iter() {
                    if ast.kind(n) != Kind::Attribute || !matches!(ast.kind(up), Kind::Fn | Kind::Struct | Kind::Enum | Kind::Union | Kind::Mod | Kind::Impl | Kind::Trait | Kind::Const | Kind::Static | Kind::TypeAlias) {
                        continue;
                    }
                    let Some(path) = ast.child(n, Kind::Path) else { continue };
                    let (_, _, segs) = segments(ast, path);
                    if segs.len() != 2 {
                        continue;
                    }
                    let mut at = n;
                    let mut module = top;
                    let mut chain = vec![n];
                    while let Some(&u) = parents.get(&at) {
                        chain.push(u);
                        at = u;
                    }
                    for &x in chain.iter().rev() {
                        module = r.module_of.get(&(k, f as u32, x)).copied().unwrap_or(module);
                    }
                    let Some(m) = r.lookup(module, segs[0].0, Ns::Type, module).and_then(|res| r.module_of_res(&res)) else { continue };
                    if [Ns::Type, Ns::Value, Ns::Macro].iter().all(|&ns| r.lookup(m, segs[1].0, ns, module).is_none()) {
                        out.push(self.diagnostic_at(ast, path, k, ErrorKind::UnresolvedPrefix));
                    }
                }
                for (n, module) in missing {
                    let (rooted, _, segs) = segments(ast, n);
                    let names: Vec<&str> = segs.iter().map(|s| s.0).collect();
                    let Some(&first) = names.first() else { continue };
                    // (A failed glob might have brought in anything.)
                    if first == "Self" {
                        let mut at = n;
                        let mut inside = false;
                        while let Some(&up) = parents.get(&at) {
                            inside |= matches!(ast.kind(up), Kind::Impl | Kind::Trait | Kind::Struct | Kind::Enum | Kind::Union);
                            at = up;
                        }
                        if !inside && names.len() > 1 {
                            out.push(self.diagnostic_at(ast, n, k, ErrorKind::UnresolvedPrefix));
                        }
                        continue;
                    }
                    // (Only a path that starts at a name an import failed to bind is the import's error; `a::f` is its own.)
                    let here = r.modules[module.0 as usize].normal.0 as usize;
                    let starts_unbound = unbound_in.contains(&(here, names[0]));
                    // (Through modules of this crate, a name an import of
                    // that module failed to bind.)
                    let mut at = names.len().gt(&1).then(|| r.lookup(module, names[0], Ns::Type, module)).flatten();
                    let private_failed = std::cell::Cell::new(false);
                    let through_unbound = names.iter().skip(1).any(|name| {
                        let Some(m) = at.as_ref().and_then(|res| r.module_of_res(res)) else { return false };
                        at = r.lookup(m, name, Ns::Type, module);
                        if r.modules[m.0 as usize].krate == k {
                            let found = unbound_in.contains(&(m.0 as usize, *name));
                            // (The name a failed import would have bound is there, and private.)
                            if found && failed.iter().any(|&i| {
                                let imp = &r.imports[i];
                                r.modules[imp.module.0 as usize].normal == m && matches!(imp.kind, ImportKind::Single(x) if x == *name) && !r.visible(imp.vis, module)
                            }) {
                                private_failed.set(true);
                            }
                            found
                        } else {
                            unbound.contains(name)
                        }
                    });
                    if through_unbound && private_failed.get() {
                        out.push(self.diagnostic_at(ast, n, k, ErrorKind::PrivateName));
                        continue;
                    }
                    let starts_unbound_local = std::iter::successors(Some(module), |&m| r.modules[m.0 as usize].parent.filter(|_| r.modules[m.0 as usize].block)).any(|m| unbound_local.contains(&(m.0, names[0])));
                    if glob && first != "self" || starts_unbound || starts_unbound_local || through_unbound {
                        continue;
                    }
                    // (`reuse path`: a function is wanted, not a list's prefix.)
                    let value = matches!(ast.kind(parents[&n]), Kind::PathExpr | Kind::PathPat)
                        || ast.kind(parents[&n]) == Kind::Delegation
                            && !ast.children(parents[&n]).iter().any(|&c| matches!(ast.kind(c), Kind::UseGroup | Kind::UseGlob));
                    let bound = matches!(ast.kind(parents[&n]), Kind::TraitBound | Kind::ImplTrait)
                        || ast.kind(parents[&n]) == Kind::PathType && parents.get(&parents[&n]).is_some_and(|&g| ast.kind(g) == Kind::ImplTrait);
                    let kind = if private(r, k, module, rooted, &names, crates[k as usize].edition) {
                        ErrorKind::PrivateName
                    } else {
                        classify(r, k, module, rooted, &names, value, crates[k as usize].edition)
                    };
                    let parent = ast.kind(parents[&n]);
                    // A pattern: `x::Y` and `Y(..)` name what is there, or nothing.
                    // (The end of a range is a value, not a constructor.)
                    let pattern = matches!(parent, Kind::PathPat | Kind::TupleStructPat) && !(parent == Kind::PathPat && parents.get(&parents[&n]).is_some_and(|&g| ast.kind(g) == Kind::RangePat));
                    let kind = match kind {
                        ErrorKind::UnresolvedPath | ErrorKind::TypeAsValue if pattern && names.len() == 1 && names[0] != "self" => {
                            let prelude = super::imports::prelude_module(r, k as usize).filter(|_| !r.without_prelude(module));
                            let exists = names[0] == "crate"
                                || [Ns::Type, Ns::Value].iter().any(|&ns| r.lookup(module, names[0], ns, module).is_some() || prelude.is_some_and(|p| r.lookup(p, names[0], ns, module).is_some()));
                            if exists { ErrorKind::NotAPatternCtor } else if let Some(why) = outer(ast, &parents, n, names[0]) { why } else { ErrorKind::NoSuchPatternCtor }
                        }
                        ErrorKind::UnresolvedPath if pattern && names != ["self"] => ErrorKind::NoSuchPatternCtor,
                        ErrorKind::UnresolvedPath if names.len() == 1 && outer(ast, &parents, n, names[0]).is_some() => outer(ast, &parents, n, names[0]).unwrap(),
                        // `T::C` where `T` is a parameter of an item around, not this one.
                        ErrorKind::UnresolvedPrefix if names.len() > 1 && outer(ast, &parents, n, names[0]) == Some(ErrorKind::OuterGeneric) => ErrorKind::OuterGeneric,
                        ErrorKind::UnresolvedPath if names == ["self"] && outer(ast, &parents, n, "self").is_some() => outer(ast, &parents, n, "self").unwrap(),
                        ErrorKind::UnresolvedPath if names == ["self"] => ErrorKind::SelfOutside,
                        // `Enum::Missing { .. }`: no such variant.
                        ErrorKind::UnresolvedPrefix | ErrorKind::UnresolvedPath
                            if matches!(parent, Kind::StructExpr | Kind::StructPat)
                                && names.len() == 2
                                && matches!(r.lookup(module, names[0], Ns::Type, module), Some(Res::Def(d)) if r.defs[d.0 as usize].kind == DefKind::Enum) =>
                        {
                            ErrorKind::AssocItemNotFound
                        }
                        ErrorKind::UnresolvedPath if matches!(parent, Kind::StructExpr | Kind::StructPat) => ErrorKind::NoSuchStruct,
                        // (A variant is not in scope inside its enum.)
                        ErrorKind::UnresolvedPath
                            if parent == Kind::PathType
                                && names.len() == 1
                                && r.lookup(module, names[0], Ns::Value, module).is_some_and(|res| !matches!(res, Res::Def(d) if r.defs[d.0 as usize].kind == DefKind::Variant)) =>
                        {
                            ErrorKind::NotAType
                        }
                        // A parameter of the function or closure around, or the name of a built-in attribute: no type.
                        ErrorKind::UnresolvedPath
                            if parent == Kind::PathType
                                && names.len() == 1
                                && (matches!(names[0], "cfg_attr" | "path" | "derive" | "inline" | "test" | "cfg" | "allow" | "deny" | "warn" | "forbid" | "doc" | "repr" | "must_use" | "no_mangle" | "cold" | "macro_use")
                                    || {
                                        let mut at = n;
                                        let mut found = false;
                                        while let Some(&up) = parents.get(&at) {
                                            if (ast.kind(up) == Kind::Closure || ast.kind(up) == Kind::Fn && ast.child(up, Kind::Block).is_some())
                                                && let Some(ps) = ast.child(up, Kind::Params).or_else(|| ast.child(up, Kind::ClosureParams))
                                            {
                                                let mut stack = vec![ps];
                                                while let Some(c) = stack.pop() {
                                                    if ast.kind(c) == Kind::IdentPat && ast.child(c, Kind::Name).is_some_and(|x| ast.token(x).ident_name() == names[0]) {
                                                        found = true;
                                                    }
                                                    stack.extend_from_slice(ast.children(c));
                                                }
                                            }
                                            at = up;
                                        }
                                        found
                                    }) =>
                        {
                            ErrorKind::NotAType
                        }
                        // A type named where a trait is wanted.
                        ErrorKind::UnresolvedPath if bound && names.len() == 1 && (r.lookup(module, names[0], Ns::Type, module).is_some() || matches!(names[0], "Debug" | "Clone" | "Copy" | "PartialEq" | "Eq" | "PartialOrd" | "Ord" | "Hash" | "Default")) => ErrorKind::NotATrait,
                        ErrorKind::UnresolvedPath if bound => ErrorKind::NoSuchTrait,
                        // `<T as Unresolved>::A`: the trait of a qualified path.
                        ErrorKind::UnresolvedPath
                            if parent == Kind::PathType && parents.get(&parents[&n]).is_some_and(|&q| ast.kind(q) == Kind::QSelf && ast.children(q).get(1) == Some(&parents[&n])) =>
                        {
                            ErrorKind::NoSuchTrait
                        }
                        ErrorKind::TypeAsValue if bound => ErrorKind::NotATrait,
                        _ => kind,
                    };
                    // `Trait::missing` before 2021: `<dyn Trait>::missing`, which
                    // needs the trait's associated types and dyn compatibility.
                    let kind = match kind {
                        ErrorKind::UnresolvedPath if value && names.len() > 1 && crates[k as usize].edition < Edition::E2021 => dyn_path(r, crates, module, &names).unwrap_or(kind),
                        _ => kind,
                    };
                    // (Through the private module, a name that is not there.)
                    if kind == ErrorKind::PrivateName && private_walk(r, k, module, rooted, &names, crates[k as usize].edition).1 {
                        let d = self.diagnostic_at(ast, n, k, ErrorKind::UnresolvedPrefix);
                        out.push(d);
                    }
                    if kind == ErrorKind::PrivateName && value && ast.kind(parents[&n]) == Kind::PathExpr && names.len() > 1 && only_in_type_space(r, k, module, rooted, &names, crates[k as usize].edition) {
                        let d = self.diagnostic_at(ast, n, k, ErrorKind::TypeAsValue);
                        if r.ctx_of(ast.token(n).0) != 0 { expanded.push(d) } else { out.push(d) }
                    }
                    let d = self.diagnostic_at(ast, n, k, kind);
                    if r.ctx_of(ast.token(n).0) != 0 { expanded.push(d) } else { out.push(d) }
                }
                // Paths that resolve, to what cannot be there.
                for (&n, &up) in parents.iter() {
                    if ast.kind(n) != Kind::Path {
                        continue;
                    }
                    let Some(res) = r.res_of(k as usize, f, n) else { continue };
                    let def = match res {
                        Res::Def(d) => Some(r.defs[d.0 as usize].kind),
                        _ => None,
                    };
                    let kind = match ast.kind(up) {
                        Kind::PathPat if matches!(def, Some(DefKind::Fn | DefKind::Static | DefKind::Mod | DefKind::Trait)) => ErrorKind::NotAPatternCtor,
                        Kind::TupleStructPat if matches!(def, Some(DefKind::Fn | DefKind::Static | DefKind::Mod | DefKind::Trait | DefKind::Const | DefKind::Enum)) => ErrorKind::NotAPatternCtor,
                        // (A closure's `for<>` binder takes no constants: E0658.)
                        Kind::TraitBound if matches!(res, Res::PrimTy(_)) && !std::iter::successors(Some(&up), |&x| parents.get(x)).any(|&x| ast.kind(x) == Kind::ForLifetimes) => ErrorKind::NotATrait,
                        // `S::Missing` where `S` is a struct.
                        Kind::TraitBound if matches!(res, Res::Partial(base, _) if matches!(**base, Res::Def(d) if r.defs[d.0 as usize].kind == DefKind::Struct)) => ErrorKind::NoSuchTrait,
                        // A local, where a type goes (`|x: bool| -> x`).
                        Kind::PathType if matches!(res, Res::Local(_)) && parents.get(&up).is_some_and(|&g| matches!(ast.kind(g), Kind::Closure | Kind::Fn | Kind::Param | Kind::RetType)) => ErrorKind::NotAType,
                        _ => continue,
                    };
                    out.push(self.diagnostic_at(ast, n, k, kind));
                }
            }
        }
        // One error for the imports of one line.
        let mut seen: FastMap<(u32, String, usize), ()> = FastMap::default();
        out.retain(|d| d.kind != ErrorKind::UnresolvedImport || seen.insert((d.krate, d.file.clone(), d.line), ()).is_none());
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out.dedup();
        out.extend(expanded);
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out
    }
}

/// The paths under `n` that did not resolve, each with the module it is in.
fn find(r: &Resolver, ast: &Ast, at: (u32, u32), n: NodeId, module: ModId, out: &mut Vec<(NodeId, ModId)>) {
    let kind = ast.kind(n);
    if matches!(
        kind,
        Kind::Use | Kind::Visibility | Kind::ImplRestriction | Kind::Attribute | Kind::InnerAttribute | Kind::TokenTree | Kind::MacroRules | Kind::MacroDef
    ) {
        return;
    }
    let module = r.module_of.get(&(at.0, at.1, n)).copied().unwrap_or(module);
    if kind == Kind::Path && (r.res_of(at.0 as usize, at.1 as usize, n).is_none() || r.private_paths.contains(&(at.0, at.1, n))) {
        out.push((n, module));
    }
    // (A macro's path that names none is the expander's error.)
    let call = matches!(kind, Kind::MacroCall | Kind::TypeMacro | Kind::PatMacro);
    for &c in ast.children(n) {
        if !(call && ast.kind(c) == Kind::Path) {
            find(r, ast, at, c, module, out);
        }
    }
}

/// What `Trait::x` is, `x` not of the trait itself: an error of the type
/// `dyn Trait`, if that is no type.
fn dyn_path(r: &Resolver, crates: &[ParsedCrate<'_>], module: ModId, names: &[&str]) -> Option<ErrorKind> {
    let mut m = Some(module);
    let mut found = None;
    while let (Some(id), None) = (m, &found) {
        found = r.lookup(id, names[0], Ns::Type, module);
        m = r.modules[id.0 as usize].parent;
    }
    for &name in &names[1..names.len() - 1] {
        found = r.lookup(r.module_of_res(&found?)?, name, Ns::Type, module);
    }
    let Some(Res::Def(d)) = found else { return None };
    // The trait and its supertraits.
    let mut traits = vec![d];
    let (mut receiverless, mut i) = (false, 0);
    while i < traits.len() {
        let def = &r.defs[traits[i].0 as usize];
        i += 1;
        if def.kind != DefKind::Trait {
            return None;
        }
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        for &c in ast.children(def.node) {
            match ast.kind(c) {
                // (An associated type with no default has to be given.)
                Kind::TypeAlias if !ast.children(c).iter().any(|&t| ast.kind(t) == Kind::PathType) => return Some(ErrorKind::AssocNotGiven),
                Kind::Fn => receiverless |= ast.child(c, Kind::Params).is_some_and(|p| ast.child(p, Kind::SelfParam).is_none()) && !ast.text(c).contains("Sized"),
                Kind::Bounds => {
                    for &b in ast.children(c) {
                        if let Some(Res::Def(s)) = ast.child(b, Kind::Path).and_then(|p| r.res_of(def.krate as usize, def.file as usize, p))
                            && !traits.contains(s)
                        {
                            traits.push(*s);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    receiverless.then_some(ErrorKind::NotDynCompatible)
}

/// Whether a path fails only because a name on it is private.
fn private(r: &Resolver, k: u32, module: ModId, rooted: bool, names: &[&str], edition: Edition) -> bool {
    private_walk(r, k, module, rooted, names, edition).0
}

/// Whether a path fails because a name on it is private, and whether it
/// goes on to name a module that has no next segment (past the private one).
fn private_walk(r: &Resolver, k: u32, module: ModId, rooted: bool, names: &[&str], edition: Edition) -> (bool, bool) {
    let start = if rooted || matches!(names.first(), Some(&("crate" | "self" | "super"))) {
        r.path_start(names, rooted, module, k, edition)
    } else {
        let mut m = Some(module);
        let mut found = None;
        while let (Some(id), None) = (m, &found) {
            found = names.first().and_then(|n| r.lookup(id, n, Ns::Type, module)).and_then(|res| r.module_of_res(&res));
            m = r.modules[id.0 as usize].parent;
        }
        found.map(|m| (m, 1)).or_else(|| r.path_start(names, rooted, module, k, edition))
    };
    let Some((mut cur, used)) = start else { return (false, false) };
    let mut hidden = false;
    for (i, &name) in names.iter().enumerate().skip(used) {
        let spaces: &[Ns] = match i + 1 == names.len() {
            true if !r.textual_export(cur, name) => &[Ns::Type, Ns::Value, Ns::Macro],
            true => &[Ns::Type, Ns::Value],
            false => &[Ns::Type],
        };
        let seen = spaces.iter().find_map(|&ns| r.lookup(cur, name, ns, module));
        let res = match seen {
            Some(res) => res,
            None => match spaces.iter().find_map(|&ns| r.lookup(cur, name, ns, cur)) {
                Some(res) => {
                    hidden = true;
                    res
                }
                None => return (hidden, hidden && i + 1 < names.len()),
            },
        };
        match r.module_of_res(&res) {
            Some(m) => cur = m,
            None => return (hidden, false),
        }
    }
    (hidden, false)
}

/// Whether the last name of a path is only a type or module, however private
/// (`core::future::async_drop(..)`: a module, no function): a value wanted
/// is said so besides what is private.
fn only_in_type_space(r: &Resolver, k: u32, module: ModId, rooted: bool, names: &[&str], edition: Edition) -> bool {
    let start = if rooted || matches!(names.first(), Some(&("crate" | "self" | "super"))) {
        r.path_start(names, rooted, module, k, edition)
    } else {
        let mut m = Some(module);
        let mut found = None;
        while let (Some(id), None) = (m, &found) {
            found = names.first().and_then(|n| r.lookup(id, n, Ns::Type, module)).and_then(|res| r.module_of_res(&res));
            m = r.modules[id.0 as usize].parent;
        }
        found.map(|m| (m, 1)).or_else(|| r.path_start(names, rooted, module, k, edition))
    };
    let Some((mut cur, used)) = start else { return false };
    for (i, &name) in names.iter().enumerate().skip(used) {
        if i + 1 == names.len() {
            return r.lookup(cur, name, Ns::Type, cur).is_some() && r.lookup(cur, name, Ns::Value, cur).is_none();
        }
        match r.lookup(cur, name, Ns::Type, cur).and_then(|res| r.module_of_res(&res)) {
            Some(m) => cur = m,
            None => return false,
        }
    }
    false
}

/// What a name not found is if something around it has it: a generic
/// parameter or local of an outer item, or a local used in a constant.
fn outer(ast: &Ast, parents: &FastMap<NodeId, NodeId>, n: NodeId, name: &str) -> Option<ErrorKind> {
    let mut at = n;
    let mut crossed = None;
    // Whether an item that does not see the generics around was left.
    let mut item = false;
    while let Some(&up) = parents.get(&at) {
        let kind = ast.kind(up);
        let generic = ast.child(up, Kind::Generics).is_some_and(|g| ast.children(g).iter().any(|&p| ast.child(p, Kind::Name).is_some_and(|x| ast.token(x).ident_name() == name)));
        if generic && item {
            return Some(ErrorKind::OuterGeneric);
        }
        // (A parameter of its own, not a value.)
        if generic && !item {
            return Some(ErrorKind::TypeAsValue);
        }
        let member = parents.get(&up).is_some_and(|&g| matches!(ast.kind(g), Kind::Impl | Kind::Trait));
        item |= matches!(kind, Kind::Struct | Kind::Enum | Kind::Union | Kind::Impl | Kind::Trait) || matches!(kind, Kind::Fn | Kind::Const | Kind::Static | Kind::TypeAlias | Kind::Delegation) && !member;
        if let Some(why) = crossed.clone() {
            // A `let` earlier in a block, or a parameter.
            let binds = |p: NodeId| {
                let mut stack = vec![p];
                while let Some(c) = stack.pop() {
                    if ast.kind(c) == Kind::IdentPat && ast.child(c, Kind::Name).is_some_and(|x| ast.token(x).ident_name() == name) {
                        return true;
                    }
                    stack.extend_from_slice(ast.children(c));
                }
                false
            };
            let local = ast.children(up).iter().any(|&c| match ast.kind(c) {
                Kind::LetStmt => ast.children(c).iter().any(|&p| crate::lower::is_pattern(ast.kind(p)) && binds(p)),
                Kind::Params => binds(c) || name == "self" && ast.child(c, Kind::SelfParam).is_some(),
                _ => false,
            });
            if local {
                return Some(why);
            }
        }
        match kind {
            Kind::Fn => crossed = crossed.or(Some(ErrorKind::OuterLocal)),
            // The block of a `reuse` is the body of an item.
            Kind::Delegation if ast.kind(at) == Kind::Block => crossed = crossed.or(Some(ErrorKind::OuterLocal)),
            Kind::Const | Kind::Static | Kind::ConstBlock => crossed = crossed.or(Some(ErrorKind::LocalInConstant)),
            // `Bar = foo`: a discriminant is a constant.
            Kind::Variant if crate::lower::is_expr(ast.kind(at)) => crossed = crossed.or(Some(ErrorKind::LocalInConstant)),
            Kind::ArrayRepeat | Kind::ArrayType if ast.children(up).last() == Some(&at) => crossed = crossed.or(Some(ErrorKind::LocalInConstant)),
            _ => {}
        }
        at = up;
    }
    None
}

/// Which error a path that did not resolve is.
fn classify(r: &Resolver, k: u32, module: ModId, rooted: bool, names: &[&str], value: bool, edition: Edition) -> ErrorKind {
    // The name in `ns`, in `m` or a module around it.
    let around = |name: &str, ns: Ns| {
        let mut m = Some(module);
        while let Some(id) = m {
            if let Some(res) = r.lookup(id, name, ns, module) {
                return Some(res);
            }
            m = r.modules[id.0 as usize].parent.filter(|_| r.modules[id.0 as usize].block || r.modules[id.0 as usize].normal != id);
        }
        None
    };
    if names == ["super"] {
        return ErrorKind::UnresolvedPrefix;
    }
    // `::name` is a name not found (in the root, or of a crate).
    if names.len() == 1 && rooted {
        return ErrorKind::UnresolvedPath;
    }
    if rooted && matches!(names[0], "crate" | "self" | "super") {
        return ErrorKind::UnresolvedPrefix;
    }
    if names.len() == 1 && !rooted {
        // (A primitive type, a macro or a built-in attribute is no value either.)
        const PRIMS: &[&str] = &["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f16", "f32", "f64", "f128", "bool", "char", "str"];
        const ATTRS: &[&str] = &["path", "derive", "inline", "test", "cfg", "allow", "deny", "warn", "forbid", "doc", "repr", "must_use", "no_mangle", "cold", "macro_use", "global_allocator", "file", "line", "column", "assert_eq", "assert_ne", "assert", "println", "print", "eprintln", "format", "vec", "panic", "write", "writeln", "env", "concat", "stringify", "include", "matches", "todo", "unimplemented", "unreachable"];
        let in_prelude = super::imports::prelude_module(r, k as usize).is_some_and(|p| r.lookup(p, names[0], Ns::Type, module).is_some());
        let named = in_prelude || r.extern_prelude_in(k, names[0], true).is_some() || around(names[0], Ns::Type).is_some() || PRIMS.contains(&names[0]) || ATTRS.contains(&names[0]) || around(names[0], Ns::Macro).is_some();
        return if value && named { ErrorKind::TypeAsValue } else { ErrorKind::UnresolvedPath };
    }
    // `super`s and `crate` where they cannot be.
    let mut depth = 0;
    let mut m = r.modules[r.modules[module.0 as usize].normal.0 as usize].parent;
    while let Some(id) = m {
        depth += !r.modules[id.0 as usize].block as usize;
        m = r.modules[id.0 as usize].parent;
    }
    let leading = names.iter().take_while(|&&s| s == "super" || s == "self").filter(|&&s| s == "super").count();
    if leading > depth || names.iter().skip_while(|&&s| s == "super" || s == "self").skip(1).any(|&s| s == "super" || s == "crate") {
        return ErrorKind::UnresolvedPrefix;
    }
    // Which segment is the first not found: only the last is a name not
    // found in what is.
    let mut cur = match names[0] {
        "crate" => Some(r.roots[k as usize]),
        "self" => Some(r.modules[module.0 as usize].normal),
        "super" => r.modules[r.modules[module.0 as usize].normal.0 as usize].parent,
        first => {
            // In the blocks around and their module, then the preludes.
            let mut m = Some(module);
            let mut found = None;
            while let (Some(id), None) = (m, &found) {
                found = r.lookup(id, first, Ns::Type, module);
                // (The module of a trait or impl is within its normal module, as a block is.)
                m = r.modules[id.0 as usize].parent.filter(|_| r.modules[id.0 as usize].block || r.modules[id.0 as usize].normal != id);
            }
            match found {
                Some(res) => r.module_of_res(&res),
                // A type of the prelude has items that are not in a module.
                None => match r.path_start(names, rooted, module, k, edition) {
                    // (2015: only `::a` starts at the crate root.)
                    Some((_, 0)) if !rooted => None,
                    Some((start, 0)) => r.lookup(start, first, Ns::Type, module).and_then(|res| r.module_of_res(&res)),
                    Some((start, _)) => Some(start),
                    None => None,
                },
            }
        }
    };
    let mut last = if matches!(names[0], "crate" | "self" | "super") { None } else { around(names[0], Ns::Type) };
    for (i, &name) in names.iter().enumerate().skip(1) {
        let Some(m) = cur else { return ErrorKind::UnresolvedPrefix };
        if i == names.len() - 1 {
            // `Trait::missing`: that is `<dyn Trait>::missing`, and a trait is no type.
            if value && edition >= Edition::E2021 && matches!(last, Some(Res::Def(d)) if r.defs[d.0 as usize].kind == DefKind::Trait) {
                return ErrorKind::TraitAsType;
            }
            return ErrorKind::UnresolvedPath;
        }
        last = r.lookup(m, name, Ns::Type, module);
        cur = last.as_ref().and_then(|res: &Res| r.module_of_res(res));
    }
    ErrorKind::UnresolvedPrefix
}
