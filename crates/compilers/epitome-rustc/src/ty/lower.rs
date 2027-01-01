//! Turning types written in the source into `Ty`s.
//!
//! A path type's meaning comes from name resolution (`Resolver::res_of`):
//! a struct, enum or union with its generic arguments (missing ones take
//! their defaults); a type alias, expanded; a primitive; a generic
//! parameter; `Self`. A path that went past a type (`T::Item`, `Self::Item`,
//! `<T as Tr>::Item`) is an associated type of a trait that bounds the type:
//! a projection.

use crate::error::ErrorKind;
use super::{Abi, FloatTy, IntTy, UintTy};
use super::{Const, DynData, FnSig, Mutbl, OpaqueDef, ParamId, TraitRef, Ty, TyCtxt, TyKind};
use crate::ast::{Ast, Kind, NodeId};
use crate::hash::FastSet;
use crate::resolve::{DefId, DefKind, Ns, Res, Resolver};
use crate::session::ParsedCrate;

/// Where a node is: crate, file, node.
pub(crate) type At = (u32, u32, NodeId);

thread_local!(
    /// The type node being lowered, for where an error is.
    static LAST: std::cell::Cell<Option<NodeId>> = const { std::cell::Cell::new(None) }
);

/// What lowering needs to know besides the tree.
pub(crate) struct Env<'c, 's> {
    pub r: &'c Resolver<'s>,
    pub crates: &'c [ParsedCrate<'s>],
}

impl<'c, 's> Env<'c, 's> {
    pub fn ast(&self, k: u32, file: u32) -> &'c Ast<'s> {
        &self.crates[k as usize].files[file as usize].ast
    }

    pub fn at_of(&self, d: DefId) -> At {
        let def = &self.r.defs[d.0 as usize];
        (def.krate, def.file, def.node)
    }
}

/// Lowering types in one place: an item of one file.
pub(crate) struct Lower<'l, 'c, 's> {
    pub tcx: &'l TyCtxt<'s>,
    pub env: &'l Env<'c, 's>,
    /// Aliases being expanded, to stop a cycle.
    pub expanding: FastSet<DefId>,
    /// `Self` of an impl whose header is being lowered (its trait may name
    /// `Self`), before it is in `Env::self_ty`.
    pub impl_self: Option<(At, Ty)>,
    /// In a body, `_` is a hole for inference (`Infer(u32::MAX)`, which
    /// the checker replaces); in a signature it is an error.
    pub holes: bool,
    pub k: u32,
    pub file: u32,
    /// The item whose signature this is (for `impl Trait`).
    pub owner: DefId,
    /// Whether a type came out as an error.
    pub failed: bool,
}

impl<'l, 'c, 's> Lower<'l, 'c, 's> {
    fn ast(&self) -> &'c Ast<'s> {
        self.env.ast(self.k, self.file)
    }

    fn err(&mut self, why: ErrorKind) -> Ty {
        self.failed = true;
        if matches!(why, ErrorKind::AssocTypeNotInBounds | ErrorKind::AssocTypeNotInTrait) {
            self.unfound(why.clone());
        }
        self.tcx.note_error(why);
        self.tcx.error()
    }

