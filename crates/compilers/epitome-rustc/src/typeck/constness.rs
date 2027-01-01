//! E0277 for `const Trait` and `[const] Trait`: what a constant context
//! calls needs impls that are `const`.

use super::check::FnCtxt;
use super::traits::{Select, Source};
use crate::ast::{Ast, Kind, NodeId};
use crate::error::ErrorKind;
use crate::resolve::{DefId, DefKind, Res};
use crate::ty::{Ty, TyKind};

/// What a body may call.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Context {
    /// A `const fn`, or a method of a `const` trait or impl: run at
    /// compile time if its caller is.
    Maybe,
    /// The value of a constant or static.
    Always,
}

fn has_keyword(ast: &Ast, n: NodeId, words: &[&str]) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && words.iter().any(|w| ast.text_is(c, w)))
}

impl FnCtxt<'_, '_> {
    fn keyword_of(&self, d: DefId, words: &[&str]) -> bool {
        let (k, f, node) = self.env.at_of(d);
        has_keyword(self.env.ast(k, f), node, words)
    }

    fn has_const_trait_impl(&self) -> bool {
        self.env.crates[self.k as usize].files.first().is_some_and(|f| {
            let a = &f.ast;
            a.children(a.root).iter().any(|&c| a.kind(c) == Kind::InnerAttribute && a.text(c).contains("feature") && a.text(c).split(|ch: char| !ch.is_alphanumeric() && ch != '_').any(|w| w == "const_trait_impl"))
        })
    }

    pub(super) fn const_context(&self) -> Option<Context> {
        let d = self.owner;
        match self.r.defs[d.0 as usize].kind {
            DefKind::Const | DefKind::Static | DefKind::AssocConst => Some(Context::Always),
            DefKind::Fn | DefKind::AssocFn => {
                // (A `const` trait's methods are not all `const`.)
                let (k, f, node) = self.env.at_of(d);
                let ast = self.env.ast(k, f);
                if ast.children(node).iter().any(|&c| ast.kind(c) == Kind::Attribute && (ast.text(c).contains("rustc_non_const_trait_method") || ast.text(c).contains("rustc_do_not_const_check"))) {
                    return None;
                }
                let within = self.tcx.generics[d.0 as usize].parent;
                (self.keyword_of(d, &["const"]) || within.is_some_and(|p| self.keyword_of(p, &["const"]))).then_some(Context::Maybe)
            }
            _ => None,
        }
    }

    /// The `const` bounds item `d` writes on its parameters: the
    /// parameter's name, the trait, and whether it is `const` rather than
    /// `[const]`.
    fn const_bounds(&self, d: DefId) -> Vec<(String, DefId, bool)> {
        let (k, f, node) = self.env.at_of(d);
        let ast = self.env.ast(k, f);
        let mut out = Vec::new();
        for &g in ast.children(node) {
            if !matches!(ast.kind(g), Kind::Generics | Kind::WhereClause) {
                continue;
            }
            for &p in ast.children(g) {
                let Some(&first) = ast.children(p).first() else { continue };
                let name = ast.text(first).trim().to_string();
                self.const_bounds_of(k, f, p, &name, &mut out);
            }
        }
        // `x: impl [const] Tr`: a parameter of its own.
        for &p in &self.tcx.generics[d.0 as usize].own {
            let info = &self.tcx.params[p.0 as usize];
            let (k, f, n) = info.at;
            if self.env.ast(k, f).kind(n) == Kind::ImplTraitType {
                self.const_bounds_of(k, f, n, &info.name, &mut out);
            }
        }
        out
    }

    /// Adds to `out` the `const` bounds written under `p`, on parameter `name`.
    fn const_bounds_of(&self, k: u32, f: u32, p: NodeId, name: &str, out: &mut Vec<(String, DefId, bool)>) {
        let ast = self.env.ast(k, f);
        let Some(bounds) = ast.child(p, Kind::Bounds) else { return };
        for &b in ast.children(bounds) {
            let always = has_keyword(ast, b, &["const"]);
            if !always && !has_keyword(ast, b, &["[const]", "~const"]) {
                continue;
            }
            let Some(path) = ast.child(b, Kind::Path) else { continue };
            if let Some(Res::Def(tr)) = self.r.res_of(k as usize, f as usize, path) {
                out.push((name.to_string(), tr.clone(), always));
            }
        }
    }

