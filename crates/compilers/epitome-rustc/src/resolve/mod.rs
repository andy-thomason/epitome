//! Name resolution: what every path in every crate refers to.
//!
//! 1. **Collect** (`collect.rs`): every item becomes a `Def`, and modules
//!    are made: the crate root, each `mod`, each `enum` (its variants),
//!    each `trait` (its items), and each block that holds items. A module
//!    has names in three namespaces (types, values, macros) and a list of
//!    glob imports. `use` declarations become `Import`s.
//! 2. **Imports** (`imports.rs`): imports are resolved in rounds until a
//!    round resolves nothing new. A glob is an edge to another module,
//!    whose names are looked up when asked for, so names a module defines
//!    or imports by name always come before glob-imported ones.
//! 3. **Paths** (`paths.rs`): every path in every file is resolved, in
//!    parallel over files, with scopes for local variables and generic
//!    parameters. The result is a side table from the path's `NodeId` to a
//!    `Res`; the tree is not changed.
//!
//! A path that reaches a type and goes on (`Vec::new`, `T::Item`,
//! `<T as Tr>::f`) resolves as far as the type; the rest is left to type
//! checking (`Res::Partial`).

mod collect;
mod errors;
mod imports;
mod paths;

use crate::ast::NodeId;
use crate::hash::FastMap;
use crate::lexer::{Edition, Token};
use crate::session::{ParsedCrate, Session};

/// The built-in types.
pub(crate) const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
    "f16", "f32", "f64", "f128",
];

/// A definition: a crate's index into `Resolver::defs`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct DefId(pub u32);

/// A module (or anything with names inside: an enum, a trait, a block):
/// an index into `Resolver::modules`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ModId(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DefKind {
    /// A module, including a crate's root.
    Mod,
    Struct,
    Union,
    Enum,
    Variant,
    Trait,
    TraitAlias,
    TypeAlias,
    Fn,
    Const,
    Static,
    /// `macro_rules!`, or a macro 2.0.
    Macro,
    /// A function, static or type in an `extern` block.
    ForeignFn,
    ForeignStatic,
    ForeignType,
    /// Items of a trait or an impl.
    AssocFn,
    AssocConst,
    AssocType,
    /// An `impl` block: no name, but a scope for `Self`.
    Impl,
}

/// Which namespace a name is in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ns {
    Type,
    Value,
    Macro,
}

/// Who may see a name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vis {
    Public,
    /// Visible in this module and the modules inside it.
    Restricted(ModId),
}

pub struct Def<'s> {
    pub kind: DefKind,
    pub name: &'s str,
    pub krate: u32,
    /// The module it is in (for the crate root, none).
    pub parent: Option<ModId>,
    /// Where it is: the file (an index into the crate's files) and node.
    pub file: u32,
    pub node: NodeId,
    pub vis: Vis,
    /// The module it makes, for a `mod`, `enum`, `trait` or block.
    pub module: Option<ModId>,
}

/// What a name or path refers to.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Res {
    Def(DefId),
    /// A local variable: the pattern node that binds it.
    Local(NodeId),
    /// A generic parameter: its node.
    Generic(NodeId),
    /// A built-in type: `u8`, `str`, `bool`.
    PrimTy(&'static str),
    /// `Self` in an impl or trait: that item's node, in that file.
    SelfTy(u32, NodeId),
    /// A path resolved as far as `base`; its last `rest` segments are
    /// associated items, for type checking to find.
    Partial(Box<Res>, u32),
}

/// One name in a module.
#[derive(Clone, Debug)]
pub struct Binding {
    pub res: Res,
    pub vis: Vis,
}

pub struct Module<'s> {
    pub krate: u32,
    pub def: Option<DefId>,
    pub parent: Option<ModId>,
    /// The module paths and names resolve from: itself for a `mod`, the
    /// enclosing `mod` for an enum, trait or block.
    pub normal: ModId,
    /// Whether this is a block (its names are seen only lexically).
    pub block: bool,
    /// For a block of a `fn`'s body: that `fn`'s name (what paths of items in it say).
    pub fn_name: Option<&'s str>,
    pub names: FastMap<(&'s str, Ns), Binding>,
    /// A second binding of a name, by the token that defines it, for where a macro 2.0's
    /// own name and the call's of the same spelling are both there.
    pub alt: FastMap<(&'s str, Ns), (&'s str, Binding)>,
    /// Glob imports: the module, and the visibility the import gives.
    pub globs: Vec<(ModId, Vis)>,
    /// Traits imported as `_` (`use Trait as _`): in scope, with no name.
    pub anon_traits: Vec<DefId>,
}

