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

    fn const_context(&self) -> Option<Context> {
        let d = self.owner;
        match self.r.defs[d.0 as usize].kind {
            DefKind::Const | DefKind::Static | DefKind::AssocConst => Some(Context::Always),
            DefKind::Fn | DefKind::AssocFn => {
                // (A `const` trait's methods are not all `const`.)
                let (k, f, node) = self.env.at_of(d);
                let ast = self.env.ast(k, f);
                if ast.children(node).iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains("rustc_non_const_trait_method")) {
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
        let s = self.probe();
        let found = self.select(t, tr, &[], 0);
        self.rollback(s);
        match found {
            Select::Yes(Source::Impl(i, _)) => self.keyword_of(tcx.impls[i].def, &["const"]),
            _ => true,
        }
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

    /// The use at `n` of `d` with `args`.
    pub(super) fn check_const(&mut self, n: NodeId, d: DefId, args: &[Ty]) {
        let tcx = self.tcx;
        let context = self.const_context();
        let params = tcx.all_params(d);
        if params.len() != args.len() {
            return;
        }
        let mut needs: Vec<(Ty, DefId, Option<Context>)> = Vec::new();
        for (name, tr, always) in self.const_bounds(d) {
            if !always && context.is_none() {
                continue;
            }
            if let Some(j) = params.iter().position(|p| tcx.params[p.0 as usize].name == name) {
                // `const Tr` asks for what holds in any constant.
                needs.push((args[j], tr, if always { Some(Context::Always) } else { context }));
            }
        }
        if context.is_some()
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
            if !tcx.has_infer(t) && !tcx.has_error(t) && !self.const_holds(t, tr, targs, context, 0) {
                self.err(n, ErrorKind::TraitNotImplemented);
            }
        }
    }
}