    /// Whether trait `tr` is `want` or has it as a supertrait.
    fn includes(&self, tr: DefId, want: DefId, depth: u32) -> bool {
        // A trait alias has what it writes `[const]` const, and the rest not.
        if self.r.defs[tr.0 as usize].kind == DefKind::TraitAlias && tr != want {
            let (k, f, node) = self.env.at_of(tr);
            let ast = self.env.ast(k, f);
            let Some(bounds) = ast.child(node, Kind::Bounds) else { return false };
            return depth < 8
                && ast.children(bounds).iter().any(|&b| {
                    (has_keyword(ast, b, &["const"]) || has_keyword(ast, b, &["[const]", "~const"]))
                        && ast.child(b, Kind::Path).is_some_and(|p| matches!(self.r.res_of(k as usize, f as usize, p), Some(&Res::Def(bt)) if self.includes(bt, want, depth + 1)))
                });
        }
        tr == want || depth < 8 && self.tcx.traits.get(&tr).is_some_and(|t| t.supertraits.iter().any(|s| self.includes(s.def, want, depth + 1)))
    }

    /// Whether `t: tr<targs>` holds at compile time, as `context` asks.
    /// What cannot be told is taken to.
    fn const_holds(&mut self, t: Ty, tr: DefId, targs: &[Ty], context: Option<Context>, depth: u32) -> bool {
        let tcx = self.tcx;
        if let TyKind::Param(p) = tcx.kind(t) {
            let name = tcx.params[p.0 as usize].name.to_string();
            let mut o = Some(self.owner);
            while let Some(x) = o {
                if name == "Self" && context == Some(Context::Maybe) && tcx.traits.contains_key(&x) && self.keyword_of(x, &["const"]) {
                    if self.includes(x, tr, 0) {
                        return true;
                    }
                }
                let given = self.const_bounds(x);
                if given.iter().any(|(n, b, always)| *n == name && (*always || context == Some(Context::Maybe)) && self.includes(*b, tr, 0)) {
                    return true;
                }
                o = tcx.generics[x.0 as usize].parent;
            }
            // No bound names it: a blanket `const impl` may give it.
            return depth < 4 && self.blanket_const_impl(t, tr, targs, context, depth);
        }
        // An associated type with a `[const]` bound holds it only where its own trait does.
        if let TyKind::Projection(assoc, l) = tcx.kind(t)
            && let Some(owner_tr) = self.trait_of(assoc)
            && let Some(&first) = tcx.tys(l).first()
            && matches!(tcx.kind(self.infer.shallow(first)), TyKind::Param(_))
        {
            // `type Assoc: const Tr;` holds that of every type it is for.
            {
                let (k, f, node) = self.env.at_of(assoc);
                let mut own = Vec::new();
                self.const_bounds_of(k, f, node, "Self", &mut own);
                if own.iter().any(|(_, b, always)| *always && self.includes(*b, tr, 0)) {
                    return true;
                }
            }
            // `trait A where Self::Assoc: const B`: of every type that has the trait.
            {
                let want = format!("Self::{}", self.r.defs[assoc.0 as usize].name);
                if self.const_bounds(owner_tr).iter().any(|(n, b, always)| *always && n.replace(' ', "") == want && self.includes(*b, tr, 0)) {
                    return true;
                }
            }
            let first = self.infer.shallow(first);
            if !self.const_holds(first, owner_tr, &[], Some(Context::Maybe), depth + 1) {
                return false;
            }
            // (And what the associated type's own `where` clauses ask of its arguments.)
            let params = tcx.all_params(assoc);
            let args = tcx.tys(l);
            if params.len() == args.len() {
                for (name, btr, always) in self.const_bounds(assoc) {
                    let Some(j) = params.iter().position(|p| tcx.params[p.0 as usize].name == name) else { continue };
                    let a = self.infer.resolve(args[j]);
                    let ctx = if always { Context::Always } else { Context::Maybe };
                    if !tcx.has_infer(a) && !self.const_holds(a, btr, &[], Some(ctx), depth + 1) {
                        return false;
                    }
                }
            }
            return true;
        }
        // `Destruct`: what is dropped must be dropped by `const` impls.
        if tcx.lang.get("destruct") == Some(&tr) && depth < 6 {
            return self.destructs(t, context, depth);
        }
        // An opaque type holds a `const` bound only where it is written.
        if let TyKind::Opaque(o, _) = tcx.kind(t) {
            let def = tcx.opaque(o);
            if def.const_bounds.is_empty() {
                // (Not told: taken to.)
                return def.bounds.iter().all(|b| !self.includes(b.def, tr, 0)) || context.is_none();
            }
            // (A `[const]` bound of what a function returns holds in a constant too: the type is a concrete one there.)
            return def.const_bounds.iter().any(|&(b, _)| self.includes(b, tr, 0));
        }
        let s = self.probe();
        let full = self.full_trait_args(tr, t, targs.to_vec());
        let found = self.select(t, tr, &full, 0);
        let ok = match found {
            Select::Yes(Source::Impl(i, iargs)) => {
                let def = tcx.impls[i].def;
                if !self.keyword_of(def, &["const"]) {
                    false
                } else if !self.const_deep {
                    true
                } else {
                    // (And its own `[const]` bounds hold of what it was given.)
                    let params = tcx.all_params(def);
                    let iargs: Vec<Ty> = iargs.iter().map(|&a| self.infer.resolve(a)).collect();
                    self.const_bounds(def).into_iter().all(|(name, bound, always)| {
                        let j = params.iter().position(|p| tcx.params[p.0 as usize].name == name);
                        let Some(&a) = j.and_then(|j| iargs.get(j)) else { return true };
                        let context = if always { Some(Context::Always) } else { context };
                        tcx.has_infer(a) || self.const_holds(a, bound, &[], context, depth + 1)
                    })
                }
            }
            _ => true,
        };
        self.rollback(s);
        ok
    }

