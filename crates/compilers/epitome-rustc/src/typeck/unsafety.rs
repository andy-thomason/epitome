//! Operations only `unsafe` code may do, done outside it (E0133): calls to
//! unsafe functions, reads through raw pointers, of union fields, and of
//! mutable and foreign statics.

use super::TypeckResults;
use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::FastSet;
use crate::resolve::{DefId, DefKind, Res, Resolver};
use crate::session::{ParsedCrate, Session, attributes};
use crate::ty::{AdtKind, Ty, TyCtxt, TyKind};

fn keyword(ast: &Ast, n: NodeId, word: &str) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == word)
}

/// The features `#[target_feature(enable = "a,b")]` on `item` turn on.
pub(super) fn target_features(ast: &Ast, item: NodeId) -> Vec<String> {
    let mut out = Vec::new();
    for (name, a) in attributes(ast, item) {
        if name != "target_feature" {
            continue;
        }
        let words: Vec<&str> = ast.tokens_of(a).iter().map(|t| t.0).collect();
        if let Some(i) = words.iter().position(|&w| w == "enable") {
            for w in words[i..].iter().filter(|w| w.starts_with('"')) {
                out.extend(w.trim_matches('"').split(',').map(|f| f.trim().trim_start_matches('+').to_string()));
            }
        }
    }
    out
}

/// Whether `item` has `#[deny(unsafe_op_in_unsafe_fn)]` (or `forbid`).
fn strict(ast: &Ast, item: NodeId) -> bool {
    let inner = ast.children(item).iter().copied().filter(|&a| ast.kind(a) == Kind::InnerAttribute);
    attributes(ast, item).map(|x| x.1).chain(inner).any(|a| {
        let text: String = ast.tokens_of(a).iter().map(|t| t.0).collect();
        (text.contains("deny(") || text.contains("forbid(")) && (text.contains("unsafe_op_in_unsafe_fn") || text.contains("rust_2024_compatibility"))
    })
}

/// Whether any of `wrong` is under `n`.
pub(super) fn spoilt(ast: &Ast, n: NodeId, wrong: &FastSet<NodeId>) -> bool {
    if wrong.is_empty() {
        return false;
    }
    let mut stack = vec![n];
    while let Some(c) = stack.pop() {
        if wrong.contains(&c) {
            return true;
        }
        stack.extend_from_slice(ast.children(c));
    }
    false
}

struct Walk<'a, 's> {
    session: &'a Session,
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    res: &'a TypeckResults,
    ast: &'a Ast<'s>,
    k: u32,
    f: u32,
    /// The nodes with type errors: a function with one is not judged.
    wrong: FastSet<NodeId>,
    /// The target features the function around enables.
    features: Vec<String>,
    out: Vec<Diagnostic>,
}

/// Where an expression is.
#[derive(Clone, Copy)]
struct At {
    /// In an `unsafe` block or function.
    allowed: bool,
    /// `unsafe_op_in_unsafe_fn` is denied.
    strict: bool,
    /// Written to, or only its address taken: not read.
    unread: bool,
    /// Only its address taken (`&raw`).
    address: bool,
}

impl Walk<'_, '_> {
    fn ty(&self, n: NodeId) -> Option<Ty> {
        let tables = &self.res.tables[self.k as usize][self.f as usize];
        tables.adjusted.get(&n).copied().or(self.res.types[self.k as usize][self.f as usize][n.0 as usize])
    }

    fn written_ty(&self, n: NodeId) -> Option<Ty> {
        self.res.types[self.k as usize][self.f as usize][n.0 as usize]
    }

    fn unsafe_fn(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        match def.kind {
            DefKind::Fn | DefKind::AssocFn => keyword(ast, def.node, "unsafe"),
            DefKind::ForeignFn => !keyword(ast, def.node, "safe"),
            _ => false,
        }
    }

