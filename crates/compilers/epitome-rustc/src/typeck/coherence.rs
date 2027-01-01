//! The rules of impls and trait objects: overlap (E0119), orphans (E0117,
//! E0210), unconstrained parameters (E0207), `Copy` (E0184, E0204),
//! `unsafe` impls (E0199, E0200), receivers (E0185, E0186) and traits no
//! `dyn` may name (E0038).

use crate::lexer::Edition;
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
/// Whether `Self` is under `n`, other than to project from (`Self::A`).
fn names_self(ast: &Ast, n: NodeId) -> bool {
    let t = ast.tokens_of(n);
    t.iter().enumerate().any(|(i, w)| w.0 == "Self" && !t.get(i + 1).is_some_and(|x| x.0.starts_with(':')))
}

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

    /// How many traits `d` names: one for a trait, those of its bounds for a trait alias.
    fn trait_count(&self, d: DefId, depth: usize) -> usize {
        match self.r.defs[d.0 as usize].kind {
            // (`PointeeSized` bounds no object.)
            DefKind::Trait if self.tcx.lang.get("pointee_sized") == Some(&d) => 0,
            DefKind::Trait => 1,
            DefKind::TraitAlias if depth < 8 => {
                let (other, item) = self.ast(d);
                let def = &self.r.defs[d.0 as usize];
                other.child(item, Kind::Bounds).map_or(0, |bs| {
                    other
                        .children(bs)
                        .iter()
                        .filter_map(|&b| other.child(b, Kind::Path))
                        .map(|p| match self.r.res_of(def.krate as usize, def.file as usize, p) {
                            Some(&Res::Def(t)) => self.trait_count(t, depth + 1),
                            _ => 1,
                        })
                        .sum()
                })
            }
            _ => 1,
        }
    }

    /// Whether a type of trait `d` or of one of its supertraits is left
    /// unspecified by a `dyn` that gives `given` (`top`: the names of the
    /// trait's own, which hide a supertrait's of the same name).
    fn unspecified(&self, d: DefId, given: &[&str], top: &[&str], depth: usize) -> bool {
        if depth > 8 {
            return false;
        }
        let (other, item) = self.ast(d);
        let def = &self.r.defs[d.0 as usize];
        for &m in other.children(item) {
            if !(other.kind(m) == Kind::TypeAlias || other.kind(m) == Kind::Const && keyword(other, m, "type")) {
                continue;
            }
            // (Only `where Self: Sized` takes a type out of the object.)
            if other.child(m, Kind::WhereClause).is_some_and(|w| other.text(w).contains("Sized")) {
                continue;
            }
            let Some(name) = other.child(m, Kind::Name).map(|x| other.token(x).0) else { continue };
            if !given.contains(&name) || depth > 0 && top.contains(&name) {
                return true;
            }
        }
        if let Some(bounds) = other.child(item, Kind::Bounds) {
            for &b in other.children(bounds) {
                let Some(p) = other.child(b, Kind::Path) else { continue };
                let Some(&Res::Def(s)) = self.r.res_of(def.krate as usize, def.file as usize, p) else { continue };
                if self.r.defs[s.0 as usize].kind != DefKind::Trait || self.tcx.traits.get(&s).is_some_and(|t| t.is_auto) {
                    continue;
                }
                let mut all: Vec<&str> = given.to_vec();
                // (A binding that mentions `Self` is not one for the object, which has no `Self` to say it of.)
                let mut mentions_self: Vec<&str> = Vec::new();
                let mut work = vec![p];
                while let Some(x) = work.pop() {
                    if other.kind(x) == Kind::AssocConstraint
                        && let Some(nm) = other.child(x, Kind::Name)
                        && other.children(x).iter().any(|&c| other.kind(c) != Kind::Name && other.text(c).contains("Self"))
                    {
                        mentions_self.push(other.token(nm).0);
                    }
                    work.extend(other.children(x).iter().copied());
                }
                all.extend(other.tokens_of(p).iter().map(|t| t.0).filter(|t| !mentions_self.contains(t)));
                // (`Fn(A) -> R` names its `Output`.)
                if other.children(p).iter().any(|&x| other.child(x, Kind::FnSugar).is_some()) {
                    all.push("Output");
                }
                if self.unspecified(s, &all, top, depth + 1) {
                    return true;
                }
            }
        }
        false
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

    /// Whether crate `k` has a `use` of the name of trait `tr` that failed.
    fn failed_use(&self, tr: DefId, k: u32) -> bool {
        let tname = self.r.defs[tr.0 as usize].name.to_string();
        self.r.failed_imports.iter().any(|&i| self.r.imports[i].krate == k && matches!(self.r.imports[i].kind, crate::resolve::ImportKind::Single(n) if n == tname))
    }

    fn orphan(&mut self, imp: &ImplDef, k: u32) {
        let Some(tr) = &imp.trait_ref else { return };
        if self.r.defs[tr.def.0 as usize].krate == k {
            return;
        }
        // (A trait whose `use` failed is no trait to judge: the name stands for what was not found.)
        if self.failed_use(tr.def, k) {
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
            TyKind::ConstArg(c) => {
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
        // (What the header writes, outside projections: a parameter it names is
        // not unconstrained, but lost to an error of the header's.)
        let mut named: Vec<&str> = Vec::new();
        for &c in ast.children(item) {
            if crate::lower::is_type(ast.kind(c)) || ast.kind(c) == Kind::ImplTrait {
                named_types(ast, c, &mut named);
            }
        }
        // (A type alias in the header is expanded: what it names is no more named than its expansion does.)
        let idef = &self.r.defs[imp.def.0 as usize];
        let (ik, jf) = (idef.krate as usize, idef.file as usize);
        let mut stack: Vec<NodeId> = ast.children(item).iter().copied().filter(|&c| crate::lower::is_type(ast.kind(c))).collect();
        let mut aliased = false;
        while let Some(x) = stack.pop() {
            if ast.kind(x) == Kind::Path && let Some(&Res::Def(d)) = self.r.res_of(ik, jf, x) && self.r.defs[d.0 as usize].kind == crate::resolve::DefKind::TypeAlias {
                aliased = true;
            }
            stack.extend(ast.children(x).iter().copied());
        }
        if aliased {
            named.clear();
        }
        let mut done: Vec<&str> = Vec::new();
        for &p in ast.children(generics) {
            if !matches!(ast.kind(p), Kind::TypeParam | Kind::ConstParam) {
                continue;
            }
            let Some(name) = ast.child(p, Kind::Name) else { continue };
            let text = ast.token(name).ident_name();
            // (A name declared twice is said once, as a duplicate.)
            if done.contains(&text) || named.contains(&text) {
                done.push(text);
                continue;
            }
            done.push(text);
            if let Some(&id) = params.iter().find(|&&id| tcx.params[id.0 as usize].name == text)
                && !seen.contains(&id)
                && !tcx.has_error(imp.self_ty)
                // (A const parameter whose type is not found is lost to that error.)
                && !(ast.kind(p) == Kind::ConstParam && tcx.const_param_ty.get(&id).is_none_or(|&t| tcx.has_error(t)))
            {
                self.report(imp.def, Some(name), if ast.kind(p) == Kind::ConstParam { ErrorKind::UnconstrainedConst } else { ErrorKind::Unconstrained });
            }
        }
        // A lifetime the header does not name, that an associated type does.
        // (Not what a projection, `<T as Tr<'a>>::A`, names: it constrains none.)
        // (`P::Assoc` is a projection: it does not name `P`.)
        fn named_types<'a>(ast: &crate::ast::Ast<'a>, n: NodeId, out: &mut Vec<&'a str>) {
            if ast.kind(n) == Kind::Path && ast.child(n, Kind::QSelf).is_some() {
                return;
            }
            if ast.children(n).is_empty() {
                out.push(ast.token(n).0);
            }
            let skip = usize::from(ast.kind(n) == Kind::Path && ast.children(n).len() > 1);
            for &c in ast.children(n).iter().skip(skip) {
                named_types(ast, c, out);
            }
        }
        fn written<'a>(ast: &crate::ast::Ast<'a>, n: NodeId, out: &mut Vec<&'a str>, skip: &FastSet<NodeId>) {
            if ast.kind(n) == Kind::Path && ast.child(n, Kind::QSelf).is_some() || skip.contains(&n) {
                return;
            }
            if ast.children(n).is_empty() {
                out.push(ast.token(n).0);
            }
            for &c in ast.children(n) {
                written(ast, c, out, skip);
            }
        }
        // (What the arguments of a `type Alias = impl Trait` name constrain nothing: the opaque type is no function of them.)
        let mut opaque_args: FastSet<NodeId> = FastSet::default();
        {
            let mut stack: Vec<NodeId> = ast.children(item).iter().copied().filter(|&c| crate::lower::is_type(ast.kind(c))).collect();
            while let Some(x) = stack.pop() {
                if ast.kind(x) == Kind::Path
                    && let Some(&Res::Def(d)) = self.r.res_of(ik, jf, x)
                    && self.r.defs[d.0 as usize].kind == crate::resolve::DefKind::TypeAlias
                    && tcx.type_of(d).is_some_and(|t| matches!(tcx.kind(t), crate::ty::TyKind::Opaque(..)))
                {
                    let mut inner = ast.children(x).to_vec();
                    while let Some(y) = inner.pop() {
                        opaque_args.insert(y);
                        inner.extend(ast.children(y).iter().copied());
                    }
                }
                stack.extend(ast.children(x).iter().copied());
            }
        }
        let mut header: Vec<&str> = Vec::new();
        for &c in ast.children(item) {
            if crate::lower::is_type(ast.kind(c)) || ast.kind(c) == Kind::ImplTrait {
                written(ast, c, &mut header, &opaque_args);
            }
        }
        let mut in_assoc: Vec<&str> = ast
            .children(item)
            .iter()
            .filter(|&&c| ast.kind(c) == Kind::TypeAlias)
            .flat_map(|&c| ast.tokens_of(c).iter().map(|t| t.0))
            .collect();
        // What a method returns where the trait's returns `impl Trait` is an
        // associated type too.
        if let Some(tr) = &imp.trait_ref {
            let (tast, titem) = self.ast(tr.def);
            let opaque = |f: NodeId| tast.child(f, Kind::RetType).is_some_and(|r| tast.tokens_of(r).iter().any(|t| t.0 == "impl"));
            for &c in ast.children(item) {
                if ast.kind(c) != Kind::Fn {
                    continue;
                }
                let Some(name) = ast.child(c, Kind::Name).map(|x| ast.token(x).0) else { continue };
                let rpitit = tast.children(titem).iter().any(|&t| tast.kind(t) == Kind::Fn && tast.child(t, Kind::Name).is_some_and(|x| tast.token(x).0 == name) && opaque(t));
                if rpitit && let Some(r) = ast.child(c, Kind::RetType) {
                    in_assoc.extend(ast.tokens_of(r).iter().map(|t| t.0));
                }
            }
        }
        let where_text: Vec<&str> = ast.child(item, Kind::WhereClause).map_or(Vec::new(), |w| ast.tokens_of(w).iter().map(|t| t.0).collect());
        for &p in ast.children(generics) {
            if ast.kind(p) != Kind::LifetimeParam {
                continue;
            }
            let Some(&lt) = ast.children(p).iter().find(|&&c| ast.kind(c) == Kind::Lifetime) else { continue };
            let text = ast.token(lt).0;
            if !header.contains(&text) && !where_text.contains(&text) && in_assoc.contains(&text) && !tcx.has_error(imp.self_ty) {
                self.report(imp.def, Some(lt), ErrorKind::Unconstrained);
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
        let foreign = match tcx.kind(imp.self_ty) {
            TyKind::Adt(d, _) => self.r.defs[d.0 as usize].krate != self.r.defs[imp.def.0 as usize].krate,
            _ => true,
        };
        if (tcx.lang.get("drop") == Some(&tr.def) || tcx.lang.get("async_drop") == Some(&tr.def)) && !imp.negative && !tcx.has_error(imp.self_ty) && foreign {
            let at = ast.child(item, Kind::ImplTrait);
            self.report(imp.def, at, ErrorKind::DropOnNonAdt);
        }
        if tcx.lang.get("const_param_ty") == Some(&tr.def) && !imp.negative {
            self.const_param_ty_impl(imp, ast, item);
            return;
        }
        if tcx.lang.get("copy") != Some(&tr.def) || imp.negative {
            return;
        }
        let TyKind::Adt(d, l) = tcx.kind(imp.self_ty) else { return };
        let Some(adt) = tcx.adts.get(&d) else { return };
        let drops = tcx.lang.get("drop").is_some_and(|dr| tcx.impls.iter().any(|i| i.trait_ref.as_ref().is_some_and(|t| t.def == *dr) && matches!(tcx.kind(i.self_ty), TyKind::Adt(x, _) if x == d)));
        if drops {
            // (A derived impl is the type's own fault.)
            if has_attribute(ast, item, "automatically_derived") {
                self.report(d, None, ErrorKind::CopyAndDrop);
                return;
            }
            let at = ast.child(item, Kind::ImplTrait);
            self.report(imp.def, at, ErrorKind::CopyAndDrop);
            return;
        }
        let params = tcx.all_params(d);
        let args = tcx.tys(l);
        if params.len() != args.len() {
            return;
        }
        let mut solver = Solver::for_owner(tcx, self.r, self.crates, self.index, imp.def);
        let first = adt.variants.iter().flat_map(|v| &v.fields).position(|f| {
            let t = subst(tcx, f.ty, &params, &args);
            !solver.may_be_copy(t)
        });
        if let Some(first) = first {
            // A derived impl is the type's own fault: said at the field.
            if has_attribute(ast, item, "automatically_derived") {
                let (tast, titem) = self.ast(d);
                let nodes = if self.r.defs[d.0 as usize].kind == DefKind::Enum { tast.children(titem).iter().copied().filter(|&c| tast.kind(c) == Kind::Variant).collect() } else { vec![titem] };
                let fields: Vec<NodeId> = nodes
                    .iter()
                    .flat_map(|&v| tast.children(v).iter().copied().filter(|&c| matches!(tast.kind(c), Kind::NamedFields | Kind::TupleFields)).collect::<Vec<_>>())
                    .flat_map(|l| tast.children(l).iter().copied().filter(|&c| matches!(tast.kind(c), Kind::FieldDef | Kind::TupleField)).collect::<Vec<_>>())
                    .collect();
                if fields.len() == adt.variants.iter().map(|v| v.fields.len()).sum::<usize>() {
                    self.report(d, Some(fields[first]), ErrorKind::NotCopyField);
                    return;
                }
            }
            let at = ast.child(item, Kind::ImplTrait);
            self.report(imp.def, at, ErrorKind::NotCopy);
        }
    }

    /// An impl's header as written (up to its body).
    fn header_text(&self, d: DefId) -> String {
        let (ast, item) = self.ast(d);
        let t = ast.text(item);
        t.split('{').next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The header with its lifetimes and `for<..>` binders left out.
    fn header_without_regions(&self, d: DefId) -> String {
        let t = self.header_text(d);
        let mut out = String::new();
        let mut chars = t.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' {
                while chars.peek().is_some_and(|c| c.is_alphanumeric() || *c == '_') {
                    chars.next();
                }
            } else {
                out.push(c);
            }
        }
        out.replace("for<>", "").replace("for<, ", "").split_whitespace().collect::<Vec<_>>().join(" ").replace("& ", "&")
    }

    /// Whether crate `k` has `#![feature(name)]`.
    fn has_feature(&self, k: u32, name: &str) -> bool {
        self.crates[k as usize].files.first().is_some_and(|f| {
            f.ast.children(f.ast.root).iter().any(|&a| f.ast.kind(a) == Kind::InnerAttribute && f.ast.text(a).contains("feature") && f.ast.text(a).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == name))
        })
    }

    /// Whether `t` may be the type of a const parameter, as `ConstParamTy_`
    /// holds for it: the integers, `bool`, `char`, arrays and tuples of such,
    /// the types with an impl of it, and with `unsized_const_params` also
    /// `str`, slices and shared references.
    fn const_param_ty(&self, t: Ty, unsized_ok: bool, depth: u32) -> bool {
        let tcx = self.tcx;
        if depth > 8 {
            return true;
        }
        match tcx.kind(t) {
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Error | TyKind::Param(_) | TyKind::Projection(..) | TyKind::Opaque(..) | TyKind::Infer(_) => true,
            TyKind::Tuple(l) => tcx.tys(l).into_iter().all(|x| self.const_param_ty(x, unsized_ok, depth + 1)),
            TyKind::Array(x, _) => self.const_param_ty(x, unsized_ok, depth + 1),
            TyKind::Slice(x) => unsized_ok && self.const_param_ty(x, unsized_ok, depth + 1),
            TyKind::Str => unsized_ok,
            TyKind::Ref(m, x) => unsized_ok && m == crate::ty::Mutbl::Not && self.const_param_ty(x, unsized_ok, depth + 1),
            TyKind::Adt(d, _) => {
                let Some(tr) = tcx.lang.get("const_param_ty") else { return true };
                tcx.impls.iter().any(|i| !i.negative && i.trait_ref.as_ref().is_some_and(|x| x.def == *tr) && matches!(tcx.kind(i.self_ty), TyKind::Adt(x, _) if x == d))
            }
            _ => false,
        }
    }

    /// An impl of `ConstParamTy_` for a type with a field that is not one
    /// (E0204), or for a reference to such a type.
    fn const_param_ty_impl(&mut self, imp: &ImplDef, ast: &Ast, item: NodeId) {
        let tcx = self.tcx;
        let k = self.r.defs[imp.def.0 as usize].krate;
        if self.crates[k as usize].files.first().is_some_and(|f| f.ast.children(f.ast.root).iter().any(|&a| f.ast.kind(a) == Kind::InnerAttribute && f.ast.text(a).contains("staged_api"))) {
            return;
        }
        // (`const_param_ty_unchecked`: no check of the fields.)
        if self.has_feature(k, "const_param_ty_unchecked") {
            return;
        }
        let unsized_ok = self.has_feature(k, "unsized_const_params");
        match tcx.kind(imp.self_ty) {
            TyKind::Ref(_, x) => {
                if !self.const_param_ty(x, unsized_ok, 0) {
                    let at = ast.child(item, Kind::ImplTrait);
                    self.report(imp.def, at, ErrorKind::NotConstParamTy);
                }
            }
            TyKind::Adt(d, l) => {
                let Some(adt) = tcx.adts.get(&d) else { return };
                let params = tcx.all_params(d);
                let args = tcx.tys(l);
                if params.len() != args.len() {
                    return;
                }
                let first = adt.variants.iter().flat_map(|v| &v.fields).position(|f| !self.const_param_ty(subst(tcx, f.ty, &params, &args), unsized_ok, 0));
                let Some(first) = first else { return };
                if has_attribute(ast, item, "automatically_derived") {
                    let (tast, titem) = self.ast(d);
                    let nodes = if self.r.defs[d.0 as usize].kind == DefKind::Enum { tast.children(titem).iter().copied().filter(|&c| tast.kind(c) == Kind::Variant).collect() } else { vec![titem] };
                    let fields: Vec<NodeId> = nodes
                        .iter()
                        .flat_map(|&v| tast.children(v).iter().copied().filter(|&c| matches!(tast.kind(c), Kind::NamedFields | Kind::TupleFields)).collect::<Vec<_>>())
                        .flat_map(|l| tast.children(l).iter().copied().filter(|&c| matches!(tast.kind(c), Kind::FieldDef | Kind::TupleField)).collect::<Vec<_>>())
                        .collect();
                    if fields.len() == adt.variants.iter().map(|v| v.fields.len()).sum::<usize>() {
                        self.report(d, Some(fields[first]), ErrorKind::NotConstParamTyField);
                        return;
                    }
                }
                let at = ast.child(item, Kind::ImplTrait);
                self.report(imp.def, at, ErrorKind::NotConstParamTy);
            }
            _ => {}
        }
    }

    /// How many traits that are not auto the trait alias `d` stands for (the aliases in it too).
    fn plain_traits(&self, d: DefId, depth: u32) -> usize {
        let (other, item) = self.ast(d);
        let def = &self.r.defs[d.0 as usize];
        let mut n = 0;
        if depth > 8 {
            return 0;
        }
        for &b in other.child(item, Kind::Bounds).map_or(&[][..], |bs| other.children(bs)) {
            let Some(bp) = other.child(b, Kind::Path) else { continue };
            match self.r.res_of(def.krate as usize, def.file as usize, bp) {
                Some(&Res::Def(t)) if self.r.defs[t.0 as usize].kind == DefKind::Trait && !self.tcx.traits.get(&t).is_some_and(|x| x.is_auto) => n += 1,
                Some(&Res::Def(t)) if self.r.defs[t.0 as usize].kind == DefKind::TraitAlias => n += self.plain_traits(t, depth + 1),
                _ => {}
            }
        }
        n
    }

    /// Whether a bound of trait `d` gives `Self` as an argument, written
    /// or by default (`trait T: PartialEq`).
    fn self_argument(&self, d: DefId, bound: NodeId) -> bool {
        let (ast, _) = self.ast(d);
        let Some(path) = ast.child(bound, Kind::Path) else { return false };
        let Some(segment) = ast.children(path).iter().rev().copied().find(|&x| ast.kind(x) == Kind::Segment) else { return false };
        if ast.child(segment, Kind::FnSugar).is_some_and(|a| names_self(ast, a)) {
            return true;
        }
        let args = ast.child(segment, Kind::GenericArgs).map_or(&[][..], |g| ast.children(g));
        let constant_self = |a: NodeId| ast.kind(a) == Kind::Block && ast.tokens_of(a).iter().any(|t| t.0 == "Self");
        if args.iter().any(|&a| ast.kind(a) != Kind::AssocConstraint && (names_self(ast, a) || constant_self(a))) {
            return true;
        }
        if ast.child(segment, Kind::FnSugar).is_some() {
            return false;
        }
        let def = &self.r.defs[d.0 as usize];
        let Some(&Res::Def(t)) = self.r.res_of(def.krate as usize, def.file as usize, path) else { return false };
        if self.r.defs[t.0 as usize].kind != DefKind::Trait {
            return false;
        }
        let given = args.iter().filter(|&&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint)).count();
        let (other, item) = self.ast(t);
        let params = other.child(item, Kind::Generics).map_or(&[][..], |g| other.children(g));
        // (After its bounds, a type parameter's type is its default.)
        params.iter().filter(|&&x| other.kind(x) != Kind::LifetimeParam).skip(given).any(|&x| {
            other.kind(x) == Kind::TypeParam && other.children(x).iter().any(|&c| crate::ty::lower::is_type(other.kind(c)) && names_self(other, c))
        })
    }

    /// Whether a `where` clause or supertrait list of `n` (in trait `d`)
    /// uses `Self` other than as what is bounded. In a method's, naming it
    /// in what is bounded counts too.
    fn bounds_name_self(&self, d: DefId, n: NodeId, method: bool) -> bool {
        let (ast, _) = self.ast(d);
        let bad = |bounds: NodeId| ast.children(bounds).iter().any(|&b| ast.kind(b) == Kind::TraitBound && self.self_argument(d, b));
        if ast.kind(n) != Kind::Fn && ast.child(n, Kind::Bounds).is_some_and(bad) {
            return true;
        }
        ast.child(n, Kind::WhereClause).is_some_and(|w| {
            ast.children(w).iter().any(|&p| {
                let subject = ast.children(p).iter().copied().find(|&c| crate::ty::lower::is_type(ast.kind(c)));
                (method && subject.is_some_and(|t| ast.text(t) != "Self" && names_self(ast, t))) || ast.child(p, Kind::Bounds).is_some_and(bad)
            })
        })
    }

    /// Whether method `m` of trait `d` has `where Self: Other`, for an
    /// `Other` that is neither an auto trait, a supertrait nor only for
    /// sized types.
    fn asks_of_self(&self, d: DefId, m: NodeId) -> bool {
        let (ast, _) = self.ast(d);
        let def = &self.r.defs[d.0 as usize];
        let (k, f) = (def.krate as usize, def.file as usize);
        let sized = self.tcx.lang.get("sized");
        let supers = self.tcx.traits.get(&d).map_or(&[][..], |t| &t.supertraits[..]);
        let predicates = ast.child(m, Kind::WhereClause).map_or(&[][..], |w| ast.children(w));
        let on_self: Vec<DefId> = predicates
            .iter()
            .filter(|&&p| ast.children(p).iter().any(|&c| crate::ty::lower::is_type(ast.kind(c)) && ast.text(c) == "Self"))
            .filter_map(|&p| ast.child(p, Kind::Bounds))
            .flat_map(|b| ast.children(b).iter().copied())
            .filter_map(|b| match ast.child(b, Kind::Path).and_then(|p| self.r.res_of(k, f, p)) {
                Some(&Res::Def(t)) => Some(t),
                _ => None,
            })
            .collect();
        let needs_sized = |t: &DefId| sized == Some(t) || self.tcx.traits.get(t).is_some_and(|x| x.supertraits.iter().any(|s| sized == Some(&s.def)));
        !on_self.iter().any(needs_sized)
            && on_self.iter().any(|t| *t != d && self.tcx.traits.get(t).is_some_and(|x| !x.is_auto) && !supers.iter().any(|s| s.def == *t))
    }

    /// The incompatible trait a type written under `n` (of `k`, `f`) is a
    /// `dyn` of, if any.
    fn dyn_in(&mut self, k: u32, f: u32, n: NodeId) -> bool {
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        let ast = &crates[k as usize].files[f as usize].ast;
        if ast.kind(n) == Kind::DynTraitType
            && let Some(bounds) = ast.child(n, Kind::Bounds)
            && ast.children(bounds).iter().any(|&b| {
                match ast.child(b, Kind::Path).and_then(|p| self.r.res_of(k as usize, f as usize, p)) {
                    Some(&Res::Def(d)) => !self.dyn_compatible(d, 0),
                    _ => false,
                }
            })
        {
            return true;
        }
        ast.children(n).iter().any(|&c| self.dyn_in(k, f, c))
    }

    /// Reports a use of what has an incompatible `dyn` in its type.
    fn implied_dyn(&mut self, k: u32, f: u32, n: NodeId) {
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        let ast = &crates[k as usize].files[f as usize].ast;
        let path = match ast.kind(n) {
            Kind::Call => ast.children(n).first().and_then(|&c| ast.child(c, Kind::Path)),
            Kind::PathType => ast.child(n, Kind::Path),
            _ => None,
        };
        let Some(&Res::Def(d)) = path.and_then(|p| self.r.res_of(k as usize, f as usize, p)) else { return };
        let def = &self.r.defs[d.0 as usize];
        let wanted = match ast.kind(n) {
            Kind::Call => def.kind == DefKind::Fn,
            _ => def.kind == DefKind::TypeAlias,
        };
        if !wanted {
            return;
        }
        let (dk, df, item) = (def.krate, def.file, def.node);
        let other = &crates[dk as usize].files[df as usize].ast;
        let types: Vec<NodeId> = match ast.kind(n) {
            Kind::Call => other.children(item).iter().copied().filter(|&c| matches!(other.kind(c), Kind::Params | Kind::RetType)).collect(),
            _ => other.children(item).to_vec(),
        };
        if types.into_iter().any(|t| self.dyn_in(dk, df, t)) {
            let found = self.session.diagnostic_at(ast, n, k, ErrorKind::NotDynCompatible);
            self.once(found);
        }
    }

    /// A struct literal in a constant, of a struct with an incompatible
    /// `dyn` field.
    fn constant_literals(&mut self, k: u32, f: u32, n: NodeId) {
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        let ast = &crates[k as usize].files[f as usize].ast;
        if ast.kind(n) == Kind::StructExpr
            && let Some(&Res::Def(d)) = ast.child(n, Kind::Path).and_then(|p| self.r.res_of(k as usize, f as usize, p))
            && self.r.defs[d.0 as usize].kind == DefKind::Struct
        {
            let def = &self.r.defs[d.0 as usize];
            let (dk, df, item) = (def.krate, def.file, def.node);
            if self.dyn_in(dk, df, item) {
                let found = self.session.diagnostic_at(ast, n, k, ErrorKind::NotDynCompatible);
                self.once(found);
            }
        }
        for &c in ast.children(n) {
            self.constant_literals(k, f, c);
        }
    }

    /// Adds an error unless its line has it already, as rustc does.
    fn once(&mut self, found: Diagnostic) {
        if !self.out.iter().any(|o| o.kind == found.kind && o.file == found.file && o.line == found.line) {
            self.out.push(found);
        }
    }

    /// In `impl dyn Trait` for an incompatible trait, `self` and `Self::x`
    /// name it again.
    fn dyn_self(&mut self, k: u32, f: u32, n: NodeId) {
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        let ast = &crates[k as usize].files[f as usize].ast;
        let receiver = ast.kind(n) == Kind::SelfParam;
        let projected = ast.kind(n) == Kind::Path && {
            let t = ast.tokens_of(n);
            t.first().is_some_and(|w| w.0 == "Self") && t.len() > 1
        };
        if receiver || projected {
            let found = self.session.diagnostic_at(ast, n, k, ErrorKind::NotDynCompatible);
            // (rustc says it twice of `Self::x`: of `Self` and of `x`.)
            self.out.push(found.clone());
            if projected {
                self.out.push(found);
            }
            return;
        }
        for &c in ast.children(n) {
            self.dyn_self(k, f, c);
        }
    }

    /// Whether a method of trait `d` may be called on a `dyn` with a
    /// receiver of type `t`: `Self`, a reference or pointer to it, or a
    /// type with `DispatchFromDyn` around such.
    fn dispatchable(&self, d: DefId, t: NodeId) -> bool {
        let (ast, _) = self.ast(d);
        match ast.kind(t) {
            Kind::RefType | Kind::PtrType => ast.children(t).last().is_some_and(|&x| ast.text(x) == "Self"),
            Kind::PathType => {
                let Some(path) = ast.child(t, Kind::Path) else { return true };
                let def = &self.r.defs[d.0 as usize];
                let Some(&Res::Def(adt)) = self.r.res_of(def.krate as usize, def.file as usize, path) else { return true };
                if !matches!(self.r.defs[adt.0 as usize].kind, DefKind::Struct | DefKind::Enum) {
                    return true;
                }
                let Some(dispatch) = self.tcx.lang.get("dispatch_from_dyn") else { return true };
                let wraps = self.tcx.impls.iter().any(|i| {
                    i.trait_ref.as_ref().is_some_and(|r| r.def == *dispatch) && matches!(self.tcx.kind(i.self_ty), TyKind::Adt(a, _) if a == adt)
                });
                let inner = ast
                    .children(path)
                    .iter()
                    .rev()
                    .find_map(|&x| ast.child(x, Kind::GenericArgs))
                    .and_then(|g| ast.children(g).iter().copied().find(|&a| crate::ty::lower::is_type(ast.kind(a))));
                wraps && inner.is_none_or(|x| self.dispatchable(d, x))
            }
            _ => true,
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
        let kind = self.r.defs[d.0 as usize].kind;
        if !matches!(kind, DefKind::Trait | DefKind::TraitAlias) || depth > 8 {
            return true;
        }
        let (ast, item) = self.ast(d);
        if self.tcx.lang.get("sized") == Some(&d) || crate::session::has_attribute(ast, item, "rustc_dyn_incompatible_trait") {
            return false;
        }
        if kind == DefKind::TraitAlias {
            let def = &self.r.defs[d.0 as usize];
            let (k, f) = (def.krate as usize, def.file as usize);
            let bounds = ast.child(item, Kind::Bounds).map_or(&[][..], |b| ast.children(b));
            return !self.bounds_name_self(d, item, false)
                && bounds.iter().all(|&b| match ast.child(b, Kind::Path).and_then(|p| self.r.res_of(k, f, p)) {
                    Some(&Res::Def(t)) => self.dyn_compatible(t, depth + 1),
                    _ => true,
                });
        }
        let sized_self = |n: NodeId| {
            ast.child(n, Kind::WhereClause).is_some_and(|w| {
                ast.children(w).iter().any(|&p| {
                    let t: Vec<&str> = ast.tokens_of(p).iter().map(|t| t.0).collect();
                    t.first() == Some(&"Self") && t.get(1) == Some(&":") && t.get(2) != Some(&":") && t.contains(&"Sized")
                })
            })
        };
        let bound_sized = ast.child(item, Kind::Bounds).is_some_and(|b| ast.children(b).iter().any(|&x| ast.text(x) == "Sized"));
        let unusable = ast.child(item, Kind::Bounds).is_some_and(|b| {
            ast.children(b).iter().any(|&x| {
                let first: Vec<&str> = ast.tokens_of(x).iter().take(2).map(|t| t.0).collect();
                first.first() == Some(&"const")
                    || ast.child(x, Kind::ForLifetimes).is_some_and(|f| ast.children(f).iter().any(|&q| ast.kind(q) != Kind::LifetimeParam))
            })
        });
        if unusable || bound_sized || sized_self(item) || self.bounds_name_self(d, item, false) {
            return false;
        }
        for &m in ast.children(item) {
            if sized_self(m) {
                continue;
            }
            match ast.kind(m) {
                Kind::Const if !keyword(ast, m, "type") => return false,
                Kind::Const if ast.children(m).iter().any(|&c| crate::ty::lower::is_type(ast.kind(c)) && ast.tokens_of(c).iter().any(|t| t.0 == "Self")) => return false,
                Kind::TypeAlias if ast.child(m, Kind::Generics).is_some() => return false,
                Kind::TypeAlias if self.bounds_name_self(d, m, false) => return false,
                Kind::Fn => {
                    let params = ast.child(m, Kind::Params);
                    let method = params.is_some_and(|p| ast.child(p, Kind::SelfParam).is_some() || ast.children(p).first().is_some_and(|&x| ast.tokens_of(x).first().is_some_and(|t| t.0 == "self")));
                    if !method || keyword(ast, m, "async") {
                        return false;
                    }
                    if ast.child(m, Kind::Generics).is_some_and(|g| ast.children(g).iter().any(|&p| ast.kind(p) != Kind::LifetimeParam)) {
                        return false;
                    }
                    if self.bounds_name_self(d, m, true) || self.asks_of_self(d, m) {
                        return false;
                    }
                    let receiver = params.and_then(|p| ast.children(p).first().copied());
                    let written = receiver.and_then(|x| ast.children(x).iter().copied().find(|&c| crate::ty::lower::is_type(ast.kind(c))));
                    if written.is_some_and(|t| !self.dispatchable(d, t)) {
                        return false;
                    }
                    // `&mut self` of a trait that relaxes the default trait: `DispatchFromDyn` for `&mut` does not.
                    if receiver.is_some_and(|x| ast.tokens_of(x).iter().take(3).map(|t| t.0).eq(["&", "mut", "self"]) || written.is_some_and(|t| ast.tokens_of(t).iter().take(3).map(|t| t.0).eq(["&", "mut", "Self"])))
                        && let Some(name) = super::gates::default_trait_name(self.tcx, self.r)
                        && super::gates::trait_relaxes_default(self.crates, self.r, d, &name)
                        && super::gates::mut_impl_strict(self.tcx, self.r, self.crates, "dispatch_from_dyn")
                    {
                        return false;
                    }
                    // `Self` or `impl Trait` outside the receiver.
                    let typed = |x: &NodeId| matches!(ast.kind(*x), Kind::Param | Kind::SelfParam);
                    let others = params.into_iter().flat_map(|p| ast.children(p).iter().copied().filter(typed).skip(1));
                    let own = ast.child(item, Kind::Name).map_or("", |x| ast.token(x).0);
                    for n in others.chain(ast.child(m, Kind::RetType)) {
                        let t: Vec<&str> = ast.tokens_of(n).iter().map(|t| t.0).collect();
                        if t.contains(&"impl") || t.iter().enumerate().any(|(i, &w)| w == "Self" && !t.get(i + 1).is_some_and(|n| n.starts_with(':') || *n == "as" && t.get(i + 2) == Some(&own))) {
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
        let before = self.out.len();
        self.objects(k, f, n);
        // Whether a type alias's `dyn` is compatible is not checked until
        // it is used.
        if self.crates[k as usize].files[f as usize].ast.kind(n) == Kind::TypeAlias {
            let new = self.out.split_off(before);
            self.out.extend(new.into_iter().filter(|d| d.kind != ErrorKind::NotDynCompatible));
        }
    }

    fn objects(&mut self, k: u32, f: u32, n: NodeId) {
        let crates: &'a [ParsedCrate<'s>] = self.crates;
        let ast = &crates[k as usize].files[f as usize].ast;
        if matches!(ast.kind(n), Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute) {
            return;
        }
        self.implied_dyn(k, f, n);
        if matches!(ast.kind(n), Kind::Const | Kind::Static) {
            self.constant_literals(k, f, n);
        }
        if ast.kind(n) == Kind::Impl
            && ast.child(n, Kind::ImplTrait).is_none()
            && let Some(t) = ast.child(n, Kind::DynTraitType)
            && self.dyn_in(k, f, t)
        {
            for &c in ast.children(n).iter().filter(|&&c| ast.kind(c) == Kind::Fn) {
                self.dyn_self(k, f, c);
            }
        }
        // Before 2021, a trait's name as a type is a `dyn`.
        if ast.kind(n) == Kind::PathType
            && crates[k as usize].edition < Edition::E2021
            && let Some(p) = ast.child(n, Kind::Path)
            && ast.child(p, Kind::QSelf).is_none()
            && let Some(&Res::Def(d)) = self.r.res_of(k as usize, f as usize, p)
            && self.r.defs[d.0 as usize].kind == DefKind::Trait
            && !self.dyn_compatible(d, 0)
        {
            let found = self.session.diagnostic_at(ast, n, k, ErrorKind::NotDynCompatible);
            self.once(found);
        }
        if ast.kind(n) == Kind::DynTraitType
            && (crates[k as usize].edition < Edition::E2021 || ast.child(n, Kind::Keyword).is_some())
            && let Some(bounds) = ast.child(n, Kind::Bounds)
            // (Two traits is an error of its own.)
            && ast.children(bounds).iter().filter(|&&b| {
                matches!(ast.child(b, Kind::Path).and_then(|p| self.r.res_of(k as usize, f as usize, p)),
                    Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Trait && !self.tcx.traits.get(&d).is_some_and(|t| t.is_auto))
            }).count() < 2
        {
            for &b in ast.children(bounds) {
                if let Some(p) = ast.child(b, Kind::Path)
                    && let Some(&Res::Def(d)) = self.r.res_of(k as usize, f as usize, p)
                    && !self.dyn_compatible(d, 0)
                {
                    // `dyn Tr<A = X>` of a generic associated type written
                    // without its arguments: that is said, and this no more.
                    let tdef = &self.r.defs[d.0 as usize];
                    let (tast, titem) = (&crates[tdef.krate as usize].files[tdef.file as usize].ast, tdef.node);
                    let gat_bare = ast.children(p).last().and_then(|&s| ast.child(s, Kind::GenericArgs)).is_some_and(|g| {
                        ast.children(g).iter().any(|&c| {
                            ast.kind(c) == Kind::AssocConstraint
                                && ast.child(c, Kind::GenericArgs).is_none()
                                && ast.child(c, Kind::Name).is_some_and(|x| {
                                    let cname = ast.token(x).ident_name();
                                    tast.children(titem).iter().any(|&m| {
                                        tast.kind(m) == Kind::TypeAlias
                                            && tast.child(m, Kind::Name).is_some_and(|y| tast.token(y).ident_name() == cname)
                                            && tast.child(m, Kind::Generics).is_some_and(|g| !tast.children(g).is_empty())
                                    })
                                })
                        })
                    });
                    // (Of a signature, the count said instead is all that is; in a body both are: see `quiet_ambiguity`.)
                    let _ = gat_bare;
                    let found = self.session.diagnostic_at(ast, n, k, ErrorKind::NotDynCompatible);
                    self.once(found);
                    break;
                }
            }
        }
        // `dyn 'static +`, `dyn Alias` of an alias that names no trait.
        if ast.kind(n) == Kind::DynTraitType
            && let Some(bounds) = ast.child(n, Kind::Bounds)
        {
            let named: usize = ast
                .children(bounds)
                .iter()
                .filter_map(|&b| ast.child(b, Kind::Path))
                .map(|p| match self.r.res_of(k as usize, f as usize, p) {
                    Some(&Res::Def(d)) => self.trait_count(d, 0),
                    // (Not found: said already.)
                    _ => 1,
                })
                .sum();
            if named == 0 {
                self.out.push(self.session.diagnostic_at(ast, n, k, ErrorKind::DynWithoutTrait));
            }
        }
        if ast.kind(n) == Kind::DynTraitType
            && let Some(bounds) = ast.child(n, Kind::Bounds)
        {
            let mut plain = 0;
            for &b in ast.children(bounds) {
                let Some(p) = ast.child(b, Kind::Path) else { continue };
                let Some(&Res::Def(d)) = self.r.res_of(k as usize, f as usize, p) else { continue };
                // (A trait alias is the traits it names.)
                if self.r.defs[d.0 as usize].kind == DefKind::TraitAlias {
                    let n_plain = self.plain_traits(d, 0);
                    plain += n_plain;
                    // An alias of the one trait, whose associated types it leaves out.
                    let (aa, anode) = self.ast(d);
                    let (ak, af) = (self.r.defs[d.0 as usize].krate as usize, self.r.defs[d.0 as usize].file as usize);
                    if n_plain == 1
                        && ast.children(bounds).iter().filter(|&&x| ast.child(x, Kind::Path).is_some()).count() == 1
                        && let Some(abounds) = aa.child(anode, Kind::Bounds)
                        && let [ab] = aa.children(abounds)
                        && let Some(ap) = aa.child(*ab, Kind::Path)
                        && let Some(&Res::Def(td)) = self.r.res_of(ak, af, ap)
                        && self.r.defs[td.0 as usize].kind == DefKind::Trait
                        && !self.tcx.traits.get(&td).is_some_and(|t| t.is_auto)
                    {
                        let (other, item) = self.ast(td);
                        let given: Vec<&str> = aa.tokens_of(ap).iter().map(|t| t.0).collect();
                        let sugar = aa.children(ap).iter().any(|&s| aa.child(s, Kind::FnSugar).is_some());
                        let top: Vec<&str> = other
                            .children(item)
                            .iter()
                            .filter(|&&m| other.kind(m) == Kind::TypeAlias || other.kind(m) == Kind::Const && keyword(other, m, "type"))
                            .filter_map(|&m| other.child(m, Kind::Name).map(|x| other.token(x).0))
                            .collect();
                        if !sugar && self.unspecified(td, &given, &top, 0) && self.dyn_compatible(td, 0) {
                            self.out.push(self.session.diagnostic_at(ast, b, k, ErrorKind::AssocNotGiven));
                        }
                    }
                    continue;
                }
                if self.r.defs[d.0 as usize].kind != DefKind::Trait || self.tcx.traits.get(&d).is_some_and(|t| t.is_auto) {
                    continue;
                }
                plain += 1;
                let (other, item) = self.ast(d);
                let given: Vec<&str> = ast.tokens_of(p).iter().map(|t| t.0).collect();
                let sugar = ast.children(p).iter().any(|&s| ast.child(s, Kind::FnSugar).is_some());
                let top: Vec<&str> = other
                    .children(item)
                    .iter()
                    .filter(|&&m| other.kind(m) == Kind::TypeAlias || other.kind(m) == Kind::Const && keyword(other, m, "type"))
                    .filter_map(|&m| other.child(m, Kind::Name).map(|x| other.token(x).0))
                    .collect();
                let missing = plain == 1 && !sugar && bounds_count(self, ast, bounds, k, f) == 1 && self.unspecified(d, &given, &top, 0);
                // (rustc says no more of a trait that `dyn` may not name.)
                if missing && self.dyn_compatible(d, 0) {
                    self.out.push(self.session.diagnostic_at(ast, b, k, ErrorKind::AssocNotGiven));
                }
            }
            if plain > 1 {
                self.out.push(self.session.diagnostic_at(ast, n, k, ErrorKind::ManyTraits));
            }
        }
        let kids = ast.children(n);
        for (i, &c) in kids.iter().enumerate() {
            let reused = ast.kind(n) == Kind::Delegation && ast.kind(c) == Kind::PathType;
            if reused || ast.kind(n) == Kind::ImplTrait || ast.kind(n) == Kind::QSelf && i == 1 {
                for &inner in ast.child(c, Kind::Path).map_or(&[][..], |p| ast.children(p)) {
                    self.trait_objects(k, f, inner);
                }
                continue;
            }
            self.trait_objects(k, f, c);
        }
    }
}

impl Session {
    /// Says which traits are not dyn compatible, to type checking (once): `dyn` of one is an error type.
    pub(super) fn taint_dyn<'s>(&self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, index: &Index<'s>) -> bool {
        tcx.begin_dyn_taint(|| {
            let mut cx = Cx { session: self, tcx, r, crates, index, out: Vec::new(), compatible: FastMap::default() };
            let traits: Vec<DefId> = (0..r.defs.len() as u32).map(DefId).filter(|&d| r.defs[d.0 as usize].kind == DefKind::Trait).collect();
            traits.into_iter().filter(|&d| !cx.dyn_compatible(d, 0)).collect()
        })
    }

    /// The broken rules of impls and trait objects in the crates `only`.
    pub fn coherence_diagnostics<'s>(&self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, only: &[u32]) -> Vec<Diagnostic> {
        let index = Index::new(tcx, r);
        let mut cx = Cx { session: self, tcx, r, crates, index: &index, out: Vec::new(), compatible: FastMap::default() };
        for &k in only {
            let has_feature = |names: &[&str]| {
                crates[k as usize].files.first().is_some_and(|f| {
                    f.ast.children(f.ast.root).iter().any(|&a| f.ast.kind(a) == Kind::InnerAttribute && f.ast.tokens_of(a).iter().any(|t| names.contains(&t.0)))
                })
            };
            let loose = has_feature(&["marker_trait_attr"]);
            let negative_coherence = has_feature(&["with_negative_coherence"]);
            let specializing = has_feature(&["specialization", "min_specialization"]);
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
            let const_impl = |i: usize| {
                let def = &r.defs[tcx.impls[i].def.0 as usize];
                let a = &crates[def.krate as usize].files[def.file as usize].ast;
                a.kind(def.node) == Kind::Impl && keyword(a, def.node, "const")
            };
            // Each impl against those of its trait before it.
            if !loose {
                let mut solver = Solver::new(tcx, r, crates, &index);
                for &j in &mine {
                    let imp = &tcx.impls[j];
                    let Some(tr) = &imp.trait_ref else { continue };
                    // (An orphan overlaps what it should not be near.)
                    let (ast, item) = cx.ast(imp.def);
                    let here = cx.session.diagnostic_at(ast, item, k, ErrorKind::Orphan);
                    let orphaned = cx.out.iter().any(|d| matches!(d.kind, ErrorKind::Orphan | ErrorKind::UncoveredParameter) && d.krate == k && d.file == here.file && here.line.abs_diff(d.line) <= 1);
                    // (A `#[marker]` trait's impls may overlap.)
                    let (of, written) = cx.ast(tr.def);
                    let marker = of.children(written).iter().any(|&c| of.kind(c) == Kind::Attribute && of.text(c).starts_with("#[marker"));
                    if orphaned || marker || cx.failed_use(tr.def, k) || tcx.has_error(imp.self_ty) || tcx.tys(tr.args).iter().any(|&a| tcx.has_error(a)) {
                        continue;
                    }
                    let negative: Vec<usize> = index.negative_impls.get(&tr.def).cloned().unwrap_or_default();
                    let none = Default::default();
                    let ti = index.trait_impls.get(&tr.def).unwrap_or(&none);
                    let mut others: Vec<usize> = match super::check::head(tcx, imp.self_ty) {
                        Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
                        None => ti.by_head.values().flatten().chain(&ti.blanket).copied().collect(),
                    };
                    // (A `default impl` is no impl of the trait, but what overlaps it is as much in the way.)
                    if !imp.negative {
                        others.extend((0..tcx.impls.len()).filter(|&i| tcx.impls[i].partial && !tcx.impls[i].negative && tcx.impls[i].trait_ref.as_ref().is_some_and(|x| x.def == tr.def) && !tcx.has_error(tcx.impls[i].self_ty)));
                    }
                    // (Of other crates, only those this one depends on.)
                    let earlier = |i: usize| {
                        let c = r.defs[tcx.impls[i].def.0 as usize].krate;
                        i != j
                            && if c == k { i < j } else { crates[k as usize].deps.as_ref().is_none_or(|deps| deps.contains(&crates[c as usize].name)) }
                    };
                    let others = if imp.negative { negative } else { others };
                    if others.into_iter().any(|i| {
                        earlier(i)
                            && tcx.impls[i].negative == imp.negative
                            && solver.overlaps(i, j, k, negative_coherence)
                            // (Two fn pointer types that differ only in their regions, `for<'a> fn(&'a ())` and `fn(&'static ())`, overlap
                            // only under the leak check: a warning, not an error.)
                            && !(matches!(tcx.kind(tcx.impls[i].self_ty), TyKind::FnPtr(_))
                                && matches!(tcx.kind(imp.self_ty), TyKind::FnPtr(_))
                                && cx.header_without_regions(tcx.impls[i].def) == cx.header_without_regions(imp.def)
                                && cx.header_text(tcx.impls[i].def) != cx.header_text(imp.def))
                            // (With specialization, one that is more specific than the other is fine.)
                            // (But a `const impl` is not specialized by one that is not.)
                            && !(specializing
                                && (!(const_impl(i) && !const_impl(j)) && Solver::for_owner(tcx, r, crates, &index, tcx.impls[j].def).specializes(j, i)
                                    || !(const_impl(j) && !const_impl(i)) && Solver::for_owner(tcx, r, crates, &index, tcx.impls[i].def).specializes(i, j)))
                    }) {
                        let at = ast.child(item, Kind::ImplTrait);
                        cx.report(imp.def, at, ErrorKind::Overlap);
                        if let Some(d) = cx.out.last_mut() {
                            d.subject = imp.trait_ref.as_ref().map(|t| t.def.0);
                        }
                    }
                }
            }
            // Two inherent impls with a method of one name, for types that
            // may be one. (Impls of the very same type are found elsewhere.)
            let mut solver = Solver::new(tcx, r, crates, &index);
            let mut before: FastMap<&str, Vec<(usize, NodeId)>> = FastMap::default();
            for &j in &mine {
                let imp = &tcx.impls[j];
                // (One with an error in its type, `impl A` for `A<const N>`, is taken for any of the type.)
                if imp.trait_ref.is_some() || tcx.has_error(imp.self_ty) && !matches!(tcx.kind(imp.self_ty), TyKind::Adt(..)) {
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