    /// Whether dropping a `t` is done by `const` impls only.
    fn destructs(&mut self, t: Ty, context: Option<Context>, depth: u32) -> bool {
        let tcx = self.tcx;
        let t = self.infer.resolve(t);
        if tcx.has_infer(t) || tcx.has_error(t) {
            return true;
        }
        let Some(drop) = tcx.lang.get("drop").copied() else { return true };
        let parts: Vec<Ty> = match tcx.kind(t) {
            TyKind::Adt(d, l) => {
                let args = tcx.tys(l);
                // Its own `Drop` impl.
                let mut impls = Vec::new();
                if let Some(ti) = self.index.trait_impls.get(&drop) {
                    for &i in ti.all.iter() {
                        let s = self.probe();
                        let m = self.impl_matches(i, t, &[], 1);
                        let m = m.map(|a| a.iter().map(|&x| self.infer.resolve(x)).collect::<Vec<_>>());
                        self.rollback(s);
                        if let Some(a) = m {
                            impls.push((i, a));
                        }
                    }
                }
                for (i, iargs) in impls {
                    let def = tcx.impls[i].def;
                    if !self.keyword_of(def, &["const"]) {
                        return false;
                    }
                    let params = tcx.all_params(def);
                    for (name, bound, always) in self.const_bounds(def) {
                        let j = params.iter().position(|p| tcx.params[p.0 as usize].name == name);
                        let Some(&a) = j.and_then(|j| iargs.get(j)) else { continue };
                        let ctx = if always { Some(Context::Always) } else { context };
                        if !tcx.has_infer(a) && !self.const_holds(a, bound, &[], ctx, depth + 1) {
                            return false;
                        }
                    }
                }
                // Its fields.
                match tcx.adts.get(&d) {
                    Some(adt) => {
                        let params = tcx.all_params(d);
                        adt.variants.iter().flat_map(|v| v.fields.iter()).map(|f| crate::ty::collect::subst(tcx, f.ty, &params, &args)).collect()
                    }
                    None => Vec::new(),
                }
            }
            TyKind::Tuple(l) => tcx.tys(l).to_vec(),
            TyKind::Array(x, _) | TyKind::Slice(x) => vec![x],
            TyKind::Closure(c, _, _) if self.closures.contains(&c) => self.captured_types(c),
            _ => Vec::new(),
        };
        parts.into_iter().all(|p| {
            let p = self.normalize(p, 1);
            self.destructs(p, context, depth + 1)
        })
    }

    /// Whether an `impl<A> tr for A` is `const`, matches `t`, and has its
    /// `[const]` bounds hold.
    fn blanket_const_impl(&mut self, t: Ty, tr: DefId, targs: &[Ty], context: Option<Context>, depth: u32) -> bool {
        let tcx = self.tcx;
        let blanket = self.index.trait_impls.get(&tr).map(|x| x.blanket.clone()).unwrap_or_default();
        blanket.into_iter().any(|i| {
            let def = tcx.impls[i].def;
            if !self.keyword_of(def, &["const"]) {
                return false;
            }
            let s = self.probe();
            let params = tcx.all_params(def);
            let holds = self.impl_matches(i, t, targs, 1).is_some_and(|args| {
                self.const_bounds(def).into_iter().all(|(name, bound, always)| {
                    let j = params.iter().position(|p| tcx.params[p.0 as usize].name == name);
                    let Some(&a) = j.and_then(|j| args.get(j)) else { return true };
                    let a = self.infer.resolve(a);
                    let context = if always { Some(Context::Always) } else { context };
                    tcx.has_infer(a) || self.const_holds(a, bound, &[], context, depth + 1)
                })
            });
            self.rollback(s);
            holds
        })
    }

