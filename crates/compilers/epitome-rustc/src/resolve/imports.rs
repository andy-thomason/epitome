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
    let bound: crate::hash::FastSet<&str> = r.imports.iter().filter_map(|i| if let ImportKind::Single(n) = i.kind { Some(n).filter(|&n| n != "_" && n != "{}") } else { None }).collect();
    let bound: &crate::hash::FastSet<&str> = &bound;
    loop {
        let before = pending.len();
        let mut still = Vec::new();
        for i in pending {
            match try_import(r, i, bound) {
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
        // (Nor in a built-in attribute re-exported (`pub use cfg_attr as
        // attr;`): it is no definition.)
        let builtin = imp.path.len() == 1 && imp.edition >= Edition::E2018 && matches!(imp.path[0], "cfg_attr" | "cfg" | "derive" | "inline" | "must_use" | "allow" | "warn" | "deny" | "forbid");
        // (Nor `use lib::mac;` of a crate that has proc-macro libraries of its
        // own, which it may re-export.)
        let via_crate = imp.path.len() == 2
            && first.is_some_and(|first| r.crate_index.get(*first).is_some_and(|&k| !r.crate_proc_macros[k].is_empty()));
        // (Unless the libraries' macros are known and the imported name is none of them.)
        let last = imp.path.last().copied();
        let known = |k: usize| !r.crate_proc_macro_names[k].is_empty() && !matches!(imp.kind, ImportKind::Glob) && !last.is_some_and(|l| r.crate_proc_macro_names[k].iter().any(|n| n == l));
        let via_crate = via_crate && !first.is_some_and(|first| r.crate_index.get(*first).is_some_and(|&k| known(k)));
        let own = first.is_some_and(|first| r.crate_proc_macros[imp.krate as usize].iter().any(|p| p == first)) && !(imp.path.len() == 2 && known(imp.krate as usize));
        !builtin && !via_crate && !own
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
    pub(crate) fn extern_prelude(&self, krate: u32, name: &str) -> Option<ModId> {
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
            && !self.macro_externs.iter().any(|(k, n, p)| *k == krate && n == name && {
                let i = self.opaque_bodies.partition_point(|r| r.0 <= *p);
                i.checked_sub(1).is_some_and(|j| *p < self.opaque_bodies[j].1)
            })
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
            "self" if path.get(1) != Some(&"super") => Some((normal, 1)),
            "self" | "super" => {
                let mut cur = normal;
                let mut used = usize::from(first == "self");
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

    /// Whether the macro `name` of module `m` is a `#[macro_export]`
    /// `macro_rules!` written there: a path finds it at the crate root,
    /// not here.
    pub(super) fn textual_export(&self, m: ModId, name: &str) -> bool {
        let module = &self.modules[m.0 as usize];
        let root = self.roots[module.krate as usize];
        let Some(b) = module.names.get(&(name, Ns::Macro)) else { return false };
        let Res::Def(d) = b.res else { return false };
        m != root
            && self.defs[d.0 as usize].parent == Some(m)
            && b.vis == Vis::Restricted(module.normal)
            && self.modules[root.0 as usize].names.get(&(name, Ns::Macro)).is_some_and(|at| at.res == b.res)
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

fn try_import(r: &mut Resolver, i: usize, bound: &crate::hash::FastSet<&str>) -> Outcome {
    // A path written in a macro 2.0's body names things where the macro is
    // defined; failing that, where it was called (what its own expansion defines).
    let m = r.imports[i].module;
    // 2018: a first segment another import of the module is to bind (it may
    // be that one's, so not yet known): they wait for each other, in a cycle.
    let imp = &r.imports[i];
    if imp.edition >= Edition::E2018
        && !imp.rooted
        && let Some(&first) = imp.path.first()
        && !matches!(first, "crate" | "self" | "super" | "Self")
        && bound.contains(first)
        && [Ns::Type, Ns::Value, Ns::Macro].iter().all(|&ns| r.modules[m.0 as usize].names.get(&(first, ns)).is_none())
        && r.imports.iter().enumerate().any(|(j, o)| j != i && o.module == m && o.path.first() != Some(&first) && matches!(o.kind, ImportKind::Single(n) if n == first))
    {
        return Outcome::Wait;
    }
    if let Some(from) = r.imports[i].path.first().and_then(|&p| r.def_site_module(p))
        && from != m
        && matches!(try_import_in(r, i, from), Outcome::Done)
    {
        return Outcome::Done;
    }
    try_import_in(r, i, m)
}

fn try_import_in(r: &mut Resolver, i: usize, look: ModId) -> Outcome {
    let imp = &r.imports[i];
    let (m, krate, edition, rooted, vis) = (imp.module, imp.krate, imp.edition, imp.rooted, imp.vis);
    let home = m;
    let m = look;
    let path = imp.path.clone();
    match imp.kind {
        ImportKind::Glob => {
            let Some((start, used)) = r.path_start(&path, rooted, m, krate, edition) else { return Outcome::Wait };
            let Some(target) = r.follow(start, &path[used..], m) else { return Outcome::Wait };
            let module = &mut r.modules[home.0 as usize];
            if module.parent.is_none() && !module.block {
                r.root_globs.insert(module.krate);
            }
            let globs = &mut module.globs;
            if target != home {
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
            if target != home && path.first().is_some_and(|p| r.ctx_of(p) == 0) {
                r.plain_globs.insert((home, target));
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
                        if ns == Ns::Macro && r.textual_export(target, last) {
                            continue;
                        }
                        // (What the importing module cannot see is not imported, though a macro 2.0 wrote the path.)
                        if let Some(res) = r.lookup(target, last, ns, if m != home { home } else { m }) {
                            found.push((ns, res));
                        }
                    }
                    (found, last)
                }
            };
            let mut found = found;
            if r.imports[i].module_only {
                found.retain(|f| f.0 == Ns::Type);
            }
            if empty {
                found.retain(|(_, res)| !matches!(res, Res::Def(d) if matches!(r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Union | DefKind::Fn | DefKind::Const | DefKind::Static | DefKind::TypeAlias | DefKind::Variant)));
            }
            if found.is_empty() {
                return Outcome::Wait;
            }
            // `pub use super::foo;` of a `foo` whose module is private and
            // whose function is not: each no further than it is seen.
            let mut narrower = None;
            if path.len() > 1
                && vis == Vis::Public
                && found.len() > 1
                && let Some((start, used)) = r.path_start(&path, rooted, m, krate, edition)
                && used < path.len()
                && let Some(target) = r.follow(start, &path[used..path.len() - 1], m)
                && let Some(b) = r.modules[target.0 as usize].names.get(&(name, Ns::Type))
                && b.vis != Vis::Public
                && matches!(b.res, Res::Def(d) if r.defs[d.0 as usize].kind == DefKind::Mod)
            {
                narrower = Some(b.vis);
            }
            for (ns, res) in found {
                let vis = narrower.filter(|_| ns == Ns::Type).unwrap_or(vis);
                r.bind(home, name, ns, res, vis);
            }
            Outcome::Done
        }
    }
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
