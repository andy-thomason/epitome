//! Resolving `use` declarations to a fixed point, and finding each crate's
//! prelude.

use super::{DefKind, ImportKind, ModId, Ns, Res, Resolver, Vis};
use crate::lexer::Edition;

/// What trying an import gave.
enum Outcome {
    Done,
    /// Not yet: something it needs may come from another import.
    Wait,
}

pub(super) fn resolve_imports(r: &mut Resolver) {
    let mut pending: Vec<usize> = (0..r.imports.len()).collect();
    loop {
        let before = pending.len();
        let mut still = Vec::new();
        for i in pending {
            match try_import(r, i) {
                Outcome::Done => {}
                Outcome::Wait => still.push(i),
            }
        }
        pending = still;
        if pending.len() == before {
            break;
        }
    }
    // Imports from a proc-macro library (`use test_macros::Derive;`) are of
    // macros, which expansion finds by name: nothing to bind here.
    pending.retain(|&i| {
        let imp = &r.imports[i];
        let first = imp.path.iter().find(|&&s| !matches!(s, "crate" | "self" | "" | "::"));
        !first.is_some_and(|first| r.crate_proc_macros[imp.krate as usize].iter().any(|p| p == first))
    });
    r.failed_imports = pending;
    find_preludes(r);
}

impl<'s> Resolver<'s> {
    /// The crate root module of a crate named `name` in the session.
    pub(super) fn crate_root(&self, name: &str) -> Option<ModId> {
        self.crate_index
            .get(name)
            .map(|&k| self.roots[k])
            .or_else(|| self.crate_namespaces.iter().find(|n| n.0 == name).map(|n| n.1))
    }

    /// A crate in crate `krate`'s extern prelude: a crate of the session by
    /// its name (one of its deps, if it has a list of them), or an `extern
    /// crate` (perhaps renamed) at the crate root.
    pub(super) fn extern_prelude(&self, krate: u32, name: &str) -> Option<ModId> {
        self.extern_prelude_in(krate, name, false)
    }

    /// As `extern_prelude`; `strict` for a name written without `::` (and so
    /// not what a macro's `$crate` made), where `alloc` is not there unless
    /// the program says `extern crate alloc`.
    pub(super) fn extern_prelude_in(&self, krate: u32, name: &str, strict: bool) -> Option<ModId> {
        let root = self.roots[krate as usize];
        if let Some(b) = self.modules[root.0 as usize].names.get(&(name, Ns::Type))
            && let Res::Def(d) = b.res
            && self.defs[d.0 as usize].parent.is_none()
        {
            return self.defs[d.0 as usize].module;
        }
        // (`alloc` is a crate of the program only if it says `extern crate alloc`.)
        if strict && name == "alloc" && self.crate_user[krate as usize] {
            return None;
        }
        if let Some(deps) = &self.crate_deps[krate as usize]
            && !deps.iter().any(|d| d == name || d.strip_prefix(name).is_some_and(|r| r.starts_with("::")))
        {
            return None;
        }
        self.crate_root(name)
    }

    /// The module a path's first segment starts from, for a path written
    /// in module `m` of crate `krate`: `crate`, `self`, `super`, an extern
    /// crate, or (2018 on) a name in `m`. Returns the module, and how many
    /// segments it used.
    pub(crate) fn path_start(
        &self,
        path: &[&str],
        rooted: bool,
        m: ModId,
        krate: u32,
        edition: Edition,
    ) -> Option<(ModId, usize)> {
        let normal = self.modules[m.0 as usize].normal;
        let first = *path.first()?;
        if rooted {
            // `::a`: a crate in 2018 on; the crate root in 2015.
            return if edition >= Edition::E2018 {
                Some((self.extern_prelude(krate, first)?, 1))
            } else {
                Some((self.roots[krate as usize], 0))
            };
        }
        match first {
            "crate" => Some((self.roots[krate as usize], 1)),
            "self" => Some((normal, 1)),
            "super" => {
                let mut cur = normal;
                let mut used = 0;
                while path.get(used) == Some(&"super") {
                    cur = self.modules[cur.0 as usize].parent.map(|p| self.modules[p.0 as usize].normal)?;
                    used += 1;
                }
                Some((cur, used))
            }
            _ if edition < Edition::E2018 => Some((self.roots[krate as usize], 0)),
            _ => {
                // A name in scope here, else a crate.
                if let Some(res) =
                    self.lookup(m, first, Ns::Type, m).or_else(|| self.lookup(normal, first, Ns::Type, m))
                    && let Some(md) = self.module_of_res(&res)
                {
                    return Some((md, 1));
                }
                if let Some(c) = self.extern_prelude_in(krate, first, true) {
                    return Some((c, 1));
                }
                // A name of the standard prelude (`use Default::default;`).
                let p = prelude_module(self, krate as usize)?;
                let res = self.lookup(p, first, Ns::Type, m)?;
                Some((self.module_of_res(&res)?, 1))
            }
        }
    }