    fn res(&self, path: NodeId) -> Option<&'c Res> {
        let r: &'c Resolver<'s> = self.env.r;
        r.res_of(self.k as usize, self.file as usize, path)
    }

    /// The type a type node stands for.
    fn unfound(&mut self, why: ErrorKind) {
        if let Some(n) = LAST.get() {
            self.tcx.unfound.lock().unwrap().push((self.k, self.file, n, why));
        }
    }

    pub fn ty(&mut self, n: NodeId) -> Ty {
        LAST.set(Some(n));
        let ast = self.ast();
        let kids: Vec<NodeId> = ast.children(n).to_vec();
        match ast.kind(n) {
            Kind::PathType => match kids.first() {
                Some(&p) => self.path_ty(p),
                None => self.err(ErrorKind::EmptyPathType),
            },
            Kind::RefType => {
                let keyword = |k: &str| kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == k);
                let mutbl = if keyword("mut") { Mutbl::Mut } else { Mutbl::Not };
                let inner = *kids.last().unwrap();
                let t = self.ty(inner);
                let r = self.tcx.mk(TyKind::Ref(mutbl, t));
                if keyword("pin") { self.tcx.pin(r) } else { r }
            }
            Kind::PtrType => {
                let mutbl = if ast.token(kids[0]).0 == "mut" { Mutbl::Mut } else { Mutbl::Not };
                let t = self.ty(kids[1]);
                self.tcx.mk(TyKind::Ptr(mutbl, t))
            }
            Kind::ArrayType => {
                let t = self.ty(kids[0]);
                let c = self.konst(kids[1]);
                self.tcx.mk(TyKind::Array(t, c))
            }
            Kind::SliceType => {
                let t = self.ty(kids[0]);
                self.tcx.mk(TyKind::Slice(t))
            }
            Kind::TupleType => {
                let tys = kids.iter().map(|&c| self.ty(c)).collect();
                let l = self.tcx.list(tys);
                self.tcx.mk(TyKind::Tuple(l))
            }
            Kind::ParenType => self.ty(kids[0]),
            Kind::PatternType => {
                let t = self.ty(kids[0]);
                let pat: String = ast.text(kids[1]).chars().filter(|c| !c.is_whitespace()).collect();
                // (Bounds of the other kind than the base type are said by `item_diagnostics`.)
                let bounds: Vec<&str> = pat.split("..").map(|b| b.trim_start_matches('=')).filter(|b| !b.is_empty()).collect();
                let wrong = match self.tcx.kind(t) {
                    TyKind::Int(_) | TyKind::Uint(_) => bounds.iter().any(|b| b.starts_with('\'')),
                    TyKind::Char => bounds.iter().any(|b| b.starts_with(|c: char| c.is_ascii_digit())),
                    _ => false,
                };
                if wrong {
                    return self.tcx.error();
                }
                match pattern_range(self.tcx.kind(t), &pat) {
                    Some((start, end)) => {
                        let (s, e) = (self.tcx.konst(Const::Value(start)), self.tcx.konst(Const::Value(end)));
                        self.tcx.mk(TyKind::Pat(t, s, e))
                    }
                    // (Of a type parameter: a type of its own, which no other type is, as `impl<T> Tr for T` would have it.)
                    None if matches!(self.tcx.kind(t), TyKind::Param(_)) => {
                        let e = self.tcx.konst(Const::Error);
                        self.tcx.mk(TyKind::Pat(t, e, e))
                    }
                    // A pattern we do not follow: no niche, just the type.
                    None => t,
                }
            }
            Kind::NeverType => self.tcx.mk(TyKind::Never),
            Kind::InferType if self.holes => self.tcx.mk(TyKind::Infer(u32::MAX)),
            Kind::InferType => self.err(ErrorKind::InferInSignature),
            // (E0516 is reported where the body is borrow checked.)
            Kind::TypeofType if self.holes => self.tcx.mk(TyKind::Infer(u32::MAX)),
            Kind::TypeofType => self.tcx.error(),
            Kind::FnPtrType => self.fn_ptr(n),
            // In a parameter's type: the parameter it stands for.
            Kind::ImplTraitType if let Some(&p) = self.tcx.param_at.get(&(self.k, self.file, n)) => self.tcx.mk(TyKind::Param(p)),
            Kind::ImplTraitType => {
                let bounds = kids.first().map(|&b| self.bounds(b)).unwrap_or_default();
                let neg_bounds = kids.first().map(|&b| self.neg_bounds(b).into_iter().map(|t| t.def).collect()).unwrap_or_default();
                let ast = self.ast();
                let maybe_sized = kids.first().is_some_and(|&b| {
                    ast.children(b).iter().any(|&tb| ast.kind(tb) == Kind::TraitBound && ast.children(tb).first().is_some_and(|&o| ast.kind(o) == Kind::Op && ast.token(o).0 == "?"))
                });
                let mut const_bounds = Vec::new();
                if let Some(&b) = kids.first() {
                    for &tb in self.ast().children(b).to_vec().iter() {
                        let ast = self.ast();
                        if ast.kind(tb) != Kind::TraitBound {
                            continue;
                        }
                        let always = ast.children(tb).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.text_is(c, "const"));
                        let maybe = ast.children(tb).iter().any(|&c| ast.kind(c) == Kind::Keyword && (ast.text_is(c, "[const]") || ast.text_is(c, "~const")));
                        if (always || maybe)
                            && let Some(path) = ast.child(tb, Kind::Path)
                            && let Some(t) = self.trait_ref(path)
                        {
                            const_bounds.push((t.def, always));
                        }
                    }
                }
                let def = OpaqueDef { owner: self.owner, bounds, neg_bounds, maybe_sized, const_bounds };
                let id = match self.tcx.pending_opaque(self.owner) {
                    Some((id, at)) if at == n => {
                        self.tcx.fill_opaque(id, def);
                        id
                    }
                    _ => self.tcx.new_opaque(def),
                };
                self.tcx.mk(TyKind::Opaque(id, self.tcx.identity_args(self.owner)))
            }
            Kind::DynTraitType => {
                let b = kids.iter().copied().find(|&c| ast.kind(c) == Kind::Bounds);
                let mut traits = b.map(|b| self.bounds(b)).unwrap_or_default();
                traits = self.expand_aliases(traits, 0);
                // (`dyn PointeeSized` names no trait an object could have.)
                let pointee = self.tcx.lang.get("pointee_sized").copied();
                if traits.is_empty() || pointee.is_some() && traits.iter().all(|t| Some(t.def) == pointee) {
                    return self.err(ErrorKind::DynWithoutTrait);
                }
                // The principal trait first, then the auto traits in order
                // of definition: `dyn Send + FnOnce()` is `dyn FnOnce() +
                // Send`.
                let auto = |t: &crate::ty::TraitRef| {
                    let def = &self.env.r.defs[t.def.0 as usize];
                    let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                    ast.children(def.node).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "auto")
                };
                traits.sort_by_key(|t| if auto(t) { (1, t.def.0) } else { (0, 0) });
                let d = self.tcx.dyn_(DynData { traits });
                self.tcx.mk(TyKind::Dyn(d))
            }
            Kind::TypeMacro => self.err(ErrorKind::MacroInType),
            // Lifetimes are not kept: the type it binds.
            Kind::UnsafeBinderType => {
                let inner = self.ty(*kids.last().unwrap());
                if !self.tcx.has_infer(inner) && !self.tcx.has_error(inner) {
                    self.tcx.binder_uses.lock().unwrap().insert((self.k, self.file, n), (self.owner, inner));
                }
                inner
            }
            Kind::BuiltinType => {
                // `field_of(T, f)`: `FieldRepresentingType<T, VARIANT, FIELD>`.
                let t = self.ty(kids[1]);
                let path = field_path(&ast.text(kids[2]));
                let Some((v, f)) = self.tcx.field_index(t, &path) else { return self.err(ErrorKind::FieldOfNotFound) };
                self.tcx.field_of_uses.lock().unwrap().insert((self.k, self.file, n), (t, path.clone()));
                let Some(&frt) = self.tcx.lang.get("field_representing_type") else { return self.err(ErrorKind::NoFieldRepresentingType) };
                let c = |cx: &mut Self, x: u32| {
                    let k = cx.tcx.konst(Const::Value(x as u128));
                    cx.tcx.mk(TyKind::ConstArg(k))
                };
                let (v, f) = (c(self, v), c(self, f as u32));
                let args = self.tcx.list(vec![t, v, f]);
                self.tcx.mk(TyKind::Adt(frt, args))
            }
            _ => self.err(ErrorKind::NotAType),
        }
    }

    /// Whether `e` is `<P as Trait>::NAME` for a primitive `P` that no impl
    /// of the (local) trait could cover.
    fn unimplemented_qualified(&mut self, e: NodeId) -> bool {
        let ast = self.ast();
        let Some(path) = ast.children(e).first().copied().filter(|&p| ast.kind(p) == Kind::Path) else { return false };
        let Some(q) = ast.child(path, Kind::QSelf) else { return false };
        let qk = ast.children(q).to_vec();
        let Some(&tr) = qk.get(1) else { return false };
        let Some(&tp) = ast.children(tr).first() else { return false };
        let self_ty = self.ty(qk[0]);
        // (A self type that was not found: said, and no constant to be mismatched.)
        if self.tcx.has_error(self_ty) {
            return true;
        }
        if !matches!(self.tcx.kind(self_ty), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Bool | TyKind::Char | TyKind::Float(_) | TyKind::Str) {
            return false;
        }
        let Some(t) = self.trait_ref(tp) else { return false };
        let tcx = self.tcx;
        self.env.r.defs[t.def.0 as usize].kind == DefKind::Trait
            && tcx.impls.iter().all(|i| {
                i.trait_ref.as_ref().is_none_or(|r| r.def != t.def)
                    || !matches!(tcx.kind(i.self_ty), TyKind::Param(_) | TyKind::Projection(..) | TyKind::Opaque(..) | TyKind::Error)
                        && i.self_ty != self_ty
            })
    }

    /// A constant in a type: an array length.
    pub fn konst(&mut self, e: NodeId) -> super::ConstId {
        let c = self.konst_raw(e);
        // With `generic_const_exprs` an arithmetic expression is an anonymous
        // constant that carries the substitutions of the item it is in, used
        // or not (`fn f<T>() -> [u8; 6 + 1]` is not `[u8; 7]` while `T` is
        // unknown, and `T` cannot be the type holding it).
        let ast = self.ast();
        if ast.kind(e) == Kind::Binary && matches!(self.tcx.const_of(c), Const::Value(_) | Const::Bin(..)) && self.gce() {
            let args = self.tcx.identity_args(self.owner);
            if !self.tcx.tys(args).is_empty() {
                return self.tcx.konst(Const::Unev(c, args));
            }
        }
        c
    }

    /// What is wrong with a path used as a constant that names a generic
    /// type or a trait without saying their arguments (`Struct::N`).
    fn bare_path_const(&self, e: NodeId) -> Option<ErrorKind> {
        let ast = self.ast();
        let p = *ast.children(e).first()?;
        if ast.text(p).contains(['<', ' ']) {
            return None;
        }
        let (base, partial) = match self.res(p)? {
            Res::Partial(b, n) => (&**b, *n),
            r => (r, 0),
        };
        let Res::Def(d) = base else { return None };
        let def = &self.env.r.defs[d.0 as usize];
        // A variant of a generic enum (`None`), its arguments not said.
        if def.kind == DefKind::Variant
            && partial == 0
            && let Some(en) = def.parent.and_then(|m| self.env.r.modules[m.0 as usize].def)
        {
            let ed = &self.env.r.defs[en.0 as usize];
            let da = self.env.ast(ed.krate, ed.file);
            let generic = da.child(ed.node, Kind::Generics).is_some_and(|g| da.children(g).iter().any(|&c| matches!(da.kind(c), Kind::TypeParam | Kind::ConstParam)));
            return generic.then_some(ErrorKind::MissingGenericArg);
        }
        // `Tr::N`, resolved at once to the trait's constant: whose `Self`?
        if def.kind == DefKind::AssocConst
            && partial == 0
            && !ast.text(p).starts_with("Self")
            && def.parent.and_then(|m| self.env.r.modules[m.0 as usize].def).is_some_and(|t| self.env.r.defs[t.0 as usize].kind == DefKind::Trait)
        {
            return Some(ErrorKind::AmbiguousAssoc);
        }
        match def.kind {
            DefKind::Struct | DefKind::Enum | DefKind::Union => {
                let da = self.env.ast(def.krate, def.file);
                let generic = da.child(def.node, Kind::Generics).is_some_and(|g| da.children(g).iter().any(|&c| matches!(da.kind(c), Kind::TypeParam | Kind::ConstParam) || partial == 0 && da.kind(c) == Kind::LifetimeParam));
                // `S::N` of an inherent impl, with `min_generic_const_args`, is an inherent
                // associated item: gated.
                let inherent = partial == 1 && ast.text(p).matches("::").count() == 1 && self.has_feature("min_generic_const_args") && !self.has_feature("inherent_associated_types");
                generic.then_some(ErrorKind::MissingGenericArg).or(inherent.then_some(ErrorKind::Unstable))
            }
            DefKind::Trait if partial == 1 || ast.text(p).contains("::") => Some(ErrorKind::AmbiguousAssoc),
            _ => None,
        }
    }

    /// Whether the crate has `#![feature(generic_const_exprs)]`.
    fn gce(&self) -> bool {
        self.has_feature("generic_const_exprs")
    }

    fn has_feature(&self, name: &str) -> bool {
        self.env.crates[self.k as usize].files.first().is_some_and(|f| {
            f.ast.children(f.ast.root).iter().any(|&a| f.ast.kind(a) == Kind::InnerAttribute && f.ast.text(a).contains(name))
        })
    }

    /// With `min_generic_const_args`: a constant that is a projection of a
    /// generic type (`T::N`, `<G<N> as Tr>::N`), or an aggregate of one
    /// (`[<u8 as Tr>::N]`), is not evaluated here: it is known by its text.
    fn projection_const(&mut self, e: NodeId, aggregate: bool) -> bool {
        let ast = self.ast();
        if !(self.has_feature("min_generic_const_args") || self.has_feature("generic_const_args")) {
            return false;
        }
        match ast.kind(e) {
            Kind::PathExpr => {
                let Some(&p) = ast.children(e).first() else { return false };
                ast.child(p, Kind::QSelf).is_some() && (aggregate || self.deep_generic(e))
                    || matches!(self.res(p), Some(Res::Partial(b, _)) if matches!(**b, Res::Generic(_)))
            }
            Kind::Array | Kind::Tuple => ast.children(e).to_vec().into_iter().any(|c| self.projection_const(c, true)),
            _ => false,
        }
    }

    fn konst_raw(&mut self, e: NodeId) -> super::ConstId {
        let ast = self.ast();
        let c = match ast.kind(e) {
            // `true` and `false`, and a `char`, are values too.
            Kind::Literal if matches!(ast.token(e).0, "true" | "false") => Const::Value((ast.token(e).0 == "true") as u128),
            Kind::Literal if ast.token(e).0.len() >= 3 && ast.token(e).0.starts_with('\'') && ast.token(e).0.ends_with('\'') && ast.token(e).0.chars().count() == 3 => {
                Const::Value(ast.token(e).0.chars().nth(1).map_or(0, |c| c as u128))
            }
            Kind::Literal if ast.token(e).0.starts_with(['"', 'b']) && ast.token(e).0.contains('"') && let Some(h) = literal_hash(ast.token(e).0) => Const::Lit(h),
            Kind::Literal => {
                let t = ast.token(e).0;
                let digits: String = t
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit() || *c == '_' || *c == 'x')
                    .filter(|&c| c != '_')
                    .collect();
                let v = if let Some(h) = digits.strip_prefix("0x") {
                    u128::from_str_radix(h, 16).ok()
                } else {
                    digits.parse().ok()
                };
                // (A float is no length.)
                v.filter(|_| !t.contains('.')).map_or(Const::Expr(self.k, self.file, e), Const::Value)
            }
            // `<i32 as Foo>::ID` where nothing could implement `Foo` for
            // `i32`: no constant, and no more errors from what uses it.
            Kind::PathExpr if self.unimplemented_qualified(e) => Const::Error,
            // `C` (a struct with parameters) or `Struct::N` where a constant is
            // wanted, with its generic arguments left out; `Tr::N` of a trait,
            // whose `Self` is not said.
            Kind::PathExpr if let Some(why) = self.bare_path_const(e) => {
                self.tcx.unfound.lock().unwrap().push((self.k, self.file, e, why));
                Const::Error
            }
            Kind::PathExpr if let Some(v) = self.fold(e) => Const::Value(v),
            Kind::PathExpr | Kind::Array | Kind::Tuple if self.projection_const(e, false) => Const::Lit(hash_of(&self.projection_key(e)) | 1 << 63),
            Kind::PathExpr => match ast.children(e).first().and_then(|&p| self.res(p)) {
                Some(Res::Generic(n)) => match self.tcx.param_at.get(&(self.k, self.file, *n)) {
                    Some(&p) => Const::Param(p),
                    None => Const::Expr(self.k, self.file, e),
                },
                _ => Const::Expr(self.k, self.file, e),
            },
            Kind::Block if ast.children(e).len() == 1 => return self.konst(ast.children(e)[0]),
            // Arithmetic on literals (`[T; (32 - 1)]` in the array impls
            // `core` makes by macro) is a value, so that impls for other
            // lengths do not match.
            Kind::Paren | Kind::Binary if let Some(v) = self.fold(e) => Const::Value(v),
            Kind::Paren if ast.children(e).len() == 1 => return self.konst(ast.children(e)[0]),
            // `N + 1`: arithmetic on a parameter, compared by structure.
            Kind::Binary if ast.children(e).len() == 3 && bin_op(&ast.text(ast.children(e)[1])).is_some() => {
                let kids = ast.children(e).to_vec();
                let op = bin_op(&ast.text(kids[1])).unwrap();
                let (a, b) = (self.konst_raw(kids[0]), self.konst_raw(kids[2]));
                let ok = |c| matches!(self.tcx.const_of(c), Const::Value(_) | Const::Param(_) | Const::Bin(..) | Const::SizeOf(_));
                if ok(a) && ok(b) { Const::Bin(op, a, b) } else { Const::Expr(self.k, self.file, e) }
            }
            // `size_of::<T>()` (`mem::size_of`, the intrinsic).
            Kind::Call if let Some(t) = self.size_of_arg(e) => Const::SizeOf(t),
            _ if let Some(h) = literal_hash(&ast.text(e)) => Const::Lit(h),
            // `[N]`: an aggregate of a parameter differs from one of other
            // text, as one of literals does.
            Kind::Array | Kind::Tuple if self.names_generic(e) => Const::Lit(hash_of(&ast.text(e).split_whitespace().collect::<String>())),
            _ => Const::Expr(self.k, self.file, e),
        };
        self.tcx.konst(c)
    }

    /// What names a projection constant: its self type and name (`T::N` is
    /// `<T as Tr>::N`), or the text of an aggregate.
    fn projection_key(&self, e: NodeId) -> String {
        let ast = self.ast();
        let squash = |n: NodeId| ast.text(n).split_whitespace().collect::<String>();
        if ast.kind(e) == Kind::PathExpr
            && let Some(&p) = ast.children(e).first()
        {
            let segs: Vec<NodeId> = ast.children(p).iter().copied().filter(|&c| ast.kind(c) == Kind::Segment).collect();
            if let Some(&last) = segs.last() {
                let name = ast.child(last, Kind::Name).map(squash).unwrap_or_default();
                if let Some(q) = ast.child(p, Kind::QSelf)
                    && let Some(&t) = ast.children(q).first()
                {
                    return format!("{}::{name}", squash(t));
                }
                if segs.len() == 2 {
                    return format!("{}::{name}", ast.child(segs[0], Kind::Name).map(squash).unwrap_or_default());
                }
            }
        }
        squash(e)
    }

    /// Whether a generic parameter is named anywhere in an expression.
    fn deep_generic(&mut self, e: NodeId) -> bool {
        if matches!(self.res(e), Some(Res::Generic(_))) {
            return true;
        }
        self.ast().children(e).to_vec().into_iter().any(|c| self.deep_generic(c))
    }

    /// Whether an expression names a generic parameter.
    fn names_generic(&mut self, e: NodeId) -> bool {
        let ast = self.ast();
        if ast.kind(e) == Kind::PathExpr {
            return matches!(ast.children(e).first().and_then(|&p| self.res(p)), Some(Res::Generic(_)));
        }
        ast.children(e).to_vec().into_iter().any(|c| self.names_generic(c))
    }

    /// The value of literals joined by `+`, `-` and `*` (and parentheses).
    fn fold(&mut self, e: NodeId) -> Option<u128> {
        let ast = self.ast();
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Literal => {
                let t = ast.token(e).0;
                if t.contains('.') {
                    return None;
                }
                let digits: String = t.chars().take_while(|c| c.is_ascii_digit() || *c == '_').filter(|&c| c != '_').collect();
                digits.parse().ok()
            }
            Kind::Paren | Kind::Block if kids.len() == 1 => self.fold(kids[0]),
            Kind::Binary if kids.len() == 3 => {
                let (x, y) = (self.fold(kids[0])?, self.fold(kids[2])?);
                super::collect::bin_value(bin_op(&ast.text(kids[1]))?, x, y)
            }
            // `usize::MAX`.
            Kind::PathExpr => match ast.text(e).as_str() {
                "u8::MAX" => Some(u8::MAX as u128),
                "u16::MAX" => Some(u16::MAX as u128),
                "u32::MAX" => Some(u32::MAX as u128),
                "u64::MAX" | "usize::MAX" => Some(u64::MAX as u128),
                "u128::MAX" => Some(u128::MAX),
                _ => None,
            },
            _ => None,
        }
    }

    /// `T` of a call `size_of::<T>()` (of `core::mem`'s, or the
    /// intrinsic), with no arguments.
    fn size_of_arg(&mut self, call: NodeId) -> Option<Ty> {
        let ast = self.ast();
        let kids = ast.children(call);
        let callee = *kids.first()?;
        if ast.kind(callee) != Kind::PathExpr || kids.iter().skip(1).any(|&a| !ast.children(a).is_empty()) {
            return None;
        }
        let path = *ast.children(callee).first()?;
        let Some(Res::Def(d)) = self.res(path) else { return None };
        let def = &self.env.r.defs[d.0 as usize];
        if def.name != "size_of" || def.kind != DefKind::Fn {
            return None;
        }
        let seg = ast.children(path).iter().rev().copied().find(|&s| ast.kind(s) == Kind::Segment)?;
        let g = ast.child(seg, Kind::GenericArgs)?;
        let [t] = ast.children(g) else { return None };
        Some(self.ty(*t))
    }

    fn fn_ptr(&mut self, n: NodeId) -> Ty {
        let ast = self.ast();
        let mut inputs = Vec::new();
        let mut output = None;
        let mut variadic = false;
        let mut unsafety = false;
        let mut abi = Abi::Rust;
        let mut splat: Option<u16> = None;
        for &c in ast.children(n) {
            match ast.kind(c) {
                Kind::Keyword if ast.token(c).0 == "unsafe" => unsafety = true,
                Kind::Keyword if ast.token(c).0 == "extern" => abi = Abi::C,
                Kind::Abi => abi = Abi::named(crate::cfg::string_value(ast.token(c).0)),
                Kind::Params => {
                    for &p in ast.children(c) {
                        match ast.kind(p) {
                            Kind::Variadic => variadic = true,
                            Kind::Param => {
                                let t = *ast.children(p).last().unwrap();
                                if ast.children(p).iter().any(|&a| ast.kind(a) == Kind::Attribute && ast.text(a).contains("rustc_splat")) {
                                    splat = Some(inputs.len() as u16);
                                }
                                inputs.push(self.ty(t));
                            }
                            _ => {}
                        }
                    }
                }
                Kind::RetType => output = Some(self.ty(ast.children(c)[0])),
                _ => {}
            }
        }
        let output = output.unwrap_or_else(|| self.tcx.unit());
        let inputs = self.tcx.list(inputs);
        let s = self.tcx.sig(FnSig { inputs, output, unsafety, variadic, abi, splat });
        self.tcx.mk(TyKind::FnPtr(s))
    }

    /// The type a path in a type stands for.
    pub fn path_ty(&mut self, path: NodeId) -> Ty {
        let ast = self.ast();
        if let Some(q) = ast.child(path, Kind::QSelf) {
            return self.qualified(path, q);
        }
        let Some(res) = self.res(path) else {
            let first =
                ast.children(path).iter().find(|&&s| ast.kind(s) == Kind::Segment).map_or("", |&s| ast.token(s).0);
            return self.err(ErrorKind::UnresolvedTypePath(first.to_string()));
        };
        let last = ast.children(path).iter().rev().copied().find(|&s| ast.kind(s) == Kind::Segment);
        match res {
            Res::Def(d) => {
                let d = *d;
                match self.env.r.defs[d.0 as usize].kind {
                    DefKind::Struct | DefKind::Enum | DefKind::Union => {
                        let args = self.args(d, last);
                        self.tcx.mk(TyKind::Adt(d, args))
                    }
                    DefKind::TypeAlias => {
                        let target = super::collect::alias_ty(self.tcx, self.env, &mut self.expanding, d);
                        let args = self.args(d, last);
                        let args = self.tcx.tys(args);
                        let params = self.tcx.all_params(d);
                        // `Alias<()>` of `type Alias<T> = T where String: From<T>`: judged with the item, where the alias is checked.
                        if self.tcx.predicates[d.0 as usize].iter().any(|p| matches!(p, super::Pred::Trait(..)))
                            && params.len() == args.len()
                            && !args.iter().any(|&x| self.tcx.has_infer(x) || self.tcx.has_error(x))
                        {
                            self.tcx.alias_uses.lock().unwrap().insert((self.k, self.file, path), (self.owner, d, args.to_vec()));
                        }
                        super::collect::subst(self.tcx, target, &params, &args)
                    }
                    DefKind::Trait | DefKind::TraitAlias => {
                        // A bare trait as a type, from before `dyn`.
                        match self.trait_ref(path) {
                            Some(t) => {
                                let d = self.tcx.dyn_(DynData { traits: vec![t] });
                                self.tcx.mk(TyKind::Dyn(d))
                            }
                            None => self.err(ErrorKind::BadTraitObject),
                        }
                    }
                    DefKind::ForeignType => self.tcx.mk(TyKind::Foreign(d)),
                    DefKind::Const | DefKind::AssocConst => {
                        let c = self.tcx.konst(Const::Expr(self.k, self.file, path));
                        self.tcx.mk(TyKind::ConstArg(c))
                    }
                    DefKind::AssocType => {
                        // `Self::A` in an impl whose own type was already
                        // reported (`impl<T> Local {`) says nothing more.
                        let first = ast.children(path).iter().find(|&&s| ast.kind(s) == Kind::Segment).map_or("", |&s| ast.token(s).0);
                        let imp = self.tcx.generics.get(self.owner.0 as usize).and_then(|g| g.parent).unwrap_or(self.owner);
                        let bad_self = first == "Self" && self.tcx.impls.iter().any(|i| i.def == imp && self.tcx.has_error(i.self_ty));
                        if bad_self {
                            self.failed = true;
                            self.tcx.error()
                        } else {
                            self.err(ErrorKind::AssocTypeWithoutSelf)
                        }
                    }
                    other => self.err(ErrorKind::PathKindInType(format!("{other:?}"))),
                }
            }
            Res::PrimTy(p) => prim(self.tcx, p),
            Res::Generic(n) => match self.tcx.param_at.get(&(self.k, self.file, *n)) {
                Some(&p) => {
                    if self.tcx.params[p.0 as usize].is_const {
                        let c = self.tcx.konst(Const::Param(p));
                        self.tcx.mk(TyKind::ConstArg(c))
                    } else {
                        self.tcx.mk(TyKind::Param(p))
                    }
                }
                None => self.err(ErrorKind::GenericParamNotFound),
            },
            Res::SelfTy(f, n) => match self.self_ty_at(&(self.k, *f, *n)) {
                Some(t) => t,
                None => {
                    let what = self
                        .tcx
                        .def_at
                        .get(&(self.k, *f, *n))
                        .map(|d| format!("{:?}", self.env.r.defs[d.0 as usize].kind));
                    let node_kind = format!("{:?}", self.env.ast(self.k, *f).kind(*n));
                    self.err(ErrorKind::SelfHereNoTypeAt { def: what.unwrap_or_default(), node: node_kind })
                }
            },
            Res::Partial(base, rest) if *rest == 1 => {
                let name = last.map_or("", |s| ast.token(s).0);
                // `Foo::Bar` (`inherent_associated_types`): a type of one
                // of `Foo`'s inherent impls.
                if let Res::Def(d) = &**base
                    && matches!(self.env.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
                {
                    let segs: Vec<NodeId> =
                        ast.children(path).iter().copied().filter(|&s| ast.kind(s) == Kind::Segment).collect();
                    let prev = segs.len().checked_sub(2).map(|i| segs[i]);
                    let args = self.args(*d, prev);
                    let bt = self.tcx.mk(TyKind::Adt(*d, args));
                    if let Some(t) = self.inherent_assoc(bt, *d, name, last, path) {
                        return t;
                    }
                    // Some inherent impl of it has such a type, but none for these arguments.
                    if self.defines_inherent(*d, name) {
                        self.unfound(ErrorKind::AssocTypeNotFound);
                        return self.err(ErrorKind::AssocTypeNotFound);
                    }
                }
                // `Self::Ty` where `Self` is a type with an inherent associated type of that name: that one comes first.
                if let Res::SelfTy(f, n) = &**base
                    && let Some(st) = self.self_ty_at(&(self.k, *f, *n))
                    && let TyKind::Adt(d, _) = self.tcx.kind(st)
                    && self.has_feature("inherent_associated_types")
                    && let Some(t) = self.inherent_assoc(st, d, name, last, path)
                {
                    return t;
                }
                // (The impl's own has its arguments already: `T::R<'a>`
                // as `Self::F` is not `R` written without `'a`.)
                if let Some(t) = self.own_impl_assoc(base, name, last) {
                    return t;
                }
                let t = self.assoc_of(base, name, last);
                self.gat_args(t, last)
            }
            Res::Partial(..) => self.err(ErrorKind::AssocPathSegments),
            Res::Local(_) => self.err(ErrorKind::LocalInType),
        }
    }

    /// `<T as Trait>::Assoc` or `<T>::Assoc`.
    fn qualified(&mut self, path: NodeId, q: NodeId) -> Ty {
        let ast = self.ast();
        let qk = ast.children(q).to_vec();
        let self_ty = self.ty(qk[0]);
        let seg = ast.children(path).iter().copied().find(|&s| ast.kind(s) == Kind::Segment);
        let name = seg.map_or("", |s| ast.token(s).0);
        if ast.children(path).iter().filter(|&&s| ast.kind(s) == Kind::Segment).count() != 1 {
            return self.err(ErrorKind::QualifiedPathSegments);
        }
        let t = self.qualified_assoc(self_ty, &qk, name);
        self.gat_args(t, seg)
    }

    /// `<self_ty as qk[1]>::name`, or `<self_ty>::name`.
    fn qualified_assoc(&mut self, self_ty: Ty, qk: &[NodeId], name: &str) -> Ty {
        let ast = self.ast();
        match qk.get(1) {
            Some(&tr) => {
                let Some(&tp) = ast.children(tr).first() else { return self.err(ErrorKind::BadQualifiedTrait) };
                let Some(t) = self.trait_ref(tp) else { return self.err(ErrorKind::QualifiedTraitNotFound) };
                self.projection(self_ty, &t, name)
            }
            None => {
                // `<T>::Assoc`: as `T::Assoc`.
                match self.tcx.kind(self_ty) {
                    TyKind::Param(p) => self.assoc_of_param(p, self_ty, name),
                    _ => self.err(ErrorKind::AssocTypeOfConcrete),
                }
            }
        }
    }

    /// A generic associated type's own arguments, written on `seg`
    /// (`<T as Tr>::Assoc<u8>`), added to projection `t`.
    fn gat_args(&mut self, t: Ty, seg: Option<NodeId>) -> Ty {
        let TyKind::Projection(assoc, l) = self.tcx.kind(t) else { return t };
        // Its lifetimes are not elided: all or none (when it has none) are written.
        let wanted = {
            let def = &self.env.r.defs[assoc.0 as usize];
            let ast = self.env.ast(def.krate, def.file);
            ast.child(def.node, Kind::Generics).map_or(0, |g| ast.children(g).iter().filter(|&&p| ast.kind(p) == Kind::LifetimeParam).count())
        };
        let written = seg.and_then(|s| self.ast().child(s, Kind::GenericArgs)).map_or(0, |g| self.ast().children(g).iter().filter(|&&a| self.ast().kind(a) == Kind::Lifetime).count());
        if wanted != written && (wanted > 0 || written > 0) {
            self.unfound(ErrorKind::MissingGenericArg);
            return self.err(ErrorKind::MissingGenericArg);
        }
        if self.tcx.generics[assoc.0 as usize].own.is_empty()
            || seg.and_then(|s| self.ast().child(s, Kind::GenericArgs)).is_none()
        {
            return t;
        }
        let mut args = self.tcx.tys(l).to_vec();
        args.extend(self.tcx.tys(self.args(assoc, seg)));
        let l = self.tcx.list(args.to_vec());
        self.tcx.mk(TyKind::Projection(assoc, l))
    }

    /// `Self::name` in an impl that defines it: that definition.
    fn own_impl_assoc(&mut self, base: &Res, name: &str, seg: Option<NodeId>) -> Option<Ty> {
        let Res::SelfTy(f, n) = base else { return None };
        let at = (self.k, *f, *n);
        let self_ty = self.self_ty_at(&at)?;
        let d = *self.tcx.def_at.get(&at)?;
        if self.env.r.defs[d.0 as usize].kind != DefKind::Impl {
            return None;
        }
        // `impl<T> Windows {`, whose own type was reported: nothing is known of `Self::A`.
        if self.tcx.has_error(self_ty) {
            self.failed = true;
            return Some(self.tcx.error());
        }
        let m = self.env.r.defs[d.0 as usize].module.or_else(|| self.impl_module(d))?;
        let Some(Res::Def(a)) = self.env.r.lookup(m, name, Ns::Type, m) else { return None };
        if self.env.r.defs[a.0 as usize].parent != Some(m) {
            return None;
        }
        let t = super::collect::alias_ty(self.tcx, self.env, &mut self.expanding, a);
        // `Self::Assoc<u8>`: its own parameters too.
        let own = self.tcx.generics[a.0 as usize].own.clone();
        if own.is_empty() || seg.and_then(|s| self.ast().child(s, Kind::GenericArgs)).is_none() {
            return Some(t);
        }
        let args = self.tcx.tys(self.args(a, seg));
        Some(super::collect::subst(self.tcx, t, &own, &args))
    }

    /// `base::name` for an associated type (`seg` its segment).
    fn assoc_of(&mut self, base: &Res, name: &str, seg: Option<NodeId>) -> Ty {
        match base {
            Res::Generic(n) => match self.tcx.param_at.get(&(self.k, self.file, *n)) {
                Some(&p) => {
                    let t = self.tcx.mk(TyKind::Param(p));
                    self.assoc_of_param(p, t, name)
                }
                None => self.err(ErrorKind::GenericParamNotFound),
            },
            Res::SelfTy(f, n) => {
                let at = (self.k, *f, *n);
                let Some(self_ty) = self.self_ty_at(&at) else { return self.err(ErrorKind::SelfHereNoType) };
                let Some(&d) = self.tcx.def_at.get(&at) else { return self.err(ErrorKind::SelfOfNothing) };
                match self.env.r.defs[d.0 as usize].kind {
                    DefKind::Trait => {
                        // The trait's own, or one a `where Self: Tr` on
                        // the item gives.
                        if super::collect::find_assoc(self.env, d, name).is_none()
                            && let TyKind::Param(p) = self.tcx.kind(self_ty)
                        {
                            return self.assoc_of_param(p, self_ty, name);
                        }
                        let t = TraitRef { def: d, args: self.tcx.list(Vec::new()), bindings: Vec::new(), assoc_bounds: Vec::new() };
                        let t = TraitRef { args: self.trait_identity(d), ..t };
                        self.projection(self_ty, &t, name)
                    }
                    DefKind::Impl => {
                        // A supertrait's, from the impl of that trait for
                        // the same type (`Self::Target` in `DerefMut`).
                        if let Some(t) = self.super_impl_assoc(d, self_ty, name) {
                            return t;
                        }
                        match self.tcx.impl_index.get(&d).map(|&i| self.tcx.impls[i].trait_ref.clone()) {
                            Some(Some(t)) => {
                                // A supertrait's type whose impl has parameters:
                                // the projection is on that supertrait.
                                if let Some((_, owner)) = super::collect::find_assoc(self.env, t.def, name)
                                    && owner != t.def
                                    && let Some(st) =
                                        self.tcx.traits.get(&t.def).and_then(|td| td.supertraits.iter().find(|s| s.def == owner)).cloned()
                                {
                                    let params = self.tcx.all_params(t.def);
                                    let mut args = vec![self_ty];
                                    args.extend(self.tcx.tys(t.args));
                                    let sargs: Vec<Ty> = self
                                        .tcx
                                        .tys(st.args)
                                        .into_iter()
                                        .map(|a| super::collect::subst(self.tcx, a, &params, &args))
                                        .collect();
                                    let st = TraitRef { args: self.tcx.list(sargs), ..st };
                                    return self.projection(self_ty, &st, name);
                                }
                                self.projection(self_ty, &t, name)
                            }
                            _ => self.err(ErrorKind::InherentAssocType),
                        }
                    }
                    _ => self.err(ErrorKind::AssocTypeOfConcrete),
                }
            }
            _ => self.err(ErrorKind::AssocTypeOfConcrete),
        }
    }

    /// `name` of a supertrait of impl `d`'s trait, as the impl of that
    /// supertrait for exactly the same self type defines it.
    fn super_impl_assoc(&mut self, d: DefId, self_ty: Ty, name: &str) -> Option<Ty> {
        let tcx = self.tcx;
        let tr = tcx.impls[*tcx.impl_index.get(&d)?].trait_ref.as_ref()?.def;
        let (_, owner) = super::collect::find_assoc(self.env, tr, name)?;
        if owner == tr {
            return None;
        }
        let other = tcx.impls.iter().find(|i| i.self_ty == self_ty && i.trait_ref.as_ref().is_some_and(|t| t.def == owner))?.def;
        let m = self.env.r.defs[other.0 as usize].module.or_else(|| self.impl_module(other))?;
        let Some(Res::Def(a)) = self.env.r.lookup(m, name, Ns::Type, m) else { return None };
        if !tcx.generics[a.0 as usize].own.is_empty() || !tcx.all_params(other).is_empty() {
            return None;
        }
        Some(super::collect::alias_ty(tcx, self.env, &mut self.expanding, a))
    }

    /// Whether an inherent impl of ADT `d` has an associated type `name`.
    fn defines_inherent(&mut self, d: DefId, name: &str) -> bool {
        let tcx = self.tcx;
        tcx.impls.iter().any(|imp| {
            imp.trait_ref.is_none()
                && matches!(tcx.kind(imp.self_ty), TyKind::Adt(e, _) if e == d)
                && self.env.r.defs[imp.def.0 as usize].module.or_else(|| self.impl_module(imp.def)).is_some_and(|m| {
                    matches!(self.env.r.lookup(m, name, Ns::Type, m), Some(Res::Def(a)) if self.env.r.defs[a.0 as usize].kind == DefKind::AssocType)
                })
        })
    }

    /// Associated type `name` of an inherent impl of ADT `d` that fits
    /// `bt`, with the impl's parameters as `bt` makes them.
    fn inherent_assoc(&mut self, bt: Ty, d: DefId, name: &str, seg: Option<NodeId>, path: NodeId) -> Option<Ty> {
        let tcx = self.tcx;
        for imp in &tcx.impls {
            if imp.trait_ref.is_some() || !matches!(tcx.kind(imp.self_ty), TyKind::Adt(e, _) if e == d) {
                continue;
            }
            let Some(m) = self.env.r.defs[imp.def.0 as usize].module.or_else(|| self.impl_module(imp.def)) else { continue };
            let Some(Res::Def(a)) = self.env.r.lookup(m, name, Ns::Type, m) else { continue };
            let params = tcx.all_params(imp.def);
            let mut args: Vec<Option<Ty>> = vec![None; params.len()];
            if !match_ty(tcx, imp.self_ty, bt, &params, &mut args) {
                continue;
            }
            // A parameter a hole stood for is a hole too.
            let holes = self.holes;
            let args: Vec<Ty> = args
                .into_iter()
                .zip(&params)
                .map(|(a, &p)| {
                    a.unwrap_or_else(|| tcx.mk(if holes { TyKind::Infer(u32::MAX) } else { TyKind::Param(p) }))
                })
                .collect();
            let t = super::collect::alias_ty(tcx, self.env, &mut self.expanding, a);
            let t0 = t;
            let mut t = super::collect::subst(tcx, t, &params, &args);
            let mut params_all = params.clone();
            // `Ty::Pr<String>`: its own parameters too.
            let own = tcx.generics[a.0 as usize].own.clone();
            let mut all = args;
            if !own.is_empty() && seg.and_then(|s| self.ast().child(s, Kind::GenericArgs)).is_some() {
                let oargs = tcx.tys(self.args(a, seg));
                t = super::collect::subst(tcx, t, &own, &oargs);
                all.extend(oargs);
                params_all.extend(own.iter().copied());
            }
            // `S<_>::P` of `type P = ()`: the `_` is left unknown.
            if self.holes && all.iter().any(|&x| tcx.has_infer(x)) && !tcx.has_infer(t) && !tcx.has_error(t) {
                self.unfound(ErrorKind::TypeLeftUnknown);
            }
            // `S<_>::T`: the holes' identity is kept for the body's check.
            if self.holes && all.iter().any(|&x| tcx.has_infer(x)) && !all.iter().any(|&x| tcx.has_error(x)) && params_all.len() == all.len() {
                tcx.iat_pending.lock().unwrap().push((t, t0, params_all, all.clone(), a, imp.def));
            }
            // What its impl and it ask of those arguments is judged with the item.
            if !all.iter().any(|&x| tcx.has_infer(x) || tcx.has_error(x)) {
                let key = (self.k, self.file, path);
                tcx.iat_uses.lock().unwrap().insert(key, (self.owner, a, imp.def, all));
            }
            return Some(t);
        }
        None
    }

    fn self_ty_at(&self, at: &At) -> Option<Ty> {
        match self.impl_self {
            Some((a, t)) if a == *at => Some(t),
            _ => self.tcx.self_ty.get(at).copied(),
        }
    }

    fn impl_module(&self, d: DefId) -> Option<crate::resolve::ModId> {
        self.env.r.module_of.get(&self.env.at_of(d)).copied()
    }

    /// `P::name` for a generic parameter: a trait that bounds `P` and has
    /// (or whose supertraits have) an associated type `name`.
    fn assoc_of_param(&mut self, p: ParamId, self_ty: Ty, name: &str) -> Ty {
        let owner = self.tcx.params[p.0 as usize].owner;
        // `Self` of a trait: that trait.
        if self.tcx.params[p.0 as usize].name == "Self"
            && self.env.r.defs[owner.0 as usize].kind == DefKind::Trait
            && super::collect::find_assoc(self.env, owner, name).is_some()
        {
            let t = TraitRef { def: owner, args: self.trait_identity(owner), bindings: Vec::new(), assoc_bounds: Vec::new() };
            return self.projection(self_ty, &t, name);
        }
        for t in self.param_bound_traits(p, name) {
            if super::collect::find_assoc(self.env, t.def, name).is_some() {
                return self.projection(self_ty, &t, name);
            }
        }
        self.err(ErrorKind::AssocTypeNotInBounds)
    }

    /// The trait refs written as bounds on parameter `p` (on it and in
    /// `where` clauses of its owner and the owner's parents) that have
    /// an associated type `name`. Others are not lowered: `where Self:
    /// AsRef<Self::Bar>` names `Bar` itself.
    fn param_bound_traits(&mut self, p: ParamId, name: &str) -> Vec<TraitRef> {
        let pd = self.tcx.params[p.0 as usize].clone();
        let mut out = Vec::new();
        // The item being lowered and its parents (which include the
        // parameter's owner): a method's `where T: Tr` bounds its impl's
        // `T`.
        let mut owner = Some(self.owner);
        while let Some(o) = owner {
            let (k, f, node) = self.env.at_of(o);
            let ast = self.env.ast(k, f);
            let saved = (self.k, self.file);
            (self.k, self.file) = (k, f);
            // `T: Bound` in the parameter list.
            if pd.at.1 == f
                && let Some(b) = ast.child(pd.at.2, Kind::Bounds)
                && pd.at.0 == k
            {
                out.extend(self.bounds_having(b, name));
            }
            // `where T: Bound`.
            if let Some(w) = ast.child(node, Kind::WhereClause) {
                for &pred in ast.children(w) {
                    let kids = ast.children(pred);
                    let (Some(&t), Some(&b)) = (
                        kids.iter().find(|&&c| ast.kind(c) == Kind::PathType),
                        kids.iter().find(|&&c| ast.kind(c) == Kind::Bounds),
                    ) else {
                        continue;
                    };
                    let is_p = ast.children(t).first().and_then(|&path| self.res(path)).is_some_and(|r| match r {
                        Res::Generic(n) => self.tcx.param_at.get(&(k, f, *n)) == Some(&p),
                        // `where Self: Tr` in a trait.
                        Res::SelfTy(sf, sn) => {
                            pd.name == "Self" && self.tcx.def_at.get(&(k, *sf, *sn)) == Some(&pd.owner)
                        }
                        _ => false,
                    });
                    if is_p {
                        out.extend(self.bounds_having(b, name));
                    }
                }
            }
            (self.k, self.file) = saved;
            owner = self.tcx.generics[o.0 as usize].parent;
        }
        out
    }

    /// A trait's own parameters as arguments (without `Self`).
    fn trait_identity(&self, t: DefId) -> super::List {
        let tys: Vec<Ty> = self.tcx.all_params(t).into_iter().skip(1).map(|p| self.tcx.param_arg(p)).collect();
        self.tcx.list(tys)
    }

    /// `<self_ty as t>::name`.
    fn projection(&mut self, self_ty: Ty, t: &TraitRef, name: &str) -> Ty {
        match super::collect::find_assoc(self.env, t.def, name) {
            Some((assoc, owner)) => {
                let mut args = vec![self_ty];
                args.extend(self.tcx.tys(t.args));
                // (`G: Tr` of a `Tr<R = ()>` is `Tr<()>`.)
                let params = self.tcx.all_params(t.def);
                let defaults = &self.tcx.generics[t.def.0 as usize].defaults;
                while args.len() < params.len() {
                    let Some(d) = defaults.get(args.len()).copied().flatten() else { break };
                    let d = super::collect::subst(self.tcx, d, &params[..args.len()], &args);
                    args.push(d);
                }
                // A supertrait's type is a projection on that supertrait,
                // at its arguments (`Self::Output` of `Tr: Index<usize>`).
                if owner != t.def
                    && let Some(up) = self.supertrait_args(t.def, &args, owner, 0)
                {
                    args = up;
                }
                let l = self.tcx.list(args);
                self.tcx.mk(TyKind::Projection(assoc, l))
            }
            None => self.err(ErrorKind::AssocTypeNotInTrait),
        }
    }

    /// The arguments (`Self` first) of supertrait `of` of trait `tr` at
    /// `args`.
    fn supertrait_args(&mut self, tr: DefId, args: &[Ty], of: DefId, depth: u32) -> Option<Vec<Ty>> {
        let params = self.tcx.all_params(tr);
        if depth > 8 || params.len() != args.len() {
            return None;
        }
        let supers = self.tcx.traits.get(&tr)?.supertraits.clone();
        for s in supers {
            let mut up = vec![args[0]];
            up.extend(self.tcx.tys(s.args).into_iter().map(|a| super::collect::subst(self.tcx, a, &params, args)));
            if s.def == of {
                return Some(up);
            }
            if let Some(found) = self.supertrait_args(s.def, &up, of, depth + 1) {
                return Some(found);
            }
        }
        None
    }

    /// The generic arguments a path segment gives item `d`: written ones,
    /// then defaults for the rest.
    fn args(&mut self, d: DefId, seg: Option<NodeId>) -> super::List {
        let ast = self.ast();
        let mut tys = Vec::new();
        if let Some(seg) = seg
            && let Some(g) = ast.child(seg, Kind::GenericArgs)
        {
            for &a in ast.children(g) {
                match ast.kind(a) {
                    Kind::Lifetime | Kind::AssocConstraint => {}
                    Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock => {
                        let c = self.konst(a);
                        if let Some(&p) = self.tcx.generics[d.0 as usize].own.get(tys.len()) {
                            self.tcx.const_sites.lock().unwrap().insert((self.k, self.file, a), p);
                        }
                        tys.push(self.tcx.mk(TyKind::ConstArg(c)));
                    }
                    _ => tys.push(self.ty(a)),
                }
            }
        }
        let g = self.tcx.generics[d.0 as usize].clone();
        let parent_args = g.parent_count as usize;
        let want = g.own.len();
        let _ = parent_args;
        while tys.len() < want {
            match g.defaults.get(tys.len()).copied().flatten() {
                Some(t) => {
                    // Defaults may name earlier parameters.
                    let params = g.own[..tys.len()].to_vec();
                    let sofar = tys.clone();
                    tys.push(super::collect::subst(self.tcx, t, &params, &sofar));
                }
                None => {
                    let e = self.err(ErrorKind::MissingGenericArg);
                    tys.push(e);
                }
            }
        }
        tys.truncate(want);
        self.tcx.list(tys)
    }

    /// The trait a path in a bound names, its arguments and bindings.
    pub fn trait_ref(&mut self, path: NodeId) -> Option<TraitRef> {
        let ast = self.ast();
        let def = match self.res(path)? {
            Res::Def(d) if matches!(self.env.r.defs[d.0 as usize].kind, DefKind::Trait | DefKind::TraitAlias) => *d,
            _ => return None,
        };
        let seg = ast.children(path).iter().rev().copied().find(|&s| ast.kind(s) == Kind::Segment)?;
        let mut tys = Vec::new();
        let mut bindings = Vec::new();
        let mut assoc_bounds = Vec::new();
        for &c in ast.children(seg) {
            match ast.kind(c) {
                Kind::GenericArgs => {
                    for &a in ast.children(c) {
                        match ast.kind(a) {
                            Kind::Lifetime => {}
                            Kind::AssocConstraint => {
                                let kids = ast.children(a);
                                let name = ast.token(kids[0]).0;
                                let value = kids.iter().rev().copied().find(|&v| is_type(ast.kind(v)));
                                let found = super::collect::find_assoc(self.env, def, name);
                                // (`method(..): Bound` is return type notation, which names a method.)
                                let rtn = ast.tokens_of(a).get(1).is_some_and(|t| t.0 == "(")
                                    && self.env.r.defs[def.0 as usize].module.is_some_and(|m| matches!(self.env.r.lookup(m, name, Ns::Value, m), Some(Res::Def(f)) if self.env.r.defs[f.0 as usize].kind == DefKind::AssocFn));
                                if found.is_none() && !rtn && super::collect::find_assoc_const(self.env, def, name).is_none() {
                                    LAST.set(Some(a));
                                    self.unfound(ErrorKind::AssocTypeNotInTrait);
                                }
                                if let (Some(v), Some((assoc, _))) = (value, found) {
                                    let t = self.ty(v);
                                    bindings.push((assoc, t));
                                } else if let (Some(b), Some((assoc, _))) =
                                    (kids.iter().copied().find(|&v| ast.kind(v) == Kind::Bounds), found)
                                {
                                    // Lowering these can need the bounds of
                                    // other parameters, whose bounds can
                                    // need these: only so deep.
                                    thread_local!(static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
                                    if DEPTH.get() < 2 {
                                        DEPTH.set(DEPTH.get() + 1);
                                        for tr in self.bounds(b) {
                                            assoc_bounds.push((assoc, tr));
                                        }
                                        DEPTH.set(DEPTH.get() - 1);
                                    }
                                } else if let Some(ca) = super::collect::find_assoc_const(self.env, def, name)
                                    && let Some(&v) =
                                        kids.iter().rev().find(|&&v| matches!(ast.kind(v), Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock))
                                {
                                    // `ASSOC<N> = 10`: the value, then its own arguments.
                                    let value = self.konst(v);
                                    let mut parts = vec![self.tcx.mk(TyKind::ConstArg(value))];
                                    if let Some(g) = kids.iter().copied().find(|&k| ast.kind(k) == Kind::GenericArgs) {
                                        for &x in ast.children(g) {
                                            match ast.kind(x) {
                                                Kind::Lifetime => {}
                                                Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock => {
                                                    let c = self.konst(x);
                                                    parts.push(self.tcx.mk(TyKind::ConstArg(c)));
                                                }
                                                _ => parts.push(self.ty(x)),
                                            }
                                        }
                                    }
                                    let l = self.tcx.list(parts);
                                    bindings.push((ca, self.tcx.mk(TyKind::Tuple(l))));
                                }
                            }
                            Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock => {
                                let c = self.konst(a);
                                tys.push(self.tcx.mk(TyKind::ConstArg(c)));
                            }
                            _ => tys.push(self.ty(a)),
                        }
                    }
                }
                Kind::FnSugar => {
                    // `Fn(A, B) -> C`: `Fn<(A, B)>` with `Output = C`.
                    let mut inputs = Vec::new();
                    let mut output = None;
                    for &x in ast.children(c) {
                        match ast.kind(x) {
                            Kind::RetType => output = Some(self.ty(ast.children(x)[0])),
                            Kind::Op => {}
                            _ => inputs.push(self.ty(x)),
                        }
                    }
                    let l = self.tcx.list(inputs);
                    tys.push(self.tcx.mk(TyKind::Tuple(l)));
                    let out = output.unwrap_or_else(|| self.tcx.unit());
                    if let Some((assoc, _)) = super::collect::find_assoc(self.env, def, "Output") {
                        bindings.push((assoc, out));
                    }
                }
                _ => {}
            }
        }
        Some(TraitRef { def, args: self.tcx.list(tys), bindings, assoc_bounds })
    }

    /// `async Fn(A) -> B` (`async_trait_bounds`): `AsyncFn(A) -> B`, and
    /// so for `FnMut` and `FnOnce`.
    fn async_bound(&self, tb: NodeId, mut t: TraitRef) -> TraitRef {
        let ast = self.ast();
        if !ast.children(tb).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "async") {
            return t;
        }
        let lang = |n: &str| self.tcx.lang.get(n).copied();
        for (sync, asy) in [("fn", "async_fn"), ("fn_mut", "async_fn_mut"), ("fn_once", "async_fn_once")] {
            if lang(sync) == Some(t.def)
                && let Some(a) = lang(asy)
            {
                t.def = a;
                let (out, aout) = (lang("fn_once_output"), lang("async_fn_once_output"));
                for b in &mut t.bindings {
                    if Some(b.0) == out
                        && let Some(o) = aout
                    {
                        b.0 = o;
                    }
                }
            }
        }
        t
    }

    /// The trait bounds in a `Bounds` node whose trait has an associated
    /// type `name`.
    fn bounds_having(&mut self, b: NodeId, name: &str) -> Vec<TraitRef> {
        let ast = self.ast();
        let mut out = Vec::new();
        for &tb in ast.children(b) {
            let Some(path) = ast.child(tb, Kind::Path).filter(|_| ast.kind(tb) == Kind::TraitBound) else { continue };
            if let Some(Res::Def(d)) = self.res(path)
                && super::collect::find_assoc(self.env, *d, name).is_none()
            {
                continue;
            }
            out.extend(self.trait_ref(path));
        }
        out
    }

    /// The negative bounds (`!Copy`) in a `Bounds` node.
    pub fn neg_bounds(&mut self, b: NodeId) -> Vec<TraitRef> {
        let ast = self.ast();
        let mut out = Vec::new();
        for &tb in ast.children(b) {
            if ast.kind(tb) == Kind::TraitBound
                && ast.children(tb).iter().any(|&c| ast.kind(c) == Kind::Op && ast.token(c).0 == "!")
                && let Some(path) = ast.child(tb, Kind::Path)
                && let Some(t) = self.trait_ref(path)
            {
                out.push(t);
            }
        }
        out
    }

    /// The trait bounds in a `Bounds` node (lifetimes, `?Sized` and
    /// `use<..>` are not kept).
    /// A trait alias in `dyn` stands for the traits it names, with its arguments put in.
    fn expand_aliases(&mut self, traits: Vec<TraitRef>, depth: u32) -> Vec<TraitRef> {
        let mut out = Vec::new();
        for t in traits {
            if self.env.r.defs[t.def.0 as usize].kind != DefKind::TraitAlias || depth > 6 {
                out.push(t);
                continue;
            }
            let def = &self.env.r.defs[t.def.0 as usize];
            let (k, f, node) = (def.krate, def.file, def.node);
            let ast = self.env.ast(k, f);
            let Some(bounds) = ast.child(node, Kind::Bounds) else { continue };
            let mut l = Lower { tcx: self.tcx, env: self.env, expanding: FastSet::default(), impl_self: None, holes: false, k, file: f, owner: t.def, failed: false };
            let inner = l.bounds(bounds);
            let params = self.tcx.all_params(t.def);
            let args = self.tcx.tys(t.args);
            let put = |cx: &Self, x: Ty| super::collect::subst(cx.tcx, x, &params, &args);
            let inner: Vec<TraitRef> = inner
                .into_iter()
                .map(|r| {
                    let a: Vec<Ty> = self.tcx.tys(r.args).into_iter().map(|x| put(self, x)).collect();
                    TraitRef { def: r.def, args: self.tcx.list(a), bindings: r.bindings.iter().map(|&(d, x)| (d, put(self, x))).collect(), assoc_bounds: r.assoc_bounds.clone() }
                })
                .collect();
            out.extend(self.expand_aliases(inner, depth + 1));
        }
        out
    }

    pub fn bounds(&mut self, b: NodeId) -> Vec<TraitRef> {
        let ast = self.ast();
        let mut out = Vec::new();
        for &tb in ast.children(b) {
            if ast.kind(tb) != Kind::TraitBound {
                continue;
            }
            if ast.children(tb).iter().any(|&c| ast.kind(c) == Kind::Op && matches!(ast.token(c).0, "?" | "!")) {
                // `?Leak<Undefined = ()>`: its arguments are validated, though it adds no bound.
                if ast.children(tb).iter().any(|&c| ast.kind(c) == Kind::Op && ast.token(c).0 == "?")
                    && let Some(path) = ast.child(tb, Kind::Path)
                    && ast.children(path).iter().any(|&sg| ast.child(sg, Kind::GenericArgs).is_some())
                {
                    let _ = self.trait_ref(path);
                }
                continue;
            }
            let Some(path) = ast.child(tb, Kind::Path) else { continue };
            match self.trait_ref(path) {
                Some(t) => out.push(self.async_bound(tb, t)),
                None => {
                    self.err(ErrorKind::BoundNotTrait);
                }
            }
        }
        out
    }
}

