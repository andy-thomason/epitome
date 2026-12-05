//! The rules of impls and trait objects: overlap (E0119), orphans (E0117,
//! E0210), unconstrained parameters (E0207), `Copy` (E0184, E0204),
//! `unsafe` impls (E0199, E0200), receivers (E0185, E0186) and traits no
//! `dyn` may name (E0038).

use super::{Index, Solver};
use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::{FastMap, FastSet};
use crate::resolve::{DefId, DefKind, Res, Resolver};
use crate::session::{ParsedCrate, Session, has_attribute};
use crate::ty::collect::subst;
use crate::ty::{AdtKind, ImplDef, List, ParamId, Pred, Ty, TyCtxt, TyKind};

fn keyword(ast: &Ast, n: NodeId, word: &str) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == word)
}

struct Cx<'a, 's> {
    session: &'a Session,
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    index: &'a Index<'s>,
    out: Vec<Diagnostic>,
    /// Whether each trait may be named by `dyn`.
    compatible: FastMap<DefId, bool>,
}

/// How many traits that are not auto traits a bound list names.
fn bounds_count(cx: &Cx, ast: &Ast, bounds: NodeId, k: u32, f: u32) -> usize {
    ast.children(bounds)
        .iter()
        .filter_map(|&b| ast.child(b, Kind::Path))
        .filter(|&p| matches!(cx.r.res_of(k as usize, f as usize, p), Some(&Res::Def(d)) if cx.r.defs[d.0 as usize].kind == DefKind::Trait && !cx.tcx.traits.get(&d).is_some_and(|t| t.is_auto)))
        .count()
}

impl<'a, 's> Cx<'a, 's> {
    fn ast(&self, d: DefId) -> (&'a Ast<'s>, NodeId) {
        let def = &self.r.defs[d.0 as usize];
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        (&crates[def.krate as usize].files[def.file as usize].ast, def.node)
    }

