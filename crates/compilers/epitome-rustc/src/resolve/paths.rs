//! Resolving every path in every file, in parallel over files.
//!
//! A walk of each file keeps a stack of scopes ("ribs") for what is
//! visible lexically: generic parameters and `Self`, function parameters,
//! `let` bindings, match arms, `if let` and `while let` conditions,
//! `for` patterns and closure parameters. An item inside a function starts
//! afresh: it cannot see the function's locals or generics.
//!
//! A one-segment name is looked up in the ribs, then in the module's items
//! (from an enclosing block outward to its module), then the extern
//! prelude (crate names, for types), the std prelude, and the built-in
//! types. A longer path follows modules (and enums and traits, which hold
//! names too) from its first segment; when it reaches a type it stops and
//! records the rest for type checking.

use super::{DefKind, ModId, Ns, Res, ResolveStats, Resolver};
use crate::ast::{Ast, Kind, NodeId};
use crate::hash::FastMap;
use crate::pool;
use crate::session::{ParsedCrate, Session};
use std::sync::Mutex;

use super::PRIMITIVES;

/// The syntax context of a name seen from every context.
const ANY_CTX: u32 = u32::MAX;

pub(super) fn resolve_paths<'s>(session: &Session, r: &mut Resolver<'s>, crates: &[ParsedCrate<'s>]) {
    let jobs: Vec<(usize, usize)> =
        crates.iter().enumerate().flat_map(|(k, c)| (0..c.files.len()).map(move |i| (k, i))).collect();
    type FileRes = (usize, usize, Vec<Option<Res>>, Vec<NodeId>);
    let out: Mutex<Vec<FileRes>> = Mutex::new(Vec::new());
    let rr: &Resolver<'s> = r;
    pool::run(session.threads(), jobs, |(k, i), _| {
        let f = &crates[k].files[i];
        let mut w = Walker {
            r: rr,
            krate: k as u32,
            file: i as u32,
            ast: &f.ast,
            module: rr.file_modules[k][i],
            ribs: Vec::new(),
            member: false,
            out: vec![None; f.ast.nodes.len()],
            fallback: false,
            lenient: false,
            hidden: Vec::new(),
        };
        w.walk(f.ast.root);
        out.lock().unwrap().push((k, i, w.out, w.hidden));
    });
    let mut res: Vec<Vec<Vec<Option<Res>>>> =
        crates.iter().map(|c| (0..c.files.len()).map(|_| Vec::new()).collect()).collect();
    let mut private_paths = crate::hash::FastSet::default();
    for (k, i, m, h) in out.into_inner().unwrap() {
        res[k][i] = m;
        private_paths.extend(h.into_iter().map(|n| (k as u32, i as u32, n)));
    }
    r.private_paths = private_paths;
    r.res = res;
}