pub(crate) fn is_type(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        PathType
            | RefType
            | PtrType
            | ArrayType
            | SliceType
            | TupleType
            | ParenType
            | PatternType
            | NeverType
            | InferType
            | TypeofType
            | FnPtrType
            | ImplTraitType
            | DynTraitType
            | UnsafeBinderType
            | BuiltinType
            | TypeMacro
    )
}

pub(crate) fn prim(tcx: &TyCtxt, p: &str) -> Ty {
    let k = match p {
        "bool" => TyKind::Bool,
        "char" => TyKind::Char,
        "str" => TyKind::Str,
        "i8" => TyKind::Int(IntTy::I8),
        "i16" => TyKind::Int(IntTy::I16),
        "i32" => TyKind::Int(IntTy::I32),
        "i64" => TyKind::Int(IntTy::I64),
        "i128" => TyKind::Int(IntTy::I128),
        "isize" => TyKind::Int(IntTy::Isize),
        "u8" => TyKind::Uint(UintTy::U8),
        "u16" => TyKind::Uint(UintTy::U16),
        "u32" => TyKind::Uint(UintTy::U32),
        "u64" => TyKind::Uint(UintTy::U64),
        "u128" => TyKind::Uint(UintTy::U128),
        "usize" => TyKind::Uint(UintTy::Usize),
        "f16" => TyKind::Float(FloatTy::F16),
        "f32" => TyKind::Float(FloatTy::F32),
        "f64" => TyKind::Float(FloatTy::F64),
        "f128" => TyKind::Float(FloatTy::F128),
        _ => TyKind::Error,
    };
    tcx.mk(k)
}

