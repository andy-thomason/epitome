//! Collecting definitions, modules and imports from the expanded trees.

use super::{Binding, Def, DefId, DefKind, Import, ImportKind, ModId, Module, Ns, Res, Resolver, Vis};
use crate::ast::{Ast, Kind, NodeId};
use crate::hash::FastMap;
use crate::lexer::Edition;
use crate::session::{ParsedCrate, Session, has_attribute};

/// Builds the definitions, modules and imports of every crate.
pub(super) fn collect<'s>(session: &Session, crates: &[ParsedCrate<'s>]) -> Resolver<'s> {
    let mut builtin_texts = session.builtin_texts.lock().unwrap().clone();
    builtin_texts.sort();
    let mut proc_hygiene = session.proc_hygiene.lock().unwrap().clone();
    proc_hygiene.sort();
    let mut r = Resolver {
        defs: Vec::new(),
        modules: Vec::new(),
        roots: Vec::new(),
        crate_names: crates.iter().map(|c| c.name.clone()).collect(),
        root_macros: Default::default(),
        root_globs: Default::default(),
        crate_index: {
            let mut m = std::collections::HashMap::new();
            for (k, c) in crates.iter().enumerate() {
                m.entry(c.name.clone()).or_insert(k);
            }
            m
        },
        crate_deps: crates.iter().map(|c| c.deps.clone()).collect(),
        crate_user: {
            let lib = crate::sysroot::rust_src();
            crates.iter().map(|c| !(lib.as_ref().is_some_and(|l| c.dir.starts_with(l)) || { let d = c.dir.to_string_lossy(); d.contains("/rustlib/src/") || d.contains("/library/") })).collect()
        },
        crate_proc_macros: crates.iter().map(|c| c.proc_macros.iter().map(|p| p.0.clone()).collect()).collect(),
        crate_proc_macro_names: crates.iter().map(|c| c.proc_macro_names.clone()).collect(),
        editions: crates.iter().map(|c| c.edition).collect(),
        preludes: vec![None; crates.len()],
        file_modules: Vec::new(),
        module_of: FastMap::default(),
        private_paths: Default::default(),
        proc_output: session.proc_editions.lock().unwrap().iter().map(|x| (x.0, x.1)).collect(),
        imports: Vec::new(),
        
        no_prelude: Vec::new(),
        failed_imports: Vec::new(),
        prelude_imports: vec![None; crates.len()],
        no_core: vec![false; crates.len()],
        no_std: vec![false; crates.len()],
        res: Vec::new(),
        def_site: Vec::new(),
        macro_bodies: Vec::new(),
        dup_names: Default::default(),
        plain_globs: Default::default(),
        opaque_bodies: Vec::new(),
        body_editions: Vec::new(),
        nested_bodies: Vec::new(),
        macro_externs: Vec::new(),
        crate_namespaces: Vec::new(),
        builtin_texts,
        proc_hygiene,
    };
    // Crate roots first, so that `extern crate` can name any of them.
    for (k, c) in crates.iter().enumerate() {
        let root = r.new_module(k as u32, None, false);
        let def = r.new_def(DefKind::Mod, "", k as u32, None, 0, NodeId(0), Vis::Public, Some(root));
        r.modules[root.0 as usize].def = Some(def);
        r.roots.push(root);
        if let Some(f) = c.files.first() {
            let ast = &f.ast;
            let inner = |name: &str| {
                ast.children(ast.root).iter().any(|&a| {
                    ast.kind(a) == Kind::InnerAttribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == name)
                })
            };
            r.no_core[k] = inner("no_core");
            r.no_std[k] = inner("no_std");
            if inner("no_implicit_prelude") {
                r.no_prelude.push(root);
            }
        }
    }
    // `my_api::utils`: a module `my_api` whose `utils` is that crate.
    for k in 0..crates.len() {
        let name = r.crate_names[k].clone();
        let parts: Vec<&str> = name.split("::").collect();
        for i in 1..parts.len() {
            let prefix = parts[..i].join("::");
            let module = match r.crate_namespaces.iter().find(|n| n.0 == prefix) {
                Some(&(_, m)) => m,
                None => {
                    let m = r.new_module(k as u32, None, false);
                    let def = r.new_def(DefKind::Mod, "", k as u32, None, 0, NodeId(0), Vis::Public, Some(m));
                    r.modules[m.0 as usize].def = Some(def);
                    r.crate_namespaces.push((prefix, m));
                    m
                }
            };
            let next = if i + 1 == parts.len() {
                r.modules[r.roots[k].0 as usize].def
            } else {
                let p2 = parts[..i + 1].join("::");
                r.crate_namespaces.iter().find(|n| n.0 == p2).and_then(|&(_, m)| r.modules[m.0 as usize].def)
            };
            if let Some(d) = next {
                let seg: &'static str = Box::leak(parts[i].to_string().into_boxed_str());
                r.bind(module, seg, Ns::Type, Res::Def(d), Vis::Public);
            }
        }
    }
    for (k, c) in crates.iter().enumerate() {
        let mut file_modules = vec![r.roots[k]; c.files.len()];
        for (i, f) in c.files.iter().enumerate() {
            let m = if i == 0 {
                r.roots[k]
            } else {
                match f.parent.and_then(|(pf, node)| r.module_of.get(&(k as u32, pf as u32, node)).copied()) {
                    Some(m) => m,
                    None => continue,
                }
            };
            file_modules[i] = m;
            let mut cx = Collector { r: &mut r, krate: k as u32, file: i as u32, ast: &f.ast, crates, fn_name: None };
            cx.items(f.ast.root, m);
        }
        r.file_modules.push(file_modules);
    }
    // The `extern crate std;` (`core` with `no_std`) a crate root has
    // without writing it, which 2015's paths start from: `::std::x` and
    // `use std::x;`. Later editions find crates by name instead. A name the
    // crate defines itself comes first.
    for k in 0..crates.len() {
        if r.editions[k] >= Edition::E2018 || r.no_core[k] {
            continue;
        }
        let name = if r.no_std[k] { "core" } else { "std" };
        let root = r.roots[k];
        if let Some(c) = r.crate_root(name)
            && c != root
            && let Some(def) = r.modules[c.0 as usize].def
        {
            r.bind(root, name, Ns::Type, Res::Def(def), Vis::Restricted(root));
        }
    }
    // Names a proc macro wrote with `Span::def_site()` resolve from the root
    // of the crate it was called in (where `extern crate` it wrote is).
    for (&p, &(len, k)) in session.proc_def_site.lock().unwrap().iter() {
        if let Some(&root) = r.roots.get(k) {
            r.def_site.push((p, p + len, root));
        }
    }
    r.def_site.sort_by_key(|x| x.0);
    r.macro_bodies.sort();
    r.body_editions.sort_by_key(|x| x.0);
    r.opaque_bodies.sort();
    // A macro an expansion defined has its own body where the text of a written macro's body holds it.
    let written_bodies = r.macro_bodies.clone();
    r.nested_bodies.sort();
    r.nested_bodies.dedup();
    r.nested_bodies.retain(|&(s, e)| written_bodies.iter().any(|&(a, b)| a <= s && e <= b && (a, b) != (s, e)));
    r
}