    /// Follows module names from `start` along `segs`.
    pub(super) fn follow(&self, start: ModId, segs: &[&str], from: ModId) -> Option<ModId> {
        let mut cur = start;
        for &s in segs {
            let res = self.lookup(cur, s, Ns::Type, from)?;
            cur = self.module_of_res(&res)?;
        }
        Some(cur)
    }
}

fn try_import(r: &mut Resolver, i: usize) -> Outcome {
    let imp = &r.imports[i];
    let (m, krate, edition, rooted, vis) = (imp.module, imp.krate, imp.edition, imp.rooted, imp.vis);
    let path = imp.path.clone();
    match imp.kind {
        ImportKind::Glob => {
            let Some((start, used)) = r.path_start(&path, rooted, m, krate, edition) else { return Outcome::Wait };
            let Some(target) = r.follow(start, &path[used..], m) else { return Outcome::Wait };
            let module = &mut r.modules[m.0 as usize];
            if module.parent.is_none() && !module.block {
                r.root_globs.insert(module.krate);
            }
            let globs = &mut module.globs;
            if target != m {
                match globs.iter_mut().find(|g| g.0 == target) {
                    // `use inner::*; pub use inner::*;`: the wider one.
                    Some(g) => {
                        if vis == Vis::Public {
                            g.1 = vis;
                        }
                    }
                    None => globs.push((target, vis)),
                }
            }
            Outcome::Done
        }
        ImportKind::Single(name) => {
            // (`use a::{};`: `a` is to be a module, an enum or a trait, and binds nothing.)
            let empty = name == "{}";
            let name = if empty { "_" } else { name };
            // `use a;` with one segment: a crate, or a name here.
            let (found, last) = if path.len() == 1 && !matches!(path[0], "crate" | "self" | "super") {
                let n = path[0];
                let mut found: Vec<(Ns, Res)> = Vec::new();
                for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                    // The enclosing blocks first (`use bar;` of a
                    // `macro_rules! bar` in the same function), then the
                    // module.
                    let mut cur = m;
                    let res = loop {
                        if let Some(res) = r.lookup(cur, n, ns, m) {
                            break Some(res);
                        }
                        let module = &r.modules[cur.0 as usize];
                        match module.parent {
                            Some(p) if module.block => cur = p,
                            _ => break None,
                        }
                    };
                    let normal = r.modules[m.0 as usize].normal;
                    if let Some(res) = res.or_else(|| r.lookup(normal, n, ns, m)) {
                        found.push((ns, res));
                    }
                }
                // 2015: a name at the crate root (`use Foo;` in a module).
                if found.is_empty() && edition < Edition::E2018 {
                    let root = r.roots[krate as usize];
                    for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                        if let Some(res) = r.lookup(root, n, ns, m) {
                            found.push((ns, res));
                        }
                    }
                }
                if found.is_empty()
                    && let Some(root) = r.extern_prelude_in(krate, n, true)
                {
                    found.push((Ns::Type, Res::Def(r.modules[root.0 as usize].def.unwrap())));
                }
                // The standard prelude (`use Ok;`).
                if found.is_empty()
                    && let Some(p) = prelude_module(r, krate as usize)
                {
                    for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                        if let Some(res) = r.lookup(p, n, ns, m) {
                            found.push((ns, res));
                        }
                    }
                }
                // `use bool;` (as `core::primitive` does).
                if found.is_empty()
                    && let Some(&p) = super::PRIMITIVES.iter().find(|&&p| p == n)
                {
                    found.push((Ns::Type, Res::PrimTy(p)));
                }
                (found, n)
            } else {
                let Some((start, used)) = r.path_start(&path, rooted, m, krate, edition) else { return Outcome::Wait };
                if used == path.len() {
                    // `use crate as c;`, `use super;`: the module itself.
                    let Some(def) = r.modules[start.0 as usize].def else { return Outcome::Wait };
                    (vec![(Ns::Type, Res::Def(def))], *path.last().unwrap())
                } else {
                    let Some(target) = r.follow(start, &path[used..path.len() - 1], m) else { return Outcome::Wait };
                    let last = *path.last().unwrap();
                    let mut found = Vec::new();
                    for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                        if let Some(res) = r.lookup(target, last, ns, m) {
                            found.push((ns, res));
                        }
                    }
                    (found, last)
                }
            };
            let mut found = found;
            if empty {
                found.retain(|(_, res)| !matches!(res, Res::Def(d) if matches!(r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Union | DefKind::Fn | DefKind::Const | DefKind::Static | DefKind::TypeAlias | DefKind::Variant)));
            }
            if found.is_empty() {
                return Outcome::Wait;
            }
            if !empty
                && let Some(module) = wide_reexport(r, i, &found, last)
            {
                r.wide_reexports.push((i, module));
            }
            for (ns, res) in found {
                r.bind(m, name, ns, res, vis);
            }
            Outcome::Done
        }
    }
}