/// The values a pattern type's pattern allows, as `start..=end` in two's
/// complement (wrapping): `1..`, `..0 | 1..`, `0..=999`, `0..u32::MAX`,
/// `!null` (on a pointer). `None` for what this does not follow.
fn pattern_range(t: TyKind, pat: &str) -> Option<(u128, u128)> {
    let (bits, signed) = match t {
        TyKind::Ptr(..) => (64, false),
        TyKind::Char => (32, false),
        k => crate::consteval::int_bits(k, 64)?,
    };
    let mask = if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 };
    if pat == "!null" {
        return Some((1, mask));
    }
    let (min, max): (i128, i128) = if signed {
        if bits >= 128 {
            (i128::MIN, i128::MAX)
        } else {
            (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
        }
    } else {
        (0, if bits >= 128 { -1 } else { (1i128 << bits) - 1 })
    };
    let value = |s: &str| -> Option<i128> {
        // A character: `'\u{1}'`, `'a'`.
        if let Some(c) = s.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')) {
            return match c.strip_prefix("\\u{").and_then(|x| x.strip_suffix('}')) {
                Some(h) => i128::from_str_radix(&h.replace('_', ""), 16).ok(),
                None if c.chars().count() == 1 => Some(c.chars().next()? as i128),
                None => None,
            };
        }
        let s = s.replace('_', "");
        // (`char::MAX as u32`: whitespace is gone, so the cast is `as` and a type.)
        let s = match s.find("as") {
            Some(i) if i > 0 && !s.starts_with("0x") => s[..i].to_string(),
            _ => s,
        };
        if s == "char::MAX" {
            return Some(0x10FFFF);
        }
        if let Some((ty, which)) = s.split_once("::") {
            let k = crate::consteval::prim_named(ty)?;
            if k != t {
                return None;
            }
            return match which {
                "MAX" => Some(max),
                "MIN" => Some(min),
                _ => None,
            };
        }
        let (neg, s) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s.as_str()),
        };
        let v = match s.strip_prefix("0x") {
            Some(h) => i128::from_str_radix(h, 16).ok()?,
            None => s.parse::<i128>().ok()?,
        };
        Some(if neg { -v } else { v })
    };
    // One range: (low, high), inclusive.
    let range = |r: &str| -> Option<(i128, i128)> {
        if let Some((a, b)) = r.split_once("..=") {
            Some((if a.is_empty() { min } else { value(a)? }, value(b)?))
        } else if let Some((a, b)) = r.split_once("..") {
            Some((if a.is_empty() { min } else { value(a)? }, if b.is_empty() { max } else { value(b)? - 1 }))
        } else {
            let v = value(r)?;
            Some((v, v))
        }
    };
    let parts: Vec<&str> = pat.split('|').collect();
    let (lo, hi) = match parts.as_slice() {
        [one] => range(one)?,
        // `..0 | 1..`: from the second's start round to the first's end.
        [a, b] => {
            let (a, b) = (range(a)?, range(b)?);
            if a.0 == min && b.1 == max {
                (b.0, a.1)
            } else if b.0 == min && a.1 == max {
                (a.0, b.1)
            } else {
                return None;
            }
        }
        _ => return None,
    };
    // An exclusive end at the type's minimum (`1..0`) is an error: a mark
    // beyond the mask, which `validity` tells.
    if hi < min && bits <= 64 && parts.len() == 1 {
        return Some((lo as u128 & mask, (1u128 << 64) | (hi as u128 & mask)));
    }
    Some((lo as u128 & mask, hi as u128 & mask))
}

