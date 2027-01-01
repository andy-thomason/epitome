//! Things written where, or as, they may not be: labels, elided lifetimes,
//! `impl Trait`, visibilities, generic arguments, trait names as types,
//! casts, and fields of struct expressions.

use super::TypeckResults;
use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::{FastMap, FastSet};
use crate::lexer::Edition;
use crate::resolve::Vis;
use crate::resolve::{DefId, DefKind, ImportKind, Ns, Res, Resolver};
use crate::session::{ParsedCrate, Session, has_attribute};
use crate::ty::{AdtKind, Ty, TyCtxt, TyKind};

struct Walk<'a, 's> {
    session: &'a Session,
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    res: &'a TypeckResults,
    ast: &'a Ast<'s>,
    k: u32,
    f: u32,
    edition: Edition,
    features: &'a FastSet<&'s str>,
    /// The nodes around the one being read.
    above: Vec<NodeId>,
    /// The labels in scope.
    labels: Vec<(&'s str, bool)>,
    /// The items whose constant parameter a binding has shadowed (said once).
    shadowed: FastSet<NodeId>,
    out: Vec<Diagnostic>,
}

fn keyword(ast: &Ast, n: NodeId, word: &str) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == word)
}

impl<'s> Walk<'_, 's> {
    fn report(&mut self, n: NodeId, kind: ErrorKind) {
        self.out.push(self.session.diagnostic_at(self.ast, n, self.k, kind));
    }

    fn parent(&self, up: usize) -> Option<Kind> {
        self.above.len().checked_sub(up).map(|i| self.ast.kind(self.above[i]))
    }

    fn def_ast(&self, d: DefId) -> (&Ast<'s>, NodeId) {
        let def = &self.r.defs[d.0 as usize];
        (&self.crates[def.krate as usize].files[def.file as usize].ast, def.node)
    }

    fn ty(&self, n: NodeId) -> Option<Ty> {
        let (k, f) = (self.k as usize, self.f as usize);
        self.res.tables[k][f].adjusted.get(&n).copied().or(self.res.types[k][f][n.0 as usize])
    }

    /// `impl Trait` is for signatures.
    fn impl_trait(&mut self, n: NodeId) {
        let allowed = self.above.iter().rev().find_map(|&a| match self.ast.kind(a) {
            // (Of an `Fn(..) -> impl Trait`, only with its feature.)
            Kind::RetType if self.parent_of(a) == Some(Kind::FnSugar) => Some(self.features.contains("impl_trait_in_fn_trait_return")),
            Kind::Params | Kind::RetType => Some(self.parent_of(a) != Some(Kind::FnPtrType)),
            // Not in the generics of an item (bounds, defaults), nor in a qualified path.
            Kind::Generics if self.parent_of(a) != Some(Kind::Fn) => Some(false),
            Kind::QSelf => Some(false),
            Kind::LetStmt | Kind::Static | Kind::Cast => Some(self.features.contains("impl_trait_in_bindings")),
            Kind::NamedFields | Kind::TupleFields | Kind::FnPtrType | Kind::WhereClause | Kind::ClosureParams | Kind::PathExpr => Some(false),
            Kind::TypeAlias => Some(true),
            // (`const C: impl Trait`: no.)
            Kind::Const => Some(false),
            _ => None,
        });
        if allowed == Some(false) {
            self.report(n, ErrorKind::ImplTraitPosition);
        }
    }

    /// The lifetimes written (or left out) under `n`, as elision counts
    /// them: those left out, those named, and each reference left out.
    fn lifetimes(&self, n: NodeId, elided: &mut Vec<NodeId>, named: &mut FastSet<&'s str>) {
        let ast = self.ast;
        match ast.kind(n) {
            // (These elide among themselves.)
            Kind::FnPtrType | Kind::FnSugar | Kind::Attribute => return,
            Kind::Segment if ast.child(n, Kind::FnSugar).is_some() => return,
            k if crate::lower::is_expr(k) => return,
            Kind::RefType if !ast.children(n).iter().any(|&x| ast.kind(x) == Kind::Lifetime) => elided.push(n),
            Kind::Lifetime => {
                let t = ast.token(n).0;
                if t == "'_" {
                    elided.push(n);
                } else {
                    named.insert(t);
                }
            }
            Kind::Path => {
                if let Some(&Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, n)
                    && matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
                {
                    let (other, item) = self.def_ast(d);
                    let wants = other.child(item, Kind::Generics).map_or(0, |g| other.children(g).iter().filter(|&&p| other.kind(p) == Kind::LifetimeParam).count());
                    if wants > 0 && !ast.tokens_of(n).iter().any(|t| t.0.starts_with('\'')) {
                        elided.extend(std::iter::repeat_n(n, wants));
                    }
                }
            }
            _ => {}
        }
        for &c in ast.children(n) {
            self.lifetimes(c, elided, named);
        }
    }

    /// A return type's lifetimes left out come from one place in the
    /// parameters, or from `&self`: of a function, a `fn` pointer type or
    /// `Fn(..)`.
    fn elision(&mut self, f: NodeId) {
        let ast = self.ast;
        let Some(ret) = ast.child(f, Kind::RetType) else { return };
        let params: Vec<NodeId> = if ast.kind(f) == Kind::FnSugar {
            ast.children(f).iter().copied().filter(|&c| c != ret).collect()
        } else {
            let Some(p) = ast.child(f, Kind::Params) else { return };
            ast.children(p).to_vec()
        };
        let mut out = Vec::new();
        self.lifetimes(ret, &mut out, &mut FastSet::default());
        let Some(&first) = out.first() else { return };
        // (A lifetime named by two parameters is two places.)
        let mut places = 0;
        for p in params {
            let receiver = ast.kind(f) == Kind::Fn && (ast.kind(p) == Kind::SelfParam || ast.tokens_of(p).iter().take(3).any(|t| t.0 == "self"));
            // One reference to `Self` in the receiver's type is where they
            // come from.
            let mut under = vec![p];
            let (mut to_self, mut opaque, mut bound) = (0, Vec::new(), Vec::new());
            while let Some(c) = under.pop() {
                if ast.kind(c) == Kind::RefType && ast.tokens_of(c).iter().any(|t| t.0 == "Self") {
                    to_self += 1;
                }
                if ast.kind(c) == Kind::ImplTraitType {
                    opaque.push(c);
                }
                if ast.kind(c) == Kind::ForLifetimes {
                    bound.extend(ast.tokens_of(c).iter().map(|t| t.0).filter(|t| t.starts_with('\'')));
                }
                under.extend_from_slice(ast.children(c));
            }
            if receiver && (to_self == 1 || ast.kind(p) == Kind::SelfParam && to_self == 0 && ast.tokens_of(p).iter().any(|t| t.0 == "&")) {
                return;
            }
            // (A receiver that is not a reference to `Self` gives no lifetime to elide to.)
            // (Several of them are several places.)
            if receiver {
                places += if to_self >= 2 { 2 } else { 0 };
                continue;
            }
            let (mut elided, mut named) = (Vec::new(), FastSet::default());
            self.lifetimes(p, &mut elided, &mut named);
            // (Those left out in an `impl Trait` are its own.)
            for o in opaque {
                let mut within = vec![o];
                while let Some(c) = within.pop() {
                    elided.retain(|&e| e != c);
                    within.extend_from_slice(ast.children(c));
                }
            }
            // (Nor do those a `for<..>` binds.)
            places += elided.len() + named.iter().filter(|n| !bound.contains(*n)).count();
        }
        if places != 1 {
            self.report(first, ErrorKind::MissingLifetime);
        }
    }

    fn parent_of(&self, n: NodeId) -> Option<Kind> {
        let i = self.above.iter().position(|&a| a == n)?;
        i.checked_sub(1).map(|i| self.ast.kind(self.above[i]))
    }

    fn arguments(&mut self, path: NodeId) {
        let ast = self.ast;
        // `<X as Fn()>::call`, `impl Fn(u32) -> u32 for S`: the sugar binds `Output`, which is not allowed there.
        if ast.children(path).iter().any(|&s| ast.child(s, Kind::FnSugar).is_some()) {
            let n = self.above.len();
            let as_trait = n >= 2 && self.parent(2) == Some(Kind::QSelf) && ast.children(self.above[n - 2]).get(1) == Some(&self.above[n - 1]);
            if as_trait || self.parent(2) == Some(Kind::ImplTrait) {
                self.report(path, ErrorKind::ConstraintHere);
            }
        }
        let res = self.r.res_of(self.k as usize, self.f as usize, path);
        let bound = matches!(self.parent(1), Some(Kind::TraitBound));
        let segments: Vec<NodeId> = ast.children(path).iter().copied().filter(|&c| ast.kind(c) == Kind::Segment).collect();
        for &s in ast.children(path) {
            let Some(g) = ast.child(s, Kind::GenericArgs) else { continue };
            let last = segments.last() == Some(&s);
            let mut other = false;
            // (A wrong number is said first.)
            let counted = match res {
                Some(&Res::Def(d)) => {
                    let (a, item) = self.def_ast(d);
                    let theirs = a.child(item, Kind::Generics).map_or(0, |g| a.children(g).iter().filter(|&&p| a.kind(p) == Kind::LifetimeParam).count());
                    theirs == ast.children(g).iter().filter(|&&x| ast.kind(x) == Kind::Lifetime).count()
                }
                _ => true,
            };
            for &a in ast.children(g) {
                match ast.kind(a) {
                    Kind::Lifetime if other && counted => self.report(a, ErrorKind::ArgumentOrder),
                    Kind::Lifetime => {}
                    Kind::AssocConstraint => {
                        // `B<U<1i32> = ()>` of `type U<T>`: a constant where a type is wanted.
                        if let Some(&Res::Def(td)) = res
                            && self.r.defs[td.0 as usize].kind == DefKind::Trait
                            && let Some(inner) = ast.child(a, Kind::GenericArgs)
                            && let Some(cname) = ast.child(a, Kind::Name).map(|x| ast.token(x).ident_name())
                        {
                            let (tast, titem) = self.def_ast(td);
                            let gparams: Vec<Kind> = tast
                                .children(titem)
                                .iter()
                                .find(|&&m| tast.kind(m) == Kind::TypeAlias && tast.child(m, Kind::Name).is_some_and(|x| tast.token(x).ident_name() == cname))
                                .and_then(|&m| tast.child(m, Kind::Generics))
                                .map(|g| tast.children(g).iter().map(|&p| tast.kind(p)).filter(|&k| k != Kind::LifetimeParam).collect())
                                .unwrap_or_default();
                            let bad = ast
                                .children(inner)
                                .iter()
                                .copied()
                                .filter(|&x| !matches!(ast.kind(x), Kind::Lifetime | Kind::AssocConstraint))
                                .zip(&gparams)
                                .find(|&(x, &p)| p == Kind::TypeParam && matches!(ast.kind(x), Kind::Literal | Kind::Block | Kind::Unary));
                            if let Some((x, _)) = bad {
                                self.report(x, ErrorKind::ArgumentOrder);
                            }
                        }
                        // `C<X = u32> = ()`: the constraint's own arguments take none (said twice).
                        if let Some(inner) = ast.child(a, Kind::GenericArgs)
                            && let Some(&c) = ast.children(inner).iter().find(|&&c| ast.kind(c) == Kind::AssocConstraint)
                        {
                            self.report(c, ErrorKind::ConstraintHere);
                            self.report(a, ErrorKind::ConstraintHere);
                        }
                        // `Tr<Assoc<A> = T>`: the written arguments of the associated type are counted against its parameters.
                        if let Some(&Res::Def(td)) = res
                            && self.r.defs[td.0 as usize].kind == DefKind::Trait
                            && let Some(inner) = ast.child(a, Kind::GenericArgs)
                            && let Some(cname) = ast.child(a, Kind::Name).map(|x| ast.token(x).ident_name())
                        {
                            let (tast, titem) = self.def_ast(td);
                            let params: Option<Vec<Kind>> = tast
                                .children(titem)
                                .iter()
                                .find(|&&m| tast.kind(m) == Kind::TypeAlias && tast.child(m, Kind::Name).is_some_and(|x| tast.token(x).ident_name() == cname))
                                .map(|&m| tast.child(m, Kind::Generics).map(|g| tast.children(g).iter().map(|&p| tast.kind(p)).collect()).unwrap_or_default());
                            if let Some(params) = params {
                                let want_l = params.iter().filter(|&&k| k == Kind::LifetimeParam).count();
                                let want_t = params.len() - want_l;
                                let got_l = ast.children(inner).iter().filter(|&&x| ast.kind(x) == Kind::Lifetime).count();
                                let got_t = ast.children(inner).iter().filter(|&&x| !matches!(ast.kind(x), Kind::Lifetime | Kind::AssocConstraint)).count();
                                if got_l != want_l && (got_l != 0 || want_l != 0) || got_t > want_t {
                                    self.report(a, ErrorKind::GenericCount);
                                }
                            }
                        }
                        let trait_ = matches!(res, Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Trait | DefKind::TraitAlias));
                        // `Tr<Assoc = T>` of a generic associated type: its own arguments are missing.
                        if let Some(&Res::Def(td)) = res
                            && self.r.defs[td.0 as usize].kind == DefKind::Trait
                            && let Some(cname) = ast.child(a, Kind::Name).map(|x| ast.token(x).ident_name())
                        {
                            let (tast, titem) = self.def_ast(td);
                            let wants = tast.children(titem).iter().any(|&m| {
                                tast.kind(m) == Kind::TypeAlias
                                    && tast.child(m, Kind::Name).is_some_and(|x| tast.token(x).ident_name() == cname)
                                    && tast.child(m, Kind::Generics).is_some_and(|g| !tast.children(g).is_empty())
                            });
                            if wants && ast.child(a, Kind::GenericArgs).is_none() {
                                self.report(a, ErrorKind::GenericCount);
                            }
                        }
                        // (Not on a type, a parameter, `Self`, an earlier segment, or the trait of `<T as Trait<..>>`.)
                        let typed = matches!(res, Some(Res::Def(_) | Res::PrimTy(_) | Res::Generic(_) | Res::SelfTy(..) | Res::Partial(..)));
                        if !bound && !trait_ && typed || self.parent(1) == Some(Kind::ImplTrait) || self.parent(1) == Some(Kind::PathType) && self.parent(2) == Some(Kind::ImplTrait) || !last || self.parent(2) == Some(Kind::QSelf) && trait_ {
                            self.report(a, ErrorKind::ConstraintHere);
                            // (`<T as Trait<A = X>>::A` is said three times.)
                            if self.parent(2) == Some(Kind::QSelf) && trait_ && last {
                                self.report(path, ErrorKind::ConstraintHere);
                                self.report(g, ErrorKind::ConstraintHere);
                            }
                        }
                    }
                    _ => other = true,
                }
            }
        }
        // A constant where the item wants a type.
        if let Some(&Res::Def(d)) = res
            && matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::Fn | DefKind::TypeAlias)
            && let Some(&last) = ast.children(path).last()
            && let Some(g) = ast.child(last, Kind::GenericArgs)
        {
            let (other, item) = self.def_ast(d);
            let params: Vec<Kind> = other.child(item, Kind::Generics).map(|g| other.children(g).iter().map(|&p| other.kind(p)).filter(|&k| k != Kind::LifetimeParam).collect()).unwrap_or_default();
            let required = other.child(item, Kind::Generics).map_or(0, |g| other.children(g).iter().filter(|&&p| other.kind(p) != Kind::LifetimeParam && !other.tokens_of(p).iter().any(|w| w.0 == "=")).count());
            let written = ast.children(g).iter().filter(|&&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint)).count();
            let wrong: Vec<NodeId> = ast
                .children(g)
                .iter()
                .copied()
                .filter(|&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint))
                .zip(&params)
                .filter(|&(a, &p)| {
                    // A type where a constant parameter is: `f::<[u8; 3]>()`.
                    p == Kind::ConstParam && params.len() == written
                        // A struct, a variant or the like named where a constant is.
                        && ast.kind(a) == Kind::PathType
                        && ast.child(a, Kind::Path).is_some_and(|q| match self.r.res_of(self.k as usize, self.f as usize, q) {
                            Some(&Res::Def(d)) => matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Variant),
                            Some(Res::Partial(base, _)) => matches!(**base, Res::Def(d) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union)),
                            _ => false,
                        })
                        || p == Kind::ConstParam && params.len() == written && matches!(ast.kind(a), Kind::ArrayType | Kind::TupleType | Kind::RefType | Kind::SliceType | Kind::PtrType | Kind::FnPtrType | Kind::NeverType)
                        || p == Kind::TypeParam
                        // (Too few arguments is said alone.)
                        && written >= required
                        && (matches!(ast.kind(a), Kind::Literal | Kind::Block | Kind::Unary)
                            // A constant parameter, or a function, named as a type.
                            || ast.kind(a) == Kind::PathType
                                && ast.child(a, Kind::Path).is_some_and(|q| match self.r.res_of(self.k as usize, self.f as usize, q) {
                                    Some(&Res::Generic(g)) => ast.kind(g) == Kind::ConstParam,
                                    Some(&Res::Def(d)) => matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::Const | DefKind::Static),
                                    _ => false,
                                }))
                })
                .map(|x| x.0)
                .collect();
            // (The first is said; the rest follow from it.)
            for a in wrong.into_iter().take(1) {
                self.report(a, ErrorKind::ArgumentOrder);
            }
            // A constant of a type with no size, as an argument.
            for (a, &p) in ast.children(g).iter().copied().filter(|&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint)).zip(&params) {
                if p != Kind::ConstParam {
                    continue;
                }
                let path = match ast.kind(a) {
                    Kind::PathType => ast.child(a, Kind::Path),
                    Kind::PathExpr => ast.child(a, Kind::Path),
                    _ => None,
                };
                if let Some(q) = path
                    && let Some(&Res::Def(c)) = self.r.res_of(self.k as usize, self.f as usize, q)
                    && self.r.defs[c.0 as usize].kind == DefKind::Const
                    && self.tcx.type_of(c).is_some_and(|t| self.shapeless(t, 0))
                {
                    self.report(a, ErrorKind::SizeUnknown);
                }
            }
        }
    }

    /// A path used as a type.
    fn path_type(&mut self, n: NodeId) {
        let ast = self.ast;
        let Some(path) = ast.child(n, Kind::Path) else { return };
        if matches!(self.parent(1), Some(Kind::ImplTrait | Kind::Delegation)) {
            return;
        }
        // The trait of `<X as Trait>` is not a type.
        if self.parent(1) == Some(Kind::QSelf) && self.above.last().is_some_and(|&q| ast.children(q).get(1) == Some(&n)) {
            return;
        }
        match self.r.res_of(self.k as usize, self.f as usize, path) {
            Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Trait && self.edition >= Edition::E2021 => {
                self.report(n, ErrorKind::TraitAsType);
            }
            // `x: Foo::Bar`, of a variant: a variant is no type. Nor is a module, a constant, a function.
            // (As an argument, `foo::<main>`, it is the arguments' to say.)
            Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Variant | DefKind::Mod | DefKind::Const | DefKind::Static | DefKind::Fn) && (self.parent(1) != Some(Kind::GenericArgs) || self.r.defs[d.0 as usize].kind == DefKind::Variant) => {
                self.report(n, ErrorKind::NotAType);
            }
            // `x: C` of a constant parameter `C`.
            Some(&Res::Generic(g)) if ast.kind(g) == Kind::ConstParam && !self.above.iter().any(|&a| matches!(ast.kind(a), Kind::Generics | Kind::GenericArgs)) => {
                self.report(n, ErrorKind::NotAType);
            }
            // `Trait::Assoc`: which type it is of is not said.
            Some(&Res::Def(d))
                if self.r.defs[d.0 as usize].kind == DefKind::AssocType
                    && ast.child(path, Kind::QSelf).is_none()
                    && ast.children(path).len() >= 2
                    && ast.children(path).first().is_some_and(|&seg| ast.token(seg).0 != "Self")
                    && self.r.defs[d.0 as usize].parent.is_some_and(|p| self.r.modules[p.0 as usize].def.is_some_and(|t| self.r.defs[t.0 as usize].kind == DefKind::Trait)) =>
            {
                self.report(n, ErrorKind::AmbiguousAssoc);
            }
            // `<dyn Trait>::Assoc`, `<<T as Tr>::A>::B`: no trait is said.
            _ if !self.features.contains("inherent_associated_types")
                && ast.child(path, Kind::QSelf).is_some_and(|q| {
                    ast.children(q).len() == 1
                        && ast.children(path).len() == 2
                        && match ast.kind(ast.children(q)[0]) {
                            Kind::DynTraitType | Kind::RefType | Kind::SliceType | Kind::TupleType | Kind::ArrayType => true,
                            Kind::PathType => ast.child(ast.children(q)[0], Kind::Path).is_some_and(|inner| ast.child(inner, Kind::QSelf).is_some_and(|iq| ast.children(iq).len() == 2)),
                            _ => false,
                        }
                }) =>
            {
                self.report(n, ErrorKind::AmbiguousAssoc);
            }
            // `Self::Assoc` in an impl that is of no trait.
            Some(Res::Partial(base, 1))
                if ast.child(path, Kind::QSelf).is_none()
                    && ast.children(path).len() == 2
                    && !self.features.contains("inherent_associated_types")
                    && matches!(**base, Res::SelfTy(f, node) if f == self.f && ast.kind(node) == Kind::Impl && ast.child(node, Kind::ImplTrait).is_none()
                        // (An impl whose own type was reported, `impl<T> Local {`, says nothing more.)
                        && !self.tcx.impls.iter().any(|i| {
                            let d = &self.r.defs[i.def.0 as usize];
                            d.krate == self.k && d.file == self.f && d.node == node && self.tcx.has_error(i.self_ty)
                        })) =>
            {
                self.report(n, ErrorKind::AmbiguousAssoc);
            }
            Some(Res::Partial(base, 1)) if ast.child(path, Kind::QSelf).is_none() => {
                let named = match **base {
                    Res::PrimTy(p) => p != "<qualified>",
                    Res::Def(d) => matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait),
                    _ => false,
                };
                if named && !self.features.contains("inherent_associated_types") && ast.children(path).len() == 2 {
                    self.report(n, ErrorKind::AmbiguousAssoc);
                }
            }
            _ => {}
        }
    }

    fn cast(&mut self, n: NodeId) {
        let kids = self.ast.children(n);
        let [value, .., to] = kids else { return };
        let (Some(from), Some(to)) = (self.ty(*value), self.res.types[self.k as usize][self.f as usize][to.0 as usize].or_else(|| self.ty(n))) else { return };
        let tcx = self.tcx;
        if tcx.has_error(from) || tcx.has_error(to) {
            return;
        }
        use TyKind::*;
        let plain = |t: TyKind| matches!(t, Int(_) | Uint(_) | Float(_) | Bool | Char);
        // (A variant with no fields but a discriminant of its own, `V() = 1`, is no unit.)
        let explicit = |v: &crate::ty::VariantDef| {
            v.def.is_some_and(|vd| {
                let (a, node) = self.def_ast(vd);
                a.children(node).iter().any(|&c| crate::lower::is_expr(a.kind(c)))
            })
        };
        // Whether `t` is a struct, or an enum with data.
        let compound = |t: TyKind| match t {
            Adt(d, _) => tcx.adts.get(&d).is_some_and(|a| a.kind != AdtKind::Enum || a.variants.iter().any(|v| !v.fields.is_empty() || v.kind != crate::ty::CtorKind::Unit && explicit(v))),
            Tuple(_) | Array(..) | Str | Slice(_) => true,
            _ => false,
        };
        // An enum of another crate that may grow variants is no number.
        let growing = |t: TyKind| match t {
            Adt(d, _) => {
                let def = &self.r.defs[d.0 as usize];
                def.krate != self.k && tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Enum) && {
                    let (a, node) = self.def_ast(d);
                    crate::session::has_attribute(a, node, "non_exhaustive")
                        || tcx.adts[&d].variants.iter().any(|v| v.def.is_some_and(|vd| {
                            let (a, node) = self.def_ast(vd);
                            crate::session::has_attribute(a, node, "non_exhaustive")
                        }))
                }
            }
            _ => false,
        };
        let why = match (tcx.kind(from), tcx.kind(to)) {
            (f, Int(_) | Uint(_)) if growing(f) => Some(ErrorKind::InvalidCast),
            (f, Int(_) | Uint(_)) if compound(f) => Some(ErrorKind::NonPrimitiveCast),
            (Ref(_, x), Ptr(_, y)) if matches!(tcx.kind(x), Array(..)) && matches!(tcx.kind(y), Adt(..)) && self.shapeless(y, 0) => Some(ErrorKind::InvalidCast),
            (Param(_), Ref(..)) => Some(ErrorKind::NonPrimitiveCast),
            (Ref(..), Int(_) | Uint(_) | Float(_)) => Some(ErrorKind::InvalidCast),
            // A reference is no `bool` or `char`; a number is no wide pointer.
            (Ref(..), Bool | Char) => Some(ErrorKind::InvalidCast),
            (Int(_) | Uint(_), Ptr(_, x)) if matches!(tcx.kind(x), Slice(_) | Str | Dyn(_)) => Some(ErrorKind::InvalidCast),
            // A struct is not a type parameter.
            (Adt(..) | Tuple(_), Param(_)) => Some(ErrorKind::NonPrimitiveCast),
            // A shared reference does not become a mutable pointer.
            (Ref(crate::ty::Mutbl::Not, _), Ptr(crate::ty::Mutbl::Mut, _)) => Some(ErrorKind::InvalidCast),
            (Bool | Char | Ptr(..) | FnPtr(_) | FnDef(..), Float(_)) => Some(ErrorKind::InvalidCast),
            (f, Float(_)) if compound(f) => Some(ErrorKind::NonPrimitiveCast),
            (Float(_), Ptr(..)) => Some(ErrorKind::InvalidCast),
            (f, Ptr(..)) if compound(f) => Some(ErrorKind::NonPrimitiveCast),
            (f, Adt(..) | Tuple(_)) if plain(f) => Some(ErrorKind::NonPrimitiveCast),
            (Ref(..), Adt(..) | Tuple(_)) => Some(ErrorKind::NonPrimitiveCast),
            // A function of another arity or ABI is not that pointer.
            (FnDef(d, _), FnPtr(s))
                if tcx.fn_sig[d.0 as usize].is_some_and(|f| {
                    let (f, s) = (tcx.sig_of(f), tcx.sig_of(s));
                    f.inputs != s.inputs && tcx.tys(f.inputs).len() != tcx.tys(s.inputs).len() || f.abi != s.abi
                }) =>
            {
                Some(ErrorKind::NonPrimitiveCast)
            }
            (Adt(..), Float(_) | Ptr(..)) => Some(ErrorKind::InvalidCast),
            (f, Bool | Char) if compound(f) => Some(ErrorKind::NonPrimitiveCast),
            (Int(_) | Uint(_) | Ptr(..) | Adt(..), Ref(..)) => Some(ErrorKind::NonPrimitiveCast),
            (f, FnPtr(_)) if plain(f) || compound(f) || matches!(f, Ref(..) | Ptr(..)) => Some(ErrorKind::NonPrimitiveCast),
            (_, Never) => Some(ErrorKind::NonPrimitiveCast),
            // A cast of pointers cannot change the metadata: the principal
            // of a trait object, with its arguments, must stay.
            (Ptr(_, x), Ptr(_, y)) if self.dyn_metadata_differs(x, y) => Some(ErrorKind::InvalidCast),
            (Ref(_, x), Ref(_, y)) if self.dyn_metadata_differs(x, y) && matches!((tcx.kind(x), tcx.kind(y)), (Dyn(_), Dyn(_))) => Some(ErrorKind::NonPrimitiveCast),
            // (Two opaque types, of which one may be unsized: the metadata may differ.)
            (Ptr(_, x), Ptr(_, y))
                if x != y && matches!((tcx.kind(x), tcx.kind(y)), (Opaque(a, _), Opaque(b, _)) if a != b && (tcx.opaque(a).maybe_sized || tcx.opaque(b).maybe_sized)) =>
            {
                Some(ErrorKind::InvalidCast)
            }
            // A reference casts to a pointer to what it refers to, or to an
            // array's elements.
            (Ref(_, x), Ptr(_, y)) if x != y && written(tcx, x) && written(tcx, y) => {
                let element = matches!(tcx.kind(x), Array(e, _) if e == y);
                (!element && !matches!(tcx.kind(y), Slice(_) | Dyn(_) | Adt(..) | Param(_))).then_some(ErrorKind::InvalidCast)
            }
            _ => None,
        };
        if let Some(why) = why {
            self.report(n, why);
        }
    }

    /// The trait object at the tail of `t`, through last struct fields.
    fn tail_dyn(&self, t: Ty, depth: u32) -> Option<Ty> {
        match self.tcx.kind(t) {
            TyKind::Dyn(_) => Some(t),
            TyKind::Adt(d, l) if depth < 4 => {
                let f = self.tcx.adts.get(&d).filter(|a| a.kind == AdtKind::Struct).and_then(|a| a.variants.first()?.fields.last())?;
                self.tail_dyn(crate::ty::collect::subst(self.tcx, f.ty, &self.tcx.all_params(d), &self.tcx.tys(l)), depth + 1)
            }
            _ => None,
        }
    }

    /// Whether casting a pointer to `x` into one to `y` would have to change
    /// the pointer metadata of a trait object (`dyn A` to `dyn B` where
    /// `B` is no supertrait of `A`, other arguments, or a wrapped object).
    fn dyn_metadata_differs(&self, x: Ty, y: Ty) -> bool {
        let tcx = self.tcx;
        let (Some(fx), Some(fy)) = (self.tail_dyn(x, 0), self.tail_dyn(y, 0)) else { return false };
        if fx == fy {
            return false;
        }
        let (TyKind::Dyn(a), TyKind::Dyn(b)) = (tcx.kind(fx), tcx.kind(fy)) else { return false };
        let (a, b) = (tcx.dyn_of(a), tcx.dyn_of(b));
        let principal = |d: &crate::ty::DynData| d.traits.iter().find(|t| !tcx.traits.get(&t.def).is_some_and(|x| x.is_auto)).cloned();
        let (pa, pb) = (principal(&a), principal(&b));
        // `&dyn A as &dyn B<_>`: the supertraits `B<..>` of `A` that the arguments fit, one only.
        if let (Some(pa), Some(pb)) = (&pa, &pb)
            && pa.def != pb.def
            && x == fx
            && y == fy
            && !tcx.has_error(fx)
            && !tcx.has_error(fy)
            && !tcx.has_infer(fx)
            && self.super_of(pa.def, pb.def, 0)
            && ![pa, pb].iter().any(|t| tcx.tys(t.args).into_iter().any(|a| super::check::has_projection_ty(tcx, a) || super::check::has_opaque(tcx, a)))
        {
            let mut found: Vec<(DefId, Vec<Ty>)> = Vec::new();
            let mut work: Vec<(DefId, Vec<Ty>)> = vec![(pa.def, tcx.tys(pa.args).into_iter().collect())];
            while let Some((d, args)) = work.pop() {
                if found.len() > 16 {
                    break;
                }
                let params = tcx.all_params(d);
                if params.len() != args.len() + 1 {
                    return false;
                }
                let mut vals = vec![fx];
                vals.extend(args.iter().copied());
                for sup in tcx.traits.get(&d).into_iter().flat_map(|t| &t.supertraits) {
                    let sargs: Vec<Ty> = tcx.tys(sup.args).into_iter().map(|a| crate::ty::collect::subst(tcx, a, &params, &vals)).collect();
                    if sup.def == pb.def {
                        found.push((sup.def, sargs.clone()));
                    }
                    work.push((sup.def, sargs));
                }
            }
            let want: Vec<Ty> = tcx.tys(pb.args).into_iter().collect();
            let fragile = |a: Ty| super::check::has_projection_ty(tcx, a) || super::check::has_opaque(tcx, a) || matches!(tcx.kind(a), TyKind::Opaque(..) | TyKind::Projection(..));
            if want.iter().any(|&a| fragile(a)) || found.iter().any(|(_, v)| v.iter().any(|&a| fragile(a))) {
                return false;
            }
            let wild = want.iter().any(|&a| tcx.has_infer(a));
            let fits = found
                .iter()
                .filter(|(_, a)| a.len() == want.len() && a.iter().zip(&want).all(|(&x, &y)| tcx.has_infer(y) || x == y))
                .count();
            return if wild { fits != 1 } else { fits == 0 && !found.is_empty() };
        }
        if tcx.has_infer(fx) || tcx.has_error(fx) || tcx.has_infer(fy) || tcx.has_error(fy) {
            return false;
        }
        // Not yet normalized: judged no further.
        let projected = |d: &Option<crate::ty::TraitRef>| {
            d.as_ref().is_some_and(|t| tcx.tys(t.args).iter().chain(t.bindings.iter().map(|b| &b.1)).any(|&a| matches!(tcx.kind(a), TyKind::Projection(..))))
        };
        if projected(&pa) || projected(&pb) {
            return false;
        }
        if x != fx || y != fy {
            // A wrapper of an object keeps the object's metadata as it is.
            return true;
        }
        match (pa, pb) {
            (Some(pa), Some(pb)) if pa.def == pb.def => pa.args != pb.args || pa.bindings != pb.bindings,
            (Some(pa), Some(pb)) => !self.super_of(pa.def, pb.def, 0),
            _ => false,
        }
    }

    fn super_of(&self, tr: DefId, of: DefId, depth: u32) -> bool {
        depth < 8 && self.tcx.traits.get(&tr).is_some_and(|t| t.supertraits.iter().any(|s| s.def == of || self.super_of(s.def, of, depth + 1)))
    }

    /// Whether values of `t` have no one size, as far as its shape says.
    fn shapeless(&self, t: Ty, depth: u32) -> bool {
        match self.tcx.kind(t) {
            TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_) | TyKind::Foreign(_) => true,
            TyKind::Tuple(l) => depth < 4 && self.tcx.tys(l).last().is_some_and(|&x| self.shapeless(x, depth + 1)),
            TyKind::Adt(d, l) => {
                depth < 4
                    && self.tcx.adts.get(&d).filter(|a| a.kind == AdtKind::Struct).and_then(|a| a.variants.first()?.fields.last()).is_some_and(|f| {
                        self.shapeless(crate::ty::collect::subst(self.tcx, f.ty, &self.tcx.all_params(d), &self.tcx.tys(l)), depth + 1)
                    })
            }
            _ => false,
        }
    }

    /// Values moved by themselves have a size: closure parameters, and what
    /// a `*` gives where it is not borrowed.
    fn sizes(&mut self, n: NodeId) {
        let ast = self.ast;
        match ast.kind(n) {
            // What a function returns by `impl Trait` has a size.
            Kind::RetType if ast.children(n).last().is_some_and(|&t| ast.kind(t) == Kind::ImplTraitType && ast.tokens_of(t).windows(2).any(|w| w[0].0 == "?" && w[1].0 == "Sized")) => {
                self.report(n, ErrorKind::SizeUnknown);
            }
            Kind::ClosureParams if !self.features.contains("unsized_fn_params") => {
                for &p in ast.children(n) {
                    let Some(&pat) = ast.children(p).iter().find(|&&c| crate::lower::is_pattern(ast.kind(c))) else { continue };
                    if self.ty(pat).is_some_and(|t| self.shapeless(t, 0)) {
                        self.report(p, ErrorKind::SizeUnknown);
                    }
                }
            }
            Kind::Unary if ast.children(n).first().is_some_and(|&o| ast.text(o) == "*") => {
                let moved = match self.parent(1) {
                    Some(Kind::Tuple | Kind::FieldInit | Kind::Array) => true,
                    Some(Kind::Args) => !self.features.contains("unsized_fn_params"),
                    Some(Kind::Binary) => self.above.last().is_some_and(|&b| ast.children(b).get(1).is_some_and(|&o| ast.text(o) == "=") && ast.children(b).last() == Some(&n) && ast.children(b).first().and_then(|&l| self.ty(l)).is_some_and(|t| self.shapeless(t, 0))),
                    _ => false,
                };
                if moved && self.ty(n).is_some_and(|t| self.shapeless(t, 0)) {
                    self.report(n, ErrorKind::SizeUnknown);
                }
            }
            // An associated type is `Self` only where that has a size.
            Kind::TypeAlias if self.parent(1) == Some(Kind::Trait) => {
                let Some(&tr) = self.above.last() else { return };
                let header: Vec<&str> = ast.tokens_of(tr).iter().map(|t| t.0).take_while(|&w| w != "{").collect();
                let words: Vec<&str> = ast.tokens_of(n).iter().map(|t| t.0).collect();
                if !header.contains(&":") && !header.contains(&"where") && words.ends_with(&["=", "Self", ";"]) && !words.contains(&"?") {
                    self.report(n, ErrorKind::SizeUnknown);
                }
            }
            // A trait's own body cannot take `Self` by value unless that
            // has a size.
            Kind::Fn if self.parent(1) == Some(Kind::Trait) && ast.child(n, Kind::Block).is_some() && !self.features.contains("unsized_fn_params") => {
                let Some(&tr) = self.above.last() else { return };
                let header: Vec<&str> = ast.tokens_of(tr).iter().map(|t| t.0).take_while(|&w| w != "{").collect();
                if header.contains(&":") || header.contains(&"where") || ast.child(n, Kind::WhereClause).is_some_and(|w| ast.tokens_of(w).iter().any(|t| t.0 == "Sized")) {
                    return;
                }
                let Some(params) = ast.child(n, Kind::Params) else { return };
                for &p in ast.children(params) {
                    let words: Vec<&str> = ast.tokens_of(p).iter().map(|t| t.0).collect();
                    let by_value = match ast.kind(p) {
                        Kind::SelfParam => matches!(words.as_slice(), ["self"] | ["mut", "self"]),
                        Kind::Param => words.ends_with(&[":", "Self"]),
                        _ => false,
                    };
                    if by_value {
                        self.report(p, ErrorKind::SizeUnknown);
                    }
                }
            }
            _ => {}
        }
    }

    /// The fields a struct expression names against those there are.
    fn fields(&mut self, n: NodeId) {
        let ast = self.ast;
        let Some(t) = self.res.types[self.k as usize][self.f as usize][n.0 as usize] else { return };
        let TyKind::Adt(d, _) = self.tcx.kind(t) else { return };
        let Some(adt) = self.tcx.adts.get(&d) else { return };
        let kids = ast.children(n);
        let Some(&path) = kids.first() else { return };
        let variant = if adt.kind == AdtKind::Enum {
            let Some(&Res::Def(v)) = self.r.res_of(self.k as usize, self.f as usize, path) else { return };
            adt.variants.iter().find(|x| x.def == Some(v))
        } else {
            adt.variants.first()
        };
        let Some(variant) = variant else { return };
        let mut named = FastSet::default();
        let mut based = false;
        let mut unknown = false;
        for &c in &kids[1..] {
            match ast.kind(c) {
                Kind::FieldInit => {
                    // (`a` alone names the field and its value.)
                    let Some(&first) = ast.children(c).iter().find(|&&x| ast.kind(x) != Kind::Attribute) else { return };
                    let text = ast.token(first).ident_name();
                    named.insert(text);
                    if !variant.fields.iter().any(|f| f.name == text) {
                        unknown = true;
                        self.report(c, if adt.kind == AdtKind::Enum { ErrorKind::NoVariantField } else { ErrorKind::NoStructField });
                    }
                }
                Kind::Attribute => {}
                _ => based = true,
            }
        }
        // (A field that is not there is said; what is missing is not, then.)
        if !unknown && !based && adt.kind != AdtKind::Union && variant.fields.iter().any(|f| !named.contains(f.name)) {
            self.report(path, ErrorKind::MissingField);
        }
    }

    /// A struct pattern without `..` names every field.
    fn pattern_fields(&mut self, n: NodeId) {
        let ast = self.ast;
        let Some(t) = self.res.types[self.k as usize][self.f as usize][n.0 as usize] else { return };
        let kids = ast.children(n);
        let d = match self.tcx.kind(t) {
            TyKind::Adt(d, _) => d,
            // (What was matched is in error: the pattern still names its struct.)
            _ if self.tcx.has_error(t) => match kids.first().and_then(|&p| self.r.res_of(self.k as usize, self.f as usize, p)) {
                Some(&Res::Def(s)) if self.r.defs[s.0 as usize].kind == DefKind::Struct => s,
                _ => return,
            },
            _ => return,
        };
        let Some(adt) = self.tcx.adts.get(&d) else { return };
        if kids.iter().any(|&c| ast.kind(c) == Kind::RestPat) || adt.kind == AdtKind::Union {
            return;
        }
        let variant = if adt.kind == AdtKind::Enum {
            let Some(&Res::Def(v)) = kids.first().and_then(|&p| self.r.res_of(self.k as usize, self.f as usize, p)) else { return };
            adt.variants.iter().find(|x| x.def == Some(v))
        } else {
            // (Of the struct the pattern names, not of what it was matched against.)
            if let Some(&Res::Def(s)) = kids.first().and_then(|&p| self.r.res_of(self.k as usize, self.f as usize, p))
                && matches!(self.r.defs[s.0 as usize].kind, DefKind::Struct | DefKind::Union | DefKind::Variant)
                && (if self.r.defs[s.0 as usize].kind == DefKind::Variant { self.tcx.generics[s.0 as usize].parent.unwrap_or(s) } else { s }) != d
            {
                return;
            }
            adt.variants.first()
        };
        let Some(variant) = variant else { return };
        let named: Vec<&str> = kids[1..].iter().filter(|&&c| ast.kind(c) == Kind::FieldPat).filter_map(|&c| ast.tokens_of(c).iter().map(|t| t.0).find(|&w| !matches!(w, "ref" | "mut" | "box"))).collect();
        // (A field that is not there is said; what is missing is not, then.)
        let unknown: Vec<NodeId> = kids[1..].iter().copied().filter(|&c| ast.kind(c) == Kind::FieldPat).filter(|&c| ast.tokens_of(c).iter().map(|t| t.0).find(|&w| !matches!(w, "ref" | "mut" | "box")).is_some_and(|w| !variant.fields.iter().any(|f| f.name == w))).collect();
        let missing = variant.fields.iter().filter(|f| !named.contains(&f.name)).count();
        // (One written alone for one left out is taken for a misspelling, and said once.)
        let misspelt = unknown.len() == 1 && missing == 1 && ast.tokens_of(unknown[0]).iter().filter(|t| !matches!(t.0, "ref" | "mut" | "box")).count() == 1;
        if !misspelt && missing > 0 {
            self.report(n, ErrorKind::PatternMissesField);
        }
    }

    fn range(&mut self, n: NodeId) {
        let ast = self.ast;
        let Some(t) = self.res.types[self.k as usize][self.f as usize][n.0 as usize] else { return };
        let numbers = ast.tokens_of(n).iter().any(|t| t.0.starts_with(|c: char| c.is_ascii_digit()));
        // (An end that is not found is said already.)
        let lost = ast.children(n).iter().any(|&c| ast.kind(c) == Kind::PathPat && ast.children(c).first().is_some_and(|&p| self.r.res_of(self.k as usize, self.f as usize, p).is_none()));
        // (An end that is a constant of a number type: what is wrong is that the range is not of the type matched, a mismatch said by the pattern.)
        let ordered_end = ast.children(n).iter().any(|&c| {
            ast.kind(c) == Kind::PathPat
                && ast.children(c).first().is_some_and(|&p| match self.r.res_of(self.k as usize, self.f as usize, p) {
                    Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Const => {
                        self.tcx.type_of(d).is_some_and(|ct| matches!(self.tcx.kind(ct), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Char | TyKind::Float(_)))
                    }
                    _ => false,
                })
        });
        // (A range of constants on a type nothing fixes: it cannot be said to be ordered.)
        if !numbers && !lost && !ordered_end && matches!(self.tcx.kind(t), TyKind::Infer(_)) && ast.children(n).iter().filter(|&&c| ast.kind(c) == Kind::PathPat).count() == 2 {
            self.report(n, ErrorKind::TypeLeftUnknown);
            return;
        }
        if !numbers && !lost && !ordered_end && !matches!(self.tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Char | TyKind::Float(_) | TyKind::Error | TyKind::Infer(_) | TyKind::Param(_)) {
            self.report(n, ErrorKind::RangeNotOrdered);
            return;
        }
        // Both ends written as numbers.
        let kids = ast.children(n);
        let Some(at) = kids.iter().position(|&c| ast.kind(c) == Kind::Op) else { return };
        let end = |c: Option<&NodeId>| {
            let text: String = ast.tokens_of(*c?).iter().map(|t| t.0).collect();
            let (sign, digits) = match text.strip_prefix('-') {
                Some(d) => (-1, d),
                None => (1, text.as_str()),
            };
            if digits.starts_with('\'') {
                return crate::lower::parse_char(digits).map(i128::from);
            }
            digits.starts_with(|c: char| c.is_ascii_digit()).then(|| crate::lower::parse_int(digits)).flatten().and_then(|v| i128::try_from(v).ok()).map(|v| sign * v)
        };
        if let (Some(lo), Some(hi)) = (end(kids[..at].first()), end(kids.get(at + 1)))
            && !matches!(self.tcx.kind(t), TyKind::Float(_))
            // (A negative end of an unsigned range is said as `Neg` missing.)
            && !(matches!(self.tcx.kind(t), TyKind::Uint(_)) && (lo < 0 || hi < 0))
            && (lo > hi || lo == hi && ast.text(kids[at]) == "..")
        {
            self.report(n, ErrorKind::EmptyRange);
        }
    }

    /// A trait named in a bound is given its lifetimes.
    fn bound_lifetimes(&mut self, path: NodeId) {
        let ast = self.ast;
        if self.parent(1) != Some(Kind::TraitBound) {
            return;
        }
        let Some(&Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, path) else { return };
        if self.r.defs[d.0 as usize].kind != DefKind::Trait || !self.wants_lifetimes(d) {
            return;
        }
        // (Its own arguments, not those inside them.)
        let mut stack = ast.children(path).to_vec();
        while let Some(c) = stack.pop() {
            match ast.kind(c) {
                Kind::Lifetime => return,
                k if crate::lower::is_type(k) => {}
                _ => stack.extend_from_slice(ast.children(c)),
            }
        }
        self.report(path, ErrorKind::MissingLifetime);
    }

    fn wants_lifetimes(&self, d: DefId) -> bool {
        let (other, item) = self.def_ast(d);
        other.child(item, Kind::Generics).is_some_and(|g| other.children(g).iter().any(|&p| other.kind(p) == Kind::LifetimeParam))
    }

    /// A field's references and lifetimes are all written.
    fn field_lifetimes(&mut self, fields: NodeId) {
        let ast = self.ast;
        let mut stack = ast.children(fields).to_vec();
        while let Some(c) = stack.pop() {
            match ast.kind(c) {
                Kind::FnPtrType | Kind::FnSugar | Kind::Attribute => continue,
                k if crate::lower::is_expr(k) => continue,
                Kind::RefType if ast.kind(fields) != Kind::ConstParam && !ast.children(c).iter().any(|&x| ast.kind(x) == Kind::Lifetime) => self.report(c, ErrorKind::MissingLifetime),
                Kind::Lifetime if ast.token(c).0 == "'_" => self.report(c, ErrorKind::MissingLifetime),
                Kind::Path => {
                    if let Some(&Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, c)
                        && matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TypeAlias)
                    {
                        if self.wants_lifetimes(d) && !ast.tokens_of(c).iter().any(|t| t.0.starts_with('\'')) {
                            self.report(c, ErrorKind::MissingLifetime);
                        }
                    }
                }
                _ => {}
            }
            stack.extend_from_slice(ast.children(c));
        }
    }

    /// Whether lifetime `lt` is written in the fields of `n` somewhere other than as an argument
    /// of a path (a reference, a `dyn` bound, a function pointer).
    fn lifetime_used_directly(&self, n: NodeId, lt: &str) -> bool {
        let ast = self.ast;
        let mut stack: Vec<NodeId> = ast.children(n).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields | Kind::Variant)).collect();
        while let Some(c) = stack.pop() {
            if !matches!(ast.kind(c), Kind::Path | Kind::GenericArgs) && ast.children(c).iter().any(|&x| ast.kind(x) == Kind::Lifetime && ast.token(x).0 == lt) {
                return true;
            }
            stack.extend_from_slice(ast.children(c));
        }
        false
    }

    /// Whether the computed variance of lifetime `lt` of item `n` is "unused".
    fn bivariant_by_computation(&self, n: NodeId, lt: &str) -> bool {
        let Some(i) = self.r.defs.iter().position(|d| d.krate == self.k && d.file == self.f && d.node == n) else { return false };
        // A path that is not there in this file may be what leaves the argument of another item unused.
        if (0..self.ast.nodes.len() as u32).any(|i| self.ast.kind(NodeId(i)) == Kind::Path && self.r.res_of(self.k as usize, self.f as usize, NodeId(i)).is_none()) {
            return false;
        }
        let v = self.session.variances(self.crates, self.r, self.tcx);
        v.of(DefId(i as u32)).is_some_and(|ps| ps.iter().any(|p| p.name == lt && p.variance == crate::regions::variance::Variance::Bi))
    }

    fn unused_parameters(&mut self, n: NodeId) {
        let ast = self.ast;
        let Some(g) = ast.child(n, Kind::Generics) else { return };
        if ast.tokens_of(n).iter().any(|t| t.0 == "lang" || t.0.starts_with("rustc_")) {
            return;
        }
        let mut used: FastSet<&str> = ast
            .children(n)
            .iter()
            .filter(|&&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields | Kind::Variant))
            .flat_map(|&c| ast.tokens_of(c).iter().map(|t| t.0))
            .collect();
        // `P::T` of `P: IntoRef<'a>`: the projection holds the lifetime of the bound.
        let field_tokens: Vec<&str> = ast
            .children(n)
            .iter()
            .filter(|&&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields | Kind::Variant))
            .flat_map(|&c| ast.tokens_of(c).iter().map(|t| t.0))
            .collect();
        for &q in ast.children(g) {
            let Some(x) = (ast.kind(q) == Kind::TypeParam).then(|| ast.child(q, Kind::Name)).flatten() else { continue };
            let pname = ast.token(x).0;
            if field_tokens.windows(3).any(|w| w[0] == pname && w[1] == ":" && w[2] == ":") {
                used.extend(ast.tokens_of(q).iter().map(|t| t.0).filter(|t| t.starts_with('\'')));
            }
        }
        // `S: Iterator<Item = T>` with `S` used: `T` is settled by it.
        for &q in ast.children(g) {
            if ast.kind(q) != Kind::TypeParam || !ast.child(q, Kind::Name).is_some_and(|x| used.contains(ast.token(x).0)) {
                continue;
            }
            let mut stack = ast.children(q).to_vec();
            while let Some(c) = stack.pop() {
                if matches!(ast.kind(c), Kind::AssocConstraint | Kind::RetType) {
                    used.extend(ast.tokens_of(c).iter().map(|t| t.0));
                } else {
                    stack.extend_from_slice(ast.children(c));
                }
            }
        }
        // `where P: Trait<Assoc = T>` with `P` used: likewise.
        if let Some(w) = ast.child(n, Kind::WhereClause) {
            for &pr in ast.children(w) {
                if ast.kind(pr) != Kind::WherePredicate {
                    continue;
                }
                let kids = ast.children(pr);
                let Some(&first) = kids.first() else { continue };
                if !ast.tokens_of(first).iter().any(|t| used.contains(t.0)) {
                    continue;
                }
                let mut stack = kids[1..].to_vec();
                while let Some(c) = stack.pop() {
                    if matches!(ast.kind(c), Kind::AssocConstraint | Kind::RetType) {
                        used.extend(ast.tokens_of(c).iter().map(|t| t.0));
                    } else {
                        stack.extend_from_slice(ast.children(c));
                    }
                }
            }
        }
        // A field with an error in it (a name or lifetime that is not there) is
        // not judged to leave a parameter unused.
        let declared: FastSet<&str> = ast.children(g).iter().filter(|&&p| ast.kind(p) == Kind::LifetimeParam).flat_map(|&p| ast.children(p).iter().copied().filter(|&c| ast.kind(c) == Kind::Lifetime).map(|c| ast.token(c).0)).collect();
        let mut stack: Vec<NodeId> = ast.children(n).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields | Kind::Variant)).collect();
        while let Some(c) = stack.pop() {
            match ast.kind(c) {
                Kind::Attribute => continue,
                Kind::Path if self.r.res_of(self.k as usize, self.f as usize, c).is_none() => return,
                Kind::RefType if !ast.children(c).iter().any(|&x| ast.kind(x) == Kind::Lifetime) => return,
                Kind::Lifetime => {
                    let t = ast.token(c).0;
                    if t != "'static" && t != "'_" && !declared.contains(t) {
                        return;
                    }
                }
                _ => {}
            }
            stack.extend_from_slice(ast.children(c));
        }
        for &p in ast.children(g) {
            let name = match ast.kind(p) {
                Kind::LifetimeParam => ast.children(p).iter().copied().find(|&c| ast.kind(c) == Kind::Lifetime),
                Kind::TypeParam => ast.child(p, Kind::Name),
                _ => None,
            };
            if let Some(name) = name
                && !used.contains(ast.token(name).0)
            {
                self.report(name, ErrorKind::UnusedParameter);
            } else if let Some(name) = name
                && ast.kind(p) == Kind::LifetimeParam
                && !self.lifetime_used_directly(n, ast.token(name).0)
                && self.bivariant_by_computation(n, ast.token(name).0)
            {
                // Used only as an argument of a type that does not use it in turn.
                self.report(name, ErrorKind::UnusedParameter);
            }
        }
    }

    /// Names imported twice, or imported and defined.
    fn imports(&mut self) {
        let (r, k, f) = (self.r, self.k, self.f);
        let ast = self.ast;
        let mut seen: FastMap<(u32, &str, bool), bool> = FastMap::default();
        let mut mine: Vec<_> = r.imports.iter().filter(|i| i.krate == k && i.file == f).collect();
        // A `use` of the name of an `extern crate` beside it.
        let mut parent: FastMap<NodeId, NodeId> = FastMap::default();
        for i in 0..ast.nodes.len() as u32 {
            for &c in ast.children(NodeId(i)) {
                parent.insert(c, NodeId(i));
            }
        }
        let extern_of = |imp: &crate::resolve::Import, name: &str| -> Option<NodeId> {
            let mut item = imp.node;
            while ast.kind(item) != Kind::Use {
                item = *parent.get(&item)?;
            }
            let module = *parent.get(&item)?;
            ast.children(module).iter().copied().find(|&e| {
                ast.kind(e) == Kind::ExternCrate
                    && ast
                        .child(e, Kind::Rename)
                        .and_then(|rn| ast.child(rn, Kind::Name))
                        .or_else(|| ast.child(e, Kind::Name))
                        .is_some_and(|n| ast.token(n).ident_name() == name)
            })
        };
        // `use self::*;`: a module is not glob-imported into itself.
        for imp in &mine {
            if !matches!(imp.kind, ImportKind::Glob) || !ast.is_original(imp.node) {
                continue;
            }
            let Some((mut at, used)) = r.path_start(&imp.path, imp.rooted, imp.module, k, imp.edition) else { continue };
            let mut found = true;
            for &s in imp.path.get(used..).unwrap_or_default() {
                match r.lookup(at, s, Ns::Type, imp.module).and_then(|x| r.module_of_res(&x)) {
                    Some(m) => at = m,
                    None => found = false,
                }
            }
            if found && at == imp.module {
                self.report(imp.node, ErrorKind::UnresolvedImport);
            }
        }
        self.reexports(&mine);
        for imp in mine {
            let ImportKind::Single(name) = imp.kind else { continue };
            if name == "_" || name == "{}" || !ast.is_original(imp.node) {
                continue;
            }
            let Some((mut at, used)) = r.path_start(&imp.path, imp.rooted, imp.module, k, imp.edition) else { continue };
            let Some((&last, middle)) = imp.path.get(used..).and_then(<[_]>::split_last) else { continue };
            if last == "self" {
                continue;
            }
            let mut found = true;
            for &s in middle {
                match r.lookup(at, s, Ns::Type, imp.module).and_then(|x| r.module_of_res(&x)) {
                    Some(m) => at = m,
                    None => found = false,
                }
            }
            if !found {
                continue;
            }
            for (ns, value) in [(Ns::Type, false), (Ns::Value, true)] {
                if r.lookup(at, last, ns, imp.module).is_none() {
                    continue;
                }
                // (A name of the type namespace: an `extern crate` of it clashes.)
                if !value && let Some(e) = extern_of(imp, name) {
                    let later = ast.node(e).first > ast.node(imp.node).first;
                    self.report(if later { e } else { imp.node }, ErrorKind::ImportedAndExternCrate);
                    break;
                }
                // (In the root of a 2015 crate, the `extern crate std;` that is there unwritten.)
                if !value && name == "std" && imp.path.len() >= 2 && imp.edition == crate::lexer::Edition::E2015 && r.file_modules[k as usize].first() == Some(&imp.module) {
                    self.report(imp.node, ErrorKind::ImportedAndExternCrate);
                    break;
                }
                if seen.insert((imp.module.0, name, value), true).is_some() {
                    self.report(imp.node, ErrorKind::ImportedTwice);
                    break;
                }
                // An item of the module by the name.
                if let Some(Res::Def(d)) = r.lookup(imp.module, name, ns, imp.module) {
                    let def = &r.defs[d.0 as usize];
                    if def.krate == k && def.parent == Some(imp.module) && def.name == name {
                        // (The later of the two.)
                        let later = def.file == f && ast.node(def.node).first > ast.node(imp.node).first;
                        self.report(if later { def.node } else { imp.node }, ErrorKind::ImportedAndDefined);
                        break;
                    }
                }
            }
        }
    }

    /// `pub use` of what is not that public (E0364, E0365).
    fn reexports(&mut self, mine: &[&crate::resolve::Import<'s>]) {
        let (ast, r, k) = (self.ast, self.r, self.k);
        for imp in mine {
            let ImportKind::Single(_) = imp.kind else { continue };
            // (One in a macro 2.0's body is checked, where the macro is.)
            let site = imp.path.first().and_then(|&p| r.def_site_module(p)).filter(|_| !ast.is_original(imp.node));
            if !(ast.is_original(imp.node) || site.is_some() || r.proc_output(ast.token(imp.node).0)) || imp.vis == Vis::Restricted(imp.module) {
                continue;
            }
            let imp_module = site.unwrap_or(imp.module);
            // `pub use super;`, `pub use self::super as up;`: a module.
            if imp.path.iter().all(|&s| s == "self" || s == "super") {
                if let Some((m, used)) = r.path_start(&imp.path, imp.rooted, imp_module, k, imp.edition)
                    && used == imp.path.len()
                    && let Some(d) = r.modules[m.0 as usize].def
                {
                    let def = &r.defs[d.0 as usize];
                    // (The crate root may be: `pub use crate as root;`.)
                    if def.parent.is_some() && def.vis != Vis::Public && imp.vis == Vis::Public {
                        self.report(imp.node, ErrorKind::CannotReexportModule);
                    }
                }
                continue;
            }
            let (mut at, last, middle): (_, &str, &[&str]) = if imp.path.len() == 1 && !matches!(imp.path[0], "crate" | "self" | "super") {
                // (A name in scope here.)
                (r.modules[imp_module.0 as usize].normal, imp.path[0], &[])
            } else {
                let Some((at, used)) = r.path_start(&imp.path, imp.rooted, imp_module, k, imp.edition) else { continue };
                let Some((&last, middle)) = imp.path.get(used..).and_then(<[_]>::split_last) else { continue };
                (at, last, middle)
            };
            if last == "self" || r.modules[at.0 as usize].krate != k {
                continue;
            }
            let mut found = true;
            for &s in middle {
                match r.lookup(at, s, Ns::Type, imp_module).and_then(|x| r.module_of_res(&x)) {
                    Some(m) => at = m,
                    None => found = false,
                }
            }
            if !found || r.modules[at.0 as usize].krate != k {
                continue;
            }
            // Whether `have` shows at least as far as the import's.
            let wide = |have: Vis, def: Option<DefId>| {
                // (A `macro_rules!` that is not exported is `pub(crate)`.)
                let have = match def {
                    Some(d) if r.defs[d.0 as usize].kind == DefKind::Macro && have != Vis::Public && { let (a, node) = self.def_ast(d); a.kind(node) == Kind::MacroRules } => {
                        let (a, node) = self.def_ast(d);
                        if crate::session::has_attribute(a, node, "macro_export") { Vis::Public } else { Vis::Restricted(r.roots[k as usize]) }
                    }
                    _ => have,
                };
                match (have, imp.vis) {
                    (Vis::Public, _) => true,
                    (_, Vis::Public) => false,
                    (Vis::Restricted(h), Vis::Restricted(w)) => {
                        let mut cur = Some(w);
                        while let Some(c) = cur {
                            if c == h {
                                return true;
                            }
                            cur = r.modules[c.0 as usize].parent;
                        }
                        false
                    }
                }
            };
            let mut any = false;
            let mut all_narrow = true;
            let mut module = true; // (every name only public in the crate)
            for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                let Some(b) = r.modules[at.0 as usize].names.get(&(last, ns)) else { continue };
                any = true;
                let def = if let Res::Def(d) = b.res { Some(d) } else { None };
                // (A variant is as visible as its enum.)
                let have = def
                    .filter(|d| r.defs[d.0 as usize].kind == DefKind::Variant)
                    .and_then(|d| r.defs[d.0 as usize].parent)
                    .and_then(|p| r.modules[p.0 as usize].def)
                    .map_or(b.vis, |e| r.defs[e.0 as usize].vis);
                if wide(have, def) {
                    all_narrow = false;
                }
                // (One that cannot be reached is said so by `E0603`.)
                if !r.visible(b.vis, imp_module) {
                    all_narrow = false;
                }
                // (A type or a module is `E0365`; a function, a variant or a macro `E0364`.)
                module &= def.is_some_and(|d| matches!(r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TraitAlias | DefKind::Mod | DefKind::TypeAlias));
            }
            if any && all_narrow {
                self.report(imp.node, if module { ErrorKind::CannotReexportModule } else { ErrorKind::CannotReexport });
            }
        }
    }

    /// An attribute named by a path starts with a tool, or something in
    /// scope.
    fn attribute(&mut self, n: NodeId) {
        let ast = self.ast;
        // `#[define_opaque(Name)]`: a type alias in scope.
        let toks: Vec<&str> = ast.tokens_of(n).iter().map(|t| t.0).collect();
        if toks.len() >= 5 && toks[2] == "define_opaque" && toks[3] == "(" && ast.is_original(n) {
            let module = self.above.iter().rev().find_map(|&a| self.r.module_of.get(&(self.k, self.f, a)).copied()).unwrap_or(self.r.file_modules[self.k as usize][self.f as usize]);
            let close = toks.iter().rposition(|&t| t == ")").unwrap_or(toks.len());
            let inner = &toks[4..close];
            if !inner.contains(&"::") {
                for &name in inner.iter().filter(|&&t| t.chars().all(|c| c.is_alphanumeric() || c == '_') && !t.is_empty()) {
                    let mut m = Some(module);
                    let (mut ty, mut val) = (false, false);
                    while let Some(id) = m {
                        ty |= self.r.lookup(id, name, Ns::Type, module).is_some();
                        val |= self.r.lookup(id, name, Ns::Value, module).is_some();
                        m = self.r.modules[id.0 as usize].parent;
                    }
                    if !ty {
                        self.report(n, if val { ErrorKind::NotAType } else { ErrorKind::UnresolvedPath });
                    }
                }
            }
        }
        // `#[bench]` takes one `&mut Bencher`; an intrinsic of a known
        // result is declared with it.
        if ast.is_original(n) && toks.len() == 4 && toks[0] == "#" && self.parent(1) == Some(Kind::Fn) {
            let f = self.above[self.above.len() - 1];
            if toks[2] == "bench" && self.session.cfg_of(self.k as usize).is_some_and(|c| c.is_set("test")) {
                let params = ast.child(f, Kind::Params).map(|p| ast.children(p).to_vec()).unwrap_or_default();
                let ok = params.len() == 1 && ast.tokens_of(params[0]).iter().any(|t| t.0 == "Bencher");
                if !ok {
                    self.report(f, ErrorKind::MismatchedTypes);
                }
            } else if toks[2] == "rustc_intrinsic" && ast.child(f, Kind::Block).is_none() && ast.child(f, Kind::RetType).is_none() {
                let name = ast.child(f, Kind::Name).map(|x| ast.text(x)).unwrap_or_default();
                if matches!(name.as_str(), "size_of" | "min_align_of" | "align_of" | "needs_drop" | "type_name" | "type_id") {
                    self.report(f, ErrorKind::MismatchedTypes);
                }
            }
        }
        // `#[derive(a::B)]`, `#[core::bench]`: paths to macros that are not there.
        if ast.is_original(n) && toks.len() >= 3 && toks[0] == "#" {
            // (`::` is two tokens: `:` `:`.)
            let mut at_of: Vec<usize> = Vec::new();
            let mut merged: Vec<&str> = Vec::new();
            let mut i = 0;
            while i < toks.len() {
                at_of.push(i);
                if toks[i] == ":" && toks.get(i + 1) == Some(&":") {
                    merged.push("::");
                    i += 2;
                } else {
                    merged.push(toks[i]);
                    i += 1;
                }
            }
            let (toks, at_of) = (merged, at_of);
            let at = |t: &str| self.session.sources.find(t).map(|s| s.locate(t));
            let mut bad: Vec<(&str, usize)> = Vec::new();
            let module = self.above.iter().rev().find_map(|&a| self.r.module_of.get(&(self.k, self.f, a)).copied()).unwrap_or(self.r.file_modules[self.k as usize][self.f as usize]);
            let all = ast.tokens_of(n);
            if toks.get(2) == Some(&"derive") && toks.get(3) == Some(&"(") {
                let close = toks.iter().rposition(|&t| t == ")").unwrap_or(toks.len());
                let mut start = 4;
                for i in 4..=close {
                    if i == close || toks[i] == "," {
                        let item = &toks[start..i];
                        let segs: Vec<&str> = item.iter().copied().filter(|&t| t != "::").collect();
                        let leading = item.first() == Some(&"::");
                        let known = ["Clone", "Copy", "Debug", "Default", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd", "CoercePointee", "From", "Reborrow", "CoerceShared"];
                        let wrong = if leading {
                            self.edition == crate::lexer::Edition::E2015 && segs.len() == 1
                        } else if segs.len() == 2 && matches!(segs[0], "core" | "std" | "alloc") {
                            !known.contains(&segs[1])
                        } else if segs.len() >= 2 {
                            matches!(self.r.lookup(module, segs[0], Ns::Type, module), Some(Res::Def(d)) if !matches!(self.r.defs[d.0 as usize].kind, DefKind::Mod | DefKind::Enum))
                        } else {
                            false
                        };
                        if wrong && !item.is_empty() {
                            bad.push((all[at_of[start]].0, 2));
                        }
                        start = i + 1;
                    }
                }
            } else if toks.get(3) == Some(&"::") && matches!(toks[2], "core") && matches!(toks.get(4), Some(&("bench" | "global_allocator" | "test_case" | "test"))) {
                bad.push((all[at_of[2]].0, 1));
            }
            for (tok, times) in bad {
                if let Some(l) = at(tok) {
                    for again in 0..times {
                        // (Said twice, as another kind with the same code, so that it is kept.)
                        let kind = if again == 0 { ErrorKind::MacroPathNotFound } else { ErrorKind::UnknownAttributePath };
                        self.out.push(Diagnostic { krate: self.k, file: l.name.clone(), line: l.line, col: l.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                    }
                }
            }
        }
        let Some(path) = ast.child(n, Kind::Path) else { return };
        let text = ast.text(path);
        let mut names = text.split("::");
        let (Some(first), Some(_)) = (names.next(), names.next()) else { return };
        if first.is_empty() || matches!(first, "rustfmt" | "clippy" | "diagnostic" | "rust_analyzer" | "miri" | "core" | "std" | "crate" | "self" | "super") || !ast.is_original(path) {
            return;
        }
        if self.features.contains("register_tool") {
            // A tool the crate registered is shadowed by an `extern crate` of the same name: that crate's macro is wanted.
            let root = self.r.file_modules[self.k as usize][0];
            if let Some(res) = self.r.lookup(root, first, Ns::Type, root)
                && let Some(m) = self.r.module_of_res(&res)
                && self.r.modules[m.0 as usize].krate != self.k
            {
                let second = text.split("::").nth(1).unwrap_or("");
                if [Ns::Macro, Ns::Type, Ns::Value].iter().all(|&ns| self.r.lookup(m, second, ns, root).is_none()) {
                    self.report(path, ErrorKind::MacroPathNotFound);
                }
            }
            return;
        }
        let module = self.above.iter().rev().find_map(|&a| self.r.module_of.get(&(self.k, self.f, a)).copied()).unwrap_or(self.r.file_modules[self.k as usize][self.f as usize]);
        let root = self.r.file_modules[self.k as usize][0];
        let found = [Ns::Type, Ns::Macro].iter().any(|&ns| self.r.lookup(module, first, ns, module).is_some() || self.r.lookup(root, first, ns, root).is_some()) || self.r.path_start(&[first, ""], false, module, self.k, self.edition).is_some_and(|x| x.1 > 0);
        let linked = self.crates[self.k as usize].files[0].ast.tokens_of(self.crates[self.k as usize].files[0].ast.root).windows(3).any(|w| w[0].0 == "extern" && w[1].0 == "crate" && w[2].0 == first);
        if !found && !linked {
            self.report(path, ErrorKind::UnknownAttributePath);
        }
    }

    fn walk(&mut self, n: NodeId) {
        let ast = self.ast;
        let kind = ast.kind(n);
        if kind == Kind::Attribute {
            self.attribute(n);
        }
        if matches!(kind, Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute | Kind::InnerAttribute) {
            return;
        }
        let kids = ast.children(n);
        let mark = self.labels.len();
        let mut outer = None;
        match kind {
            Kind::Fn | Kind::Closure | Kind::Const | Kind::Static => outer = Some(std::mem::take(&mut self.labels)),
            Kind::Block | Kind::Loop | Kind::While | Kind::For => {
                self.labels.extend(kids.iter().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| (ast.token(c).0, crate::borrowck::written_by_caller(ast, c))));
            }
            Kind::Break | Kind::Continue => {
                if let Some(&l) = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime)
                    && !self.labels.contains(&(ast.token(l).0, crate::borrowck::written_by_caller(ast, l)))
                {
                    self.report(l, ErrorKind::UndeclaredLabel);
                }
            }
            _ => {}
        }
        let in_generics = self.above.iter().rev().take_while(|&&a| !matches!(ast.kind(a), Kind::ForLifetimes | Kind::FnSugar | Kind::FnPtrType)).any(|&a| matches!(ast.kind(a), Kind::Generics | Kind::WhereClause));
        if matches!(kind, Kind::Fn | Kind::FnPtrType | Kind::FnSugar) {
            self.elision(n);
        }
        if kind == Kind::ConstParam {
            self.field_lifetimes(n);
        }
        if kind == Kind::Path && in_generics {
            self.bound_lifetimes(n);
        }
        self.sizes(n);
        // `Self` of an impl or trait, used in an item nested in one of its methods.
        if kind == Kind::Path
            && ast.children(n).first().is_some_and(|&seg| ast.kind(seg) == Kind::Segment && ast.token(seg).0 == "Self")
        {
            let at = match self.r.res_of(self.k as usize, self.f as usize, n) {
                Some(&Res::SelfTy(f, node)) if f == self.f => Some(node),
                Some(Res::Partial(base, _)) => match **base {
                    Res::SelfTy(f, node) if f == self.f => Some(node),
                    _ => None,
                },
                _ => None,
            };
            if let Some(node) = at
                && let Some(pos) = self.above.iter().position(|&a| a == node)
                && self.above[pos + 1..].iter().filter(|&&a| matches!(ast.kind(a), Kind::Fn | Kind::Struct | Kind::Enum | Kind::Union | Kind::Const | Kind::Static | Kind::TypeAlias | Kind::Trait | Kind::Impl)).count() >= 2
            {
                self.report(n, ErrorKind::OuterGeneric);
            }
        }
        match kind {
            Kind::RefType if in_generics && !kids.iter().any(|&c| ast.kind(c) == Kind::Lifetime) => self.report(n, ErrorKind::AnonymousHere),
            Kind::Lifetime if self.parent(1) == Some(Kind::LifetimeParam) && self.parent(2) == Some(Kind::ForLifetimes) && ast.token(n).0 == "'_" && ast.children(self.above[self.above.len() - 1]).first() == Some(&n) => self.report(n, ErrorKind::AnonymousHere),
            Kind::Lifetime if in_generics && ast.token(n).0 == "'_" => self.report(n, ErrorKind::AnonymousHere),
            Kind::ImplTraitType => self.impl_trait(n),
            Kind::Path => {
                self.arguments(n);
                // (The trait of `impl X for Y` is a type, as the parser has it.)
                let in_trait_position = matches!(self.parent(1), Some(Kind::TraitBound | Kind::ImplTrait))
                    || self.parent(1) == Some(Kind::PathType) && self.parent(2) == Some(Kind::ImplTrait) && self.above.last().is_some_and(|&p| ast.children(self.above[self.above.len() - 2]).first() == Some(&p));
                if in_trait_position {
                    match self.r.res_of(self.k as usize, self.f as usize, n) {
                        Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TypeAlias) => self.report(n, ErrorKind::NotATrait),
                        // (A trait alias is a trait in a bound, and none as `impl Alias for T`.)
                        Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::TraitAlias && self.parent(1) == Some(Kind::PathType) => self.report(n, ErrorKind::NotATrait),
                        Some(&Res::PrimTy(_)) if self.parent(1) == Some(Kind::PathType) => self.report(n, ErrorKind::NotATrait),
                        Some(&Res::Generic(_)) if self.parent(1) == Some(Kind::TraitBound) && !self.above.iter().any(|&a| matches!(ast.kind(a), Kind::ForLifetimes | Kind::Closure)) => self.report(n, ErrorKind::NotATrait),
                        _ => {}
                    }
                }
            }
            Kind::MethodCall => {
                // (`x.m::<T = u8>()`: a method takes no associated item constraints.)
                let g = ast.child(n, Kind::GenericArgs).or_else(|| ast.child(n, Kind::Segment).and_then(|s| ast.child(s, Kind::GenericArgs)));
                // `x.f::<10>()` where `f` takes a type: a constant where a type is wanted.
                if let Some(g) = g
                    && let Some(&(d, _)) = self.res.tables[self.k as usize][self.f as usize].methods.get(&n)
                {
                    let (other, item) = self.def_ast(d);
                    let params: Vec<Kind> = other.child(item, Kind::Generics).map(|g| other.children(g).iter().map(|&p| other.kind(p)).filter(|&k| k != Kind::LifetimeParam).collect()).unwrap_or_default();
                    let wrong = ast
                        .children(g)
                        .iter()
                        .copied()
                        .filter(|&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint))
                        .zip(&params)
                        .find(|&(a, &p)| p == Kind::TypeParam && matches!(ast.kind(a), Kind::Literal | Kind::Block | Kind::Unary));
                    if let Some((a, _)) = wrong {
                        self.report(a, ErrorKind::ArgumentOrder);
                    }
                }
                if let Some(g) = g {
                    for &a in ast.children(g) {
                        if ast.kind(a) == Kind::AssocConstraint {
                            self.report(a, ErrorKind::ConstraintHere);
                        }
                    }
                }
            }
            Kind::PathType => self.path_type(n),
            // `Foo + Send`: a trait object with no `dyn`.
            Kind::DynTraitType if self.edition >= Edition::E2021 && !ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword) => self.report(n, ErrorKind::TraitAsType),
            // `[u8; _]` in a signature, a constant, a field or a closure's parameter.
            Kind::Underscore if self.parent(1) == Some(Kind::ArrayType) => {
                let named = self.above.iter().rev().find_map(|&a| match self.ast.kind(a) {
                    Kind::LetStmt | Kind::Cast | Kind::PathExpr | Kind::MethodCall | Kind::Call | Kind::Block => Some(false),
                    Kind::Params | Kind::RetType | Kind::Const | Kind::Static | Kind::NamedFields | Kind::TupleFields | Kind::ClosureParams | Kind::TypeAlias => Some(true),
                    _ => None,
                });
                if named == Some(true) {
                    self.report(n, ErrorKind::HoleInSignature);
                }
            }
            Kind::Cast => self.cast(n),
            // `reuse X::foo`, of a function of a type's own: not found, as a trait's only are.
            Kind::Delegation => {
                let path = kids.iter().find_map(|&c| ast.child(c, Kind::Path).or((ast.kind(c) == Kind::Path).then_some(c)));
                // `reuse a::module;`, `reuse Trait::CONST;`: not a function.
                let listed = kids.iter().any(|&c| matches!(ast.kind(c), Kind::UseGroup | Kind::UseGlob))
                    || kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "impl");
                if let Some(p) = path
                    && !listed
                    && let Some(&Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, p)
                    && matches!(self.r.defs[d.0 as usize].kind, DefKind::Mod | DefKind::Trait | DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TypeAlias | DefKind::AssocConst | DefKind::Const | DefKind::Static | DefKind::AssocType)
                {
                    let at = ast.children(p).iter().rev().find(|&&s| ast.kind(s) == Kind::Segment).and_then(|&s| ast.child(s, Kind::Name)).unwrap_or(p);
                    self.report(at, ErrorKind::TypeAsValue);
                }
                if let Some(p) = path
                    && let Some(Res::Partial(base, 1)) = self.r.res_of(self.k as usize, self.f as usize, p)
                    && matches!(**base, Res::Def(d) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union))
                {
                    self.report(p, ErrorKind::UnresolvedPath);
                }
            }
            Kind::StructExpr => self.fields(n),
            Kind::PathPat => {
                if let Some(&p) = kids.first()
                    && ast.children(p).len() == 1
                    && let Some(&Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, p)
                    && matches!(self.r.defs[d.0 as usize].kind, DefKind::Static | DefKind::ForeignStatic)
                {
                    self.report(n, ErrorKind::BindingShadows);
                }
            }
            // `N @ _`, of a constant parameter `N`.
            Kind::IdentPat
                if ast.children(n).iter().any(|&c| !matches!(ast.kind(c), Kind::Keyword | Kind::Name) || ast.kind(c) == Kind::Keyword && ast.token(c).0 == "mut")
                    && ast.child(n, Kind::Name).is_some_and(|nm| {
                        let name = ast.token(nm).ident_name();
                        let owner = self.above.iter().copied().find(|&a| {
                            ast.child(a, Kind::Generics).is_some_and(|g| ast.children(g).iter().any(|&p| ast.kind(p) == Kind::ConstParam && ast.child(p, Kind::Name).is_some_and(|x| ast.token(x).ident_name() == name)))
                        });
                        owner.is_some_and(|o| self.shadowed.insert(o))
                    }) =>
            {
                self.report(n, ErrorKind::BindingShadows);
            }
            // `None @ _`: the prelude's unit variant.
            Kind::IdentPat
                if ast.child(n, Kind::Name).is_some_and(|nm| ast.token(nm).ident_name() == "None")
                    && kids.iter().any(|&c| !matches!(ast.kind(c), Kind::Name | Kind::Keyword))
                    && self.r.res_of(self.k as usize, self.f as usize, n).is_none()
                    && self.r.file_modules[self.k as usize].get(self.f as usize).is_some_and(|&m| self.r.lookup(m, "None", Ns::Value, m).is_none()) =>
            {
                self.report(n, ErrorKind::BindingShadows);
            }
            Kind::IdentPat if matches!(self.r.res_of(self.k as usize, self.f as usize, n), None | Some(Res::Def(_))) => {
                let module = self.above.iter().rev().find_map(|&a| self.r.module_of.get(&(self.k, self.f, a)).copied()).or_else(|| Some(self.r.file_modules[self.k as usize][self.f as usize]));
                if let (Some(m), Some(name)) = (module, ast.child(n, Kind::Name))
                    && let Some(Res::Def(d)) = self.r.lookup(m, ast.token(name).ident_name(), Ns::Value, m)
                    && (matches!(self.r.defs[d.0 as usize].kind, DefKind::Static | DefKind::ForeignStatic)
                        || self.r.res_of(self.k as usize, self.f as usize, n).is_none() && matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Variant)
                        // `mut C`, `C @ 2`: a binding, whatever the name is of.
                        || matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::Struct | DefKind::Variant)
                            && ast.children(n).iter().any(|&c| !matches!(ast.kind(c), Kind::Name) && !(ast.kind(c) == Kind::Keyword && ast.token(c).0 == "ref"))
                        // A tuple struct is no pattern of its own: it needs its fields.
                        || matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Variant) && {
                            let (dast, dnode) = self.def_ast(d);
                            dast.child(dnode, Kind::TupleFields).is_some()
                        })
                {
                    self.report(n, ErrorKind::BindingShadows);
                }
            }
            Kind::StructPat => self.pattern_fields(n),
            Kind::RangePat => self.range(n),
            Kind::Return | Kind::Become => {
                let inside = self.above.iter().rev().find_map(|&a| match ast.kind(a) {
                    Kind::Fn | Kind::Closure => Some(true),
                    Kind::Const | Kind::Static | Kind::ConstBlock => Some(false),
                    Kind::ArrayRepeat | Kind::ArrayType => Some(false),
                    _ => None,
                });
                if inside != Some(true) {
                    self.report(n, ErrorKind::ReturnOutside);
                }
            }
            Kind::Generics => {
                let name = |p: NodeId| ast.child(p, Kind::Name).map(|x| ast.token(x).0);
                // (A name declared twice is said so, not that its default names it.)
                let names: Vec<&str> = kids.iter().filter_map(|&q| name(q)).collect();
                let twice = names.iter().enumerate().any(|(i, n)| names[..i].contains(n));
                for (i, &p) in kids.iter().enumerate().filter(|_| !twice) {
                    let default = match ast.kind(p) {
                        Kind::TypeParam => ast.children(p).iter().find(|&&c| crate::lower::is_type(ast.kind(c))).copied(),
                        // (After its own type.)
                        Kind::ConstParam => ast.children(p).iter().filter(|&&c| !matches!(ast.kind(c), Kind::Name | Kind::Attribute)).nth(1).copied(),
                        _ => None,
                    };
                    let Some(default) = default else { continue };
                    let later: Vec<&str> = kids[i..].iter().filter_map(|&q| name(q)).collect();
                    // (Not an associated item's name: `R::X`, `Tr<X = u8>`.)
                    let tokens: Vec<&str> = ast.tokens_of(default).iter().map(|t| t.0).collect();
                    let names_later = tokens.iter().enumerate().any(|(j, t)| {
                        later.contains(t) && (j == 0 || !matches!(tokens[j - 1], "::" | ":")) && tokens.get(j + 1) != Some(&"=")
                    });
                    if names_later {
                        self.report(default, ErrorKind::DefaultNamesLater);
                    }
                }
            }
            Kind::NamedFields | Kind::TupleFields => self.field_lifetimes(n),
            Kind::TypeAlias => {
                let mut elided = Vec::new();
                for &c in kids.iter().filter(|&&c| crate::lower::is_type(ast.kind(c))) {
                    self.lifetimes(c, &mut elided, &mut FastSet::default());
                }
                if let Some(&first) = elided.first() {
                    // (In an inherent impl, a reference there is E0637.)
                    let inherent = self.above.last().is_some_and(|&a| ast.kind(a) == Kind::Impl && ast.child(a, Kind::ImplTrait).is_none());
                    self.report(first, if inherent { ErrorKind::AnonymousHere } else { ErrorKind::MissingLifetime });
                }
            }
            Kind::Struct | Kind::Enum | Kind::Union => self.unused_parameters(n),
            Kind::Fn if keyword(ast, n, "const") && matches!(self.parent(1), Some(Kind::Trait | Kind::Impl)) => {
                let of_trait = self.above.last().is_some_and(|&a| ast.kind(a) == Kind::Trait || ast.child(a, Kind::ImplTrait).is_some());
                if of_trait {
                    self.report(n, ErrorKind::ConstInTrait);
                }
            }
            Kind::Visibility => {
                let of = self.parent(2);
                let at = self.above.len().checked_sub(2).map(|i| self.above[i]);
                let trait_member = of == Some(Kind::Trait) || of == Some(Kind::Impl) && at.is_some_and(|a| ast.child(a, Kind::ImplTrait).is_some());
                if matches!(self.parent(1), Some(Kind::Impl | Kind::ExternBlock | Kind::Variant)) || matches!(self.parent(1), Some(Kind::FieldDef | Kind::TupleField)) && self.parent(3) == Some(Kind::Variant) || trait_member && matches!(self.parent(1), Some(Kind::Fn | Kind::Const | Kind::TypeAlias)) {
                    self.report(n, ErrorKind::VisibilityHere);
                }
            }
            Kind::OrPat => {
                let names = |p: NodeId| {
                    let mut out = std::collections::BTreeSet::new();
                    let mut stack = vec![p];
                    while let Some(c) = stack.pop() {
                        if ast.kind(c) == Kind::IdentPat && self.r.res_of(self.k as usize, self.f as usize, c).is_none() {
                            out.extend(ast.child(c, Kind::Name).map(|x| ast.token(x).ident_name()));
                        }
                        stack.extend(ast.children(c).iter().copied().filter(|&x| crate::lower::is_pattern(ast.kind(x)) || ast.kind(x) == Kind::FieldPat));
                    }
                    out
                };
                // (An alternative with a never pattern binds nothing that matters: `Ok(x) | Err(!)`.)
                let never = |p: NodeId| {
                    let mut stack = vec![p];
                    while let Some(c) = stack.pop() {
                        if ast.kind(c) == Kind::NeverPat {
                            return true;
                        }
                        stack.extend(ast.children(c).iter().copied());
                    }
                    false
                };
                let alts: Vec<NodeId> = kids.iter().copied().filter(|&p| !never(p)).collect();
                let first = alts.first().map(|&p| names(p));
                if alts.iter().skip(1).any(|&p| Some(names(p)) != first) {
                    self.report(n, ErrorKind::NotInAllPatterns);
                }
            }
            _ => {}
        }
        // (`dyn` and `impl` bounds name traits, not types.)
        self.above.push(n);
        for &c in kids {
            self.walk(c);
        }
        self.above.pop();
        match outer {
            Some(o) => self.labels = o,
            None => self.labels.truncate(mark),
        }
    }
}