/// A `use` to resolve.
pub struct Import<'s> {
    /// The module the `use` is in.
    pub module: ModId,
    pub krate: u32,
    /// The path's segments, after any leading `::`.
    pub path: Vec<&'s str>,
    /// `use ::a::b`.
    pub rooted: bool,
    pub kind: ImportKind<'s>,
    /// `use a::b::{self}`: of the type namespace only.
    pub module_only: bool,
    pub vis: Vis,
    /// Where it is, to record what it resolved to.
    pub file: u32,
    pub node: NodeId,
    pub edition: Edition,
}

pub enum ImportKind<'s> {
    /// `use a::b;` or `use a::b as c;`: the name it binds (`_` binds none).
    Single(&'s str),
    /// `use a::*;`
    Glob,
}

/// Everything name resolution found.
pub struct Resolver<'s> {
    pub defs: Vec<Def<'s>>,
    pub modules: Vec<Module<'s>>,
    /// Each crate's root module.
    pub roots: Vec<ModId>,
    /// Crate names, for the extern prelude.
    pub crate_names: Vec<String>,
    /// Each crate name's first crate (for `crate_root`, which a session of
    /// thousands of crates asks very often).
    pub crate_index: std::collections::HashMap<String, usize>,
    /// The crates with a macro of each name at their root.
    pub root_macros: crate::hash::FastMap<&'s str, Vec<u32>>,
    /// The crates whose root has a glob import.
    pub root_globs: std::collections::BTreeSet<u32>,
    /// For namespaced crates (`my_api::utils`, `-Z namespaced-crates`):
    /// the modules standing for their leading names (`my_api`), each
    /// holding the next.
    pub crate_namespaces: Vec<(String, ModId)>,
    /// The crates each crate may name (`CrateRoot::deps`); all if `None`.
    pub crate_deps: Vec<Option<Vec<String>>>,
    /// Whether a crate is the program's own, and not of the standard library's sources.
    pub crate_user: Vec<bool>,
    /// The names of each crate's proc-macro libraries
    /// (`CrateRoot::proc_macro`), which are not crates of the session.
    pub crate_proc_macros: Vec<Vec<String>>,
    /// The names of the macros of each crate's proc-macro libraries (empty if not listed).
    pub crate_proc_macro_names: Vec<Vec<String>>,
    pub editions: Vec<Edition>,
    /// Each crate's std prelude module, if it has one.
    pub preludes: Vec<Option<ModId>>,
    /// The module each file's top level is: per crate, per file.
    pub file_modules: Vec<Vec<ModId>>,
    /// Modules made by `mod`, `enum`, `trait` and blocks, by where they are.
    pub module_of: FastMap<(u32, u32, NodeId), ModId>,
    /// Paths that name something their module cannot see: `res` has what
    /// they name (as rustc keeps it after E0603), but they are errors.
    /// The text proc macros made (start, end).
    pub proc_output: Vec<(usize, usize)>,
    pub private_paths: crate::hash::FastSet<(u32, u32, NodeId)>,
    pub imports: Vec<Import<'s>>,
    /// Imports that never resolved.
    pub failed_imports: Vec<usize>,
    /// The modules (and crate roots) with `#![no_implicit_prelude]` or
    /// `#[no_implicit_prelude]`.
    pub no_prelude: Vec<ModId>,
    /// Each crate's `#[prelude_import]` import, if it has one.
    pub prelude_imports: Vec<Option<usize>>,
    /// Whether each crate has `#![no_core]` or `#![no_std]`.
    pub no_core: Vec<bool>,
    pub no_std: Vec<bool>,
    /// What each path resolved to: per crate, per file, indexed by node.
    pub res: Vec<Vec<Vec<Option<Res>>>>,
    /// The text of each macro 2.0's body (start and end addresses) and the
    /// module it is defined in, sorted: a path whose first token is in such
    /// text resolves in that module (definition-site hygiene).
    pub def_site: Vec<(usize, usize, ModId)>,
    /// The text of every macro body (`macro_rules!` and macro 2.0), sorted:
    /// a token's syntax context for local variables is the body it is in.
    pub macro_bodies: Vec<(usize, usize)>,
    /// Names defined twice in a module, as an opaque macro's item and a
    /// call's of the same name are: they cannot be told apart by name.
    /// Glob imports written outside any macro: they bring in no name an opaque macro 2.0 defined.
    pub plain_globs: crate::hash::FastSet<(ModId, ModId)>,
    pub dup_names: crate::hash::FastSet<(ModId, &'s str, Ns)>,
    /// The bodies of opaque macros 2.0 (`macro m`, not marked transparent
    /// or semi-opaque), sorted: their generic parameters are hygienic
    /// too, not just their locals.
    pub opaque_bodies: Vec<(usize, usize)>,
    /// `macro_bodies` with the edition of the crate each is written in.
    pub body_editions: Vec<(usize, usize, Edition)>,
    /// Bodies of macros an expansion of another macro's body defined (candidates, then kept
    /// when inside one of `macro_bodies`): names they define are their own, for items.
    pub nested_bodies: Vec<(usize, usize)>,
    /// `extern crate`s (crate, name bound, address of the `crate` token), to be told if written in a macro 2.0's body.
    pub macro_externs: Vec<(u32, String, usize)>,
    /// The text built-in macros and derives wrote, sorted
    /// (`Session::builtin_texts`).
    pub builtin_texts: Vec<(usize, usize)>,
    /// The tokens of procedural macros' output with hygienic spans, sorted,
    /// each with its expansion's number (`Session::proc_hygiene`).
    pub proc_hygiene: Vec<(usize, usize, u32)>,
}

