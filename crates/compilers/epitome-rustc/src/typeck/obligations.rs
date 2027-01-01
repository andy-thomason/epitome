//! Bounds a program must satisfy: `ty: Trait<args>`, because of what is
//! written at a node. A body queues them as it is checked and judges them
//! once its types are known; items are judged with the same rule, `fails`.

use crate::ast::Kind;
use crate::ast::NodeId;
use crate::hash::FastMap;
use crate::error::ErrorKind;
use crate::resolve::{DefId, DefKind};
use crate::ty::collect::subst;
use crate::ty::{Const, ParamId, Pred, Ty, TyCtxt, TyKind};
use super::check::FnCtxt;
use super::has_param;
use super::infer::VarKind;

/// A bound a body needs, and what to say at `at` if it does not hold.
pub(super) struct Required {
    pub at: NodeId,
    pub ty: Ty,
    pub tr: DefId,
    pub args: Vec<Ty>,
    pub why: ErrorKind,
}

/// The trait bounds of definition `d`, with `args` for `params`. (Not
/// `Sized`, which is judged by itself.)
pub(super) fn bounds_at(tcx: &TyCtxt, d: DefId, params: &[ParamId], args: &[Ty]) -> Vec<(Ty, DefId, Vec<Ty>)> {
    if params.len() != args.len() {
        return Vec::new();
    }
    let s = |t: Ty| subst(tcx, t, params, args);
    tcx.predicates[d.0 as usize]
        .iter()
        .filter_map(|p| match p {
            Pred::Trait(t, tr) if tcx.lang.get("sized") != Some(&tr.def) => {
                Some((s(*t), tr.def, tcx.tys(tr.args).into_iter().map(s).collect()))
            }
            _ => None,
        })
        .collect()
}

/// The one place a body registers the bounds it needs and asks for them to be
/// settled or judged: a thin view of the `FnCtxt`'s queues (`needed`,
/// `late_traits`, `pending`, `pending_traits`), so that a later trait solver
/// (`crate::solve`) can be put behind the same three calls. It keeps no state
/// of its own and changes no behaviour.
pub(super) struct ObligationCtxt<'c, 'a, 's> {
    cx: &'c mut FnCtxt<'a, 's>,
}

impl ObligationCtxt<'_, '_, '_> {
    /// Queues `ty: tr<args>` required at `cause`: `why` is said if it does not hold.
    pub(super) fn register(&mut self, cause: NodeId, ty: Ty, tr: DefId, args: Vec<Ty>, why: ErrorKind) {
        self.cx.needed.push(Required { at: cause, ty, tr, args, why });
    }

    /// Queues `ty: tr<args>` required at `cause`, E0277 if it does not hold.
    pub(super) fn require(&mut self, cause: NodeId, ty: Ty, tr: DefId, args: Vec<Ty>) {
        self.register(cause, ty, tr, args, ErrorKind::TraitNotImplemented);
    }

    /// A trait goal to try only once the rest is settled (`pending_traits` gets it in `flush_late_traits`).
    pub(super) fn register_late(&mut self, ty: Ty, tr: DefId, args: crate::ty::List) {
        self.cx.late_traits.push((ty, tr, args));
    }

    /// Makes the late goals pending.
    pub(super) fn flush_late_traits(&mut self) {
        let late = std::mem::take(&mut self.cx.late_traits);
        self.cx.pending_traits.extend(late);
    }

    /// Tries the pending goals again, as far as what is known allows.
    pub(super) fn select_where_possible(&mut self) {
        self.cx.process_pending();
    }

    /// At the end of the body: judges every bound queued, reporting those that do not hold.
    pub(super) fn select_all_or_error(&mut self) {
        self.cx.judge_required();
    }
}

impl<'a, 's> FnCtxt<'a, 's> {
    /// The body's obligations (see `ObligationCtxt`).
    pub(super) fn oblig(&mut self) -> ObligationCtxt<'_, 'a, 's> {
        ObligationCtxt { cx: self }
    }
}

impl FnCtxt<'_, '_> {