    /// Reports `kind` at item `d`, past its attributes.
    fn report(&mut self, d: DefId, node: Option<NodeId>, kind: ErrorKind) {
        let (ast, item) = self.ast(d);
        let at = node.unwrap_or_else(|| ast.children(item).iter().copied().find(|&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment)).unwrap_or(item));
        let k = self.r.defs[d.0 as usize].krate;
        self.out.push(self.session.diagnostic_at(ast, at, k, kind));
    }

    /// Whether `t` is a type of crate `k`'s own.
    fn local(&self, t: Ty, k: u32) -> bool {
        match self.tcx.kind(t) {
            TyKind::Adt(d, l) => {
                let (ast, item) = self.ast(d);
                self.r.defs[d.0 as usize].krate == k || has_attribute(ast, item, "fundamental") && self.tcx.tys(l).first().is_some_and(|&a| self.local(a, k))
            }
            TyKind::Ref(_, to) => self.local(to, k),
            TyKind::Dyn(id) => self.tcx.dyn_of(id).traits.first().is_some_and(|p| self.r.defs[p.def.0 as usize].krate == k),
            TyKind::Closure(..) | TyKind::AsyncBlock(..) => true,
            _ => false,
        }
    }

    /// Whether `t` is a parameter, perhaps behind `&` or a box.
    fn bare(&self, t: Ty) -> bool {
        match self.tcx.kind(t) {
            TyKind::Param(_) => true,
            TyKind::Ref(_, to) => self.bare(to),
            TyKind::Adt(d, l) => {
                let (ast, item) = self.ast(d);
                has_attribute(ast, item, "fundamental") && self.tcx.tys(l).first().is_some_and(|&a| self.bare(a))
            }
            _ => false,
        }
    }

    fn orphan(&mut self, imp: &ImplDef, k: u32) {
        let Some(tr) = &imp.trait_ref else { return };
        if self.r.defs[tr.def.0 as usize].krate == k {
            return;
        }
        let mut inputs = vec![imp.self_ty];
        inputs.extend(self.tcx.tys(tr.args));
        for t in inputs {
            if self.tcx.has_error(t) {
                return;
            }
            if self.local(t, k) {
                return;
            }
            if self.bare(t) {
                self.report(imp.def, None, ErrorKind::UncoveredParameter);
                return;
            }
        }
        self.report(imp.def, None, ErrorKind::Orphan);
    }

    /// The parameters of `t` that matching it settles.
    fn settled(&self, t: Ty, out: &mut FastSet<ParamId>) {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Param(p) => _ = out.insert(p),
            TyKind::Projection(..) => {}
            TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) => tcx.tys(l).iter().for_each(|&x| self.settled(x, out)),
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) => self.settled(x, out),
            TyKind::Array(x, c) => {
                self.settled(x, out);
                if let crate::ty::Const::Param(p) = tcx.const_of(c) {
                    out.insert(p);
                }
            }
            TyKind::FnPtr(s) => {
                let sig = tcx.sig_of(s);
                tcx.tys(sig.inputs).iter().for_each(|&x| self.settled(x, out));
                self.settled(sig.output, out);
            }
            TyKind::Dyn(id) => {
                if let Some(p) = tcx.dyn_of(id).traits.first() {
                    tcx.tys(p.args).iter().for_each(|&x| self.settled(x, out));
                    p.bindings.iter().for_each(|b| self.settled(b.1, out));
                }
            }
            _ => {}
        }
    }

    fn unconstrained(&mut self, imp: &ImplDef) {
        let tcx = self.tcx;
        let (ast, item) = self.ast(imp.def);
        let Some(generics) = ast.child(item, Kind::Generics) else { return };
        let mut seen = FastSet::default();
        self.settled(imp.self_ty, &mut seen);
        if let Some(tr) = &imp.trait_ref {
            tcx.tys(tr.args).iter().for_each(|&x| self.settled(x, &mut seen));
        }
        loop {
            let before = seen.len();
            for p in &tcx.predicates[imp.def.0 as usize] {
                let bound: &[(DefId, Ty)] = match p {
                    Pred::Trait(_, tr) => &tr.bindings,
                    Pred::Projection(_, _, _, ty) => {
                        self.settled(*ty, &mut seen);
                        &[]
                    }
                };
                bound.iter().for_each(|b| self.settled(b.1, &mut seen));
            }
            if seen.len() == before {
                break;
            }
        }
        let params = &tcx.generics[imp.def.0 as usize].own;
        for &p in ast.children(generics) {
            if ast.kind(p) != Kind::TypeParam {
                continue;
            }
            let Some(name) = ast.child(p, Kind::Name) else { continue };
            let text = ast.token(name).ident_name();
            if let Some(&id) = params.iter().find(|&&id| tcx.params[id.0 as usize].name == text)
                && !seen.contains(&id)
                && !tcx.has_error(imp.self_ty)
            {
                self.report(imp.def, Some(name), ErrorKind::Unconstrained);
            }
        }
    }

    fn marked(&mut self, imp: &ImplDef) {
        let tcx = self.tcx;
        let Some(tr) = &imp.trait_ref else { return };
        let (ast, item) = self.ast(imp.def);
        let (tast, titem) = self.ast(tr.def);
        if self.r.defs[tr.def.0 as usize].kind == DefKind::Trait && !imp.negative {
            let needs = keyword(tast, titem, "unsafe");
            let says = keyword(ast, item, "unsafe");
            // (`#[may_dangle]` makes any impl a promise.)
            let dangles = ast.tokens_of(item).iter().any(|t| t.0 == "may_dangle");
            if needs && !says {
                self.report(imp.def, None, ErrorKind::ImplNeedsUnsafe);
            } else if says && !needs && !dangles {
                self.report(imp.def, None, ErrorKind::ImplNotUnsafe);
            }
        }
        // Receivers as the trait has them.
        let receiver = |a: &Ast, f: NodeId| a.child(f, Kind::Params).is_some_and(|p| a.child(p, Kind::SelfParam).is_some() || a.children(p).first().is_some_and(|&x| a.tokens_of(x).first().is_some_and(|t| t.0 == "self")));
        for &m in ast.children(item) {
            if ast.kind(m) != Kind::Fn {
                continue;
            }
            let Some(name) = ast.child(m, Kind::Name).map(|n| ast.token(n).ident_name()) else { continue };
            let theirs = tast.children(titem).iter().copied().find(|&t| tast.kind(t) == Kind::Fn && tast.child(t, Kind::Name).is_some_and(|n| tast.token(n).ident_name() == name));
            let Some(theirs) = theirs else { continue };
            match (receiver(tast, theirs), receiver(ast, m)) {
                (true, false) => self.report(imp.def, Some(m), ErrorKind::SelfOnlyInTrait),
                (false, true) => self.report(imp.def, Some(m), ErrorKind::SelfOnlyInImpl),
                _ => {}
            }
        }
        if tcx.lang.get("copy") != Some(&tr.def) || imp.negative {
            return;
        }
        let TyKind::Adt(d, l) = tcx.kind(imp.self_ty) else { return };
        let Some(adt) = tcx.adts.get(&d) else { return };
        let drops = tcx.lang.get("drop").is_some_and(|dr| tcx.impls.iter().any(|i| i.trait_ref.as_ref().is_some_and(|t| t.def == *dr) && matches!(tcx.kind(i.self_ty), TyKind::Adt(x, _) if x == d)));
        if drops {
            let at = ast.child(item, Kind::ImplTrait);
            self.report(imp.def, at, ErrorKind::CopyAndDrop);
            return;
        }
        let params = tcx.all_params(d);
        let args = tcx.tys(l);
        if params.len() != args.len() || adt.kind == AdtKind::Union {
            return;
        }
        let mut solver = Solver::for_owner(tcx, self.r, self.crates, self.index, imp.def);
        let moved = adt.variants.iter().flat_map(|v| &v.fields).any(|f| {
            let t = subst(tcx, f.ty, &params, &args);
            !solver.may_be_copy(t)
        });
        if moved {
            let at = ast.child(item, Kind::ImplTrait);
            self.report(imp.def, at, ErrorKind::NotCopy);
        }
    }

    /// Whether `dyn` may name trait `d`.
    fn dyn_compatible(&mut self, d: DefId, depth: u32) -> bool {
        if let Some(&known) = self.compatible.get(&d) {
            return known;
        }
        self.compatible.insert(d, true);
        let ok = self.judge(d, depth);
        self.compatible.insert(d, ok);
        ok
    }

    fn judge(&mut self, d: DefId, depth: u32) -> bool {
        if self.r.defs[d.0 as usize].kind != DefKind::Trait || depth > 8 {
            return true;
        }
        let (ast, item) = self.ast(d);
        let sized_self = |n: NodeId| {
            ast.child(n, Kind::WhereClause).is_some_and(|w| {
                ast.children(w).iter().any(|&p| {
                    let t: Vec<&str> = ast.tokens_of(p).iter().map(|t| t.0).collect();
                    t.first() == Some(&"Self") && t.get(1) == Some(&":") && t.get(2) != Some(&":") && t.contains(&"Sized")
                })
            })
        };
        let bound_sized = ast.child(item, Kind::Bounds).is_some_and(|b| ast.children(b).iter().any(|&x| ast.text(x) == "Sized"));
        if bound_sized || sized_self(item) {
            return false;
        }
        for &m in ast.children(item) {
            if sized_self(m) {
                continue;
            }
            match ast.kind(m) {
                Kind::Const => return false,
                Kind::TypeAlias if ast.child(m, Kind::Generics).is_some() => return false,
                Kind::Fn => {
                    let params = ast.child(m, Kind::Params);
                    let method = params.is_some_and(|p| ast.child(p, Kind::SelfParam).is_some() || ast.children(p).first().is_some_and(|&x| ast.tokens_of(x).first().is_some_and(|t| t.0 == "self")));
                    if !method || keyword(ast, m, "async") {
                        return false;
                    }
                    if ast.child(m, Kind::Generics).is_some_and(|g| ast.children(g).iter().any(|&p| ast.kind(p) != Kind::LifetimeParam)) {
                        return false;
                    }
                    // `Self` or `impl Trait` outside the receiver.
                    let typed = |x: &NodeId| matches!(ast.kind(*x), Kind::Param | Kind::SelfParam);
                    let others = params.into_iter().flat_map(|p| ast.children(p).iter().copied().filter(typed).skip(1));
                    for n in others.chain(ast.child(m, Kind::RetType)) {
                        let t: Vec<&str> = ast.tokens_of(n).iter().map(|t| t.0).collect();
                        if t.contains(&"impl") || t.iter().enumerate().any(|(i, &w)| w == "Self" && !t.get(i + 1).is_some_and(|n| n.starts_with(':'))) {
                            return false;
                        }
                    }
                }
                _ => {}
            }
        }
        let supers: Vec<(DefId, List)> = self.tcx.traits.get(&d).map(|t| t.supertraits.iter().map(|s| (s.def, s.args)).collect()).unwrap_or_default();
        supers.into_iter().all(|(s, _)| self.tcx.lang.get("sized") != Some(&s) && self.dyn_compatible(s, depth + 1))
    }

    /// The `dyn`s under `n` that name traits they may not.
    fn trait_objects(&mut self, k: u32, f: u32, n: NodeId) {
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        let ast = &crates[k as usize].files[f as usize].ast;
        if matches!(ast.kind(n), Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute) {
            return;
        }
        if ast.kind(n) == Kind::DynTraitType
            && let Some(bounds) = ast.child(n, Kind::Bounds)
        {
            for &b in ast.children(bounds) {
                if let Some(p) = ast.child(b, Kind::Path)
                    && let Some(&Res::Def(d)) = self.r.res_of(k as usize, f as usize, p)
                    && !self.dyn_compatible(d, 0)
                {
                    self.out.push(self.session.diagnostic_at(ast, n, k, ErrorKind::NotDynCompatible));
                    break;
                }
            }
        }
        if ast.kind(n) == Kind::DynTraitType
            && let Some(bounds) = ast.child(n, Kind::Bounds)
        {
            let mut plain = 0;
            for &b in ast.children(bounds) {
                let Some(p) = ast.child(b, Kind::Path) else { continue };
                let Some(&Res::Def(d)) = self.r.res_of(k as usize, f as usize, p) else { continue };
                if self.r.defs[d.0 as usize].kind != DefKind::Trait || self.tcx.traits.get(&d).is_some_and(|t| t.is_auto) {
                    continue;
                }
                plain += 1;
                let (other, item) = self.ast(d);
                let given: Vec<&str> = ast.tokens_of(p).iter().map(|t| t.0).collect();
                let sugar = ast.children(p).iter().any(|&s| ast.child(s, Kind::FnSugar).is_some());
                let missing = plain == 1 && !sugar && bounds_count(self, ast, bounds, k, f) == 1
                    && other.children(item).iter().any(|&m| {
                        other.kind(m) == Kind::TypeAlias
                            && other.child(m, Kind::WhereClause).is_none()
                            && other.child(m, Kind::Name).is_some_and(|x| !given.contains(&other.token(x).0))
                    });
                if missing {
                    self.out.push(self.session.diagnostic_at(ast, b, k, ErrorKind::AssocNotGiven));
                }
            }
            if plain > 1 {
                self.out.push(self.session.diagnostic_at(ast, n, k, ErrorKind::ManyTraits));
            }
        }
        for &c in ast.children(n) {
            self.trait_objects(k, f, c);
        }
    }
}