impl<'s> Resolver<'s> {
    fn new_module(&mut self, krate: u32, parent: Option<ModId>, block: bool) -> ModId {
        let id = ModId(self.modules.len() as u32);
        let normal = match parent {
            Some(p) if block => self.modules[p.0 as usize].normal,
            _ => id,
        };
        self.modules.push(Module {
            krate,
            def: None,
            parent,
            normal,
            block,
            fn_name: None,
            names: FastMap::default(),
            alt: FastMap::default(),
            globs: Vec::new(),
            anon_traits: Vec::new(),
        });
        id
    }

    /// The functions an inherent impl's `reuse Tr::*` defines: one for each
    /// function of `Tr` that the impl does not have by that name.
    pub(super) fn bind_inherent_globs(&mut self, crates: &[ParsedCrate<'s>]) {
        let impls: Vec<DefId> = (0..self.defs.len() as u32).map(DefId).filter(|d| self.defs[d.0 as usize].kind == DefKind::Impl).collect();
        for imp in impls {
            let def = &self.defs[imp.0 as usize];
            let (k, f, node, m) = (def.krate, def.file, def.node, def.parent);
            let Some(sub) = def.module else { continue };
            let ast = &crates[k as usize].files[f as usize].ast;
            if ast.kind(node) != Kind::Impl || ast.child(node, Kind::ImplTrait).is_some() {
                continue;
            }
            let Some(m) = m else { continue };
            for &g in ast.children(node) {
                if ast.kind(g) != Kind::Delegation || ast.child(g, Kind::UseGlob).is_none() {
                    continue;
                }
                let Some(path) = ast.child(g, Kind::Path) else { continue };
                // (`<T as Tr>::*`: the trait is the path written after `as`.)
                let path = match ast.child(path, Kind::QSelf) {
                    Some(q) => match ast.children(q).get(1).and_then(|&t| ast.children(t).first().copied()) {
                        Some(tp) => tp,
                        None => continue,
                    },
                    None => path,
                };
                let names: Vec<&str> = ast.children(path).iter().filter(|&&c| ast.kind(c) == Kind::Segment).filter_map(|&s| ast.child(s, Kind::Name)).map(|n| ast.token(n).ident_name()).collect();
                let Some((&first, rest)) = names.split_first() else { continue };
                // The first name, from the module around the impl outwards.
                let mut at = Some(m);
                let mut res = None;
                while let Some(x) = at {
                    res = self.lookup(x, first, Ns::Type, m);
                    if res.is_some() {
                        break;
                    }
                    at = self.modules[x.0 as usize].parent;
                }
                let mut res = res;
                for n in rest {
                    res = res.and_then(|r| self.module_of_res(&r)).and_then(|mm| self.lookup(mm, n, Ns::Type, m));
                }
                let Some(Res::Def(td)) = res else { continue };
                if self.defs[td.0 as usize].kind != DefKind::Trait {
                    continue;
                }
                let Some(tm) = self.defs[td.0 as usize].module else { continue };
                let mut fns: Vec<&'s str> = self.modules[tm.0 as usize]
                    .names
                    .iter()
                    .filter(|((_, ns), b)| *ns == Ns::Value && matches!(&b.res, Res::Def(d) if self.defs[d.0 as usize].kind == DefKind::AssocFn))
                    .map(|((n, _), _)| *n)
                    .collect();
                fns.sort();
                for n in fns {
                    if self.modules[sub.0 as usize].names.contains_key(&(n, Ns::Value)) {
                        continue;
                    }
                    let d = self.new_def(DefKind::AssocFn, n, k, Some(sub), f, g, Vis::Public, None);
                    self.bind(sub, n, Ns::Value, Res::Def(d), Vis::Public);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn new_def(
        &mut self,
        kind: DefKind,
        name: &'s str,
        krate: u32,
        parent: Option<ModId>,
        file: u32,
        node: NodeId,
        vis: Vis,
        module: Option<ModId>,
    ) -> DefId {
        let id = DefId(self.defs.len() as u32);
        self.defs.push(Def { kind, name, krate, parent, file, node, vis, module });
        id
    }

    /// Adds a name to a module. An earlier name in the same namespace
    /// stays, except that a later macro shadows an earlier one.
    pub(super) fn bind(&mut self, m: ModId, name: &'s str, ns: Ns, res: Res, vis: Vis) {
        if name == "_" || name.is_empty() {
            if name == "_" && let Res::Def(d) = res {
                self.modules[m.0 as usize].anon_traits.push(d);
            }
            return;
        }
        let module = &mut self.modules[m.0 as usize];
        let (is_root, krate) = (module.parent.is_none() && !module.block, module.krate);
        let names = &mut module.names;
        if ns == Ns::Macro {
            names.insert((name, ns), Binding { res, vis });
            if is_root {
                let list = self.root_macros.entry(name).or_default();
                if list.last() != Some(&krate) {
                    list.push(krate);
                }
            }
        } else {
            if names.contains_key(&(name, ns)) {
                self.dup_names.insert((m, name, ns));
                module.alt.entry((name, ns)).or_insert((name, Binding { res: res.clone(), vis }));
            }
            names.entry((name, ns)).or_insert(Binding { res, vis });
        }
    }
}

struct Collector<'c, 'r, 's> {
    r: &'r mut Resolver<'s>,
    krate: u32,
    file: u32,
    ast: &'c Ast<'s>,
    crates: &'c [ParsedCrate<'s>],
    /// The `fn` whose body is being searched for blocks with items (they are in its path).
    fn_name: Option<&'s str>,
}

fn is_item(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        Fn | Struct
            | Union
            | Enum
            | Trait
            | TraitAlias
            | Impl
            | Mod
            | Use
            | Const
            | Static
            | TypeAlias
            | ExternCrate
            | ExternBlock
            | MacroRules
            | MacroDef
            | Delegation
    )
}

impl<'c, 'r, 's> Collector<'c, 'r, 's> {
    fn name(&self, item: NodeId) -> &'s str {
        self.ast.child(item, Kind::Name).map_or("", |n| self.ast.token(n).ident_name())
    }

    /// The visibility an item's `pub` gives, in module `m`.
    fn vis(&self, item: NodeId, m: ModId) -> Vis {
        let normal = self.r.modules[m.0 as usize].normal;
        let Some(v) = self.ast.child(item, Kind::Visibility) else { return Vis::Restricted(normal) };
        let Some(path) = self.ast.child(v, Kind::Path) else { return Vis::Public };
        let segs: Vec<&str> = self.ast.children(path).iter().map(|&s| self.ast.token(s).0).collect();
        let root = self.r.roots[self.krate as usize];
        match segs.as_slice() {
            ["crate"] => Vis::Restricted(root),
            ["self"] => Vis::Restricted(normal),
            ["super"] => {
                let p = self.r.modules[normal.0 as usize].parent.map(|p| self.r.modules[p.0 as usize].normal);
                Vis::Restricted(p.unwrap_or(root))
            }
            // `pub(in path)`: an ancestor module, which already exists.
            _ => Vis::Restricted(self.ancestor(&segs, normal).unwrap_or(root)),
        }
    }

    /// The module `pub(in a::b)` names, from module `normal`: `crate`,
    /// `self` or `super`s, then module names (a 2015 path starts at the
    /// crate root).
    fn ancestor(&self, segs: &[&str], normal: ModId) -> Option<ModId> {
        let root = self.r.roots[self.krate as usize];
        let mut cur = root;
        let mut rest = segs;
        match *segs.first()? {
            "crate" => rest = &segs[1..],
            "self" => {
                cur = normal;
                rest = &segs[1..];
            }
            "super" => {
                cur = normal;
                while rest.first() == Some(&"super") {
                    let p = self.r.modules[cur.0 as usize].parent?;
                    cur = self.r.modules[p.0 as usize].normal;
                    rest = &rest[1..];
                }
            }
            _ => {}
        }
        for &seg in rest {
            let res = self.r.lookup(cur, seg, Ns::Type, cur)?;
            cur = self.r.module_of_res(&res)?;
        }
        Some(cur)
    }

    fn def(&mut self, kind: DefKind, name: &'s str, m: ModId, node: NodeId, vis: Vis, module: Option<ModId>) -> DefId {
        self.r.new_def(kind, name, self.krate, Some(m), self.file, node, vis, module)
    }

    /// The items under `node` (a file's root, a module, or a block), in
    /// module `m`.
    fn items(&mut self, node: NodeId, m: ModId) {
        let kids = self.ast.children(node).to_vec();
        for item in kids {
            let kind = self.ast.kind(item);
            if !is_item(kind) {
                continue;
            }
            self.item(item, kind, m);
        }
    }

    fn item(&mut self, item: NodeId, kind: Kind, m: ModId) {
        let name = self.name(item);
        let vis = self.vis(item, m);
        match kind {
            Kind::Mod => {
                let sub = self.r.new_module(self.krate, Some(m), false);
                let d = self.def(DefKind::Mod, name, m, item, vis, Some(sub));
                self.r.modules[sub.0 as usize].def = Some(d);
                self.r.module_of.insert((self.krate, self.file, item), sub);
                if has_attribute(self.ast, item, "no_implicit_prelude") {
                    self.r.no_prelude.push(sub);
                }
                self.r.bind(m, name, Ns::Type, Res::Def(d), vis);
                self.items(item, sub);
            }
            Kind::Struct | Kind::Union => {
                let dk = if kind == Kind::Struct { DefKind::Struct } else { DefKind::Union };
                let d = self.def(dk, name, m, item, vis, None);
                self.r.bind(m, name, Ns::Type, Res::Def(d), vis);
                if kind == Kind::Struct && self.ast.child(item, Kind::NamedFields).is_none() {
                    // A tuple or unit struct is also its constructor: as private as its most private field.
                    let private_field = self.ast.child(item, Kind::TupleFields).is_some_and(|f| {
                        self.ast.children(f).iter().any(|&x| self.ast.kind(x) == Kind::TupleField && self.ast.child(x, Kind::Visibility).is_none())
                    });
                    let ctor = if private_field { Vis::Restricted(self.r.modules[m.0 as usize].normal) } else { vis };
                    self.r.bind(m, name, Ns::Value, Res::Def(d), ctor);
                }
                self.blocks(item, m);
            }
            Kind::Enum => {
                let sub = self.r.new_module(self.krate, Some(m), false);
                self.r.modules[sub.0 as usize].normal = m;
                let d = self.def(DefKind::Enum, name, m, item, vis, Some(sub));
                self.r.modules[sub.0 as usize].def = Some(d);
                self.r.module_of.insert((self.krate, self.file, item), sub);
                self.r.bind(m, name, Ns::Type, Res::Def(d), vis);
                for v in self.ast.children(item).to_vec() {
                    if self.ast.kind(v) != Kind::Variant {
                        continue;
                    }
                    let vn = self.name(v);
                    let vd = self.def(DefKind::Variant, vn, sub, v, Vis::Public, None);
                    self.r.bind(sub, vn, Ns::Type, Res::Def(vd), Vis::Public);
                    if self.ast.child(v, Kind::NamedFields).is_none() {
                        self.r.bind(sub, vn, Ns::Value, Res::Def(vd), Vis::Public);
                    }
                    self.blocks(v, m);
                }
            }
            Kind::Trait => {
                let sub = self.r.new_module(self.krate, Some(m), false);
                self.r.modules[sub.0 as usize].normal = m;
                let d = self.def(DefKind::Trait, name, m, item, vis, Some(sub));
                self.r.modules[sub.0 as usize].def = Some(d);
                self.r.module_of.insert((self.krate, self.file, item), sub);
                self.r.bind(m, name, Ns::Type, Res::Def(d), vis);
                self.assoc_items(item, sub, m);
            }
            Kind::TraitAlias | Kind::TypeAlias => {
                let dk = if kind == Kind::TraitAlias { DefKind::TraitAlias } else { DefKind::TypeAlias };
                let d = self.def(dk, name, m, item, vis, None);
                self.r.bind(m, name, Ns::Type, Res::Def(d), vis);
            }
            // `reuse path;`, `reuse m::{a, b as c};`: functions.
            Kind::Delegation => {
                // `reuse impl Tr for T { .. }`: an impl of the trait, whose
                // items are all delegated (calls go through the trait).
                let is_impl = self.ast.children(item).iter().any(|&c| self.ast.kind(c) == Kind::Keyword && self.ast.token(c).0 == "impl");
                if is_impl {
                    let sub = self.r.new_module(self.krate, Some(m), false);
                    let d = self.def(DefKind::Impl, "", m, item, vis, Some(sub));
                    self.r.modules[sub.0 as usize].def = Some(d);
                    self.r.modules[sub.0 as usize].normal = m;
                    self.r.module_of.insert((self.krate, self.file, item), sub);
                }
                for (n, node) in self.delegated(item) {
                    let d = self.def(DefKind::Fn, n, m, node, vis, None);
                    self.r.bind(m, n, Ns::Value, Res::Def(d), vis);
                }
                self.blocks(item, m);
            }
            Kind::Fn | Kind::Const | Kind::Static => {
                let dk = match kind {
                    Kind::Fn => DefKind::Fn,
                    Kind::Const => DefKind::Const,
                    _ => DefKind::Static,
                };
                let d = self.def(dk, name, m, item, vis, None);
                self.r.bind(m, name, Ns::Value, Res::Def(d), vis);
                self.blocks(item, m);
            }
            Kind::Impl => {
                let sub = self.r.new_module(self.krate, Some(m), false);
                let d = self.def(DefKind::Impl, "", m, item, vis, Some(sub));
                self.r.modules[sub.0 as usize].def = Some(d);
                self.r.modules[sub.0 as usize].normal = m;
                self.r.module_of.insert((self.krate, self.file, item), sub);
                self.assoc_items(item, sub, m);
            }
            Kind::ExternCrate => {
                let target = if name == "self" {
                    Some(self.krate as usize)
                } else {
                    self.crates.iter().position(|c| c.name == name)
                };
                let bound = self
                    .ast
                    .child(item, Kind::Rename)
                    .and_then(|rn| self.ast.child(rn, Kind::Name))
                    .map_or(name, |n| self.ast.token(n).ident_name());
                if let Some(t) = target {
                    let root = self.r.roots[t];
                    let def = self.r.modules[root.0 as usize].def.unwrap();
                    self.r.bind(m, bound, Ns::Type, Res::Def(def), vis);
                    // (Written in the body of a macro 2.0: not in the extern prelude.)
                    if let Some(t) = self.ast.tokens_of(item).iter().find(|t| t.0 == "crate") {
                        let p = t.0.as_ptr() as usize;
                        self.r.macro_externs.push((self.krate, bound.to_string(), p));
                    }
                } else if bound != name {
                    // A proc-macro library renamed.
                    let libs = &mut self.r.crate_proc_macros[self.krate as usize];
                    if libs.iter().any(|p| p == name) {
                        libs.push(bound.to_string());
                        // It is a crate all the same: a module of no names here, the library's macros
                        // being the host's.
                        if bound != "_" {
                            let sub = self.r.new_module(self.krate, None, false);
                            let d = self.def(DefKind::Mod, bound, m, item, vis, Some(sub));
                            self.r.modules[sub.0 as usize].def = Some(d);
                            self.r.bind(m, bound, Ns::Type, Res::Def(d), vis);
                        }
                    }
                }
            }
            Kind::ExternBlock => {
                for f in self.ast.children(item).to_vec() {
                    let (dk, ns) = match self.ast.kind(f) {
                        Kind::Fn => (DefKind::ForeignFn, Ns::Value),
                        Kind::Static => (DefKind::ForeignStatic, Ns::Value),
                        Kind::TypeAlias => (DefKind::ForeignType, Ns::Type),
                        _ => continue,
                    };
                    let fname = self.name(f);
                    let fvis = self.vis(f, m);
                    let d = self.def(dk, fname, m, f, fvis, None);
                    self.r.bind(m, fname, ns, Res::Def(d), fvis);
                }
            }
            Kind::Use => {
                let Some(tree) = self.ast.child(item, Kind::UseTree) else { return };
                let edition = self.r.editions[self.krate as usize];
                self.use_tree(tree, Vec::new(), false, edition, m, vis, item);
                if has_attribute(self.ast, item, "prelude_import") {
                    self.r.prelude_imports[self.krate as usize] = Some(self.r.imports.len() - 1);
                }
            }
            Kind::MacroRules | Kind::MacroDef => {
                let exported = has_attribute(self.ast, item, "macro_export");
                let d = self.def(DefKind::Macro, name, m, item, vis, None);
                // A `macro_rules!` can be named by `use` in its module (as
                // `pub(crate) use m;` does); a macro 2.0 has its own `pub`.
                let mvis =
                    if kind == Kind::MacroDef { vis } else { Vis::Restricted(self.r.modules[m.0 as usize].normal) };
                self.r.bind(m, name, Ns::Macro, Res::Def(d), mvis);
                // Exported, it is public at the crate root (after the binding
                // above, which it replaces for a macro written at the root).
                if exported {
                    let root = self.r.roots[self.krate as usize];
                    self.r.bind(root, name, Ns::Macro, Res::Def(d), Vis::Public);
                }
                // Only macros written in a file have a body of their own:
                // one a macro made is text of that macro's body, whose
                // context it shares (and spans of copied tokens would not
                // be one piece of text).
                let written = self.ast.is_original(item) || {
                    // (Text a proc macro made, in one piece: its tokens follow each other.)
                    let all = self.ast.tokens_of(item);
                    !all.is_empty()
                        && all.iter().all(|t| self.r.ctx_of(t.0) == 0 || self.r.ctx_of(t.0) >= super::PROC_CTX)
                        && !self.ast.is_original(item) && self.r.proc_output(all[0].0)
                        && all.windows(2).all(|w| {
                            let (a, b) = (w[0].0.as_ptr() as usize + w[0].0.len(), w[1].0.as_ptr() as usize);
                            b >= a && b - a < 64
                        })
                };
                // `#[rustc_macro_transparency = "transparent"]`: its locals
                // are the call site's.
                let transparency = crate::session::attribute_value(self.ast, item, "rustc_macro_transparency");
                let transparent = transparency.as_deref() == Some("transparent");
                let opaque = kind == Kind::MacroDef && matches!(transparency.as_deref(), None | Some("opaque"));
                for &tt in self
                    .ast
                    .children(item)
                    .iter()
                    .filter(|&&c| written && !transparent && self.ast.kind(c) == Kind::TokenTree)
                {
                    let toks = self.ast.tokens_of(tt);
                    if let (Some(a), Some(b)) = (toks.first(), toks.last()) {
                        let (start, end) = (a.0.as_ptr() as usize, b.0.as_ptr() as usize + b.0.len());
                        if end > start {
                            self.r.macro_bodies.push((start, end));
                            if opaque {
                                self.r.opaque_bodies.push((start, end));
                            }
                        }
                    }
                }
                if written && let Some(&tt) = self.ast.children(item).iter().rev().find(|&&c| self.ast.kind(c) == Kind::TokenTree) {
                    let toks = self.ast.tokens_of(tt);
                    if let (Some(a), Some(b)) = (toks.first(), toks.last()) {
                        let (start, end) = (a.0.as_ptr() as usize, b.0.as_ptr() as usize + b.0.len());
                        if end > start {
                            self.r.body_editions.push((start, end, self.r.editions[self.krate as usize]));
                        }
                    }
                }
                if !written && !transparent && let Some(&tt) = self.ast.children(item).iter().rev().find(|&&c| self.ast.kind(c) == Kind::TokenTree) {
                    let toks = self.ast.tokens_of(tt);
                    if let (Some(a), Some(b)) = (toks.first(), toks.last()) {
                        let (start, end) = (a.0.as_ptr() as usize, b.0.as_ptr() as usize + b.0.len());
                        if end > start {
                            self.r.nested_bodies.push((start, end));
                        }
                    }
                }
                if kind == Kind::MacroDef
                    && written
                    && let Some(&body) =
                        self.ast.children(item).iter().rev().find(|&&c| self.ast.kind(c) == Kind::TokenTree)
                {
                    let toks = self.ast.tokens_of(body);
                    if let (Some(a), Some(b)) = (toks.first(), toks.last()) {
                        let start = a.0.as_ptr() as usize;
                        let end = b.0.as_ptr() as usize + b.0.len();
                        if end > start {
                            self.r.def_site.push((start, end, m));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// The items of a trait or impl, in `sub`; `m` is the enclosing
    /// module, for blocks in their bodies.
    fn assoc_items(&mut self, item: NodeId, sub: ModId, m: ModId) {
        // A trait impl's `reuse`s need no items of their own: calls go
        // through the trait.
        let trait_impl = self.ast.kind(item) == Kind::Impl && self.ast.child(item, Kind::ImplTrait).is_some();
        for a in self.ast.children(item).to_vec() {
            if self.ast.kind(a) == Kind::Delegation {
                if !trait_impl {
                    for (an, node) in self.delegated(a) {
                        let d = self.def(DefKind::AssocFn, an, sub, node, Vis::Public, None);
                        self.r.bind(sub, an, Ns::Value, Res::Def(d), Vis::Public);
                    }
                }
                // Items in its target expression (`use to_import::check;`).
                self.blocks(a, m);
                continue;
            }
            let (dk, ns) = match self.ast.kind(a) {
                Kind::Fn => (DefKind::AssocFn, Ns::Value),
                Kind::Const => (DefKind::AssocConst, Ns::Value),
                Kind::TypeAlias => (DefKind::AssocType, Ns::Type),
                // Items in blocks of the header (`impl T for () where [();
                // { struct Type; 0 }]:`).
                k if !k.is_leaf() && !is_item(k) => {
                    self.blocks(a, m);
                    continue;
                }
                _ => continue,
            };
            let an = self.name(a);
            // (An inherent impl's items are as private as they are written.)
            let vis = if self.ast.kind(item) == Kind::Impl && !trait_impl { self.vis(a, m) } else { Vis::Public };
            let d = self.def(dk, an, sub, a, vis, None);
            self.r.bind(sub, an, ns, Res::Def(d), Vis::Public);
            self.blocks(a, m);
        }
    }

    /// The functions a `reuse` defines: each name, and the node standing
    /// for it (the `reuse` itself, or the `UseTree` of a list's entry). A
    /// glob or `reuse impl` defines none here.
    fn delegated(&self, item: NodeId) -> Vec<(&'s str, NodeId)> {
        let ast = self.ast;
        let renamed = |n: NodeId| ast.child(n, Kind::Rename).and_then(|r| ast.child(r, Kind::Name));
        let last = |p: NodeId| {
            ast.children(p).iter().rev().find(|&&c| ast.kind(c) == Kind::Segment).and_then(|&s| ast.child(s, Kind::Name))
        };
        let name = |n: NodeId| ast.token(n).ident_name();
        if let Some(g) = ast.child(item, Kind::UseGroup) {
            return ast
                .children(g)
                .iter()
                .filter_map(|&t| {
                    let n = renamed(t).or_else(|| ast.child(t, Kind::Path).and_then(last))?;
                    Some((name(n), t))
                })
                .collect();
        }
        if ast.child(item, Kind::UseGlob).is_some() || ast.child(item, Kind::Path).is_none() {
            return Vec::new();
        }
        let n = renamed(item).or_else(|| ast.child(item, Kind::Path).and_then(last));
        n.map(|n| vec![(name(n), item)]).unwrap_or_default()
    }

    /// Finds blocks that hold items under `node` (an item's insides), and
    /// makes a module for each.
    fn blocks(&mut self, node: NodeId, m: ModId) {
        let saved = self.fn_name;
        if self.ast.kind(node) == Kind::Fn {
            self.fn_name = Some(self.name(node));
        }
        self.blocks_in(node, m);
        self.fn_name = saved;
    }

    fn blocks_in(&mut self, node: NodeId, m: ModId) {
        let ast = self.ast;
        for &k in ast.children(node) {
            let kind = ast.kind(k);
            if kind.is_leaf() || is_item(kind) {
                continue;
            }
            if kind == Kind::Block && self.ast.children(k).iter().any(|&c| is_item(self.ast.kind(c))) {
                let b = self.r.new_module(self.krate, Some(m), true);
                self.r.modules[b.0 as usize].fn_name = self.fn_name;
                self.r.module_of.insert((self.krate, self.file, k), b);
                self.items(k, b);
                self.blocks(k, b);
            } else {
                self.blocks(k, m);
            }
        }
    }

    /// Flattens a `use` tree into imports.
    /// `edition` is the one its paths are read in (see `path_edition`).
    #[allow(clippy::too_many_arguments)]
    fn use_tree(
        &mut self,
        tree: NodeId,
        prefix: Vec<&'s str>,
        rooted: bool,
        edition: Edition,
        m: ModId,
        vis: Vis,
        item: NodeId,
    ) {
        let mut path = prefix;
        let mut rooted = rooted;
        let mut edition = edition;
        let mut tail = None;
        for &k in self.ast.children(tree) {
            match self.ast.kind(k) {
                // (`a::{::b}`: the crate root, where it cannot be.)
                Kind::PathRoot if !path.is_empty() => path.push("crate"),
                Kind::PathRoot => {
                    rooted = true;
                    edition = edition.max(self.r.path_edition(self.krate, Some(self.ast.token(k))));
                }
                Kind::Path => {
                    for &s in self.ast.children(k) {
                        path.push(self.ast.token(s).ident_name());
                    }
                }
                Kind::UseGlob | Kind::UseGroup | Kind::Rename => tail = Some(k),
                _ => {}
            }
        }
        let (krate, file) = (self.krate, self.file);
        let import = |r: &mut Resolver<'s>, path: Vec<&'s str>, kind: ImportKind<'s>| {
            r.imports.push(Import { module: m, krate, path, rooted, kind, module_only: false, vis, file, node: tree, edition });
        };
        match tail.map(|t| (t, self.ast.kind(t))) {
            Some((_, Kind::UseGlob)) => import(self.r, path, ImportKind::Glob),
            Some((g, Kind::UseGroup)) => {
                // `use foo::{};` binds nothing, but `foo` must exist.
                if self.ast.children(g).is_empty() && !path.is_empty() {
                    import(self.r, path.clone(), ImportKind::Single("{}"));
                }
                for sub in self.ast.children(g).to_vec() {
                    self.use_tree(sub, path.clone(), rooted, edition, m, vis, item);
                }
            }
            other => {
                let rename =
                    other.and_then(|(rn, _)| self.ast.child(rn, Kind::Name)).map(|n| self.ast.token(n).ident_name());
                // `a::b::{self}` names `b`.
                let module_only = path.last() == Some(&"self") && path.len() > 1;
                if module_only {
                    path.pop();
                }
                let Some(&last) = path.last() else { return };
                import(self.r, path, ImportKind::Single(rename.unwrap_or(last)));
                if let Some(i) = self.r.imports.last_mut() {
                    i.module_only = module_only;
                }
            }
        }
    }
}