/// The names of a field path written as tokens (`a.b.0`, `Some.0`): the
/// lexer may have read `0.1` as one number.
pub(crate) fn field_path(text: &str) -> Vec<String> {
    text.split('.').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// Whether `actual` is `pattern` with its parameters among `params`
/// replaced, which go in `args`.
fn match_ty(tcx: &TyCtxt, pattern: Ty, actual: Ty, params: &[ParamId], args: &mut [Option<Ty>]) -> bool {
    if let TyKind::Param(p) = tcx.kind(pattern)
        && let Some(i) = params.iter().position(|&q| q == p)
    {
        return match args[i] {
            Some(t) => t == actual,
            None => {
                args[i] = Some(actual);
                true
            }
        };
    }
    match (tcx.kind(pattern), tcx.kind(actual)) {
        (TyKind::Adt(a, x), TyKind::Adt(b, y)) if a == b => {
            tcx.tys(x).into_iter().zip(tcx.tys(y)).all(|(p, q)| match_ty(tcx, p, q, params, args))
        }
        (TyKind::Tuple(x), TyKind::Tuple(y)) => {
            let (x, y) = (tcx.tys(x), tcx.tys(y));
            x.len() == y.len() && x.into_iter().zip(y).all(|(p, q)| match_ty(tcx, p, q, params, args))
        }
        (TyKind::Ref(m, x), TyKind::Ref(n, y)) if m == n => match_ty(tcx, x, y, params, args),
        // A hole (`Container<_>::Sink`) may be anything; so may an opaque
        // type, in the body that finds what it is (`Foo<Tait>::Assoc`).
        (_, TyKind::Infer(_) | TyKind::Opaque(..)) => true,
        _ => pattern == actual,
    }
}

/// A hash of an aggregate of literals (`[3]`, `(1, true)`, `Foo { x: 1 }`,
/// `"str"`, `b"AB"`), its text without spaces (numbers in decimal, a byte
/// string as the array of its bytes), where it names no constant.
fn literal_hash(text: &str) -> Option<u64> {
    let t = text.trim();
    // (`Assume { .. }` of a transmutability check is read as written.)
    if t.contains("Assume") || t.contains("..") {
        return None;
    }
    let canon: String = if let Some(body) = t.strip_prefix("b\"").and_then(|r| r.strip_suffix('"')) {
        if body.contains('\\') {
            return None;
        }
        format!("&[{}]", body.bytes().map(|b| b.to_string()).collect::<Vec<_>>().join(","))
    } else if t.starts_with('"') && t.ends_with('"') && t.len() >= 2 {
        return Some(hash_of(t));
    } else {
        if !(t.starts_with('[') || t.starts_with('(') || t.starts_with(|c: char| c.is_ascii_uppercase()) || t.starts_with('&')) {
            return None;
        }
        let b: Vec<char> = t.chars().filter(|c| !c.is_whitespace()).collect();
        let mut out = String::new();
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            if c.is_ascii_digit() {
                let st = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '_') {
                    i += 1;
                }
                let w: String = b[st..i].iter().filter(|&&c| c != '_').collect();
                let (digits, radix) = match w.strip_prefix("0x") {
                    Some(h) => (h.to_string(), 16),
                    None => (w.clone(), 10),
                };
                let digits: String = digits.chars().take_while(|c| c.is_digit(radix)).collect();
                // (A suffix `u8` leaves `8` in hex: only decimal and plain hex are read.)
                let v = u128::from_str_radix(&digits, radix).ok()?;
                out.push_str(&v.to_string());
                continue;
            }
            if c.is_ascii_alphabetic() || c == '_' {
                let st = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '_') {
                    i += 1;
                }
                let w: String = b[st..i].iter().collect();
                if !(w == "true" || w == "false" || i < b.len() && matches!(b[i], '{' | '(' | ':') && b[i..].get(1) != Some(&':')) {
                    return None;
                }
                out.push_str(&w);
                continue;
            }
            if !"[](){},;:&-".contains(c) {
                return None;
            }
            out.push(c);
            i += 1;
        }
        out
    };
    Some(hash_of(&canon))
}

fn hash_of(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// The code of a binary operator a constant can hold (see `bin_value`).
fn bin_op(t: &str) -> Option<u8> {
    Some(match t {
        "+" | "-" | "*" | "/" | "<" | ">" => t.as_bytes()[0],
        "<=" => b'l',
        ">=" => b'g',
        "==" => b'e',
        "!=" => b'n',
        _ => return None,
    })
}
