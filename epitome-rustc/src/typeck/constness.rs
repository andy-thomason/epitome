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
                let Some(bounds) = ast.child(p, Kind::Bounds) else { continue };
                let name = ast.text(first).trim().to_string();
                for &b in ast.children(bounds) {
                    let always = has_keyword(ast, b, &["const"]);
                    if !always && !has_keyword(ast, b, &["[const]", "~const"]) {
                        continue;
                    }
                    let Some(path) = ast.child(b, Kind::Path) else { continue };
                    if let Some(Res::Def(tr)) = self.r.res_of(k as usize, f as usize, path) {
                        out.push((name.clone(), tr.clone(), always));
                    }
                }
            }
        }
        out
    }

    /// Whether trait `tr` is `want` or has it as a supertrait.
    fn includes(&self, tr: DefId, want: DefId, depth: u32) -> bool {
        tr == want || depth < 8 && self.tcx.traits.get(&tr).is_some_and(|t| t.supertraits.iter().any(|s| self.includes(s.def, want, depth + 1)))
    }

    /// Whether `t: tr` holds at compile time, as `context` asks. What
    /// cannot be told is taken to.
    fn const_holds(&mut self, t: Ty, tr: DefId, context: Option<Context>) -> bool {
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
            return false;
        }
        let s = self.probe();
        let found = self.select(t, tr, &[], 0);
        self.rollback(s);
        match found {
            Select::Yes(Source::Impl(i, _)) => self.keyword_of(tcx.impls[i].def, &["const"]),
            _ => true,
        }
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
            if !tcx.has_infer(t) && !tcx.has_error(t) && !self.const_holds(t, tr, context) {
                self.err(n, ErrorKind::TraitNotImplemented);
            }
        }
    }
}