    /// Whether `t` is, or ends in a field that is, an `extern type`.
    fn foreign_tail(&self, t: Ty, depth: u32) -> bool {
        let tcx = self.tcx;
        match tcx.kind(self.infer.resolve(t)) {
            TyKind::Foreign(_) => true,
            TyKind::Adt(d, l) if depth < 6 => tcx.adts.get(&d).filter(|a| a.kind == crate::ty::AdtKind::Struct).and_then(|a| a.variants.first()?.fields.last()).is_some_and(|f| {
                let ft = crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
                self.foreign_tail(ft, depth + 1)
            }),
            _ => false,
        }
    }

    /// E0080: `&x.a` in a constant, of a field that ends in an `extern type` after others: its offset
    /// needs an alignment that is not known.
    pub(super) fn extern_tail_offset(&mut self, n: NodeId, base: Ty, name: &str) {
        if self.const_context() != Some(Context::Always) {
            return;
        }
        let tcx = self.tcx;
        let mut t = self.infer.resolve(base);
        while let TyKind::Ref(_, x) | TyKind::Ptr(_, x) = tcx.kind(t) {
            t = self.infer.resolve(x);
        }
        let TyKind::Adt(d, l) = tcx.kind(t) else { return };
        let Some(v) = tcx.adts.get(&d).filter(|a| a.kind == crate::ty::AdtKind::Struct).and_then(|a| a.variants.first()) else { return };
        let Some(i) = v.fields.iter().position(|f| f.name == name) else { return };
        let ft = crate::ty::collect::subst(tcx, v.fields[i].ty, &tcx.all_params(d), &tcx.tys(l));
        if i > 0 && self.foreign_tail(ft, 0) {
            self.err(n, ErrorKind::ConstPanic("`extern type` field does not have a known offset".to_string()));
        }
    }

    /// The use at `n` of `d` with `args`.
    pub(super) fn check_const(&mut self, n: NodeId, d: DefId, args: &[Ty], called: bool) {
        let tcx = self.tcx;
        let context = if self.const_block_nodes.contains(&n) && (self.called_paths.contains(&n) || matches!(self.ast.kind(n), Kind::Binary | Kind::Unary)) {
            Some(Context::Always)
        } else if self.closure_nodes.contains(&n) {
            // (A closure's body is no constant context, whatever it is in.)
            None
        } else {
            self.const_context()
        };
        let params = tcx.all_params(d);
        if params.len() != args.len() {
            return;
        }
        let mut needs: Vec<(Ty, DefId, Option<Context>)> = Vec::new();
        for (name, tr, always) in self.const_bounds(d) {
            if !always && context.is_none() || !called {
                continue;
            }
            if let Some(j) = params.iter().position(|p| tcx.params[p.0 as usize].name == name) {
                // `const Tr` asks for what holds in any constant.
                needs.push((args[j], tr, if always { Some(Context::Always) } else { context }));
            }
        }
        if context.is_some()
            && called
            && let Some(tr) = self.trait_of(d)
            && self.keyword_of(tr, &["const"])
            && let Some(&first) = args.first()
        {
            needs.push((first, tr, context));
        }
        for (t, tr, context) in needs {
            let t = self.infer.resolve(t);
            let t = self.normalize(t, 1);
            let t = self.infer.resolve(t);
            // (The arguments of the trait itself, for a method of it.)
            let targs = match tcx.traits.get(&tr) {
                Some(_) if self.trait_of(d) == Some(tr) => args.get(1..tcx.all_params(tr).len()).unwrap_or_default(),
                _ => &[],
            };
            // A function item given where `[const] Fn` is asked is called by that: what it asks is asked here.
            if let TyKind::FnDef(item, l) = tcx.kind(t)
                && ["fn", "fn_mut", "fn_once"].iter().any(|x| tcx.lang.get(x) == Some(&tr))
                && item != d
            {
                let iargs = tcx.tys(l).to_vec();
                self.check_const(n, item, &iargs, true);
                continue;
            }
            if !tcx.has_infer(t) && !tcx.has_error(t) {
                if !self.const_holds(t, tr, targs, context, 0) {
                    self.err(n, ErrorKind::TraitNotImplemented);
                } else if self.trait_of(d) == Some(tr) && self.r.defs[tr.0 as usize].krate != self.k && !self.has_const_trait_impl() {
                    // A `const` trait's method in a constant, without `const_trait_impl` (where an impl is found).
                    let s = self.probe();
                    let full = self.full_trait_args(tr, t, targs.to_vec());
                    let found = matches!(self.select(t, tr, &full, 0), Select::Yes(Source::Impl(..)));
                    self.rollback(s);
                    if found {
                        self.err(n, ErrorKind::Unstable);
                    }
                }
            }
        }
    }
}