impl Session {
    /// The broken rules of impls and trait objects in the crates `only`.
    pub fn coherence_diagnostics<'s>(&self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, only: &[u32]) -> Vec<Diagnostic> {
        let index = Index::new(tcx, r);
        let mut cx = Cx { session: self, tcx, r, crates, index: &index, out: Vec::new(), compatible: FastMap::default() };
        for &k in only {
            let loose = crates[k as usize].files.first().is_some_and(|f| {
                f.ast.children(f.ast.root).iter().any(|&a| {
                    f.ast.kind(a) == Kind::InnerAttribute
                        && f.ast.tokens_of(a).iter().any(|t| matches!(t.0, "specialization" | "min_specialization" | "marker_trait_attr" | "with_negative_coherence"))
                })
            });
            let mine: Vec<usize> = (0..tcx.impls.len()).filter(|&i| r.defs[tcx.impls[i].def.0 as usize].krate == k).collect();
            for &i in &mine {
                let imp = &tcx.impls[i];
                let (ast, item) = cx.ast(imp.def);
                if ast.kind(item) != Kind::Impl {
                    continue;
                }
                cx.unconstrained(imp);
                cx.orphan(imp, k);
                cx.marked(imp);
            }
            // Each impl against those of its trait before it.
            if !loose {
                let mut solver = Solver::new(tcx, r, crates, &index);
                for &j in &mine {
                    let imp = &tcx.impls[j];
                    let Some(tr) = &imp.trait_ref else { continue };
                    // (An orphan overlaps what it should not be near.)
                    let (ast, item) = cx.ast(imp.def);
                    let orphaned = cx.out.iter().any(|d| matches!(d.kind, ErrorKind::Orphan | ErrorKind::UncoveredParameter) && cx.session.diagnostic_at(ast, item, k, ErrorKind::Orphan).line.abs_diff(d.line) <= 1);
                    if orphaned || imp.negative || tcx.has_error(imp.self_ty) || tcx.tys(tr.args).iter().any(|&a| tcx.has_error(a)) {
                        continue;
                    }
                    let Some(ti) = index.trait_impls.get(&tr.def) else { continue };
                    let others: Vec<usize> = match super::check::head(tcx, imp.self_ty) {
                        Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
                        None => ti.by_head.values().flatten().chain(&ti.blanket).copied().collect(),
                    };
                    let earlier = |i: usize| i != j && (r.defs[tcx.impls[i].def.0 as usize].krate != k || i < j);
                    if others.into_iter().any(|i| earlier(i) && !tcx.impls[i].negative && solver.overlaps(i, j)) {
                        let at = ast.child(item, Kind::ImplTrait);
                        cx.report(imp.def, at, ErrorKind::Overlap);
                    }
                }
            }
            // Two inherent impls with a method of one name, for types that
            // may be one. (Impls of the very same type are found elsewhere.)
            let mut solver = Solver::new(tcx, r, crates, &index);
            let mut before: FastMap<&str, Vec<(usize, NodeId)>> = FastMap::default();
            for &j in &mine {
                let imp = &tcx.impls[j];
                if imp.trait_ref.is_some() || tcx.has_error(imp.self_ty) {
                    continue;
                }
                let (ast, item) = cx.ast(imp.def);
                for &m in ast.children(item) {
                    if ast.kind(m) != Kind::Fn {
                        continue;
                    }
                    let Some(name) = ast.child(m, Kind::Name) else { continue };
                    let text = ast.token(name).ident_name();
                    let others = before.entry(text).or_default();
                    if let Some(&(i, first)) = others.iter().find(|&&(i, _)| {
                        i != j && tcx.impls[i].self_ty != imp.self_ty && super::check::head(tcx, tcx.impls[i].self_ty) == super::check::head(tcx, imp.self_ty) && solver.self_types_overlap(i, j)
                    }) {
                        let (other, _) = cx.ast(tcx.impls[i].def);
                        if r.defs[tcx.impls[i].def.0 as usize].file == r.defs[imp.def.0 as usize].file {
                            cx.out.push(self.diagnostic_at(other, first, k, ErrorKind::TwoImplsDefine));
                        }
                    }
                    others.push((j, name));
                }
            }
            for f in 0..crates[k as usize].files.len() {
                cx.trait_objects(k, f as u32, crates[k as usize].files[f].ast.root);
            }
        }
        let mut out = cx.out;
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col, a.code).cmp(&(b.krate, &b.file, b.line, b.col, b.code)));
        out.dedup();
        out
    }
}