    /// Whether calling `d` needs a feature the function around has not.
    fn needs_features(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        if !matches!(def.kind, DefKind::Fn | DefKind::AssocFn) {
            return false;
        }
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        let wanted = target_features(ast, def.node);
        // (The features a feature brings: `avx` has `sse2`.)
        let mut have: Vec<&str> = self.features.iter().map(String::as_str).collect();
        let mut i = 0;
        while i < have.len() {
            let more: &[&str] = match have[i] {
                "sse2" => &["sse"],
                "sse3" => &["sse2"],
                "ssse3" => &["sse3"],
                "sse4.1" => &["ssse3"],
                "sse4.2" => &["sse4.1"],
                "avx" => &["sse4.2", "xsave"],
                "avx2" => &["avx"],
                "fma" => &["avx"],
                "f16c" => &["avx"],
                "avx512f" => &["avx2", "fma", "f16c"],
                _ => &[],
            };
            for m in more {
                if !have.contains(m) {
                    have.push(m);
                }
            }
            i += 1;
        }
        wanted.iter().any(|f| !have.contains(&f.as_str()))
    }

    fn report(&mut self, n: NodeId, at: At) {
        if !at.allowed {
            self.out.push(self.session.diagnostic_at(self.ast, n, self.k, ErrorKind::NeedsUnsafe));
        }
    }

    /// The names of the fields of struct `d` that are `unsafe`.
    fn unsafe_fields(&self, d: DefId) -> Vec<String> {
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        let mut out = Vec::new();
        let mut stack = vec![def.node];
        while let Some(x) = stack.pop() {
            match ast.kind(x) {
                Kind::FieldDef if keyword(ast, x, "unsafe") => {
                    if let Some(nm) = ast.child(x, Kind::Name) {
                        out.push(ast.text(nm).trim().to_string());
                    }
                }
                Kind::Fn | Kind::Impl | Kind::Block => {}
                _ => stack.extend(ast.children(x).iter().copied()),
            }
        }
        out
    }

    fn adt_of(&self, mut t: Ty) -> Option<DefId> {
        while let TyKind::Ref(_, inner) = self.tcx.kind(t) {
            t = inner;
        }
        match self.tcx.kind(t) {
            TyKind::Adt(d, _) => Some(d),
            _ => None,
        }
    }