/// E0277 for a `const impl` that does not keep what its trait asks of it: a supertrait written
/// `[const] Foo` needs a `const` impl of it for the type, and so does a `[const]` bound on an
/// associated type, for the type the impl gives it.
pub(super) fn check_const_impls<'s>(
    tcx: &crate::ty::TyCtxt<'s>,
    r: &crate::resolve::Resolver<'s>,
    crates: &[crate::session::ParsedCrate<'s>],
    index: &super::check::Index<'s>,
    out: &mut Vec<(u32, u32, NodeId, ErrorKind)>,
) {
    for imp in tcx.impls.iter() {
        let Some(tr) = imp.trait_ref.as_ref().map(|t| t.def) else { continue };
        if imp.negative || imp.partial {
            continue;
        }
        let idef = &r.defs[imp.def.0 as usize];
        let iast = &crates[idef.krate as usize].files[idef.file as usize].ast;
        if !has_keyword(iast, idef.node, &["const"]) {
            continue;
        }
        let tdef = &r.defs[tr.0 as usize];
        let tast = &crates[tdef.krate as usize].files[tdef.file as usize].ast;
        // (Only traits whose own `[const]` bounds are written.)
        if !tast.text(tdef.node).contains("const]") && !tast.text(tdef.node).contains("~const") {
            continue;
        }
        let mut solver = super::Solver::for_owner(tcx, r, crates, index, imp.def);
        let cx = &mut solver.cx;
        let mut found = Vec::new();
        cx.const_bounds_of(tdef.krate, tdef.file, tdef.node, "Self", &mut found);
        for (_, sup, _) in found {
            // (The supertrait's arguments, as this impl's trait gives them.)
            let tparams = tcx.all_params(tr);
            let mut given = vec![imp.self_ty];
            given.extend(tcx.tys(imp.trait_ref.as_ref().unwrap().args));
            let sup_args: Vec<Ty> = tcx
                .traits
                .get(&tr)
                .and_then(|t| t.supertraits.iter().find(|s| s.def == sup))
                .map(|s| tcx.tys(s.args).into_iter().map(|a| crate::ty::collect::subst(tcx, a, &tparams, &given)).collect())
                .unwrap_or_default();
            if tparams.len() == given.len() && !cx.const_holds(imp.self_ty, sup, &sup_args, Some(Context::Always), 0) {
                out.push((idef.krate, idef.file, idef.node, ErrorKind::TraitNotImplemented));
            }
        }
        for (j, d) in r.defs.iter().enumerate() {
            if d.kind != DefKind::AssocType || tcx.generics[j].parent != Some(tr) {
                continue;
            }
            let mut asked = Vec::new();
            cx.const_bounds_of(d.krate, d.file, d.node, &d.name.to_string(), &mut asked);
            if asked.is_empty() {
                continue;
            }
            let Some((vi, vdef)) = r.defs.iter().enumerate().find(|(v, o)| o.kind == DefKind::AssocType && o.name == d.name && tcx.generics[*v].parent == Some(imp.def)) else { continue };
            let Some(value) = tcx.type_of(DefId(vi as u32)) else { continue };
            // (Judged where the value is written: its own `where` clauses are what it has.)
            let mut vsolver = super::Solver::for_owner(tcx, r, crates, index, DefId(vi as u32));
            let vcx = &mut vsolver.cx;
            vcx.const_deep = true;
            for (_, bound, _) in asked {
                if !tcx.has_infer(value) && !vcx.const_holds(value, bound, &[], Some(Context::Maybe), 0) {
                    out.push((vdef.krate, vdef.file, vdef.node, ErrorKind::TraitNotImplemented));
                }
            }
        }
    }
}