#[derive(Default)]
struct Rib<'s> {
    /// Local variables and const parameters: name, syntax context, what.
    values: Vec<(&'s str, u32, Res)>,
    types: Vec<(&'s str, Res)>,
}

struct Walker<'w, 's> {
    r: &'w Resolver<'s>,
    krate: u32,
    file: u32,
    ast: &'w Ast<'s>,
    module: ModId,
    ribs: Vec<Rib<'s>>,
    /// Walking a `reuse` that is a member of an impl or trait.
    member: bool,
    /// What each path (or identifier pattern naming a constant) resolved
    /// to, by node; `None` for a path that did not resolve.
    out: Vec<Option<Res>>,
    /// Resolving a macro 2.0's path where it was called, after not finding
    /// it where the macro is: the call site's prelude is not the macro's.
    fallback: bool,
    /// Following a path ignoring what its modules hide, to keep what it names.
    lenient: bool,
    /// The paths that only that found.
    hidden: Vec<NodeId>,
}

/// One segment of a path: its name.
pub(super) fn segments<'s>(ast: &Ast<'s>, path: NodeId) -> (bool, Option<NodeId>, Vec<(&'s str, NodeId)>) {
    let mut rooted = false;
    let mut qself = None;
    let mut segs = Vec::new();
    for &c in ast.children(path) {
        match ast.kind(c) {
            Kind::PathRoot => rooted = true,
            Kind::QSelf => qself = Some(c),
            Kind::Segment => {
                let name = ast.children(c).first().map_or("", |&n| ast.token(n).ident_name());
                segs.push((name, c));
            }
            _ => {}
        }
    }
    (rooted, qself, segs)
}

impl<'w, 's> Walker<'w, 's> {
    // ---- lookup ----

    /// A one-segment name in `ns`.
    fn lookup_name(&self, name: &str, ns: Ns, with_ribs: bool) -> Option<Res> {
        if with_ribs {
            if ns == Ns::Value {
                // A local in the same syntax context; for a name written in
                // a macro's body, then one written outside any macro (the
                // locals at the macro's definition, approximately).
                let ctx = self.r.ctx_of(name);
                // (Those bound before the macro was written: a macro written
                // after `let it`, in the same function, sees it.)
                let body_start = if ctx != 0 && ctx < super::PROC_CTX { self.r.macro_bodies.get(ctx as usize - 1).map(|b| b.0) } else { None };
                let find = |c: u32| {
                    self.ribs.iter().rev().find_map(|rib| {
                        rib.values
                            .iter()
                            .rev()
                            .find(|(n, x, _)| *n == name && (*x == c || *x == ANY_CTX) && (c == ctx || body_start.is_none_or(|b| (n.as_ptr() as usize) < b)))
                            .map(|v| v.2.clone())
                    })
                };
                // (A procedural macro's hygienic names have no definition
                // site to see locals of.)
                // (`self` is seen only by a macro written inside the method.)
                let fallback = ctx != 0
                    && ctx < super::PROC_CTX
                    && (name != "self" || body_start.is_some_and(|b| {
                        self.ribs.iter().rev().flat_map(|rib| &rib.values).find(|v| v.0 == "self").is_some_and(|v| match v.2 {
                            Res::Local(p) => b.wrapping_sub(self.ast.token(p).0.as_ptr() as usize) < 1 << 20,
                            _ => true,
                        })
                    }));
                if let Some(res) = find(ctx).or_else(|| if fallback { find(0) } else { None }) {
                    return Some(res);
                }
            } else if ns == Ns::Type {
                // A generic parameter written in an opaque macro's body is
                // seen only by names written there, and one written
                // outside only by names written outside
                // (`fn f<$T: Clone, T: PartialEq>(t1: $T, t2: T)`).
                let r = self.r;
                let ctx = r.ctx_of(name);
                let opaque = r.in_opaque_body(name);
                let sees = |n: &str| n == "Self" || r.ctx_of(n) == ctx || !(opaque || r.in_opaque_body(n));
                for rib in self.ribs.iter().rev() {
                    if let Some((_, res)) = rib.types.iter().rev().find(|(n, _)| *n == name && sees(n)) {
                        return Some(res.clone());
                    }
                }
            }
        }
        let r = self.r;
        // The enclosing blocks, then the module.
        let mut m = self.module;
        loop {
            if let Some(res) = r.lookup(m, name, ns, self.module) {
                return Some(res);
            }
            let module = &r.modules[m.0 as usize];
            match module.parent {
                Some(p) if module.block => m = p,
                _ => break,
            }
        }
        if ns == Ns::Type
            && let Some(root) = r.extern_prelude_in(self.krate, name, true)
        {
            return Some(Res::Def(r.modules[root.0 as usize].def.unwrap()));
        }
        if let Some(p) = r.preludes[self.krate as usize]
            && !self.fallback
            && !r.without_prelude(self.module)
            && let Some(res) = r.lookup(p, name, ns, self.module)
        {
            return Some(res);
        }
        if ns == Ns::Type
            && let Some(&p) = PRIMITIVES.iter().find(|&&p| p == name)
        {
            return Some(Res::PrimTy(p));
        }
        if ns == Ns::Macro {
            // Exported macros of every crate (the `#[macro_use]` prelude).
            for &root in &r.roots {
                if let Some(res) = r.lookup(root, name, Ns::Macro, root) {
                    return Some(res);
                }
            }
        }
        None
    }

    /// A whole path in `ns`.
    fn resolve_path(&self, path: NodeId, ns: Ns) -> Option<Res> {
        let (rooted, qself, segs) = segments(self.ast, path);
        if qself.is_some() {
            return Some(Res::Partial(Box::new(Res::PrimTy("<qualified>")), segs.len() as u32));
        }
        let names: Vec<&str> = segs.iter().map(|s| s.0).collect();
        if names.is_empty() {
            return None;
        }
        if names.len() == 1 && !rooted {
            if names[0] == "Self" {
                return self.lookup_name("Self", Ns::Type, true);
            }
            // A generic argument `N` is read as a type, but may be a
            // constant (a const parameter or item), as rustc also tries.
            // A module is never a type: `u8` in a type is the primitive
            // even where a module `u8` is in scope (as in `core`).
            if ns == Ns::Type
                && let Some(&p) = PRIMITIVES.iter().find(|&&p| p == names[0])
                && let Some(Res::Def(d)) = self.lookup_name(names[0], ns, true)
                && self.r.defs[d.0 as usize].kind == DefKind::Mod
            {
                return Some(Res::PrimTy(p));
            }
            return self
                .lookup_name(names[0], ns, true)
                .or_else(|| if ns == Ns::Type { self.lookup_name(names[0], Ns::Value, true) } else { None });
        }
        // The first segment: a keyword, `Self`, or a name in type scope.
        let first = names[0];
        let (cur, used) = if rooted || matches!(first, "crate" | "self" | "super") {
            let root = self.ast.child(path, Kind::PathRoot).map(|n| self.ast.token(n));
            let edition = self.r.path_edition(self.krate, root);
            // (`$crate` of a crate the program has no name for: a library's macro in std.)
            match self.r.path_start(&names, rooted, self.module, self.krate, edition) {
                Some(x) => x,
                None if rooted && root.is_some_and(crate::expand::is_synthetic) => (self.r.crate_root(first)?, 1),
                None => return None,
            }
        } else {
            let res = self.lookup_name(first, Ns::Type, true)?;
            match self.r.module_of_res(&res) {
                Some(m) => (m, 1),
                None => return Some(Res::Partial(Box::new(res), (names.len() - 1) as u32)),
            }
        };
        let last = names.len() - 1;
        let start = cur;
        let res = self.follow_path(&names, cur, used, ns);
        // `char::is_whitespace` where a module `char` is in scope: the
        // primitive type, as rustc tries when the module has no such name.
        if res.is_none()
            && used == 1
            && start != self.module
            && let Some(&p) = PRIMITIVES.iter().find(|&&p| p == first)
        {
            return Some(Res::Partial(Box::new(Res::PrimTy(p)), last as u32));
        }
        res
    }

    /// Follows `names[used..]` from module `cur`, the last in `ns`.
    fn follow_path(&self, names: &[&str], mut cur: ModId, used: usize, ns: Ns) -> Option<Res> {
        let last = names.len() - 1;
        for (i, &name) in names.iter().enumerate().skip(used) {
            let want = if i == last { ns } else { Ns::Type };
            let from = if self.lenient { cur } else { self.module };
            let found = self.r.lookup(cur, name, want, from).or_else(|| {
                // The last segment of a path in one namespace may name the
                // other: `Struct { }` and `Enum::Unit`.
                if i == last && ns != Ns::Macro {
                    let other = if ns == Ns::Value { Ns::Type } else { Ns::Value };
                    self.r.lookup(cur, name, other, from)
                } else {
                    None
                }
            });
            let res = match found {
                Some(r) => r,
                None => {
                    // A name an enum does not define (`Ordering::is_lt`)
                    // is an associated item, for type checking to find.
                    let def = self.r.modules[cur.0 as usize].def?;
                    if self.r.defs[def.0 as usize].kind == DefKind::Enum {
                        return Some(Res::Partial(Box::new(Res::Def(def)), (last - i + 1) as u32));
                    }
                    return None;
                }
            };
            if i == last {
                return Some(res);
            }
            match self.r.module_of_res(&res) {
                Some(m) => cur = m,
                None => return Some(Res::Partial(Box::new(res), (last - i) as u32)),
            }
        }
        // The path is only keywords: `crate`, `super`.
        self.r.modules[cur.0 as usize].def.map(Res::Def)
    }

    fn record(&mut self, path: NodeId, ns: Ns) {
        // A path written in a macro 2.0's body resolves where the macro is;
        // failing that (an item the expansion itself defines, which full
        // hygiene would see), where it was called.
        let saved = self.module;
        let mut res = None;
        let mut tried = false;
        if let Some(m) = self.r.def_site_module(self.ast.token(path).0) {
            tried = true;
            // (Its `crate` is the macro's crate.)
            let saved_krate = self.krate;
            self.module = m;
            self.krate = self.r.modules[m.0 as usize].krate;
            res = self.resolve_path(path, ns);
            self.module = saved;
            self.krate = saved_krate;
        }
        self.fallback = tried && res.is_none();
        let res = res.or_else(|| self.resolve_path(path, ns));
        self.fallback = false;
        // A path only a private name in the way hides keeps what it names
        // (so the errors that follow are found); the resolver says E0603.
        let res = res.or_else(|| {
            self.lenient = true;
            let kept = self.resolve_path(path, ns);
            self.lenient = false;
            kept.filter(|k| !matches!(k, Res::Partial(..))).inspect(|_| self.hidden.push(path))
        });
        if let Some(res) = res {
            self.out[path.0 as usize] = Some(res);
        }
    }

    // ---- scopes ----

    fn push(&mut self) {
        self.ribs.push(Rib::default());
    }

    fn pop(&mut self) {
        self.ribs.pop();
    }

    fn rib(&mut self) -> &mut Rib<'s> {
        if self.ribs.is_empty() {
            self.push();
        }
        self.ribs.last_mut().unwrap()
    }

    /// Generic parameters of an item, into the current rib.
    fn generics(&mut self, item: NodeId) {
        let Some(g) = self.ast.child(item, Kind::Generics) else { return };
        for &p in self.ast.children(g) {
            let Some(n) = self.ast.child(p, Kind::Name) else { continue };
            let name = self.ast.token(n).ident_name();
            match self.ast.kind(p) {
                Kind::TypeParam => self.rib().types.push((name, Res::Generic(p))),
                // Generic parameters are not hygienic, as locals are.
                Kind::ConstParam => self.rib().values.push((name, ANY_CTX, Res::Generic(p))),
                _ => {}
            }
        }
    }

    /// The names a pattern binds, resolving the paths in it as it goes.
    /// An identifier that names a unit struct, unit variant or constant in
    /// scope is that, not a new binding.
    fn pattern(&mut self, pat: NodeId, binds: &mut Vec<(&'s str, u32, Res)>) {
        match self.ast.kind(pat) {
            Kind::IdentPat => {
                let Some(n) = self.ast.child(pat, Kind::Name) else { return };
                let name = self.ast.token(n).ident_name();
                let plain = !self.ast.children(pat).iter().any(|&c| matches!(self.ast.kind(c), Kind::Keyword))
                    && self.ast.children(pat).len() == 1;
                if plain
                    && let Some(res) = self.lookup_name(name, Ns::Value, false)
                    && let Res::Def(d) = &res
                    && matches!(
                        self.r.defs[d.0 as usize].kind,
                        DefKind::Struct | DefKind::Variant | DefKind::Const | DefKind::AssocConst
                    )
                {
                    self.out[pat.0 as usize] = Some(res);
                    return;
                }
                binds.push((name, self.r.ctx_of(name), Res::Local(pat)));
                for &c in self.ast.children(pat) {
                    if !matches!(self.ast.kind(c), Kind::Name | Kind::Keyword) {
                        self.pattern(c, binds);
                    }
                }
            }
            // `p if e`: `e` sees what `p` binds.
            Kind::GuardPat => {
                let kids = self.ast.children(pat).to_vec();
                let mut inner = Vec::new();
                self.pattern(kids[0], &mut inner);
                self.push();
                self.rib().values.extend(inner.iter().cloned());
                self.walk(kids[1]);
                self.pop();
                binds.extend(inner);
            }
            Kind::PathPat | Kind::TupleStructPat => {
                let kids = self.ast.children(pat).to_vec();
                if let Some(&p) = kids.first() {
                    self.record(p, Ns::Value);
                    self.generic_args_of(p);
                }
                for &c in &kids[1..] {
                    self.pattern(c, binds);
                }
            }
            Kind::StructPat => {
                let kids = self.ast.children(pat).to_vec();
                if let Some(&p) = kids.first() {
                    self.record(p, Ns::Type);
                    self.generic_args_of(p);
                }
                for &c in &kids[1..] {
                    self.pattern(c, binds);
                }
            }
            Kind::FieldPat => {
                for &c in self.ast.children(pat).to_vec().iter() {
                    if !matches!(self.ast.kind(c), Kind::Name | Kind::Literal | Kind::Attribute | Kind::DocComment) {
                        self.pattern(c, binds);
                    }
                }
            }
            Kind::PatMacro => {
                if let Some(p) = self.ast.child(pat, Kind::Path) {
                    self.record(p, Ns::Macro);
                }
            }
            // Range ends may be paths (constants); literals have none.
            Kind::LitPat | Kind::RangePat | Kind::ConstBlock => {
                for c in self.ast.children(pat).to_vec() {
                    match self.ast.kind(c) {
                        Kind::PathPat => {
                            if let Some(&p) = self.ast.children(c).first() {
                                self.path(p, Ns::Value);
                            }
                        }
                        Kind::Op | Kind::Literal => {}
                        Kind::LitPat => {}
                        _ => self.walk(c),
                    }
                }
            }
            _ => {
                for c in self.ast.children(pat).to_vec() {
                    self.pattern(c, binds);
                }
            }
        }
    }

    /// Binds a pattern's names in the current rib.
    fn bind_pattern(&mut self, pat: NodeId) {
        let mut binds = Vec::new();
        self.pattern(pat, &mut binds);
        self.rib().values.extend(binds);
    }

    /// Walks the generic arguments inside a path's segments.
    fn generic_args_of(&mut self, path: NodeId) {
        for c in self.ast.children(path).to_vec() {
            match self.ast.kind(c) {
                Kind::Segment => {
                    for a in self.ast.children(c).to_vec().into_iter().skip(1) {
                        self.walk(a);
                    }
                }
                Kind::QSelf => self.walk(c),
                _ => {}
            }
        }
    }

    /// A path in namespace `ns`, and the types inside it.
    fn path(&mut self, path: NodeId, ns: Ns) {
        self.record(path, ns);
        self.generic_args_of(path);
    }

    /// `reuse ...`: the function (or a trait or module's functions) it
    /// calls, and the expression its first argument becomes, which has
    /// `self` in scope. `reuse impl<A> Tr<A> for T`: the generics, then the
    /// types.
    fn delegation(&mut self, n: NodeId) {
        let kids = self.ast.children(n).to_vec();
        let member = std::mem::take(&mut self.member);
        let outer_ribs = if member { 0 } else { self.ribs.len() };
        let base = self.ribs.len();
        self.push();
        self.generics(n);
        // `reuse impl`: the `self` of the block is the one of the `impl`
        // keyword's hygiene (one written by a macro's caller is not it).
        let impl_kw = kids.iter().copied().find(|&c| self.ast.kind(c) == Kind::Keyword && self.ast.token(c).0 == "impl");
        let self_ctx = impl_kw.map_or(ANY_CTX, |k| self.r.ctx_of(self.ast.token(k).0));
        let listed = kids.iter().any(|&c| matches!(self.ast.kind(c), Kind::UseGroup | Kind::UseGlob));
        let mut prefix = None;
        for &c in &kids {
            match self.ast.kind(c) {
                Kind::Path if listed => {
                    prefix = Some(c);
                    self.path(c, Ns::Type);
                }
                Kind::Path => self.path(c, Ns::Value),
                // `Tr::{a, b}`: each a function of `Tr`.
                Kind::UseGroup => {
                    // (`<T as Tr>::{..}`: the functions of `Tr`.)
                    let traits = prefix
                        .and_then(|p| self.ast.child(p, Kind::QSelf))
                        .and_then(|q| self.ast.children(q).get(1).copied())
                        .and_then(|t| self.ast.children(t).first().copied())
                        .and_then(|tp| self.out[tp.0 as usize].clone());
                    let module = traits
                        .or_else(|| prefix.and_then(|p| self.out[p.0 as usize].clone()))
                        .and_then(|r| self.r.module_of_res(&r));
                    for &t in self.ast.children(c) {
                        let Some(p) = self.ast.child(t, Kind::Path) else { continue };
                        let name = self.ast.children(p).iter().find_map(|&s| self.ast.child(s, Kind::Name));
                        let found = module.zip(name).and_then(|(m, name)| {
                            self.r.lookup(m, self.ast.token(name).ident_name(), Ns::Value, self.module)
                        });
                        // Not found (a `<T as Tr>::{..}` the resolver
                        // does not follow): what the prefix is.
                        self.out[p.0 as usize] = found.or_else(|| prefix.and_then(|q| self.out[q.0 as usize].clone()));
                    }
                }
                // The block is the body of an item: the locals and the generics
                // around are not its own (`Self` of an enclosing impl is).
                Kind::Block => {
                    let outer_self = self.ribs[..outer_ribs.min(base)].iter().rev().find_map(|r| r.types.iter().rev().find(|t| t.0 == "Self").cloned());
                    let hidden: Vec<Rib<'s>> = self.ribs.drain(..outer_ribs).collect();
                    self.push();
                    if let Some(s) = outer_self {
                        self.rib().types.push(s);
                    }
                    self.rib().values.push(("self", self_ctx, Res::Local(n)));
                    self.walk(c);
                    self.pop();
                    self.ribs.splice(0..0, hidden);
                }
                Kind::Attribute | Kind::DocComment | Kind::Visibility | Kind::Keyword | Kind::Generics | Kind::Rename => {}
                _ => self.walk(c),
            }
        }
        self.pop();
    }

    /// An `if` or `while` condition: `let` bindings in it are visible in
    /// the rest of the condition and in the body (the caller's rib).
    fn condition(&mut self, e: NodeId) {
        match self.ast.kind(e) {
            Kind::Let => {
                let kids = self.ast.children(e).to_vec();
                if let [pat, value] = kids.as_slice() {
                    self.walk(*value);
                    self.bind_pattern(*pat);
                }
            }
            Kind::Binary if self.ast.text(self.ast.children(e)[1]) == "&&" => {
                let kids = self.ast.children(e).to_vec();
                self.condition(kids[0]);
                self.condition(kids[2]);
            }
            _ => self.walk(e),
        }
    }

    /// An item: it starts with no locals in scope, and its own generics.
    fn item(&mut self, item: NodeId) {
        // `Self` of an enclosing impl stays in scope (`fn bar() -> S {
        // Self(0) }` inside a method), as rustc allows for one that is not
        // generic; items with a `Self` of their own bind it again.
        let outer_self = self.ribs.iter().rev().find_map(|r| r.types.iter().rev().find(|t| t.0 == "Self").cloned());
        let saved = std::mem::take(&mut self.ribs);
        if let Some(s) = outer_self {
            self.push();
            self.rib().types.push(s);
        }
        self.item_body(item);
        self.ribs = saved;
    }

    /// An item's insides, with the scopes it makes.
    fn item_body(&mut self, item: NodeId) {
        let kind = self.ast.kind(item);
        self.push();
        match kind {
            Kind::Impl | Kind::Trait | Kind::TraitAlias | Kind::Struct | Kind::Enum | Kind::Union => {
                let file = self.file;
                self.rib().types.push(("Self", Res::SelfTy(file, item)));
            }
            _ => {}
        }
        self.generics(item);
        let saved_module = self.module;
        if kind == Kind::Mod
            && let Some(&m) = self.r.module_of.get(&(self.krate, self.file, item))
        {
            self.module = m;
        }
        for c in self.ast.children(item).to_vec() {
            match self.ast.kind(c) {
                Kind::Params => {
                    for p in self.ast.children(c).to_vec() {
                        match self.ast.kind(p) {
                            Kind::SelfParam => {
                                let tok = self.ast.child(p, Kind::Name).map_or("self", |n| self.ast.token(n).0);
                                let ctx = self.r.ctx_of(tok);
                                self.rib().values.push(("self", ctx, Res::Local(p)));
                                if let Some(t) =
                                    self.ast.children(p).iter().copied().find(|&t| is_type(self.ast.kind(t)))
                                {
                                    self.walk(t);
                                }
                            }
                            Kind::Param | Kind::Variadic => {
                                let kids = self.ast.children(p).to_vec();
                                let kids: Vec<NodeId> = kids
                                    .into_iter()
                                    .filter(|&k| !matches!(self.ast.kind(k), Kind::Attribute | Kind::DocComment))
                                    .collect();
                                if kids.len() == 2 || self.ast.kind(p) == Kind::Variadic && kids.len() == 1 {
                                    if let Some(&t) = kids.get(1) {
                                        self.walk(t);
                                    }
                                    self.bind_pattern(kids[0]);
                                } else if let Some(&t) = kids.first() {
                                    self.walk(t);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                // Items of impls and traits keep the impl's or trait's
                // generics and `Self`.
                Kind::Fn | Kind::Const | Kind::TypeAlias | Kind::MacroCall
                    if matches!(kind, Kind::Impl | Kind::Trait) =>
                {
                    self.push();
                    self.item_body(c);
                    self.pop();
                }
                k if is_item(k) => self.item(c),
                Kind::Delegation if matches!(kind, Kind::Impl | Kind::Trait) => {
                    self.member = true;
                    self.walk(c);
                    self.member = false;
                }
                _ => self.walk(c),
            }
        }
        self.module = saved_module;
        self.pop();
    }

    // ---- the walk ----

    fn walk(&mut self, n: NodeId) {
        // `for<T> T: Trait`, `dyn for<T> Fn(T)`: the binder's type
        // parameters are in scope in what it binds.
        if let Some(f) = self.ast.child(n, Kind::ForLifetimes)
            && let params = self
                .ast
                .children(f)
                .iter()
                .copied()
                .filter(|&p| matches!(self.ast.kind(p), Kind::TypeParam | Kind::ConstParam))
                .collect::<Vec<_>>()
            && !params.is_empty()
        {
            self.push();
            for p in params {
                if let Some(name) = self.ast.child(p, Kind::Name) {
                    let name = self.ast.token(name).ident_name();
                    // (`for<const C: usize>` is parsed as a type parameter with `const` before it.)
                    let constant = self.ast.children(p).iter().any(|&x| self.ast.kind(x) == Kind::Keyword && self.ast.token(x).0 == "const");
                    if self.ast.kind(p) == Kind::ConstParam || constant {
                        self.rib().values.push((name, ANY_CTX, Res::Generic(p)));
                    } else {
                        self.rib().types.push((name, Res::Generic(p)));
                    }
                }
            }
            self.walk_node(n);
            self.pop();
            return;
        }
        self.walk_node(n);
    }

    fn walk_node(&mut self, n: NodeId) {
        let kind = self.ast.kind(n);
        match kind {
            Kind::TokenTree
            | Kind::Attribute
            | Kind::InnerAttribute
            | Kind::DocComment
            | Kind::Visibility
            | Kind::ImplRestriction
            | Kind::Use
            | Kind::MacroRules
            | Kind::MacroDef
            | Kind::ExternCrate => {}
            _ if kind.is_leaf() => {}
            Kind::Crate => {
                for c in self.ast.children(n).to_vec() {
                    self.walk(c);
                }
            }
            _ if is_item(kind) => self.item(n),
            Kind::Delegation => self.delegation(n),
            Kind::PathExpr => {
                if let Some(&p) = self.ast.children(n).first() {
                    self.path(p, Ns::Value);
                }
            }
            Kind::PathType | Kind::TraitBound => {
                for c in self.ast.children(n).to_vec() {
                    if self.ast.kind(c) == Kind::Path {
                        self.path(c, Ns::Type);
                    } else {
                        self.walk(c);
                    }
                }
            }
            Kind::StructExpr => {
                let kids = self.ast.children(n).to_vec();
                if let Some(&p) = kids.first() {
                    self.path(p, Ns::Type);
                }
                for &c in &kids[1..] {
                    self.walk(c);
                }
            }
            Kind::FieldInit => {
                let kids = self.ast.children(n).to_vec();
                match kids.iter().copied().find(|&c| !matches!(self.ast.kind(c), Kind::Attribute | Kind::DocComment)) {
                    // `S { a }`: the field's name is also a value in scope.
                    Some(name) if kids.len() == 1 && self.ast.kind(name) == Kind::Name => {
                        let s = self.ast.token(name).ident_name();
                        if let Some(res) = self.lookup_name(s, Ns::Value, true) {
                            self.out[name.0 as usize] = Some(res);
                        }
                    }
                    _ => {
                        for c in kids {
                            if !matches!(self.ast.kind(c), Kind::Name | Kind::Literal) {
                                self.walk(c);
                            }
                        }
                    }
                }
            }
            Kind::MacroCall | Kind::TypeMacro | Kind::PatMacro => {
                if let Some(p) = self.ast.child(n, Kind::Path) {
                    self.record(p, Ns::Macro);
                }
                // What expansion added to a call it left (`asm!`'s
                // operands): expressions like any other.
                for c in self.ast.children(n).to_vec() {
                    if !matches!(self.ast.kind(c), Kind::Path | Kind::TokenTree | Kind::Attribute | Kind::DocComment) {
                        self.walk(c);
                    }
                }
            }
            Kind::Block => {
                let saved = self.module;
                if let Some(&m) = self.r.module_of.get(&(self.krate, self.file, n)) {
                    self.module = m;
                }
                self.push();
                for c in self.ast.children(n).to_vec() {
                    match self.ast.kind(c) {
                        Kind::LetStmt => {
                            // The value and type first, then the bindings,
                            // which are visible after the statement.
                            let kids = self.ast.children(c).to_vec();
                            let mut pat = None;
                            for k in kids {
                                match self.ast.kind(k) {
                                    Kind::Attribute | Kind::DocComment | Kind::Keyword => {}
                                    _ if pat.is_none() => pat = Some(k),
                                    _ => self.walk(k),
                                }
                            }
                            if let Some(p) = pat {
                                self.bind_pattern(p);
                            }
                        }
                        _ => self.walk(c),
                    }
                }
                self.pop();
                self.module = saved;
            }
            Kind::If | Kind::While => {
                let kids = self.ast.children(n).to_vec();
                let start = kids.iter().position(|&k| self.ast.kind(k) != Kind::Lifetime).unwrap_or(0);
                self.push();
                self.condition(kids[start]);
                self.walk(kids[start + 1]);
                self.pop();
                for &k in &kids[start + 2..] {
                    self.walk(k);
                }
            }
            Kind::For => {
                let kids: Vec<NodeId> = self
                    .ast
                    .children(n)
                    .iter()
                    .copied()
                    .filter(|&k| !matches!(self.ast.kind(k), Kind::Lifetime | Kind::Keyword))
                    .collect();
                if let [pat, iter, body] = kids.as_slice() {
                    self.walk(*iter);
                    self.push();
                    self.bind_pattern(*pat);
                    self.walk(*body);
                    self.pop();
                }
            }
            Kind::MatchArm => {
                self.push();
                let kids = self.ast.children(n).to_vec();
                let mut seen_pat = false;
                for k in kids {
                    match self.ast.kind(k) {
                        Kind::Attribute | Kind::DocComment => {}
                        _ if !seen_pat => {
                            self.bind_pattern(k);
                            seen_pat = true;
                        }
                        Kind::Guard => {
                            let g = self.ast.children(k)[0];
                            self.condition(g);
                        }
                        _ => self.walk(k),
                    }
                }
                self.pop();
            }
            Kind::Closure => {
                self.push();
                for c in self.ast.children(n).to_vec() {
                    if self.ast.kind(c) == Kind::ClosureParams {
                        for p in self.ast.children(c).to_vec() {
                            let kids: Vec<NodeId> = self
                                .ast
                                .children(p)
                                .iter()
                                .copied()
                                .filter(|&k| !matches!(self.ast.kind(k), Kind::Attribute | Kind::DocComment))
                                .collect();
                            if let Some(&t) = kids.get(1) {
                                self.walk(t);
                            }
                            if let Some(&pat) = kids.first() {
                                self.bind_pattern(pat);
                            }
                        }
                    } else {
                        self.walk(c);
                    }
                }
                self.pop();
            }
            Kind::Let => self.condition(n),
            Kind::Field => {
                // `a.b`: only the receiver has names (and the generic
                // arguments of `a.b::<T>` written with no call).
                let kids = self.ast.children(n).to_vec();
                if let Some(&e) = kids.first() {
                    self.walk(e);
                }
                if let Some(&s) = kids.get(1) {
                    for a in self.ast.children(s).to_vec().into_iter().skip(1) {
                        self.walk(a);
                    }
                }
            }
            Kind::MethodCall => {
                let kids = self.ast.children(n).to_vec();
                self.walk(kids[0]);
                // The method's generic arguments, then the arguments.
                for a in self.ast.children(kids[1]).to_vec().into_iter().skip(1) {
                    self.walk(a);
                }
                self.walk(kids[2]);
            }
            _ if is_pattern(kind) => {
                let mut binds = Vec::new();
                self.pattern(n, &mut binds);
            }
            _ => {
                for c in self.ast.children(n).to_vec() {
                    self.walk(c);
                }
            }
        }
    }
}

fn is_item(k: Kind) -> bool {
    use Kind::*;
    matches!(k, Fn | Struct | Union | Enum | Trait | TraitAlias | Impl | Mod | Const | Static | TypeAlias | ExternBlock)
}

fn is_type(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        PathType
            | RefType
            | PtrType
            | ArrayType
            | SliceType
            | TupleType
            | ParenType
            | PatternType
            | NeverType
            | InferType
            | TypeofType
            | FnPtrType
            | ImplTraitType
            | DynTraitType
            | UnsafeBinderType
            | BuiltinType
            | TypeMacro
    )
}

fn is_pattern(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        WildPat
            | RestPat
            | IdentPat
            | LitPat
            | RangePat
            | RefPat
            | TuplePat
            | ParenPat
            | GuardPat
            | SlicePat
            | PathPat
            | TupleStructPat
            | StructPat
            | OrPat
            | BoxPat
            | NeverPat
            | BuiltinPat
            | PatMacro
    )
}

impl Resolver<'_> {
    /// Every path in expressions, types and patterns, with what it resolved
    /// to (`??` if nothing): `file:line:col path -> resolution`.
    pub fn dump(&self, crates: &[ParsedCrate], sources: &crate::source::SourceMap) -> String {
        let mut out = String::new();
        for (k, c) in crates.iter().enumerate() {
            for (i, f) in c.files.iter().enumerate() {
                let mut paths = Vec::new();
                collect_path_nodes(&f.ast, f.ast.root, &mut paths);
                for p in paths {
                    let t = f.ast.token(p);
                    let at = sources.find(t.0).map_or_else(|| "<expansion>".to_string(), |s| s.locate(t.0).to_string());
                    let what = self.res_of(k, i, p).map_or_else(|| "??".to_string(), |r| self.describe(r));
                    out.push_str(&format!("{at} {} -> {what}\n", f.ast.text(p)));
                }
            }
        }
        out
    }

    /// Counts what the paths of `crates` resolved to.
    pub fn stats(&self, crates: &[ParsedCrate]) -> ResolveStats {
        let s = ResolveStats {
            defs: self.defs.len(),
            modules: self.modules.len(),
            imports: self.imports.len(),
            imports_failed: self.failed_imports.len(),
            ..Default::default()
        };
        self.count_crates(crates, 0..crates.len(), s)
    }

    /// The same for crate `k` alone: its imports and paths (`defs` and
    /// `modules` are still the session's).
    pub fn crate_stats(&self, crates: &[ParsedCrate], k: usize) -> ResolveStats {
        let s = ResolveStats {
            defs: self.defs.len(),
            modules: self.modules.len(),
            imports: self.imports.iter().filter(|i| i.krate as usize == k).count(),
            imports_failed: self.failed_imports.iter().filter(|&&i| self.imports[i].krate as usize == k).count(),
            ..Default::default()
        };
        self.count_crates(crates, k..k + 1, s)
    }

    fn count_crates(&self, crates: &[ParsedCrate], ks: std::ops::Range<usize>, mut s: ResolveStats) -> ResolveStats {
        let mut missing: FastMap<String, usize> = FastMap::default();
        for k in ks {
            for (i, f) in crates[k].files.iter().enumerate() {
                let res = &self.res[k][i];
                count_paths(&f.ast, f.ast.root, res, &mut s, &mut missing);
            }
        }
        let mut names: Vec<(String, usize)> = missing.into_iter().collect();
        names.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        s.unresolved_names = names;
        s
    }
}

/// The path nodes under `n` that resolution looks at, in tree order.
fn collect_path_nodes(ast: &Ast, n: NodeId, out: &mut Vec<NodeId>) {
    let kind = ast.kind(n);
    if matches!(
        kind,
        Kind::Use
            | Kind::Visibility
            | Kind::ImplRestriction
            | Kind::Attribute
            | Kind::InnerAttribute
            | Kind::TokenTree
            | Kind::MacroRules
            | Kind::MacroDef
    ) {
        return;
    }
    if kind == Kind::Path {
        out.push(n);
    }
    for &c in ast.children(n) {
        collect_path_nodes(ast, c, out);
    }
}

/// Counts the paths under `n` in expressions, types and patterns (not in
/// `use`, visibilities, attributes or macro input).
fn count_paths(ast: &Ast, n: NodeId, res: &[Option<Res>], s: &mut ResolveStats, missing: &mut FastMap<String, usize>) {
    let kind = ast.kind(n);
    if matches!(
        kind,
        Kind::Use
            | Kind::Visibility
            | Kind::ImplRestriction
            | Kind::Attribute
            | Kind::InnerAttribute
            | Kind::TokenTree
            | Kind::MacroRules
            | Kind::MacroDef
    ) {
        return;
    }
    if kind == Kind::Path {
        s.paths += 1;
        match res.get(n.0 as usize).and_then(Option::as_ref) {
            Some(Res::Partial(..)) => s.partial += 1,
            Some(_) => s.resolved += 1,
            None => {
                s.unresolved += 1;
                let (_, _, segs) = segments(ast, n);
                let first = segs.first().map_or("", |x| x.0);
                *missing.entry(first.to_string()).or_default() += 1;
            }
        }
        // Paths inside generic arguments are counted on their own.
        for &c in ast.children(n) {
            count_paths(ast, c, res, s, missing);
        }
        return;
    }
    for &c in ast.children(n) {
        count_paths(ast, c, res, s, missing);
    }
}