/// The first syntax context of a procedural macro's expansion: the
/// contexts `PROC_CTX + n` come after those of the macro bodies.
pub const PROC_CTX: u32 = 1 << 24;

/// How many paths resolved, for progress reports.
#[derive(Default, Debug)]
pub struct ResolveStats {
    pub defs: usize,
    pub modules: usize,
    pub imports: usize,
    pub imports_failed: usize,
    pub paths: usize,
    pub resolved: usize,
    /// Resolved as far as a type, the rest left to type checking.
    pub partial: usize,
    pub unresolved: usize,
    /// The first segments of unresolved paths, most common first.
    pub unresolved_names: Vec<(String, usize)>,
}

/// The module tree and imports of `crates`, without resolving paths in
/// bodies: what macro expansion needs to find macros by path and `use`.
pub(crate) fn module_tree<'s>(session: &Session, crates: &[ParsedCrate<'s>]) -> Resolver<'s> {
    let mut r = collect::collect(session, crates);
    imports::resolve_imports(&mut r);
    r
}

impl Session {
    /// Resolves every name in `crates`.
    pub fn resolve<'s>(&'s self, crates: &[ParsedCrate<'s>]) -> Resolver<'s> {
        let mut r = collect::collect(self, crates);
        r.add_format_sites(crates, &self.format_texts.lock().unwrap());
        imports::resolve_imports(&mut r);
        r.bind_inherent_globs(crates);
        paths::resolve_paths(self, &mut r, crates);
        r
    }
}

impl<'s> Resolver<'s> {
    /// Makes the code `format_args!` expands to (text ranges `texts`)
    /// resolve in `core::fmt`, the module of `Arguments` (the
    /// `format_arguments` lang item), where the private `fmt::rt` is seen.
    fn add_format_sites(&mut self, crates: &[ParsedCrate<'s>], texts: &[(usize, usize)]) {
        let fmt = self.defs.iter().find(|d| {
            d.kind == DefKind::Struct && d.name == "Arguments" && {
                let ast = &crates[d.krate as usize].files[d.file as usize].ast;
                crate::session::attribute_value(ast, d.node, "lang").as_deref() == Some("format_arguments")
            }
        });
        let Some(m) = fmt.and_then(|d| d.parent) else { return };
        self.def_site.extend(texts.iter().map(|&(s, e)| (s, e, m)));
        self.def_site.sort_by_key(|x| x.0);
    }

    /// Whether `m` or a module around it has `no_implicit_prelude`.
    pub(crate) fn without_prelude(&self, m: ModId) -> bool {
        let mut cur = (!self.no_prelude.is_empty()).then_some(m);
        while let Some(id) = cur {
            if self.no_prelude.contains(&id) {
                return true;
            }
            cur = self.modules[id.0 as usize].parent;
        }
        false
    }

    /// What path (or pattern) `node` of file `file` of crate `krate`
    /// resolved to.
    pub fn res_of(&self, krate: usize, file: usize, node: NodeId) -> Option<&Res> {
        self.res.get(krate)?.get(file)?.get(node.0 as usize)?.as_ref()
    }

    /// A definition's path: `core::option::Option`.
    pub fn def_path(&self, d: DefId) -> String {
        let def = &self.defs[d.0 as usize];
        let mut parts = vec![def.name.to_string()];
        let mut m = def.parent;
        while let Some(id) = m {
            let module = &self.modules[id.0 as usize];
            if module.block {
                parts.push(module.fn_name.map_or_else(|| "{block}".to_string(), |n| n.to_string()));
            } else if let Some(md) = module.def {
                let md = &self.defs[md.0 as usize];
                if md.kind == DefKind::Impl {
                    parts.push("{impl}".to_string());
                    m = module.parent;
                    continue;
                }
                if md.parent.is_none() {
                    parts.push(self.crate_names[md.krate as usize].clone());
                    break;
                }
                parts.push(md.name.to_string());
            }
            m = module.parent;
        }
        parts.reverse();
        parts.join("::")
    }

    /// A resolution as text, for dumps.
    pub fn describe(&self, res: &Res) -> String {
        match res {
            Res::Def(d) => format!("{:?} {}", self.defs[d.0 as usize].kind, self.def_path(*d)),
            Res::Local(n) => format!("local #{}", n.0),
            Res::Generic(n) => format!("generic #{}", n.0),
            Res::PrimTy(t) => format!("builtin {t}"),
            Res::SelfTy(_, n) => format!("Self of #{}", n.0),
            Res::Partial(base, rest) => format!("{} + {rest} associated", self.describe(base)),
        }
    }

    /// The imports that did not resolve, as `module: use path`.
    pub fn failed_import_lines(&self) -> Vec<String> {
        self.failed_import_lines_where(|_| true)
    }

    /// Those of crate `k`.
    pub fn failed_import_lines_of(&self, k: u32) -> Vec<String> {
        self.failed_import_lines_where(|imp| imp.krate == k)
    }

    fn failed_import_lines_where(&self, keep: impl Fn(&Import) -> bool) -> Vec<String> {
        self.failed_imports
            .iter()
            .filter(|&&i| keep(&self.imports[i]))
            .map(|&i| {
                let imp = &self.imports[i];
                let module = self.modules[imp.module.0 as usize].normal;
                let at = self.modules[module.0 as usize].def.map_or_else(|| "?".to_string(), |d| self.def_path(d));
                let what = match imp.kind {
                    ImportKind::Glob => "*".to_string(),
                    ImportKind::Single(n) => format!("(as {n})"),
                };
                format!("{at}: use {}{} {what}", if imp.rooted { "::" } else { "" }, imp.path.join("::"))
            })
            .collect()
    }

    /// Whether a name with `vis` can be seen from module `from`.
    pub fn visible(&self, vis: Vis, from: ModId) -> bool {
        match vis {
            Vis::Public => true,
            Vis::Restricted(m) => {
                if self.modules[m.0 as usize].krate != self.modules[from.0 as usize].krate {
                    return false;
                }
                let mut cur = Some(from);
                while let Some(c) = cur {
                    if c == m {
                        return true;
                    }
                    cur = self.modules[c.0 as usize].parent;
                }
                false
            }
        }
    }

    /// The name `name` in `ns` in module `m`, as seen from `from`: its own
    /// names, then its globs' (not following a glob twice).
    pub fn lookup(&self, m: ModId, name: &str, ns: Ns, from: ModId) -> Option<Res> {
        // One list per thread, reused: lookups are far too many to each
        // make their own.
        thread_local!(static SEEN: std::cell::Cell<Vec<ModId>> = const { std::cell::Cell::new(Vec::new()) });
        let mut seen = SEEN.take();
        seen.clear();
        let found = self.lookup_in(m, name, ns, from, &mut seen, false);
        SEEN.set(seen);
        found
    }

    fn lookup_in(&self, m: ModId, name: &str, ns: Ns, from: ModId, seen: &mut Vec<ModId>, plain: bool) -> Option<Res> {
        let module = &self.modules[m.0 as usize];
        if let Some((key, b)) = module.names.get_key_value(&(name, ns)) {
            // Another of the same name, of the other kind (a macro 2.0's own, or the call's).
            let (key, b) = match module.alt.get(&(name, ns)) {
                Some((k2, b2)) if self.in_opaque_body(name) == self.in_opaque_body(k2) && self.in_opaque_body(name) != self.in_opaque_body(key.0) => (&(*k2, ns), b2),
                _ => (key, b),
            };
            // An item an opaque macro 2.0 defines, by a name written in its
            // body, is not seen by names written outside any macro (the
            // call's arguments, the code around it).
            if ns != Ns::Macro
                && !self.opaque_bodies.is_empty()
                && self.in_opaque_body(key.0)
                && self.ctx_of(name) == 0
                && !self.dup_names.contains(&(m, key.0, ns))
                // (A module of the same name may be one of the call's own.)
                && !matches!(&b.res, Res::Def(d) if self.defs[d.0 as usize].kind == DefKind::Mod)
            {
                return None;
            }
            // (Through a glob written outside any macro, not what an opaque macro 2.0 defined.)
            if plain && ns != Ns::Macro && !self.opaque_bodies.is_empty() && self.in_opaque_body(key.0) && !matches!(&b.res, Res::Def(d) if self.defs[d.0 as usize].kind == DefKind::Mod) {
                return None;
            }
            // An `extern crate` an opaque macro 2.0 writes is seen by no path.
            if ns == Ns::Type
                && !self.opaque_bodies.is_empty()
                && self.in_opaque_body(key.0)
                && matches!(&b.res, Res::Def(d) if self.defs[d.0 as usize].kind == DefKind::Mod && self.defs[d.0 as usize].module.is_some_and(|x| self.modules[x.0 as usize].parent.is_none() && !self.modules[x.0 as usize].block && self.modules[x.0 as usize].krate != module.krate))
            {
                return None;
            }
            // A name of its own shadows its globs' even where it cannot be
            // seen (a private `use` hiding a glob re-export's name).
            return self.visible(b.vis, from).then(|| b.res.clone());
        }
        // Only a module with globs can lead round in a circle: the others
        // are not noted, so most lookups note none.
        if module.globs.is_empty() || seen.contains(&m) {
            return None;
        }
        seen.push(m);
        for &(g, vis) in &module.globs {
            if !self.visible(vis, from) {
                continue;
            }
            if let Some(r) = self.lookup_in(g, name, ns, from, seen, plain || self.plain_globs.contains(&(m, g))) {
                return Some(r);
            }
        }
        None
    }

    /// The module a path whose first token is `t` resolves in, if `t` is
    /// part of a macro 2.0's body.
    pub fn def_site_module(&self, t: &str) -> Option<ModId> {
        let p = t.as_ptr() as usize;
        let i = self.def_site.partition_point(|r| r.0 <= p);
        let (s, e, m) = *self.def_site.get(i.checked_sub(1)?)?;
        (p >= s && p < e).then_some(m)
    }

    /// Whether a token is in an opaque macro 2.0's body.
    pub fn in_opaque_body(&self, t: &str) -> bool {
        let p = t.as_ptr() as usize;
        let i = self.opaque_bodies.partition_point(|r| r.0 <= p);
        i.checked_sub(1).is_some_and(|j| p < self.opaque_bodies[j].1)
    }

    /// The syntax context of a token for local variables: 0 for code
    /// written where it is, else 1 + the index of the macro body it was
    /// written in. A local bound in one context is not seen from another
    /// (rustc's hygiene for locals, in `macro_rules!` and macros 2.0).
    pub fn ctx_of(&self, t: &str) -> u32 {
        let p = t.as_ptr() as usize;
        let h = self.proc_hygiene.partition_point(|r| r.0 <= p);
        if let Some(&(s, e, id)) = h.checked_sub(1).map(|j| &self.proc_hygiene[j])
            && p >= s
            && p < e
        {
            return PROC_CTX + id;
        }
        let i = self.macro_bodies.partition_point(|r| r.0 <= p);
        match i.checked_sub(1).map(|j| (j, self.macro_bodies[j])) {
            Some((j, (s, e))) if p >= s && p < e => j as u32 + 1,
            _ => 0,
        }
    }

    /// As `ctx_of`, but a macro defined by an expansion has a context of its own.
    pub fn item_ctx_of(&self, t: &str) -> u32 {
        let p = t.as_ptr() as usize;
        let i = self.nested_bodies.partition_point(|r| r.0 <= p);
        for j in (i.saturating_sub(8)..i).rev() {
            if p < self.nested_bodies[j].1 {
                return (1 << 22) + j as u32;
            }
        }
        self.ctx_of(t)
    }

    /// Whether token `t` is text a proc macro made.
    pub fn proc_output(&self, t: &str) -> bool {
        let p = t.as_ptr() as usize;
        self.proc_output.iter().any(|&(a, b)| a <= p && p < b)
    }

    /// The edition a path in crate `krate` is resolved in, `root` being its
    /// leading `::` if it has one: the crate's, except that `::name` that
    /// `$crate` became (with tokens of expansion's own) or that a built-in
    /// macro wrote names the crate `name` in 2015 too, where `::a` is
    /// otherwise the crate root.
    pub(crate) fn path_edition(&self, krate: u32, root: Option<Token>) -> Edition {
        let edition = self.editions[krate as usize];
        let Some(t) = root else { return edition };
        if edition >= Edition::E2018 {
            return edition;
        }
        let p = t.0.as_ptr() as usize;
        let i = self.builtin_texts.partition_point(|r| r.0 <= p);
        let builtin = i > 0 && p < self.builtin_texts[i - 1].1;
        // (Written in the body of a macro of a crate of a later edition.)
        let j = self.body_editions.partition_point(|r| r.0 <= p);
        let from_macro = j > 0 && p < self.body_editions[j - 1].1 && self.body_editions[j - 1].2 >= Edition::E2018;
        if builtin || from_macro || crate::expand::is_synthetic(t) { Edition::E2018 } else { edition }
    }

    /// The macro a call `segs!` in module `m` of crate `krate` names, by
    /// path and imports (text-order `macro_rules!` scope is expansion's).
    /// `root` is the path's leading `::`, if it has one.
    pub(crate) fn resolve_macro(&self, krate: u32, m: ModId, segs: &[&str], root: Option<Token>) -> Option<DefId> {
        self.resolve_macro_as(krate, m, segs, root, false)
    }

    /// `resolve_macro`; with `private`, a macro named by path is found
    /// though `m` cannot see it (to say that it is private).
    pub(crate) fn resolve_macro_as(&self, krate: u32, m: ModId, segs: &[&str], root: Option<Token>, private: bool) -> Option<DefId> {
        let rooted = root.is_some();
        let res = if segs.len() == 1 && !rooted {
            let name = segs[0];
            let mut cur = m;
            let mut found = None;
            loop {
                if let Some(r) = self.lookup(cur, name, Ns::Macro, m) {
                    found = Some(r);
                    break;
                }
                let module = &self.modules[cur.0 as usize];
                match module.parent {
                    Some(p) if module.block || module.normal != cur => cur = p,
                    _ => break,
                }
            }
            // A name an import here failed to bind is not then found some other way.
            if found.is_none() && self.failed_imports.iter().any(|&i| {
                let imp = &self.imports[i];
                imp.krate == krate && self.modules[imp.module.0 as usize].normal == self.modules[m.0 as usize].normal && matches!(imp.kind, ImportKind::Single(n) if n == name)
            }) {
                return None;
            }
            found
                .or_else(|| self.preludes[krate as usize].and_then(|p| self.lookup(p, name, Ns::Macro, m)))
                // (A helper of a `local_inner_macros` macro: at the
                // root of a crate this one can name.)
                .or_else(|| {
                    // The crates whose root could have it: with a macro of
                    // the name there, or with globs (most names asked for
                    // here are attributes, `inline` or `doc`, which no crate
                    // has a macro of; and a session of thousands of crates
                    // must not look in all of them).
                    let mut ks: Vec<u32> = self.root_macros.get(name).cloned().unwrap_or_default();
                    ks.extend(self.root_globs.iter().copied());
                    ks.sort_unstable();
                    ks.dedup();
                    ks.into_iter().find_map(|k| {
                        let c = &self.crate_names[k as usize];
                        self.lookup(self.extern_prelude(krate, c)?, name, Ns::Macro, m)
                    })
                })
                .or_else(|| self.lookup(self.roots[krate as usize], name, Ns::Macro, m))?
        } else {
            let edition = self.path_edition(krate, root);
            // (A path `$crate` became, in a macro of another crate: what
            // that crate can name, `pub(crate)` macros too.)
            let from_crate = root.is_some_and(crate::expand::is_synthetic);
            let by_path = |start: ModId, used: usize| {
                if used >= segs.len() {
                    return None;
                }
                let from = if from_crate { start } else { m };
                let target = self.follow(start, &segs[used..segs.len() - 1], from)?;
                self.lookup(target, segs[segs.len() - 1], Ns::Macro, if from_crate || private { target } else { m })
            };
            // (`$crate` of a crate the user's is not a dependent of, as a library's macro in std.)
            let (start, used) = match self.path_start(segs, rooted, m, krate, edition) {
                Some(x) => x,
                None if from_crate => (self.crate_root(segs[0])?, 1),
                None => return None,
            };
            match by_path(start, used) {
                Some(r) => r,
                // `krate::mac!()` in 2015 with `krate` an extern crate given
                // on the command line (not `extern crate`d), or with a module
                // `krate` here that has no such macro: the extern prelude.
                None if !rooted => {
                    by_path(self.extern_prelude(krate, segs[0])?, 1)?
                }
                None => return None,
            }
        };
        match res {
            Res::Def(d) if self.defs[d.0 as usize].kind == DefKind::Macro => Some(d),
            _ => None,
        }
    }

    /// The module a resolution names, if it names one (a module, enum,
    /// trait, or a crate root).
    pub fn module_of_res(&self, res: &Res) -> Option<ModId> {
        match res {
            Res::Def(d) => self.defs[d.0 as usize].module,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::Edition;
    use crate::session::{CrateRoot, Options, Session};

    /// Resolves `src` as a crate `t` (one file) and returns the dump.
    fn dump(src: &str) -> String {
        let dir = std::env::temp_dir().join(format!("epitome-rustc-res-{}-{}", std::process::id(), src.len()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lib.rs");
        std::fs::write(&file, src).unwrap();
        let session = Session::new(Options { threads: 2, ..Default::default() });
        let mut crates = session.parse_crates(vec![CrateRoot::new("t", &file)]);
        session.expand(&mut crates);
        assert!(crates[0].errors.is_empty());
        let r = session.resolve(&crates);
        let _ = std::fs::remove_dir_all(dir);
        // Without positions: `path -> resolution`.
        r.dump(&crates, &session.sources)
            .lines()
            .map(|l| l.split_once(' ').map_or(l, |x| x.1).to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn modules_imports_and_scopes() {
        let d = dump(
            "mod a {\n\
                 pub struct S;\n\
                 pub enum E { X, Y(u8) }\n\
                 pub fn f() -> u32 { 1 }\n\
                 pub mod b { pub use super::S as T; pub fn g() {} }\n\
                 pub use self::b::*;\n\
             }\n\
             use a::{E, f};\n\
             const C: u32 = 3;\n\
             trait Tr {}\n\
             fn h<T: Tr>(x: T, n: u32) -> u32 {\n\
                 let s: a::T = a::S;\n\
                 a::g();\n\
                 let y = n + C + f();\n\
                 let v = match E::Y(1) { E::Y(z) => z as u32, E::X => y };\n\
                 let x2: T = x;\n\
                 fn inner() -> u32 { u32::MAX }\n\
                 v + inner()\n\
             }",
        );
        for want in [
            "a::T -> Struct t::a::S",
            "a::S -> Struct t::a::S",
            "a::g -> Fn t::a::b::g",
            "C -> Const t::C",
            "f -> Fn t::a::f",
            "E::Y -> Variant t::a::E::Y",
            "E::X -> Variant t::a::E::X",
            "u32::MAX -> builtin u32 + 1 associated",
            "inner -> Fn t::{block}::inner",
            "Tr -> Trait t::Tr",
        ] {
            assert!(d.lines().any(|l| l == want), "no `{want}` in:\n{d}");
        }
        // Locals and generics.
        assert!(d.lines().any(|l| l.starts_with("z -> local")), "{d}");
        assert!(d.lines().any(|l| l.starts_with("x -> local")), "{d}");
        assert!(d.lines().any(|l| l.starts_with("T -> generic")), "{d}");
        assert!(!d.contains("??"), "{d}");
    }

    #[test]
    fn pub_in_path() {
        let session = Session::new(Options { threads: 1, ..Default::default() });
        let dir = std::env::temp_dir().join(format!("epitome-rustc-vis-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lib.rs");
        std::fs::write(&file, "mod a { pub mod b { pub(in crate::a) fn f() {} pub(super) fn g() {} } }").unwrap();
        let crates = session.parse_crates(vec![CrateRoot::new("t", &file)]);
        let r = session.resolve(&crates);
        let _ = std::fs::remove_dir_all(dir);
        let def = |name: &str| r.defs.iter().find(|d| d.name == name).unwrap();
        let module_named = |name: &str| def(name).module.unwrap();
        let a = module_named("a");
        assert_eq!(def("f").vis, super::Vis::Restricted(a));
        assert_eq!(def("g").vis, super::Vis::Restricted(a));
    }

    #[test]
    fn macro_locals_are_hygienic() {
        let d = dump("macro_rules! m { ($e:expr) => {{ let x = 2; $e + x }} }\nfn f() -> i32 { let x = 1; m!(x) }");
        // Uses of `x`: the argument (the caller's `x`) and the macro's own.
        let xs: Vec<&str> = d.lines().filter(|l| l.starts_with("x -> local")).collect();
        assert_eq!(xs.len(), 2, "{d}");
        assert_ne!(xs[0], xs[1], "{d}");
        // The caller's `x` is bound first, so it has the smaller node.
        let node = |l: &str| l.rsplit('#').next().unwrap().parse::<u32>().unwrap();
        assert!(node(xs[0]) < node(xs[1]), "the argument should be the caller's `x`:\n{d}");
    }

    /// 2015's paths start at the crate root, where `std` is the injected
    /// `extern crate std`; `$crate` from another crate, and `::core` that
    /// built-in macros and derives write, name the crate in any edition.
    /// A `#[macro_export]` macro written at a crate's root is public there
    /// (`std::sm!()`).
    #[test]
    fn edition_2015_root_paths() {
        let dir = std::env::temp_dir().join(format!("epitome-rustc-2015-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, src: &str| {
            let file = dir.join(name);
            std::fs::write(&file, src).unwrap();
            file
        };
        let core = write(
            "core.rs",
            "#![no_core]\n\
             pub mod x { pub fn f() {} }\n\
             pub mod panicking { pub fn panic(_: &str) -> ! { loop {} } }\n\
             pub mod clone { pub trait Clone { fn clone(&self) -> Self; } }\n\
             #[macro_export] macro_rules! cm { () => { $crate::x::f() } }",
        );
        let std_ = write(
            "std.rs",
            "pub mod y { pub trait Tr {} pub fn g() {} }\n\
             #[macro_export] macro_rules! sm { () => { $crate::y::g() } }",
        );
        let t = write(
            "t.rs",
            "use std::y::g;\n\
             mod inner { use std::y::Tr; pub fn k<T: Tr>(_: T) { cm!(); ::std::sm!(); } }\n\
             #[derive(Clone)] struct S;\n\
             fn h<T: ::std::y::Tr>(_: T) { g(); cm!(); sm!(); std::sm!(); assert!(true); }",
        );
        let session = Session::new(Options { threads: 1, ..Default::default() });
        let mut crates = session.parse_crates(vec![
            CrateRoot::new("core", &core).edition(Edition::E2018),
            CrateRoot::new("std", &std_).edition(Edition::E2018),
            CrateRoot::new("t", &t).edition(Edition::E2015),
        ]);
        let expanded = session.expand(&mut crates);
        let r = session.resolve(&crates);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(crates.iter().all(|c| c.errors.is_empty()));
        assert!(expanded.unresolved_by_crate.is_empty());
        assert!(r.failed_import_lines_of(2).is_empty(), "{:?}", r.failed_import_lines_of(2));
        let d = r.dump(&crates, &session.sources);
        let s = r.crate_stats(&crates, 2);
        assert_eq!(s.unresolved, 0, "{:?}\n{d}", s.unresolved_names);
        for want in [
            "::std::y::Tr -> Trait std::y::Tr",
            "core ::x::f -> Fn core::x::f",
            "std ::y::g -> Fn std::y::g",
            "::core::panicking::panic -> Fn core::panicking::panic",
            "::core::clone::Clone -> Trait core::clone::Clone",
        ] {
            assert!(d.lines().any(|l| l.ends_with(want)), "no `{want}` in:\n{d}");
        }
    }

    #[test]
    fn nested_items_do_not_see_locals() {
        let d = dump("fn f() { let x = 1; fn g() -> u32 { x } }");
        assert!(d.lines().any(|l| l == "x -> ??"), "{d}");
    }

    #[test]
    fn identifier_patterns_name_constants() {
        let d = dump("const K: u32 = 1; fn f(v: u32) -> bool { match v { K => true, other => other == 2 } }");
        assert!(d.lines().any(|l| l.starts_with("other -> local")), "{d}");
        // `K` in the pattern is the constant (recorded on the pattern).
        let r = d.lines().filter(|l| l.starts_with("K ->")).count();
        assert_eq!(r, 0, "{d}");
    }
}