    fn is_union(&self, t: Ty) -> bool {
        let mut t = t;
        while let TyKind::Ref(_, inner) = self.tcx.kind(t) {
            t = inner;
        }
        matches!(self.tcx.kind(t), TyKind::Adt(d, _) if self.tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Union))
    }

    fn walk(&mut self, n: NodeId, at: At) {
        let ast = self.ast;
        let kids = ast.children(n);
        let read = At { unread: false, address: false, ..at };
        let mut inner = read;
        match ast.kind(n) {
            Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute => return,
            Kind::Mod | Kind::Impl | Kind::Trait => inner = At { allowed: false, strict: at.strict || strict(ast, n), ..read },
            Kind::Fn if spoilt(ast, n, &self.wrong) => return,
            Kind::Fn => {
                let strict = at.strict || strict(ast, n);
                inner = At { allowed: keyword(ast, n, "unsafe") && !strict, strict, ..read };
                let saved = std::mem::replace(&mut self.features, target_features(ast, n));
                for &c in kids {
                    self.walk(c, inner);
                }
                self.features = saved;
                return;
            }
            Kind::Const | Kind::Static => inner = At { allowed: false, ..read },
            Kind::Block if keyword(ast, n, "unsafe") => inner.allowed = true,
            Kind::Paren => inner = at,
            Kind::Call => {
                if let Some(mut t) = kids.first().and_then(|&c| self.written_ty(c)) {
                    while let TyKind::Ref(_, to) = self.tcx.kind(t) {
                        t = to;
                    }
                    let unsafe_ = match self.tcx.kind(t) {
                        TyKind::FnDef(d, _) => self.unsafe_fn(d) || self.needs_features(d),
                        TyKind::FnPtr(s) => self.tcx.sig_of(s).unsafety,
                        _ => false,
                    };
                    if unsafe_ {
                        self.report(n, at);
                    }
                }
            }
            // `asm!` is unsafe.
            Kind::MacroCall if kids.first().is_some_and(|&p| ast.text(p).trim_end_matches('!').rsplit("::").next() == Some("asm")) => {
                self.report(n, at);
            }
            Kind::MethodCall => {
                if let Some(&(d, _)) = self.res.tables[self.k as usize][self.f as usize].methods.get(&n)
                    && (self.unsafe_fn(d) || self.needs_features(d))
                {
                    self.report(n, at);
                }
            }
            Kind::Unary if kids.len() == 2 && ast.text(kids[0]) == "*" => {
                if self.written_ty(kids[1]).is_some_and(|t| matches!(self.tcx.kind(t), TyKind::Ptr(..))) {
                    self.report(n, at);
                }
            }
            Kind::StructExpr => {
                if let Some(d) = self.written_ty(n).and_then(|t| self.adt_of(t))
                    && !self.unsafe_fields(d).is_empty()
                {
                    self.report(n, at);
                }
            }
            Kind::Field => {
                if let Some(&base) = kids.first() {
                    if let Some(d) = self.ty(base).and_then(|t| self.adt_of(t))
                        && let Some(&nm) = kids.last()
                        && self.unsafe_fields(d).iter().any(|f| *f == ast.text(nm).trim())
                    {
                        self.report(n, at);
                    }
                    if !at.unread && self.ty(base).is_some_and(|t| self.is_union(t)) {
                        self.report(n, at);
                    }
                    // (A part of what is written is not read either.)
                    inner = at;
                }
            }
            Kind::Binary if kids.len() == 3 && ast.text(kids[1]) == "=" => {
                self.walk(kids[0], At { unread: true, ..at });
                self.walk(kids[2], read);
                return;
            }
            Kind::Borrow if keyword(ast, n, "raw") => inner = At { unread: true, address: true, ..at },
            Kind::PathExpr => {
                let res = kids.first().and_then(|&p| self.r.res_of(self.k as usize, self.f as usize, p));
                if let Some(&Res::Def(d)) = res
                    && matches!(self.r.defs[d.0 as usize].kind, DefKind::Static | DefKind::ForeignStatic)
                {
                    let def = &self.r.defs[d.0 as usize];
                    let dast = &self.crates[def.krate as usize].files[def.file as usize].ast;
                    let (mutable, safe) = (keyword(dast, def.node, "mut"), keyword(dast, def.node, "safe"));
                    // (Its address alone may be taken.)
                    let foreign = !safe && def.kind == DefKind::ForeignStatic;
                    if (mutable || foreign) && !at.address {
                        self.report(n, at);
                    }
                }
            }
            Kind::StructPat => {
                if let Some(d) = self.written_ty(n).and_then(|t| self.adt_of(t)) {
                    let fields = self.unsafe_fields(d);
                    if !fields.is_empty() {
                        for &c in &kids[1..] {
                            let name = ast.text(c).split(':').next().unwrap_or("").trim().trim_start_matches("ref ").trim_start_matches("mut ").trim().to_string();
                            if fields.contains(&name) {
                                self.report(c, at);
                            }
                        }
                    }
                }
                if self.written_ty(n).is_some_and(|t| self.is_union(t)) {
                    for &c in &kids[1..] {
                        let reads = ast.kind(c) == Kind::FieldPat
                            && ast.children(c).last().is_some_and(|&p| {
                                ast.kind(p) != Kind::WildPat && !(ast.kind(p) == Kind::StructPat && self.written_ty(p).is_some_and(|t| self.is_union(t)))
                            });
                        if reads {
                            self.report(c, at);
                        }
                    }
                }
            }
            _ => {}
        }
        for &c in kids {
            self.walk(c, inner);
        }
    }
}

impl Session {
    /// The unsafe operations of the crates `only` outside `unsafe`.
    pub fn unsafety_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, tcx: &TyCtxt<'_>, res: &TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let wrong = super::wrong_nodes(res);
        for &k in only {
            let denied = crates[k as usize].files.first().is_some_and(|f| strict(&f.ast, f.ast.root));
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let mut w = Walk { session: self, tcx, r, crates, res, ast: &file.ast, k, f: f as u32, wrong: wrong.get(&(k, f as u32)).cloned().unwrap_or_default(), features: Vec::new(), out: Vec::new() };
                w.walk(file.ast.root, At { allowed: false, strict: denied, unread: false, address: false });
                out.append(&mut w.out);
            }
        }
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out.dedup();
        out
    }
}