    /// Queues the bounds of definition `d` at `args`.
    /// `f::<{ 0u8 }>` for a `const B: bool`: the blocks written for item
    /// `d`'s constants, of a primitive type, are checked against it. One
    /// that is wrong gives no leave to transmute.
    pub(super) fn const_arguments(&mut self, at: NodeId, d: DefId, args: &[Ty]) {
        let tcx = self.tcx;
        let params = tcx.all_params(d);
        if params.len() != args.len() {
            return;
        }
        for (&p, &a) in params.iter().zip(args) {
            let TyKind::ConstArg(c) = tcx.kind(a) else { continue };
            let (k, f, n) = match tcx.const_of(c) {
                Const::Expr(k, f, n) => (k, f, n),
                Const::Lit(_) if let Some(&n) = self.written_consts.get(&c) => (self.k, self.file, n),
                _ => continue,
            };
            let info = &tcx.params[p.0 as usize];
            let (_pk, _pf, _node) = info.at;
            if !info.is_const || (k, f) != (self.k, self.file) || !matches!(self.ast.kind(n), Kind::Block | Kind::Call) {
                continue;
            }
            // (Only a literal, a closure, or an aggregate of literals: no generics to be in scope.)
            let inner = self.ast.text(n).trim_start_matches('{').trim_end_matches('}').trim().to_string();
            let literal = matches!(inner.as_str(), "" | "true" | "false") || inner.starts_with(|c: char| c.is_ascii_digit()) && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            // (A closure is no constant of a primitive type either.)
            let closure = inner.starts_with(['|']) || inner.starts_with("async |") || inner.starts_with("async ||") || inner.starts_with("move |");
            let body = self.ast.children(n).first().copied();
            let closed = self.ast.children(n).len() == 1 && body.is_some_and(|b| matches!(self.ast.kind(b), Kind::Array | Kind::ArrayRepeat | Kind::Tuple) && self.closed_expr(b));
            // (A call of a function with arguments of literals, where no generics are in scope.)
            let call_node = if self.ast.kind(n) == Kind::Call { Some(n) } else if self.ast.children(n).len() == 1 { body.filter(|&b| self.ast.kind(b) == Kind::Call) } else { None };
            let call = call_node.is_some_and(|b| {
                self.ast.children(b).first().is_some_and(|&c| self.ast.kind(c) == Kind::PathExpr)
                    && self.ast.children(b).iter().skip(1).all(|&a| self.ast.children(a).iter().all(|&x| self.closed_expr(x)))
            }) && tcx.all_params(self.owner).is_empty();
            if !literal && !closure && !closed && !call {
                continue;
            }
            let Some(&declared) = tcx.const_param_ty.get(&p) else { continue };
            let declared = subst(tcx, declared, &params, args);
            let declared = self.infer.resolve(declared);
            let prim = matches!(tcx.kind(declared), TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_));
            if (!prim && !closed) || tcx.has_infer(declared) || tcx.has_error(declared) || has_param(tcx, declared) {
                continue;
            }
            let want = declared;
            let before = self.located.len();
            let got = self.expr(n, Some(want));
            self.coerce(n, got, want);
            if self.located.len() == before {
                continue;
            }
            // The item's transmute bounds that do not use the constant.
            let bounds = bounds_at(tcx, d, &params, args);
            if bounds.iter().any(|b| tcx.lang.get("transmute_trait") == Some(&b.1)) {
                let name = info.name;
                let used = bounds.iter().flat_map(|b| &b.2).any(|&x| match tcx.kind(x) {
                    TyKind::ConstArg(c) => matches!(tcx.const_of(c), Const::Expr(k, f, n) if self.env.ast(k, f).text(n).contains(name)),
                    _ => false,
                });
                if !used {
                    // (Beside the E0308, which hides other unmet bounds.)
                    self.located.push((at, ErrorKind::NotTransmutable));
                }
            }
        }
    }

    /// Whether an expression is made of literals only (and so means the
    /// same wherever it is written).
    fn closed_expr(&self, e: NodeId) -> bool {
        match self.ast.kind(e) {
            Kind::Literal => true,
            Kind::Array | Kind::ArrayRepeat | Kind::Tuple | Kind::Paren | Kind::Unary => self.ast.children(e).iter().all(|&c| self.closed_expr(c)),
            _ => false,
        }
    }

    pub(super) fn require_item(&mut self, at: NodeId, d: DefId, args: &[Ty]) {
        self.const_arguments(at, d, args);
        for (ty, tr, args) in bounds_at(self.tcx, d, &self.tcx.all_params(d), args) {
            self.oblig().require(at, ty, tr, args);
        }
        // `-Zexperimental-default-bounds`: a type parameter has the crate's default trait
        // (`#[lang = "default_trait1"]`) unless it writes `?Trait`; judged of concrete types.
        if let Some(&dt) = self.tcx.lang.get("default_trait1") {
            let params = self.tcx.all_params(d);
            let name = self.r.defs[dt.0 as usize].name.to_string();
            if params.len() == args.len() {
                for (&p, &a) in params.iter().zip(args) {
                    let info = &self.tcx.params[p.0 as usize];
                    if info.is_const || info.name == "Self" || info.name == "impl" {
                        continue;
                    }
                    let a = self.infer.resolve(a);
                    if matches!(self.tcx.kind(a), TyKind::Foreign(_) | TyKind::Adt(..)) && !self.tcx.has_infer(a) && !self.tcx.has_error(a) {
                        let (k, f, owner) = self.env.at_of(info.owner);
                        let relaxed = self.env.ast(k, f).text(owner).contains(&format!("?{name}"));
                        if !relaxed {
                            self.oblig().require(at, a, dt, Vec::new());
                        }
                    }
                }
            }
        }
        if let Some(neg) = self.tcx.neg_predicates.get(&d) {
            let (params, args) = (self.tcx.all_params(d), args);
            if params.len() == args.len() {
                for &(t, tr) in neg {
                    self.neg_needed.push((at, subst(self.tcx, t, &params, args), tr));
                }
            }
        }
    }

    /// E0277: `T: !Trait` needs a negative impl, or the same bound in scope
    /// (`!Sized` also holds of what is unsized).
    pub(super) fn check_negative(&mut self) {
        let tcx = self.tcx;
        for (at, ty, tr) in std::mem::take(&mut self.neg_needed) {
            let ty = self.norm(ty);
            let ty = self.infer.resolve(ty);
            if tcx.has_infer(ty) || tcx.has_error(ty) {
                continue;
            }
            let mut d = Some(self.owner);
            let mut in_scope = false;
            while let Some(x) = d {
                in_scope |= tcx.neg_predicates.get(&x).is_some_and(|v| v.iter().any(|&(t, r)| t == ty && r == tr));
                d = tcx.generics[x.0 as usize].parent;
            }
            let holds = in_scope
                || (tcx.lang.get("sized") == Some(&tr) && matches!(tcx.kind(ty), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_)))
                || self.index.negative_impls.get(&tr).cloned().unwrap_or_default().into_iter().any(|i| {
                    let s = self.probe();
                    let m = self.can_use(tcx.impls[i].def) && self.impl_matches(i, ty, &[], 1).is_some();
                    self.rollback(s);
                    m
                });
            if !holds {
                self.located.push((at, ErrorKind::TraitNotImplemented));
            }
        }
    }

    /// Before numbers fall back: a bound only one impl fits says what
    /// they are, through that impl's `where` clauses too (`&[{integer};
    /// 2]: PartialEq<&[u8; 2]>` makes it `u8`).
    pub(super) fn settle_by_only_impl(&mut self) {
        let tcx = self.tcx;
        let mut work: Vec<(Ty, DefId, Vec<Ty>)> = self.needed.iter().map(|r| (r.ty, r.tr, r.args.clone())).collect();
        work.extend(self.pending_traits.iter().map(|&(t, tr, l)| (t, tr, tcx.tys(l).to_vec())));
        work.extend(self.compared.iter().map(|&(_, a, tr, b)| (a, tr, vec![b])));
        for (_, d, args) in self.wanted.iter().chain(&self.methods) {
            if tcx.all_params(*d).len() == args.len() {
                work.extend(bounds_at(tcx, *d, &tcx.all_params(*d), args));
            }
        }
        // What `-> impl Trait` is must meet its bounds, which may say what its numbers are (`[0; 3]` for `impl PartialEq<[u8; 3]>`).
        let hidden: Vec<(Ty, Ty)> = self.defined.values().copied().collect();
        for (v, t) in hidden {
            let TyKind::Opaque(o, l) = tcx.kind(t) else { continue };
            let def = tcx.opaque(o);
            let (params, oargs) = (tcx.all_params(def.owner), tcx.tys(l));
            for tr in def.bounds.clone() {
                let tr = super::traits::subst_trait_ref(tcx, &tr, &params, &oargs);
                work.push((v, tr.def, tcx.tys(tr.args).to_vec()));
            }
        }
        // (An impl may ask for another without end.)
        let mut steps = 0;
        let mut progressed = true;
        while progressed && steps < 64 {
            progressed = false;
            let mut i = 0;
            while i < work.len() && steps < 64 {
                let (t, tr, args) = work[i].clone();
                let t = self.norm(t);
                let t = self.infer.resolve(t);
                let args: Vec<Ty> = args.iter().map(|&a| self.norm(a)).collect();
                let args: Vec<Ty> = args.iter().map(|&a| self.infer.resolve(a)).collect();
                let all = std::iter::once(t).chain(args.iter().copied());
                if !all.clone().any(|x| tcx.has_infer(x)) {
                    work.swap_remove(i);
                    continue;
                }
                // (Only numbers open: anything else is not this's to guess.)
                if !all.clone().all(|x| self.only_numeric_infer(x)) {
                    i += 1;
                    continue;
                }
                let Some(more) = self.only_impl(t, tr, &args) else {
                    i += 1;
                    continue;
                };
                work.swap_remove(i);
                work.extend(more);
                steps += 1;
                progressed = true;
            }
        }
    }

    /// Reports the queued bounds that do not hold, as rustc does: each
    /// once however often it was queued at a place, and not one that
    /// another failing there implies (`trait Foo: Baz`: of `T: Foo` and
    /// `T: Baz`, only the first).
    pub(super) fn judge_required(&mut self) {
        let mut failed: Vec<(NodeId, Ty, DefId, Vec<Ty>, ErrorKind)> = Vec::new();
        for (n, ret, fr, residual) in std::mem::take(&mut self.late_try) {
            if self.infer.var_kind(self.infer.shallow(ret)).is_none() {
                self.oblig().require(n, ret, fr, vec![residual]);
            }
        }
        let mismatched = self.located.iter().any(|l| l.1 == ErrorKind::MismatchedTypes);
        for r in std::mem::take(&mut self.needed) {
            // A `let a: dyn Trait = <wrong value>`: what is wrong in the value is said, not also the size.
            if mismatched && matches!(self.tcx.kind(self.infer.resolve(r.ty)), TyKind::Dyn(_)) {
                continue;
            }
            // (Compared as they simplify: `<T as X>::U: Clone` may be
            // `str: Clone`.)
            let Some((ty, args)) = self.unmet_bound(r.ty, r.tr, &r.args) else {
                // An `impl Trait` has an auto trait if what it hides does: judged
                // once the bodies that define it are done.
                if self.tcx.traits.get(&r.tr).is_some_and(|x| x.is_auto) && r.why == ErrorKind::TraitNotImplemented {
                    let t = self.infer.resolve(r.ty);
                    if !self.tcx.has_infer(t) && (super::check::has_opaque(self.tcx, t) || super::check::has_async_block(self.tcx, t)) {
                        self.deferred_auto.push((r.at, t, r.tr));
                    }
                }
                continue;
            };
            // A trait with the one impl, which holds for other constants only
            // (`Is<false>: True` of `impl True for Is<true>`): the
            // constants are what is mismatched.
            let why = if r.why == ErrorKind::TraitNotImplemented && only_constants_differ(self.tcx, self.infer.resolve(ty), r.tr) { ErrorKind::MismatchedTypes } else { r.why };
            if !failed.iter().any(|f| (f.0, f.1, f.2, &f.3, &f.4) == (r.at, ty, r.tr, &args, &why)) {
                failed.push((r.at, ty, r.tr, args, why));
            }
        }
        // A type alias's `impl Trait` is met from the alias's own where clauses only.
        for (at, v, tr, targs, alias, aargs) in std::mem::take(&mut self.alias_needed) {
            let tcx = self.tcx;
            let params = tcx.all_params(alias);
            let mut env = Vec::new();
            if params.len() == aargs.len() {
                for p in tcx.predicates[alias.0 as usize].clone() {
                    match p {
                        crate::ty::Pred::Trait(t, r) => {
                            let t = crate::ty::collect::subst(tcx, t, &params, &aargs);
                            let r = super::traits::subst_trait_ref(tcx, &r, &params, &aargs);
                            self.elaborate(t, &r, &mut env);
                        }
                        _ => {}
                    }
                }
            }
            let saved = std::mem::replace(&mut self.env_preds, env);
            let unmet = self.unmet_bound(v, tr, &targs);
            self.env_preds = saved;
            if let Some((ty, args)) = unmet
                && !failed.iter().any(|f| (f.0, f.1, f.2, &f.3) == (at, ty, tr, &args))
            {
                failed.push((at, ty, tr, args, ErrorKind::TraitNotImplemented));
            }
        }
        // What the body that defines a type alias's `impl Trait` hides is well formed only if the
        // bounds it relies on (the function's, for a closure) are the alias's own.
        for (at, v, alias, aargs) in std::mem::take(&mut self.alias_wf) {
            let tcx = self.tcx;
            let hv = self.infer.resolve(v);
            let wanted: Vec<(Ty, DefId, Vec<Ty>)> = match tcx.kind(hv) {
                TyKind::Closure(..) | TyKind::AsyncBlock(..) => {
                    let mut w = bounds_at(tcx, self.owner, &tcx.all_params(self.owner), &tcx.tys(tcx.identity_args(self.owner)).to_vec());
                    if let Some(p) = tcx.generics[self.owner.0 as usize].parent {
                        w.extend(bounds_at(tcx, p, &tcx.all_params(p), &tcx.tys(tcx.identity_args(p)).to_vec()));
                        // A trait's method has `Self: Trait` for what its body uses.
                        if self.r.defs[p.0 as usize].kind == DefKind::Trait {
                            let ids = tcx.tys(tcx.identity_args(p)).to_vec();
                            if let Some((&me, rest)) = ids.split_first() {
                                w.push((me, p, rest.to_vec()));
                            }
                        }
                    }
                    w
                }
                TyKind::Adt(d, l) => bounds_at(tcx, d, &tcx.all_params(d), &tcx.tys(l).to_vec()),
                TyKind::FnDef(d, l) => bounds_at(tcx, d, &tcx.all_params(d), &tcx.tys(l).to_vec()),
                _ => continue,
            };
            let params = tcx.all_params(alias);
            let mut env = Vec::new();
            if params.len() == aargs.len() {
                for p in tcx.predicates[alias.0 as usize].clone() {
                    if let crate::ty::Pred::Trait(t, r) = p {
                        let t = crate::ty::collect::subst(tcx, t, &params, &aargs);
                        let r = super::traits::subst_trait_ref(tcx, &r, &params, &aargs);
                        self.elaborate(t, &r, &mut env);
                    }
                }
            }
            let saved = std::mem::replace(&mut self.env_preds, env);
            for (ty, tr, targs) in wanted {
                if !ty_has_param(tcx, ty) {
                    continue;
                }
                if let Some((ty, args)) = self.unmet_bound(ty, tr, &targs)
                    && !failed.iter().any(|f| (f.0, f.1, f.2, &f.3) == (at, ty, tr, &args))
                {
                    failed.push((at, ty, tr, args, ErrorKind::TraitNotImplemented));
                }
            }
            self.env_preds = saved;
        }
        let mut said: FastMap<NodeId, u32> = FastMap::default();
        for (at, ty, tr, _, why) in &failed {
            if failed.iter().any(|o| o.0 == *at && o.1 == *ty && o.2 != *tr && self.has_supertrait(o.2, *tr, 0)) {
                continue;
            }
            let before = said.entry(*at).or_default();
            if *before == 0 {
                self.err(*at, why.clone());
            } else if matches!(why, ErrorKind::TraitNotImplemented | ErrorKind::TraitAlsoNotImplemented(_)) {
                // (`err` keeps one error to a node: these go beside it.)
                if self.located.iter().any(|l| l.0 == *at && matches!(l.1, ErrorKind::TraitNotImplemented | ErrorKind::TraitAlsoNotImplemented(_))) {
                    self.located.push((*at, ErrorKind::TraitAlsoNotImplemented(*before)));
                }
            }
            *before += 1;
        }
    }

    fn has_supertrait(&self, tr: DefId, of: DefId, depth: u32) -> bool {
        depth < 8
            && self.tcx.traits.get(&tr).is_some_and(|t| t.supertraits.iter().any(|s| s.def == of || self.has_supertrait(s.def, of, depth + 1)))
    }

    /// Whether `t: tr<args>` is certainly not so.
    pub(super) fn fails(&mut self, t: Ty, tr: DefId, args: &[Ty]) -> bool {
        self.unmet_bound(t, tr, args).is_some()
    }

    /// `t` and `args` as they are now known, if `t: tr<args>` is certainly
    /// not so. Only a bound whose types are all known, and are ones
    /// selection can be relied on for, is judged.
    fn unmet_bound(&mut self, t: Ty, tr: DefId, args: &[Ty]) -> Option<(Ty, Vec<Ty>)> {
        let transmute = self.tcx.lang.get("transmute_trait") == Some(&tr);
        let auto = transmute || self.tcx.traits.get(&tr).is_some_and(|x| x.is_auto);
        let settled = |cx: &mut Self, t: Ty| {
            let t = cx.infer.resolve(t);
            let t = cx.normalize(t, 1);
            let t = cx.infer.resolve(t);
            (!cx.tcx.has_infer(t) && !cx.tcx.has_error(t) && (auto || cx.is_judged(t))).then_some(t)
        };
        // A trait of this crate that no type of the head of `t` has an impl of, nor does a parameter: no
        // matter what is inside (`&_: Ref` of an impl for `&mut [_]`).
        {
            let rt = self.infer.resolve(t);
            let tcx = self.tcx;
            if tcx.has_infer(rt)
                && !tcx.has_error(rt)
                && self.located.is_empty()
                && !auto
                && self.r.defs[tr.0 as usize].krate == self.k
                && self.r.defs[tr.0 as usize].kind == DefKind::Trait
                && let Some(h) = (match tcx.kind(rt) {
                    TyKind::Ref(m, _) => Some((2u8, m as u32)),
                    TyKind::Tuple(l) => Some((1, tcx.tys(l).len() as u32)),
                    TyKind::Adt(d, _) => Some((0, d.0)),
                    TyKind::Slice(_) => Some((4, 0)),
                    TyKind::Array(..) => Some((5, 0)),
                    TyKind::Closure(..) => Some((12, 0)),
                    _ => None,
                })
            {
                let head = |x: Ty| -> Option<(u8, u32)> {
                    Some(match tcx.kind(x) {
                        TyKind::Ref(m, _) => (2, m as u32),
                        TyKind::Tuple(l) => (1, tcx.tys(l).len() as u32),
                        TyKind::Adt(d, _) => (0, d.0),
                        TyKind::Slice(_) => (4, 0),
                        TyKind::Array(..) => (5, 0),
                        TyKind::Ptr(..) => (3, 0),
                        TyKind::Str => (6, 0),
                        TyKind::Bool => (7, 0),
                        TyKind::Char => (8, 0),
                        TyKind::Int(_) => (9, 0),
                        TyKind::Uint(_) => (10, 0),
                        TyKind::Float(_) => (11, 0),
                        TyKind::Closure(..) => (12, 0),
                        _ => return None,
                    })
                };
                let blanket_or_same = tcx.impls.iter().any(|i| i.trait_ref.as_ref().is_some_and(|x| x.def == tr) && !i.negative && head(i.self_ty).is_none_or(|x| x == h));
                if !blanket_or_same && !self.assumed(rt, tr, args) {
                    return Some((rt, args.to_vec()));
                }
            }
        }
        // An impl for a type with an anonymous constant (`A<{ 6 + 1 }>` of `generic_const_exprs`) carries its
        // own arguments: a variable among them cannot be what holds it, so `A<_>: Bar<_>` of an impl
        // `impl<N> Bar<N> for A<{ 6 + 1 }>` is not so (the occurs check), not left open.
        {
            let rt = self.infer.resolve(t);
            let tcx = self.tcx;
            let unev = |x: Ty| matches!(tcx.kind(x), TyKind::Adt(_, l) if tcx.tys(l).into_iter().any(|a| matches!(tcx.kind(a), TyKind::ConstArg(c) if matches!(tcx.const_of(c), Const::Unev(..)))));
            if tcx.has_infer(rt)
                && !tcx.has_error(rt)
                && !auto
                && self.located.is_empty()
                && matches!(tcx.kind(rt), TyKind::Adt(..))
                && self.r.defs[tr.0 as usize].krate == self.k
                && self.r.defs[tr.0 as usize].kind == DefKind::Trait
                && !self.assumed(rt, tr, args)
            {
                let cands: Vec<usize> = (0..tcx.impls.len()).filter(|&i| tcx.impls[i].trait_ref.as_ref().is_some_and(|x| x.def == tr) && !tcx.impls[i].negative).collect();
                if cands.iter().any(|&i| unev(tcx.impls[i].self_ty)) {
                    let args_now: Vec<Ty> = args.iter().map(|&a| self.infer.resolve(a)).collect();
                    let mut any = false;
                    for i in cands {
                        let snap = self.probe();
                        let m = self.impl_matches(i, rt, &args_now, 1).is_some();
                        self.rollback(snap);
                        if m {
                            any = true;
                            break;
                        }
                    }
                    if !any {
                        return Some((rt, args.to_vec()));
                    }
                }
            }
        }
        // An opaque type has what its bounds say (and what blanket impls give): `impl Debug: FromIterator<_>` is not so.
        {
            let rt = self.infer.resolve(t);
            if let TyKind::Opaque(..) = self.tcx.kind(rt)
                && !self.tcx.has_infer(rt)
                && !auto
                && !self.is_builtin_marker_pub(tr, rt)
                && self.located.is_empty()
                && !self.assumed(rt, tr, args)
                && !self.type_bounds(rt).iter().any(|p| matches!(p, Pred::Trait(_, b) if b.def == tr))
                && self.tcx.lang.get("sized") != Some(&tr)
                && !self.tcx.impls.iter().any(|i| {
                    i.trait_ref.as_ref().is_some_and(|x| x.def == tr) && !i.negative && matches!(self.tcx.kind(i.self_ty), TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Projection(..))
                })
            {
                return Some((rt, args.to_vec()));
            }
        }
        // An `async` block is no coroutine, nor a coroutine a future, whatever is not known yet.
        {
            let rt = self.infer.resolve(t);
            let is = |n: &str| self.tcx.lang.get(n) == Some(&tr);
            if matches!(self.tcx.kind(rt), TyKind::AsyncBlock(..)) && is("coroutine") || matches!(self.tcx.kind(rt), TyKind::Coroutine(..)) && is("future_trait") {
                return Some((rt, args.to_vec()));
            }
        }
        // An `unsafe fn` (or one of another ABI) is no `Fn*`, whatever its generic arguments are yet.
        {
            let rt = self.infer.resolve(t);
            if matches!(self.tcx.kind(rt), TyKind::FnDef(..))
                && ["fn", "fn_mut", "fn_once", "async_fn", "async_fn_mut", "async_fn_once"].iter().any(|l| self.tcx.lang.get(l) == Some(&tr))
                && self.not_plainly_callable(rt)
                && !self.tcx.has_error(rt)
            {
                return Some((rt, args.to_vec()));
            }
        }
        // A number not yet fixed (`{integer}`, `{float}`) meets a trait of this crate with no impl for any
        // number (nor a blanket one): `{integer}: Scalar` of an impl for `f64` is not so.
        {
            let rt = self.infer.shallow(t);
            let tcx = self.tcx;
            if let TyKind::Infer(_) = tcx.kind(rt)
                && let Some(vk) = self.infer.var_kind(rt)
                && matches!(vk, VarKind::Int | VarKind::Float)
                && !auto
                && args.is_empty()
                && self.located.iter().all(|l| l.1 == ErrorKind::MismatchedTypes)
                && self.r.defs[tr.0 as usize].krate == self.k
                && self.r.defs[tr.0 as usize].kind == DefKind::Trait
                && !self.assumed(rt, tr, args)
            {
                let int = matches!(vk, VarKind::Int);
                let possible = tcx.impls.iter().any(|i| {
                    i.trait_ref.as_ref().is_some_and(|x| x.def == tr)
                        && !i.negative
                        && match tcx.kind(i.self_ty) {
                            TyKind::Int(_) | TyKind::Uint(_) => int,
                            TyKind::Float(_) => !int,
                            TyKind::Param(_) | TyKind::Infer(_) | TyKind::Projection(..) | TyKind::Error => true,
                            _ => false,
                        }
                });
                if !possible {
                    return Some((rt, Vec::new()));
                }
            }
        }
        let t = match settled(self, t) {
            Some(t) => t,
            // A struct with a `_` left in it (`Misc<_>: From<T>`) is judged by its head when the
            // arguments are known and nothing else is wrong.
            None => {
                let rt = self.infer.resolve(t);
                let known_args = args.iter().all(|&a| settled(self, a).is_some());
                if !auto && known_args && self.located.is_empty() && !self.tcx.has_error(rt) && matches!(self.tcx.kind(rt), TyKind::Adt(..)) && !self.only_numeric_infer(rt) {
                    rt
                } else {
                    return None;
                }
            }
        };
        // `T: PartialEq` is `T: PartialEq<T>`; a trait missing arguments
        // has them filled in here, and is judged only if they are known.
        let args_in = args.to_vec();
        let args = self.full_trait_args(tr, t, args.to_vec());
        // (What may be assumed need not be known to say that nothing is
        // transmutable between parameters.)
        let args = args.into_iter().enumerate().map(|(i, a)| settled(self, a).or((transmute && i == 1).then_some(a))).collect::<Option<Vec<Ty>>>();
        let Some(args) = args else {
            // (Of a type that is known, with arguments that are not: no impl of the trait for it, whatever they are, is none.)
            if auto || transmute {
                return None;
            }
            let args = self.full_trait_args(tr, t, args_in);
            let open: Vec<Ty> = args.iter().map(|&a| if self.tcx.has_infer(self.infer.resolve(a)) { self.infer.fresh() } else { self.infer.resolve(a) }).collect();
            // (Only where no impl could be for it, even by a parameter: what an impl's `where` needs of the unknown is another matter.)
            let tcx = self.tcx;
            let head = |x: Ty| -> Option<(u8, u32)> {
                Some(match tcx.kind(x) {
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
            let Some(h) = head(t) else { return None };
            let candidate = tcx.impls.iter().any(|i| i.trait_ref.as_ref().is_some_and(|x| x.def == tr) && !i.negative && head(i.self_ty).is_none_or(|x| x == h));
            if candidate {
                return None;
            }
            return (!open.iter().any(|&a| self.tcx.has_error(a)) && self.unmet(t, tr, &open)).then_some((t, args.iter().map(|&a| self.infer.resolve(a)).collect()));
        };
        self.unmet(t, tr, &args).then_some((t, args))
    }

    /// The inherent impl definition `d` is in.
    pub(super) fn inherent_impl_of(&self, d: DefId) -> Option<DefId> {
        let imp = self.tcx.generics[d.0 as usize].parent?;
        self.tcx.impl_index.get(&imp).is_some_and(|&i| self.tcx.impls[i].trait_ref.is_none()).then_some(imp)
    }

    /// Whether no impl or assumption gives `t: tr<targs>`, both wholly
    /// known.
    pub(super) fn unmet(&mut self, t: Ty, tr: DefId, targs: &[Ty]) -> bool {
        let tcx = self.tcx;
        if tcx.lang.get("transmute_trait") == Some(&tr) {
            return self.transmute_fails(t, targs);
        }
        // An impl whose header has an error (`impl B for &Missing`) stands
        // for what was meant, which is not known: nothing is judged unmet
        // against its trait (an error type fits every type).
        if tcx.sig_errors > 0
            && tcx.impls.iter().any(|i| self.r.defs[i.def.0 as usize].krate == self.k && i.trait_ref.as_ref().is_some_and(|x| x.def == tr) && !i.negative && (tcx.has_error(i.self_ty) || tcx.tys(i.trait_ref.as_ref().unwrap().args).iter().any(|&a| tcx.has_error(a))))
        {
            return false;
        }
        // A trait alias holds if what it stands for does.
        if self.r.defs[tr.0 as usize].kind == DefKind::TraitAlias {
            let params = tcx.all_params(tr);
            if params.len() != 1 || !targs.is_empty() {
                return false;
            }
            let own = tcx.mk(TyKind::Param(params[0]));
            return bounds_at(tcx, tr, &params, &[t]).len() == tcx.predicates[tr.0 as usize].len()
                && tcx.predicates[tr.0 as usize].clone().iter().any(|p| match p {
                    Pred::Trait(s, b) if *s == own && b.def != tr => self.unmet(t, b.def, &tcx.tys(b.args)),
                    _ => false,
                });
        }
        // `dyn Tr<A = T>: Tr` needs `T` to meet the bounds declared on `A`.
        if let TyKind::Dyn(d) = tcx.kind(t) {
            for obj in tcx.dyn_of(d).traits {
                if obj.def != tr && !self.has_supertrait(obj.def, tr, 0) {
                    continue;
                }
                for &(assoc, value) in &obj.bindings {
                    let value = self.infer.resolve(value);
                    if tcx.has_infer(value) || tcx.has_error(value) || !self.is_judged(value) {
                        continue;
                    }
                    for p in tcx.predicates[assoc.0 as usize].clone() {
                        if let Pred::Trait(pt, b) = p
                            && matches!(tcx.kind(pt), TyKind::Projection(x, _) if x == assoc)
                            && tcx.tys(b.args).is_empty()
                            && self.unmet(value, b.def, &[])
                        {
                            return true;
                        }
                    }
                }
            }
        }
        // (Traits the compiler implements itself are not judged.)
        if ["sized", "meta_sized", "pointee_sized", "destruct", "freeze", "unsize", "tuple_trait", "discriminant_kind", "pointee_trait", "async_fn", "async_fn_mut", "async_fn_once", "try_as_dyn"]
                .iter()
                .any(|l| tcx.lang.get(l) == Some(&tr))
            // (`Tuple` of a number, a struct or a reference is plainly unmet.)
            && !(tcx.lang.get("tuple_trait") == Some(&tr)
                && matches!(tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Adt(..) | TyKind::Ref(..)))
        {
            return false;
        }
        // Of what is callable, only types that could not be are judged.
        if ["fn", "fn_mut", "fn_once"].iter().any(|l| tcx.lang.get(l) == Some(&tr))
            && !self.not_plainly_callable(t)
            && !matches!(tcx.kind(t), TyKind::Param(_) | TyKind::Adt(..) | TyKind::Bool | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Str | TyKind::Tuple(_))
        {
            return false;
        }
        if tcx.traits.get(&tr).is_some_and(|x| x.is_auto) {
            return self.auto_fails(t, tr, &mut Vec::new());
        }
        let s = self.probe();
        // `T: PartialEq` is `T: PartialEq<T>`.
        let targs: Vec<Ty> = self.full_trait_args(tr, t, targs.to_vec()).into_iter().map(|a| self.normalize(a, 1)).collect();
        // (Deeper than elsewhere: a chain of references, each an impl needing the next, `&mut &mut V: Iterator`.)
        let deeper = self.where_depth.max(6);
        let saved_depth = std::mem::replace(&mut self.where_depth, deeper);
        let no = matches!(self.select(t, tr, &targs, 0), super::traits::Select::No);
        self.where_depth = saved_depth;
        self.rollback(s);
        no
    }

    /// Whether selection is relied on to say that `t` implements nothing:
    /// not for types made of what only this body or its bounds can see
    /// through.
    pub(super) fn is_judged(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Bool | TyKind::Str | TyKind::Param(_) => true,
            TyKind::Tuple(l) | TyKind::Adt(_, l) => tcx.tys(l).into_iter().all(|x| self.is_judged(x)),
            TyKind::Ref(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.is_judged(x),
            TyKind::Projection(_, l) => tcx.tys(l).into_iter().all(|x| matches!(tcx.kind(x), TyKind::Param(_)) || matches!(tcx.kind(x), TyKind::Projection(..)) && self.is_judged(x)),
            TyKind::Opaque(..) => true,
            TyKind::Closure(..) => true,
            TyKind::Dyn(_) | TyKind::FnDef(..) | TyKind::FnPtr(_) => true,
            TyKind::Ptr(_, x) => self.is_judged(x),
            TyKind::AsyncBlock(..) | TyKind::Coroutine(..) | TyKind::GenBlock(..) => true,
            TyKind::Infer(_) | TyKind::Error => false,
            _ => true,
        }
    }
}

/// Whether a type is, or holds, a generic parameter (only those are met from a where clause).
fn ty_has_param(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Param(_) => true,
        TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::Projection(_, l) => tcx.tys(l).into_iter().any(|x| ty_has_param(tcx, x)),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => ty_has_param(tcx, x),
        _ => false,
    }
}

/// Whether `ty: tr` has one impl, whose self type is `ty` but for
/// constant arguments of other values.
pub(super) fn only_constants_differ(tcx: &TyCtxt, ty: Ty, tr: DefId) -> bool {
    fn value(tcx: &TyCtxt, c: crate::ty::ConstId) -> Option<u128> {
        match tcx.const_of(c) {
            Const::Value(v) => Some(v),
            Const::Unev(i, _) => value(tcx, i),
            _ => None,
        }
    }
    let TyKind::Adt(d, l) = tcx.kind(ty) else { return false };
    let mut impls = tcx.impls.iter().filter(|i| i.trait_ref.as_ref().is_some_and(|x| x.def == tr));
    let (Some(i), None) = (impls.next(), impls.next()) else { return false };
    if i.negative {
        return false;
    }
    let TyKind::Adt(d2, l2) = tcx.kind(i.self_ty) else { return false };
    if d != d2 {
        return false;
    }
    let (xs, ys) = (tcx.tys(l), tcx.tys(l2));
    let mut differ = false;
    for (&a, &b) in xs.iter().zip(ys.iter()) {
        if a == b {
            continue;
        }
        match (tcx.kind(a), tcx.kind(b)) {
            (TyKind::ConstArg(c), TyKind::ConstArg(e)) if let (Some(x), Some(y)) = (value(tcx, c), value(tcx, e)) && x != y => differ = true,
            _ => return false,
        }
    }
    differ
}