/// Whether `t` is written out: nothing in it has yet to be worked out.
fn plain(tcx: &TyCtxt, t: Ty, depth: u32) -> bool {
    let all = |l| tcx.tys(l).into_iter().all(|x| plain(tcx, x, depth + 1));
    depth < 8
        && !tcx.has_error(t)
        && match tcx.kind(t) {
            TyKind::Bool | TyKind::Char | TyKind::Str | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Never | TyKind::Param(_) | TyKind::Foreign(_) => true,
            TyKind::Tuple(l) | TyKind::Adt(_, l) => all(l),
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) => plain(tcx, x, depth + 1),
            TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().all(|t| all(t.args) && t.bindings.iter().all(|b| plain(tcx, b.1, depth + 1))),
            TyKind::FnPtr(s) => {
                let sig = tcx.sig_of(s);
                all(sig.inputs) && plain(tcx, sig.output, depth + 1)
            }
            // (An array whose length is a number: any other is an
            // expression two signatures may write differently.)
            TyKind::Array(x, c) => matches!(tcx.const_of(c), crate::ty::Const::Value(_)) && plain(tcx, x, depth + 1),
            _ => false,
        }
}

/// Whether two types are made by different constructors (`Option<_>` and
/// `Result<_, _>`, a struct and an integer), whatever is inside them.
fn heads_differ(tcx: &TyCtxt, x: Ty, y: Ty) -> bool {
    let head = |t: Ty| -> Option<(u8, u32)> {
        Some(match tcx.kind(t) {
            TyKind::Adt(d, _) => (0, d.0),
            TyKind::Tuple(l) => (1, tcx.tys(l).len() as u32),
            TyKind::Ref(..) => (2, 0),
            TyKind::Ptr(..) => (3, 0),
            TyKind::Slice(_) => (4, 0),
            TyKind::Array(..) => (5, 0),
            TyKind::Str => (6, 0),
            TyKind::Bool => (7, 0),
            TyKind::Char => (8, 0),
            TyKind::Int(_) => (9, 0),
            TyKind::Uint(_) => (10, 0),
            TyKind::Float(_) => (11, 0),
            _ => return None,
        })
    };
    matches!((head(x), head(y)), (Some(a), Some(b)) if a != b)
}