/// Whether import `i` of `found` (the name `last`) gives it to more than
/// could see it, in every namespace; if so, whether it is a module.
fn wide_reexport(r: &Resolver, i: usize, found: &[(Ns, Res)], last: &str) -> Option<bool> {
    let imp = &r.imports[i];
    // The module the name is in.
    let target = if imp.path.len() == 1 {
        let mut cur = imp.module;
        loop {
            let module = &r.modules[cur.0 as usize];
            if found.iter().any(|(ns, _)| module.names.contains_key(&(last, *ns))) {
                break Some(cur);
            }
            match module.parent {
                Some(p) if module.block => cur = p,
                _ => break None,
            }
        }
    } else {
        let (start, used) = r.path_start(&imp.path, imp.rooted, imp.module, imp.krate, imp.edition)?;
        if used == imp.path.len() { None } else { r.follow(start, &imp.path[used..imp.path.len() - 1], imp.module) }
    };
    let itself = imp.path.iter().all(|&s| matches!(s, "self" | "super" | "crate"));
    let mut module = true;
    for &(ns, ref res) in found {
        let Res::Def(d) = *res else { return None };
        let def = &r.defs[d.0 as usize];
        let own = target.and_then(|t| r.modules[t.0 as usize].names.get(&(last, ns)));
        let item = match own {
            // (A variant is as visible as its enum.)
            _ if def.kind == DefKind::Variant => def.parent.and_then(|p| r.modules[p.0 as usize].def).map(|e| r.defs[e.0 as usize].vis)?,
            // (`macro_rules!` is seen by text, not by this.)
            _ if def.kind == DefKind::Macro => return None,
            Some(b) => b.vis,
            None if itself => def.module.map(|own| if def.parent.is_none() { Vis::Restricted(own) } else { def.vis })?,
            // (Through a glob, or the extern prelude.)
            None => return None,
        };
        let wide = match (item, imp.vis) {
            (Vis::Public, _) => false,
            (Vis::Restricted(_), Vis::Public) => true,
            (seen, Vis::Restricted(to)) => !r.visible(seen, to),
        };
        if !wide {
            return None;
        }
        module &= def.kind == DefKind::Mod;
    }
    (!found.is_empty()).then_some(module)
}

/// Each crate's prelude: what `#[prelude_import]` imports, or else
/// `std::prelude::rust_20xx` (`core`'s with `no_std`).
fn find_preludes(r: &mut Resolver) {
    for k in 0..r.roots.len() {
        r.preludes[k] = prelude_module(r, k);
    }
}

/// Crate `k`'s prelude module: its `#[prelude_import]`'s, or
/// `std::prelude::rust_20xx` (`core`'s with `no_std`).
pub(super) fn prelude_module(r: &Resolver, k: usize) -> Option<ModId> {
    if let Some(i) = r.prelude_imports[k] {
        let imp = &r.imports[i];
        let (start, used) = r.path_start(&imp.path, imp.rooted, imp.module, imp.krate, imp.edition)?;
        return r.follow(start, &imp.path[used..], imp.module);
    }
    if r.no_core[k] {
        return None;
    }
    let from = if r.no_std[k] { "core" } else { "std" };
    let root = r.crate_root(from).or_else(|| r.crate_root("core"))?;
    let edition = match r.editions[k] {
        Edition::E2015 => "rust_2015",
        Edition::E2018 => "rust_2018",
        Edition::E2021 => "rust_2021",
        Edition::E2024 => "rust_2024",
    };
    r.follow(root, &["prelude", edition], root)
}