/// A type with nothing left to find out about it.
fn written(tcx: &TyCtxt, t: Ty) -> bool {
    !tcx.has_infer(t) && plain(tcx, t, 0)
}

impl Session {
    /// Trait methods implemented with other parameter or result types.
    fn method_signatures<'s>(&self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, only: &[u32], out: &mut Vec<Diagnostic>) {
        let defs: FastMap<(u32, u32, NodeId), DefId> = r.defs.iter().enumerate().filter(|(_, d)| only.contains(&d.krate) && d.parent.is_some()).map(|(i, d)| ((d.krate, d.file, d.node), DefId(i as u32))).collect();
        for i in &tcx.impls {
            let def = &r.defs[i.def.0 as usize];
            let Some(tr) = &i.trait_ref else { continue };
            if !only.contains(&def.krate) || i.negative || tcx.has_error(i.self_ty) {
                continue;
            }
            let t = &r.defs[tr.def.0 as usize];
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            let other = &crates[t.krate as usize].files[t.file as usize].ast;
            let outer = tcx.all_params(tr.def);
            let mut given = vec![i.self_ty];
            given.extend(tcx.tys(tr.args));
            if outer.len() != given.len() {
                continue;
            }
            let theirs: FastMap<&str, DefId> = r
                .defs
                .iter()
                .enumerate()
                .filter(|(_, d)| d.krate == t.krate && d.file == t.file && other.children(t.node).contains(&d.node))
                .map(|(i, d)| (d.name, DefId(i as u32)))
                .collect();
            // (A trait above which is `Sized` is for types with a size.)
            let sized = tcx.traits.get(&tr.def).is_some_and(|x| x.supertraits.iter().any(|s| tcx.lang.get("sized") == Some(&s.def)));
            let said = ast.child(def.node, Kind::WhereClause).is_some_and(|w| ast.tokens_of(w).iter().any(|t| t.0 == "Sized"));
            if sized && !said && matches!(tcx.kind(i.self_ty), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_)) {
                let at = ast.children(def.node).iter().copied().filter(|&c| crate::lower::is_type(ast.kind(c))).last().unwrap_or(def.node);
                out.push(self.diagnostic_at(ast, at, def.krate, ErrorKind::SizeUnknown));
            }
            // A generic associated type's const parameters have the types the trait gives.
            for &m in ast.children(def.node) {
                if ast.kind(m) != Kind::TypeAlias {
                    continue;
                }
                let Some(&mine) = defs.get(&(def.krate, def.file, m)) else { continue };
                let Some(&their) = theirs.get(r.defs[mine.0 as usize].name) else { continue };
                let consts = |a: &Ast, n: NodeId| -> Vec<(NodeId, String)> {
                    a.child(n, Kind::Generics)
                        .map(|g| a.children(g).iter().copied().filter(|&p| a.kind(p) == Kind::ConstParam).map(|p| (p, a.children(p).iter().copied().find(|&t| crate::lower::is_type(a.kind(t))).map(|t| a.text(t).to_string()).unwrap_or_default())).collect())
                        .unwrap_or_default()
                };
                let (mine_c, their_c) = (consts(ast, m), consts(other, r.defs[their.0 as usize].node));
                if mine_c.len() == their_c.len()
                    && let Some(i) = mine_c.iter().zip(&their_c).position(|(a, b)| a.1 != b.1)
                {
                    out.push(self.diagnostic_at(ast, mine_c[i].0, def.krate, ErrorKind::MethodTypeDiffers));
                }
            }
            for &m in ast.children(def.node) {
                if ast.kind(m) != Kind::Fn {
                    continue;
                }
                let Some(&mine) = defs.get(&(def.krate, def.file, m)) else { continue };
                let Some(&their) = theirs.get(r.defs[mine.0 as usize].name) else { continue };
                let (Some(a), Some(b)) = (tcx.fn_sig[mine.0 as usize], tcx.fn_sig[their.0 as usize]) else { continue };
                let (a, b) = (tcx.sig_of(a), tcx.sig_of(b));
                let (own_a, own_b) = (tcx.generics[mine.0 as usize].own.len(), tcx.generics[their.0 as usize].own.len());
                let (ia, ib) = (tcx.tys(a.inputs), tcx.tys(b.inputs));
                let receiver = |a: &Ast, n: NodeId| a.child(n, Kind::Params).is_some_and(|p| a.child(p, Kind::SelfParam).is_some());
                if own_a != own_b || ia.len() != ib.len() || receiver(ast, m) != receiver(other, r.defs[their.0 as usize].node) {
                    continue;
                }
                let mut params = outer.clone();
                params.extend(&tcx.generics[their.0 as usize].own);
                let mut args = given.clone();
                let identity = tcx.tys(tcx.identity_args(mine));
                args.extend(&identity[identity.len() - own_a..]);
                if params.len() != args.len() {
                    continue;
                }
                let differs = |x: Ty, y: Ty| {
                    let y = crate::ty::collect::subst(tcx, y, &params, &args);
                    x != y && (plain(tcx, x, 0) && plain(tcx, y, 0) || heads_differ(tcx, x, y))
                };
                let written: Vec<NodeId> = ast.child(m, Kind::Params).map(|p| ast.children(p).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::Param | Kind::SelfParam)).collect()).unwrap_or_default();
                let at = ia.iter().zip(&ib).position(|(&x, &y)| differs(x, y)).and_then(|n| written.get(n).copied()).or_else(|| differs(a.output, b.output).then(|| ast.child(m, Kind::RetType).unwrap_or(m)));
                let at = at.or_else(|| (a.unsafety != b.unsafety || a.abi != b.abi).then_some(m));
                if let Some(at) = at {
                    out.push(self.diagnostic_at(ast, at, def.krate, ErrorKind::MethodTypeDiffers));
                }
            }
        }
    }

    /// What the crates `only` write where, or as, they may not.
    pub fn form_diagnostics<'s>(&self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, res: &TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for &k in only {
            let mut features = FastSet::default();
            if let Some(file) = crates[k as usize].files.first() {
                let ast = &file.ast;
                for &a in ast.children(ast.root) {
                    if ast.kind(a) == Kind::InnerAttribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == "feature") {
                        features.extend(ast.tokens_of(a).iter().map(|t| t.0));
                    }
                }
            }
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let mut w = Walk { session: self, tcx, r, crates, res, ast: &file.ast, k, f: f as u32, edition: crates[k as usize].edition, features: &features, above: Vec::new(), labels: Vec::new(), shadowed: FastSet::default(), out: Vec::new() };
                w.walk(file.ast.root);
                w.imports();
                out.append(&mut w.out);
            }
        }
        // A `#[test]` function gives what `Termination` is implemented for: `()`, `Result<(), E>`, not `f32`.
        for (i, def) in r.defs.iter().enumerate() {
            if def.kind != DefKind::Fn || !only.contains(&def.krate) {
                continue;
            }
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            if ast.kind(def.node) != Kind::Fn || !has_attribute(ast, def.node, "test") {
                continue;
            }
            let Some(sig) = tcx.fn_sig[i] else { continue };
            let mut ret = tcx.sig_of(sig).output;
            if let TyKind::Adt(a, args) = tcx.kind(ret)
                && r.defs[a.0 as usize].name == "Result"
                && let Some(&ok) = tcx.tys(args).first()
            {
                ret = ok;
            }
            if matches!(tcx.kind(ret), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Str) {
                let at = ast.child(def.node, Kind::Name).unwrap_or(def.node);
                out.push(self.diagnostic_at(ast, at, def.krate, ErrorKind::TraitNotImplemented));
            }
        }
        self.method_signatures(crates, r, tcx, only, &mut out);
        // Methods two inherent impls of one type both have.
        let mut seen: FastMap<(Ty, &str), (u32, u32, NodeId)> = FastMap::default();
        for i in &tcx.impls {
            let def = &r.defs[i.def.0 as usize];
            if i.trait_ref.is_some() || !only.contains(&def.krate) || tcx.has_error(i.self_ty) {
                continue;
            }
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            let mut here = FastSet::default();
            for &m in ast.children(def.node) {
                if !matches!(ast.kind(m), Kind::Fn | Kind::Const) {
                    continue;
                }
                let Some(name) = ast.child(m, Kind::Name) else { continue };
                let text = ast.token(name).ident_name();
                if let Some(&(k, f, first)) = seen.get(&(i.self_ty, text))
                    && !here.contains(text)
                {
                    out.push(self.diagnostic_at(&crates[k as usize].files[f as usize].ast, first, k, ErrorKind::TwoImplsDefine));
                }
                here.insert(text);
                seen.entry((i.self_ty, text)).or_insert((def.krate, def.file, name));
            }
        }
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col, a.code).cmp(&(b.krate, &b.file, b.line, b.col, b.code)));
        out.dedup();
        out
    }
}
