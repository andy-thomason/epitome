//! Traits in a body: which impl (or bound) makes a type implement a
//! trait, what an associated type is for a type, and what is built on
//! those (trait methods, operators, `Deref`, `Fn`, `IntoIterator`, `?`).
//!
//! Selection looks, in order, at:
//!
//! - what the body may assume: its item's (and parents') `where` clauses,
//!   with supertraits added, and the bounds of a `dyn` or `impl Trait`;
//! - obligations made while checking (a generic function's bounds on the
//!   variables standing for its parameters, an `impl Trait` result's
//!   bounds), which only say something about that same variable;
//! - closures, function items and pointers for the `Fn` traits, and
//!   `Sized` for everything;
//! - impls of the trait, found by the head of the type (and blanket impls),
//!   each tried in a snapshot, with its own `where` clauses checked a few
//!   levels deep.
//!
//! One impl matching is a result; several is ambiguous, which is not an
//! error: the variables may be settled later, and anything waiting on an
//! associated type is kept as a pending obligation, tried again later.

use super::check::{FnCtxt, Head, head};
use super::Adjust;
use super::infer::VarKind;
use crate::ast::{Kind, NodeId};
use crate::hash::FastMap;
use crate::resolve::{DefId, DefKind, ModId, Ns, Res};
use crate::ty::collect::subst;
use crate::ty::{Mutbl, Pred, TraitRef, Ty, TyKind};

/// A trait's impls, found by the head of their self type; `blanket` are
/// those whose self type is a parameter (or has no head).
#[derive(Default)]
pub struct TraitImpls {
    pub by_head: FastMap<Head, Vec<usize>>,
    pub blanket: Vec<usize>,
    pub all: Vec<usize>,
}

/// What makes a type implement a trait.
#[derive(Clone, Debug)]
pub(super) enum Source {
    /// An impl, with its arguments.
    Impl(usize, Vec<Ty>),
    /// Something the body may assume (or an obligation on a variable).
    Bound,
    /// Built in; for the `Fn` traits, the result type, and for `Future`
    /// (of an `async` block) the output.
    Builtin(Option<Ty>),
}

#[derive(Clone, Debug)]
pub(super) enum Select {
    No,
    Yes(Source),
    Ambiguous,
}

impl Select {
    pub(super) fn holds(&self) -> bool {
        !matches!(self, Select::No)
    }
}

/// How deep impls' `where` clauses are checked, and projections followed.
const MAX_DEPTH: u32 = 6;
/// How deep an associated type that is another projection is followed.
const MAX_PROJ_NEST: u32 = 64;

/// How deep impls' `where` clauses are checked when a projection's impl is
/// ambiguous at a body's usual depth.
const DEEP_WHERE: u32 = 4;

impl<'a, 's> FnCtxt<'a, 's> {
    // ---- the predicates a body starts with ----

    /// What the body of `owner` may assume: its and its parents'
    /// predicates, `Self: Trait` in a trait, and all their supertraits.
    pub(super) fn env_predicates(&mut self) {
        let tcx = self.tcx;
        let mut preds = Vec::new();
        let mut o = Some(self.owner);
        while let Some(d) = o {
            preds.extend(tcx.predicates[d.0 as usize].iter().cloned());
            if self.r.defs[d.0 as usize].kind == DefKind::Trait {
                let params = tcx.all_params(d);
                if let Some((&s, rest)) = params.split_first() {
                    let self_ty = self.mk(TyKind::Param(s));
                    let args: Vec<Ty> = rest.iter().map(|&p| tcx.param_arg(p)).collect();
                    preds.push(Pred::Trait(self_ty, TraitRef { def: d, args: tcx.list(args), bindings: Vec::new(), assoc_bounds: Vec::new() }));
                }
            }
            o = tcx.generics[d.0 as usize].parent;
        }
        let mut out = Vec::new();
        for p in preds {
            match p {
                Pred::Trait(t, tr) => self.elaborate(t, &tr, &mut out),
                p => {
                    if !out.contains(&p) {
                        out.push(p)
                    }
                }
            }
        }
        self.env_preds = out;
        // `where <S as Identity<Q>>::T: Clone` is `S: Clone` when the
        // projection can be worked out: that too.
        let n = self.env_preds.len();
        for i in 0..n {
            let Pred::Trait(t, tr) = self.env_preds[i].clone() else { continue };
            // `F: FnMut(B, Self::Item) -> R`, with `Self::Item` worked out (`I::Item`): that bound too, as a body's calls meet it so.
            let targs = self.tcx.tys(tr.args);
            if targs.iter().any(|&a| has_projection(self.tcx, a)) {
                let nargs: Vec<Ty> = targs
                    .iter()
                    .map(|&a| {
                        let n = self.normalize(a, 1);
                        self.infer.resolve(n)
                    })
                    .collect();
                if nargs[..] != targs[..] && nargs.iter().all(|&a| !self.tcx.has_infer(a)) {
                    let ntr = TraitRef { args: self.tcx.list(nargs), ..tr.clone() };
                    let mut more = Vec::new();
                    self.elaborate(t, &ntr, &mut more);
                    for p in more {
                        if !self.env_preds.contains(&p) {
                            self.env_preds.push(p);
                        }
                    }
                }
            }
            if !matches!(self.tcx.kind(t), TyKind::Projection(..)) {
                // `[<M<R, <A as Alloc<R>>::Buffer> as S>::Cell]: V`: the
                // projections inside the type are worked out, as a body's
                // types are, so that the bound meets what the body has.
                if has_projection(self.tcx, t) {
                    let nt = self.normalize(t, 1);
                    let nt = self.infer.resolve(nt);
                    if nt != t && !self.tcx.has_infer(nt) {
                        let mut more = Vec::new();
                        self.elaborate(nt, &tr, &mut more);
                        for p in more {
                            if !self.env_preds.contains(&p) {
                                self.env_preds.push(p);
                            }
                        }
                    }
                }
                continue;
            }
            let nt = self.normalize(t, 1);
            let nt = self.infer.resolve(nt);
            if nt != t && !self.tcx.has_infer(nt) && !matches!(self.tcx.kind(nt), TyKind::Projection(..)) {
                let mut more = Vec::new();
                self.elaborate(nt, &tr, &mut more);
                for p in more {
                    if !self.env_preds.contains(&p) {
                        self.env_preds.push(p);
                    }
                }
            }
        }
    }

    /// `t: tr`, its bindings as projections, and the same for each
    /// supertrait, into `out` (once each).
    pub(super) fn elaborate(&self, t: Ty, tr: &TraitRef, out: &mut Vec<Pred>) {
        let tcx = self.tcx;
        let p = Pred::Trait(t, tr.clone());
        if out.contains(&p) || out.len() > 256 {
            return;
        }
        out.push(p);
        for &(assoc, b) in &tr.bindings {
            let mut args = vec![t];
            args.extend(tcx.tys(tr.args));
            out.push(Pred::Projection(t, assoc, tcx.list(args), b));
        }
        for (assoc, b) in &tr.assoc_bounds {
            let mut args = vec![t];
            args.extend(tcx.tys(tr.args));
            let p = self.mk(TyKind::Projection(*assoc, tcx.list(args)));
            self.elaborate(p, b, out);
        }
        let Some(def) = tcx.traits.get(&tr.def) else { return };
        let params = tcx.all_params(tr.def);
        let mut args = vec![t];
        args.extend(tcx.tys(tr.args));
        // Arguments not written take their defaults (`T: BytewiseEq` is
        // `BytewiseEq<T>`, so its supertrait `PartialEq<Rhs>` is
        // `PartialEq<T>`).
        let defaults = &tcx.generics[tr.def.0 as usize].defaults;
        while args.len() < params.len() {
            let Some(d) = defaults.get(args.len()).copied().flatten() else { break };
            let a = subst(tcx, d, &params[..args.len()], &args);
            args.push(a);
        }
        for sup in &def.supertraits {
            let sup = subst_trait_ref(tcx, sup, &params, &args);
            self.elaborate(t, &sup, out);
        }
    }

    /// The predicates a `dyn` or `impl Trait` type `t` brings.
    pub(super) fn type_bounds(&self, t: Ty) -> Vec<Pred> {
        let tcx = self.tcx;
        let mut out = Vec::new();
        match tcx.kind(t) {
            TyKind::Dyn(d) => {
                for tr in tcx.dyn_of(d).traits {
                    self.elaborate(t, &tr, &mut out);
                }
            }
            TyKind::Opaque(o, l) => {
                let def = tcx.opaque(o);
                let params = tcx.all_params(def.owner);
                let args = tcx.tys(l);
                for tr in def.bounds {
                    let tr = subst_trait_ref(tcx, &tr, &params, &args);
                    self.elaborate(t, &tr, &mut out);
                }
            }
            // `<T as Trait>::A`: what the trait declares of `A`.
            TyKind::Projection(a, l) => {
                let params = tcx.all_params(a);
                let args = tcx.tys(l);
                for p in &tcx.predicates[a.0 as usize] {
                    match p {
                        Pred::Trait(pt, tr) if args.len() >= params.len() || params.len() == args.len() + tcx.generics[a.0 as usize].own.len() => {
                            let pt = subst(tcx, *pt, &params, &args);
                            // (Its own bound names it by `Self` only: `type A<U>: Tr`.)
                            let pt = match tcx.kind(pt) {
                                TyKind::Projection(a2, l2) if a2 == a && tcx.tys(l2).len() < args.len() => self.mk(TyKind::Projection(a, tcx.list(args.clone().to_vec()))),
                                _ => pt,
                            };
                            if pt == t || self.infer.resolve(pt) == self.infer.resolve(t) {
                                let tr = subst_trait_ref(tcx, tr, &params, &args);
                                self.elaborate(t, &tr, &mut out);
                            }
                        }
                        _ => {}
                    }
                }
                // And the `where` clauses on it of the trait it, or a
                // projection it is of, belongs to (`where Self::Iter:
                // Iterator, <Self::Iter as Iterator>::Item: Bar`), which
                // hold as its bounds do.
                let mut cur = t;
                while let TyKind::Projection(a, l) = tcx.kind(cur) {
                    let args = tcx.tys(l);
                    if let Some(tr) = self.trait_of(a) {
                        let tparams = tcx.all_params(tr);
                        if args.len() >= tparams.len() {
                            let targs = &args[..tparams.len()];
                            for p in &tcx.predicates[tr.0 as usize] {
                                if let Pred::Trait(pt, ptr) = p
                                    && subst(tcx, *pt, &tparams, targs) == t
                                {
                                    let ptr = subst_trait_ref(tcx, ptr, &tparams, targs);
                                    self.elaborate(t, &ptr, &mut out);
                                }
                            }
                        }
                    }
                    let Some(&base) = args.first() else { break };
                    cur = base;
                }
            }
            _ => {}
        }
        out
    }

    /// `pred`, from a generic item used at arguments that are variables:
    /// kept to say what those variables must be.
    pub(super) fn oblige(&mut self, pred: Pred) {
        let self_ty = match &pred {
            Pred::Trait(t, _) | Pred::Projection(t, ..) => *t,
        };
        // Checked against impls once known: the arguments' unknowns, or
        // the type's (an opaque type's hidden type, bound by its bounds).
        if let Pred::Trait(t, tr) = &pred
            && self.pending_traits.len() < 4096
            && (self.tcx.tys(tr.args).into_iter().any(|a| self.tcx.has_infer(self.infer.resolve(a)))
                || self.infer.var_kind(self.infer.shallow(*t)) == Some(VarKind::General))
        {
            self.pending_traits.push((*t, tr.def, tr.args));
        }
        // `S: R<E = A>` with `S` known and `A` not: `A` is `S`'s `E`.
        if let Pred::Projection(_, a, l, t) = &pred
            && !self.tcx.has_infer(self.infer.resolve(self_ty))
            && self.tcx.has_infer(self.infer.resolve(*t))
        {
            let args = self.tcx.tys(*l);
            let v = self.project_or_var(*a, &args);
            self.infer.unify(v, *t);
            return;
        }
        if !self.tcx.has_infer(self.infer.resolve(self_ty)) || self.obligations.len() > 4096 {
            return;
        }
        if let Pred::Projection(_, a, l, t) = &pred {
            self.pending.push((*a, *l, *t));
            if let Some(c) = self.cur_expr { self.pending_at.entry(*t).or_insert(c); }
        }
        self.obligations.push(pred);
    }

    /// The predicates of item `d` (and its parents) at arguments `args`,
    /// as obligations.
    pub(super) fn oblige_item(&mut self, d: DefId, args: &[Ty]) {
        self.oblige_item_in(d, args, false)
    }

    /// The well-formedness of `<args[0] as Trait<..>>::Assoc`, written in
    /// the body: the trait's own bounds on its parameters
    /// (`U: EqualTo<Ty = Self>`), which can guide inference.
    pub(super) fn oblige_wf(&mut self, tr: DefId, args: &[Ty]) {
        self.oblige_item_in(tr, args, true)
    }

    fn oblige_item_in(&mut self, d: DefId, args: &[Ty], wf: bool) {
        let tcx = self.tcx;
        let params = tcx.all_params(d);
        let mut o = Some(d);
        while let Some(x) = o {
            // An inherent impl's `where` clauses are its methods' too
            // (`impl<T, F: FnOnce(T)> DropGuard<T, F>`: what `new`'s closure
            // takes); a trait's or a trait impl's are not obligations here.
            let kind = self.r.defs[x.0 as usize].kind;
            let inherent = kind == DefKind::Impl && tcx.impl_index.get(&x).is_some_and(|&i| tcx.impls[i].trait_ref.is_none());
            if matches!(kind, DefKind::Impl | DefKind::Trait) && !inherent && !(wf && x == d) {
                break;
            }
            for p in tcx.predicates[x.0 as usize].clone() {
                // (Not `Self: Trait`, which is what is being asked.)
                if wf && matches!(&p, Pred::Trait(_, tr) if tr.def == d) {
                    continue;
                }
                // Substituted, with projections in them normalised (or
                // variables standing for them), so that a closure checked
                // against them sees through `<Self as Iterator>::Item`.
                let sub = |cx: &mut Self, t: Ty| {
                    let t = subst(tcx, t, &params, args);
                    cx.normalize(t, 0)
                };
                let p = match p {
                    Pred::Trait(t, tr) => {
                        let tr = subst_trait_ref(tcx, &tr, &params, args);
                        let targs: Vec<Ty> = tcx.tys(tr.args).into_iter().map(|x| self.normalize(x, 0)).collect();
                        let bindings = tr.bindings.iter().map(|&(d, b)| (d, self.normalize(b, 0))).collect();
                        let tr = TraitRef { args: tcx.list(targs), bindings, ..tr };
                        Pred::Trait(sub(self, t), tr)
                    }
                    Pred::Projection(t, a, l, b) => {
                        let l2: Vec<Ty> = tcx.tys(l).into_iter().map(|x| sub(self, x)).collect();
                        Pred::Projection(sub(self, t), a, tcx.list(l2), sub(self, b))
                    }
                };
                // `<T as Foo>::ASSOC<?N> == 10` (an associated const's
                // binding): the impl'"'"'s value for it, equal to 10, settles `?N`.
                if let Pred::Projection(t, a, l, b) = &p
                    && self.r.defs[a.0 as usize].kind == DefKind::AssocConst
                {
                    let args = tcx.tys(*l);
                    self.solve_const_projection(*a, &args, *b);
                    let _ = t;
                }
                // Unknowns in it (`C<?N>: Foo<3>`): the one impl that fits
                // may settle them.
                if let Pred::Trait(t, tr) = &p
                    && Some(&tr.def) != tcx.lang.get("sized")
                    && (tcx.has_infer(self.infer.resolve(*t))
                        || tcx.tys(tr.args).iter().any(|&a| tcx.has_infer(self.infer.resolve(a))))
                {
                    self.pending_traits.push((*t, tr.def, tr.args));
                }
                self.oblige(p);
            }
            o = tcx.generics[x.0 as usize].parent;
        }
    }

    /// `<args[0] as Trait<..>>::assoc<own..> == want` for an associated
    /// const: what the impl gives it, made equal to `want`.
    fn solve_const_projection(&mut self, assoc: DefId, args: &[Ty], want: Ty) {
        let tcx = self.tcx;
        let Some(tr) = self.trait_of(assoc) else { return };
        let ntr = tcx.all_params(tr).len();
        if args.len() < ntr {
            return;
        }
        let name = self.r.defs[assoc.0 as usize].name;
        let Select::Yes(Source::Impl(i, iargs)) = self.select(args[0], tr, &args[1..ntr], 0) else { return };
        let Some(item) = self.impl_item(i, name, Ns::Value) else { return };
        let Some(value) = self.const_item_value(item) else { return };
        // The impl'"'"'s own arguments, then the const'"'"'s.
        let params = tcx.all_params(item);
        let mut a = iargs;
        a.extend_from_slice(&args[ntr..]);
        if a.len() != params.len() {
            return;
        }
        let c = crate::ty::collect::subst_const(tcx, value, &params, &a);
        let got = self.mk(TyKind::ConstArg(c));
        self.infer.unify(got, want);
    }

    /// The value of a `const` item, as a constant: its initializer, if it
    /// is a literal or a const parameter.
    fn const_item_value(&self, item: DefId) -> Option<crate::ty::ConstId> {
        let (k, f, node) = self.env.at_of(item);
        let ast = self.env.ast(k, f);
        let e = ast.children(node).iter().rev().copied().find(|&c| {
            matches!(ast.kind(c), Kind::Literal | Kind::PathExpr | Kind::Unary | Kind::Block)
        })?;
        let mut l = crate::ty::lower::Lower {
            tcx: self.tcx,
            env: &self.env,
            expanding: crate::hash::FastSet::default(),
            impl_self: None,
            holes: false,
            k,
            file: f,
            owner: item,
            failed: false,
        };
        Some(l.konst(e))
    }

    /// A snapshot of inference and of the obligations.
    pub(super) fn probe(&self) -> (super::infer::Snapshot, usize, usize, usize) {
        (self.infer.snapshot(), self.obligations.len(), self.pending.len(), self.pending_traits.len())
    }

    pub(super) fn rollback(&mut self, s: (super::infer::Snapshot, usize, usize, usize)) {
        self.infer.rollback(s.0);
        self.obligations.truncate(s.1);
        self.pending.truncate(s.2);
        self.pending_traits.truncate(s.3);
    }

    /// Whether a predicate's self type `pt` is `t`: by unifying, unless
    /// `pt` is still a variable (an obligation), which only matches itself.
    fn self_matches(&mut self, pt: Ty, t: Ty) -> bool {
        let ps = self.infer.shallow(pt);
        if self.infer.var_kind(ps).is_some() || self.infer.var_kind(t).is_some() {
            return ps == t;
        }
        self.infer.unify(ps, t)
    }

    fn args_unify(&mut self, a: &[Ty], b: &[Ty]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| self.infer.unify(x, y))
    }

    /// Whether `t: tr<targs>` is something the body may assume (or an
    /// obligation on `t`), unifying `targs` with it if so.
    pub(super) fn assumed(&mut self, t: Ty, tr: DefId, targs: &[Ty]) -> bool {
        self.assumed_with(t, tr, targs, None)
    }

    /// The same, or (given `all`) what each bound that fits would make
    /// `targs`, none of them kept.
    fn assumed_with(&mut self, t: Ty, tr: DefId, targs: &[Ty], mut all: Option<&mut Vec<Vec<Ty>>>) -> bool {
        let tcx = self.tcx;
        let open = targs.iter().any(|&a| tcx.has_infer(self.infer.resolve(a)));
        let bounds = self.type_bounds(t);
        let n = self.env_preds.len() + self.obligations.len();
        for i in 0..n + bounds.len() {
            let p = if i < self.env_preds.len() {
                &self.env_preds[i]
            } else if i < n {
                &self.obligations[i - self.env_preds.len()]
            } else {
                &bounds[i - n]
            };
            let Pred::Trait(pt, ptr) = p else { continue };
            if ptr.def != tr {
                continue;
            }
            let (pt, pargs) = (*pt, ptr.args);
            // An obligation says something only while its type is a
            // variable; once known, the impl that satisfies it is needed.
            let obligation = i >= self.env_preds.len() && i < n;
            if obligation && self.infer.var_kind(self.infer.shallow(pt)).is_none() {
                continue;
            }
            let s = self.probe();
            let pargs = self.full_trait_args(tr, pt, tcx.tys(pargs).to_vec());
            if self.self_matches(pt, t) && self.args_unify(&pargs, targs) {
                match all.as_deref_mut() {
                    None => {
                        // Two bounds fit arguments not known yet (`(): Tr<T>` and `(): Tr<u32>` for `(): Tr<?U>`): it holds, and says nothing of them.
                        if open && i < self.env_preds.len() {
                            self.rollback(s);
                            let another = (i + 1..self.env_preds.len()).any(|j| {
                                let Pred::Trait(pt2, ptr2) = self.env_preds[j].clone() else { return false };
                                if ptr2.def != tr {
                                    return false;
                                }
                                let s2 = self.probe();
                                let pa2 = self.full_trait_args(tr, pt2, tcx.tys(ptr2.args).to_vec());
                                let fits = self.self_matches(pt2, t) && self.args_unify(&pa2, targs);
                                self.rollback(s2);
                                fits
                            });
                            if another {
                                return true;
                            }
                            // A bound with no parameter in it once its projections are worked out is global: an impl beside it is as good.
                            let mut global = true;
                            for x in std::iter::once(pt).chain(tcx.tys(pargs_list(&self.env_preds[i])).to_vec()) {
                                let nx = self.normalize(x, MAX_DEPTH - 1);
                                let nx = self.infer.resolve(nx);
                                if super::has_param(tcx, nx) {
                                    global = false;
                                }
                            }
                            if global && tcx.impls.iter().any(|x| x.trait_ref.as_ref().is_some_and(|r| r.def == tr)) {
                                return true;
                            }
                            // (Not ambiguous: the first is the one.)
                            let pargs = self.full_trait_args(tr, pt, tcx.tys(pargs_list(&self.env_preds[i])).to_vec());
                            let _ = self.self_matches(pt, t) && self.args_unify(&pargs, targs);
                        }
                        return true;
                    }
                    Some(all) => {
                        // (Equal once normalized: `Into<String>` and `Into<<T
                        // as Elaborate>::Assoc>` with `Assoc = String`.)
                        let got: Vec<Ty> = targs
                            .iter()
                            .map(|&a| {
                                let r = self.infer.resolve(a);
                                let n = self.normalize(r, MAX_DEPTH - 1);
                                self.infer.resolve(n)
                            })
                            .collect();
                        if !all.contains(&got) {
                            all.push(got);
                        }
                        self.rollback(s);
                        continue;
                    }
                }
            }
            self.rollback(s);
            // A supertrait's arguments may name the bound's own
            // projections (`Module: Mul<<Self as Module>::Ring>` with
            // `Ring = R`): worked out, shallowly.
            if pargs.iter().any(|&x| has_projection(tcx, x)) {
                let pargs: Vec<Ty> = pargs.iter().map(|&x| self.normalize(x, MAX_DEPTH - 1)).collect();
                if self.self_matches(pt, t) && self.args_unify(&pargs, targs) {
                    return true;
                }
                self.rollback(s);
            }
        }
        false
    }

    // ---- selection ----

    /// Traits the compiler implements itself (or that hold for every type
    /// as far as type checking cares): `Sized` and its kin, `Tuple` for
    /// tuples, auto traits, and `Copy`/`Clone` for closures and function
    /// items and pointers.
    pub(super) fn is_builtin_marker_pub(&self, tr: DefId, t: Ty) -> bool {
        self.is_builtin_marker(tr, t)
    }

    /// Of `FieldRepresentingType<T, V, F>` with known `V` and `F`: `T` and the type of that field.
    fn field_of(&self, t: Ty) -> Option<(Ty, Ty)> {
        let tcx = self.tcx;
        let TyKind::Adt(d, l) = tcx.kind(self.infer.resolve(t)) else { return None };
        if tcx.lang.get("field_representing_type") != Some(&d) {
            return None;
        }
        let a = tcx.tys(l);
        let num = |x: Ty| match tcx.kind(x) {
            TyKind::ConstArg(c) => match tcx.const_of(c) {
                crate::ty::Const::Value(v) => Some(v as usize),
                _ => None,
            },
            _ => None,
        };
        let (base, v, f) = (*a.first()?, num(*a.get(1)?)?, num(*a.get(2)?)?);
        let base = self.infer.resolve(base);
        let ft = match tcx.kind(base) {
            TyKind::Tuple(l) => *tcx.tys(l).get(f)?,
            TyKind::Adt(ad, al) => {
                let adt = tcx.adts.get(&ad)?;
                let fd = adt.variants.get(v)?.fields.get(f)?;
                crate::ty::collect::subst(tcx, fd.ty, &tcx.all_params(ad), &tcx.tys(al))
            }
            _ => return None,
        };
        Some((base, ft))
    }

    fn is_builtin_marker(&self, tr: DefId, t: Ty) -> bool {
        let tcx = self.tcx;
        let is = |name: &str| tcx.lang.get(name) == Some(&tr);
        if self.params_strict && matches!(tcx.kind(t), TyKind::Param(_)) && (is("freeze") || tcx.traits.get(&tr).is_some_and(|d| d.is_auto)) {
            return false;
        }
        if tcx.traits.get(&tr).is_some_and(|d| d.is_auto) {
            return true;
        }
        if ["sized", "meta_sized", "pointee_sized", "destruct", "freeze", "unsize", "discriminant_kind", "pointee_trait", "transmute_trait", "bikeshed_guaranteed_no_drop"]
            .iter()
            .any(|n| is(n))
        {
            return true;
        }
        // `Field` of a field representing type: of a sized struct or tuple that is not packed.
        if is("field")
            && let TyKind::Adt(d, l) = tcx.kind(self.infer.shallow(t))
            && tcx.lang.get("field_representing_type") == Some(&d)
        {
            let base = self.infer.shallow(tcx.tys(l)[0]);
            let sized = !super::wf::is_unsized(tcx, &self.env, self.owner, base, 0);
            return sized
                && match tcx.kind(base) {
                    TyKind::Tuple(_) => true,
                    TyKind::Adt(bd, _) => {
                        tcx.adts.get(&bd).is_some_and(|a| a.kind == crate::ty::AdtKind::Struct) && {
                            let def = &self.r.defs[bd.0 as usize];
                            let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                            !crate::session::attributes(ast, def.node).any(|(n, a)| n == "repr" && ast.tokens_of(a).iter().any(|t| t.0 == "packed"))
                        }
                    }
                    _ => false,
                };
        }
        match tcx.kind(t) {
            TyKind::Tuple(_) if is("tuple_trait") => true,
            TyKind::FnPtr(_) if is("fn_ptr_trait") => true,
            TyKind::Closure(..) | TyKind::FnDef(..) | TyKind::FnPtr(_) | TyKind::Never => is("copy") || is("clone"),
            _ => false,
        }
    }

    /// Whether `t` certainly lacks the auto trait `tr`: an impl says so
    /// (`impl<T> !Send for *const T`), or says nothing and some part of
    /// `t` lacks it. What only a body or its bounds can see through is
    /// taken to have it.
    /// Whether `t` is a function that is `unsafe`, of another ABI, or
    /// needs target features.
    pub(super) fn not_plainly_callable(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        let odd = |s| {
            let s = tcx.sig_of(s);
            s.unsafety || s.abi != crate::ty::Abi::Rust
        };
        match tcx.kind(t) {
            TyKind::FnPtr(s) => odd(s),
            TyKind::FnDef(d, _) => {
                let (k, f, node) = self.env.at_of(d);
                let ast = self.env.ast(k, f);
                tcx.fn_sig[d.0 as usize].is_some_and(odd)
                    || ast.children(node).iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains("target_feature"))
            }
            _ => false,
        }
    }

    pub(super) fn auto_fails(&mut self, t: Ty, tr: DefId, seen: &mut Vec<Ty>) -> bool {
        let tcx = self.tcx;
        let t = self.infer.resolve(t);
        let t = self.normalize(t, 1);
        if seen.len() > 64 || seen.contains(&t) || tcx.has_infer(t) || tcx.has_error(t) {
            return false;
        }
        seen.push(t);
        if let TyKind::Param(p) = tcx.kind(t) {
            return tcx.params[p.0 as usize].name != "Self" && !self.assumed(t, tr, &[]);
        }
        // A `static` coroutine is not `Unpin`: it may borrow from itself.
        if let TyKind::Closure(c, _, _) | TyKind::Coroutine(c, _, _) = tcx.kind(t)
            && self.r.defs[tr.0 as usize].name == "Unpin"
        {
            let (k, f, node) = tcx.closure_at(c);
            if self.env.ast(k, f).text(node).trim_start().starts_with("static") {
                return true;
            }
        }
        let matches = |cx: &mut Self, i: usize| {
            let s = cx.probe();
            let ok = cx.impl_matches(i, t, &[], 1).is_some();
            cx.rollback(s);
            ok
        };
        // A `str` is a `[u8]` as far as an auto trait goes.
        if tcx.kind(t) == TyKind::Str {
            let bytes = crate::ty::lower::prim(tcx, "u8");
            let slice = self.mk(TyKind::Slice(bytes));
            if self.auto_fails(slice, tr, &mut seen.clone()) {
                return true;
            }
        }
        let negative = self.index.negative_impls.get(&tr).cloned().unwrap_or_default();
        // (Only the impls of crates this one depends on.)
        if negative.into_iter().any(|i| self.can_use(tcx.impls[i].def) && matches(self, i)) {
            return true;
        }
        if let Some(h) = head(tcx, t)
            && let Some(ti) = self.index.trait_impls.get(&tr)
            && let Some(own) = ti.by_head.get(&h).map(|v| v.iter().copied().filter(|&i| self.can_use(tcx.impls[i].def)).collect::<Vec<_>>())
            && !own.is_empty()
        {
            // Impls for this kind of type say all there is: none of their
            // `where` clauses holding, it does not have the trait.
            return !own.into_iter().any(|i| {
                let s = self.probe();
                let args = self.impl_matches(i, t, &[], 1);
                // Selection takes every auto trait to hold: those the
                // impl asks for are judged here.
                let holds = args.is_some_and(|args| {
                    let def = tcx.impls[i].def;
                    let params = tcx.all_params(def);
                    tcx.predicates[def.0 as usize].iter().all(|p| {
                        let Pred::Trait(pt, ptr) = p else { return true };
                        let (pt, pa) = (subst(tcx, *pt, &params, &args), tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, &params, &args)).collect::<Vec<Ty>>());
                        if !tcx.traits.get(&ptr.def).is_some_and(|x| x.is_auto) {
                            // (Another trait: it does not hold where nothing implements it for the type.)
                            let pt = self.infer.resolve(pt);
                            return self.infer.var_kind(pt).is_some() || tcx.has_infer(pt) || !matches!(self.select(pt, ptr.def, &pa, 1), Select::No);
                        }
                        !self.auto_fails(pt, ptr.def, &mut seen.clone())
                    })
                });
                self.rollback(s);
                holds
            });
        }
        // An `extern` type is neither `Send` nor `Sync`.
        if matches!(tcx.kind(t), TyKind::Foreign(_)) {
            return ["send", "sync"].iter().any(|l| tcx.lang.get(l) == Some(&tr))
                || matches!(self.r.defs[tr.0 as usize].name, "Send" | "Sync");
        }
        let parts: Vec<Ty> = match tcx.kind(t) {
            TyKind::Tuple(l) => tcx.tys(l).to_vec(),
            TyKind::Array(x, _) | TyKind::Slice(x) | TyKind::Ref(_, x) => vec![x],
            TyKind::Adt(d, l) => {
                // `PhantomData<T>` holds a `T`, for what auto traits say.
                if tcx.lang.get("phantom_data") == Some(&d) {
                    return tcx.tys(l).first().is_some_and(|&x| self.auto_fails(x, tr, seen));
                }
                let Some(adt) = tcx.adts.get(&d) else { return false };
                // An `unsafe auto trait` is not had by a type with an `unsafe` field.
                if self.unsafe_auto(tr) && self.has_unsafe_field(d) {
                    return true;
                }
                let params = tcx.all_params(d);
                let args = tcx.tys(l);
                if params.len() != args.len() {
                    return false;
                }
                adt.variants.iter().flat_map(|v| &v.fields).map(|f| crate::ty::collect::subst(tcx, f.ty, &params, &args)).collect()
            }
            // A closure of this body is what it captured.
            TyKind::Closure(c, _, _) | TyKind::AsyncBlock(c, _, _) if self.closures.contains(&c) => self.captured_types(c),
            // One of another body: what it was found to hold.
            TyKind::Closure(c, _, _) | TyKind::AsyncBlock(c, _, _) if self.foreign_captured.contains_key(&c) => self.foreign_captured[&c].clone(),
            // The `impl Trait` an `async fn` or `-> impl Trait` of a trait gives, for a type that is a parameter: only its bounds are known.
            TyKind::Opaque(o, l)
                if self.r.defs[tcx.opaque(o).owner.0 as usize].kind == crate::resolve::DefKind::AssocFn
                    && self.trait_of(tcx.opaque(o).owner).is_some()
                    && tcx.tys(l).first().is_some_and(|&x| matches!(tcx.kind(self.infer.shallow(x)), TyKind::Param(_))) =>
            {
                return !self.assumed(t, tr, &[]) && !self.type_bounds(t).iter().any(|p| matches!(p, Pred::Trait(_, b) if b.def == tr));
            }
            // The future of a trait's `async fn`, for a type that is a parameter: nothing says what it holds.
            TyKind::AsyncBlock(c, _, l)
                if !self.closures.contains(&c)
                    && !self.foreign_captured.contains_key(&c)
                    && tcx.tys(l).first().is_some_and(|&x| matches!(tcx.kind(self.infer.shallow(x)), TyKind::Param(_)))
                    && {
                        let (k, f, node) = tcx.closure_at(c);
                        self.r.defs.iter().enumerate().any(|(i, d)| d.krate == k && d.file == f && d.node == node && d.kind == crate::resolve::DefKind::AssocFn && self.trait_of(DefId(i as u32)).is_some())
                    } =>
            {
                return !self.assumed(t, tr, &[]);
            }
            // A `dyn` has the auto traits it names, or a trait it names has as a supertrait.
            TyKind::Dyn(_) => return !self.type_bounds(t).iter().any(|p| matches!(p, Pred::Trait(_, b) if b.def == tr)),
            // An associated type of a parameter, that nothing says has it.
            TyKind::Projection(_, l) if tcx.tys(l).first().is_some_and(|&x| matches!(tcx.kind(self.infer.shallow(x)), TyKind::Param(_))) => return !self.assumed(t, tr, &[]),
            _ => return false,
        };
        parts.into_iter().any(|x| self.auto_fails(x, tr, seen))
    }

    /// Whether trait `tr` is written `unsafe auto trait`.
    fn unsafe_auto(&self, tr: DefId) -> bool {
        let (k, f, node) = self.env.at_of(tr);
        let ast = self.env.ast(k, f);
        let kw = |x: NodeId, w: &str| ast.children(x).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == w);
        kw(node, "unsafe") && kw(node, "auto")
    }

    /// Whether a field of the struct, enum or union `d` is written `unsafe`.
    fn has_unsafe_field(&self, d: DefId) -> bool {
        let (k, f, node) = self.env.at_of(d);
        let ast = self.env.ast(k, f);
        let mut stack = vec![node];
        while let Some(x) = stack.pop() {
            match ast.kind(x) {
                Kind::FieldDef | Kind::TupleField if ast.children(x).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "unsafe") => return true,
                Kind::Fn | Kind::Impl | Kind::Block => {}
                _ => stack.extend(ast.children(x).iter().copied()),
            }
        }
        false
    }

    /// What the closure `c`, written in this body, holds: of each variable
    /// it uses whole, the value, or a reference to it.
    pub(super) fn captured_types(&mut self, c: crate::ty::ClosureId) -> Vec<Ty> {
        let captures = self.captures(c);
        let held: Vec<Ty> = self.held_locals(c).into_iter().filter_map(|l| self.types.get(&l).copied()).collect();
        held.into_iter().chain(captures
            .into_iter()
            // (Of one used by its fields, only those are held.)
            .filter(|x| x.whole)
            .filter_map(|x| {
                let t = *self.types.get(&x.local)?;
                Some(if x.by_value { t } else { self.mk(TyKind::Ref(Mutbl::Not, t)) })
            }).collect::<Vec<_>>())
            .collect()
    }

    /// `select` for the trait of a projection: a bound that could be any
    /// of several is not taken (see `select`).
    fn select_projecting(&mut self, t: Ty, tr: DefId, targs: &[Ty], depth: u32) -> Select {
        let was = std::mem::replace(&mut self.projecting, true);
        let sel = self.select(t, tr, targs, depth);
        self.projecting = was;
        sel
    }

    /// Whether, and how, `t: tr<targs>`.
    pub(super) fn select(&mut self, t: Ty, tr: DefId, targs: &[Ty], depth: u32) -> Select {
        // Selecting that normalizes that selects (a projection in a bound
        // restarts the depth): no answer, not a stack overflow.
        if self.select_nesting == 0 {
            self.select_fuel = 200_000;
        }
        if self.select_nesting > 48 || self.select_fuel == 0 {
            return Select::Ambiguous;
        }
        self.select_fuel -= 1;
        self.select_nesting += 1;
        let key = (self.infer.resolve(t), tr);
        if targs.is_empty() && depth > 0 && self.select_stack.contains(&key) && !self.assumed(t, tr, targs) {
            self.select_nesting -= 1;
            self.select_cycle = true;
            return Select::Ambiguous;
        }
        self.select_stack.push(key);
        let sel = self.select_inner(t, tr, targs, depth);
        self.select_stack.pop();
        self.select_nesting -= 1;
        sel
    }

    fn select_inner(&mut self, t: Ty, tr: DefId, targs: &[Ty], depth: u32) -> Select {
        let tcx = self.tcx;
        // (Only for this call, not the `where` clauses it checks.)
        let skip_assumed = std::mem::take(&mut self.skip_assumed);
        let mut t = self.infer.shallow(t);
        // A projection of a projection of ... (a blanket impl that gives no
        // type): nothing is known of it.
        {
            let mut chain = 0;
            let mut u = t;
            while let TyKind::Projection(_, l) = tcx.kind(u) {
                chain += 1;
                match tcx.tys(l).first() {
                    Some(&f) => u = self.infer.shallow(f),
                    None => break,
                }
            }
            if chain > 6 {
                return Select::Ambiguous;
            }
        }
        // `<Map<I, F> as Iterator>::Item: Tr`: what the projection is.
        if let TyKind::Projection(..) = tcx.kind(t)
            && depth < MAX_DEPTH
        {
            let n = self.normalize(t, depth + 1);
            t = self.infer.shallow(n);
        }
        if depth > MAX_DEPTH || tcx.kind(t) == TyKind::Error {
            return Select::Ambiguous;
        }
        // Bounds that would make the unknowns in `targs` different types
        // (`Allocator<f64, ?G>` against `Allocator<f64, A>` and `Allocator<
        // f64, B>`): which is meant is not known yet, so none is taken.
        if self.projecting && targs.iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) {
            let mut fits = Vec::new();
            self.assumed_with(t, tr, targs, Some(&mut fits));
            if fits.len() > 1 {
                return Select::Ambiguous;
            }
        }
        if !skip_assumed && self.assumed(t, tr, targs) {
            return Select::Yes(Source::Bound);
        }
        let var = self.infer.var_kind(t);
        if var == Some(VarKind::General) {
            return Select::Ambiguous;
        }
        // A closure of this body is `Clone` and `Copy` when what it holds is.
        if let TyKind::Closure(c, _, _) = tcx.kind(t)
            && self.closures.contains(&c)
            && ["clone", "copy"].iter().any(|n| tcx.lang.get(n) == Some(&tr))
        {
            let mut ambiguous = false;
            for e in self.captured_types(c) {
                match self.select(e, tr, &[], depth + 1) {
                    Select::Yes(_) => {}
                    Select::No => return Select::No,
                    Select::Ambiguous => ambiguous = true,
                }
            }
            return if ambiguous { Select::Ambiguous } else { Select::Yes(Source::Builtin(None)) };
        }
        if let TyKind::Closure(c, _, _) = tcx.kind(t)
            && !self.closures.contains(&c)
            && ["clone", "copy"].iter().any(|n| tcx.lang.get(n) == Some(&tr))
            && let Some((owner, held)) = self.held_upvars.clone().and_then(|h| h.get(&c).cloned())
            && owner == self.owner
        {
            let mut ambiguous = false;
            for e in held {
                match self.select(e, tr, &[], depth + 1) {
                    Select::Yes(_) => {}
                    Select::No => return Select::No,
                    Select::Ambiguous => ambiguous = true,
                }
            }
            return if ambiguous { Select::Ambiguous } else { Select::Yes(Source::Builtin(None)) };
        }
        // The compiler's own impl of `Field`, for the type of a field of a sized struct or tuple
        // that is not packed, whose type is sized.
        if tcx.lang.get("field") == Some(&tr)
            && let Some((base, ft)) = self.field_of(t)
        {
            let plain = match tcx.kind(base) {
                TyKind::Tuple(_) => true,
                TyKind::Adt(d, _) => {
                    let def = &self.r.defs[d.0 as usize];
                    let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                    tcx.adts.get(&d).is_some_and(|a| a.kind == crate::ty::AdtKind::Struct)
                        && !ast.children(def.node).iter().any(|&a| ast.kind(a) == Kind::Attribute && ast.text(a).contains("repr") && ast.text(a).contains("packed"))
                }
                _ => false,
            };
            let (b, f) = (self.infer.resolve(base), self.infer.resolve(ft));
            if !plain || super::wf::is_unsized(tcx, &self.env, self.owner, b, 0) || super::wf::is_unsized(tcx, &self.env, self.owner, f, 0) {
                return Select::No;
            }
            return Select::Yes(Source::Builtin(None));
        }
        if self.is_builtin_marker(tr, t) {
            return Select::Yes(Source::Builtin(None));
        }
        // Tuples are `Clone` and `Copy` when their elements are, built in.
        if let TyKind::Tuple(l) = tcx.kind(t)
            && ["clone", "copy"].iter().any(|n| tcx.lang.get(n) == Some(&tr))
        {
            let mut ambiguous = false;
            for e in tcx.tys(l) {
                match self.select(e, tr, &[], depth + 1) {
                    Select::Yes(_) => {}
                    Select::No => return Select::No,
                    Select::Ambiguous => ambiguous = true,
                }
            }
            return if ambiguous { Select::Ambiguous } else { Select::Yes(Source::Builtin(None)) };
        }
        // A pattern type is `Clone` and `Copy` when its base type is.
        if let TyKind::Pat(base, ..) = tcx.kind(t)
            && ["clone", "copy"].iter().any(|n| tcx.lang.get(n) == Some(&tr))
        {
            return match self.select(base, tr, &[], depth + 1) {
                Select::Yes(_) => Select::Yes(Source::Builtin(None)),
                other => other,
            };
        }
        // Closures, function items and pointers implement the `Fn` traits.
        if ["fn", "fn_mut", "fn_once"].iter().any(|l| tcx.lang.get(l) == Some(&tr)) {
            // (Not those that are not safe Rust functions to call.)
            if self.not_plainly_callable(t) {
                return Select::No;
            }
            let sig = match tcx.kind(t) {
                TyKind::FnDef(d, l) => self.callable_sig(d, l),
                TyKind::FnPtr(s) | TyKind::Closure(_, s, _) => {
                    let s = tcx.sig_of(s);
                    Some((tcx.tys(s.inputs).to_vec(), s.output))
                }
                _ => None,
            };
            if let Some((inputs, output)) = sig {
                let output = match self.revealed {
                    Some(h) if matches!(tcx.kind(t), TyKind::FnDef(..)) => crate::mono::reveal(tcx, h, output),
                    _ => output,
                };
                // (What this body is defining is, in it, the type it gets: `define::<'a>` in `fn define() -> impl Sized`.)
                let output = match tcx.kind(output) {
                    TyKind::Opaque(o, _) if self.defined.get(&o).is_some_and(|d| d.1 == output) => self.defined[&o].0,
                    _ => output,
                };
                let tuple = self.mk(TyKind::Tuple(tcx.list(inputs)));
                return match targs.first() {
                    Some(&a) if self.infer.unify(a, tuple) => Select::Yes(Source::Builtin(Some(output))),
                    _ => Select::No,
                };
            }
        }
        // Closures, function items and pointers whose result is a future
        // implement the `AsyncFn` traits, with that future as what a call
        // gives (`async || {}`).
        if ["async_fn", "async_fn_mut", "async_fn_once"].iter().any(|l| tcx.lang.get(l) == Some(&tr)) {
            if self.not_plainly_callable(t) {
                return Select::No;
            }
            let sig = match tcx.kind(t) {
                TyKind::FnDef(d, l) => self.callable_sig(d, l),
                TyKind::FnPtr(s) | TyKind::Closure(_, s, _) => {
                    let s = tcx.sig_of(s);
                    Some((tcx.tys(s.inputs).to_vec(), s.output))
                }
                _ => None,
            };
            if let Some((inputs, output)) = sig {
                let fut = self.lang("future_trait");
                let is_future = fut.is_some_and(|f| self.select(self.infer.shallow(output), f, &[], depth + 1).holds());
                let tuple = self.mk(TyKind::Tuple(tcx.list(inputs)));
                return match targs.first() {
                    Some(&a) if is_future && self.infer.unify(a, tuple) => Select::Yes(Source::Builtin(Some(output))),
                    _ => Select::No,
                };
            }
        }
        // Coroutines implement `Coroutine<R>` for their resume type `R`.
        if let TyKind::Coroutine(_, parts, _) = tcx.kind(t)
            && tcx.lang.get("coroutine") == Some(&tr)
        {
            let resume = tcx.tys(match tcx.kind(parts) {
                TyKind::Tuple(l) => l,
                _ => return Select::No,
            })[0];
            let r = targs.first().copied().unwrap_or_else(|| self.unit());
            return if self.infer.unify(r, resume) { Select::Yes(Source::Builtin(None)) } else { Select::No };
        }
        // `gen` blocks implement `Iterator`, `async gen` ones
        // `AsyncIterator`, their `Item` the type they yield.
        if let TyKind::GenBlock(_, _, _, a) = tcx.kind(t)
            && tcx.lang.get(if a { "async_iterator" } else { "iterator" }) == Some(&tr)
        {
            return Select::Yes(Source::Builtin(None));
        }
        // `async` blocks implement `Future`, with their value as `Output`.
        if let TyKind::AsyncBlock(_, out, _) = tcx.kind(t)
            && tcx.lang.get("future_trait") == Some(&tr)
        {
            return Select::Yes(Source::Builtin(Some(out)));
        }
        let Some(ti) = self.index.trait_impls.get(&tr) else { return Select::No };
        let cands: Vec<usize> = match head(tcx, t) {
            Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
            None if var.is_some() => ti.all.clone(),
            None => ti.blanket.clone(),
        };
        let cands = self.visible_impls(cands);
        // One candidate is matched once: trying it first would double the
        // work at each level of an impl that requires itself.
        if let [i] = cands[..] {
            let s = self.probe();
            return match self.impl_matches(i, t, targs, depth) {
                Some(args) => Select::Yes(Source::Impl(i, args)),
                None => {
                    self.rollback(s);
                    Select::No
                }
            };
        }
        let mut matched: Vec<usize> = Vec::new();
        for i in cands {
            let s = self.probe();
            let ok = self.impl_matches(i, t, targs, depth).is_some();
            self.rollback(s);
            if ok {
                matched.push(i);
            }
        }
        // An impl bound to a feature the crate does not enable takes no part where another fits
        // (`f32: From<{float}>` has `From<f16>` unstable beside it).
        if matched.len() > 1 {
            let enabled: Vec<usize> = matched.iter().copied().filter(|&i| self.impl_feature_on(i)).collect();
            if !enabled.is_empty() {
                matched = enabled;
            }
        }
        let found = match matched[..] {
            [] => None,
            [i] => Some(i),
            _ => return Select::Ambiguous,
        };
        match found {
            Some(i) => match self.impl_matches(i, t, targs, depth) {
                Some(args) => Select::Yes(Source::Impl(i, args)),
                None => Select::No,
            },
            None => Select::No,
        }
    }

    /// Where several impls match `t: tr<args>` (a specialising family, such
    /// as `SpecExtend`'s), but every one that does gives the variables in
    /// `args` the same types: those types. Whether it settled them.
    fn settle_by_agreement(&mut self, t: Ty, tr: DefId, args: &[Ty]) -> bool {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        let Some(ti) = self.index.trait_impls.get(&tr) else { return false };
        let cands: Vec<usize> = match head(tcx, t) {
            Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
            None => return false,
        };
        let cands = self.visible_impls(cands);
        let mut agreed: Option<Vec<Ty>> = None;
        for i in cands {
            let s = self.probe();
            let got = self.impl_matches(i, t, args, 1).map(|_| args.iter().map(|&a| self.infer.resolve(a)).collect::<Vec<Ty>>());
            self.rollback(s);
            let Some(got) = got else { continue };
            if got.iter().any(|&a| tcx.has_infer(a)) {
                return false;
            }
            match &agreed {
                None => agreed = Some(got),
                Some(a) if *a == got => {}
                Some(_) => return false,
            }
        }
        let Some(agreed) = agreed else { return false };
        args.iter().zip(agreed).all(|(&a, b)| self.infer.unify(a, b))
    }

    /// For a concrete `t` that several impls match (specialisation): the
    /// one that is more specific than each of the others, which match its
    /// header. Its arguments, as `select` gives them. The impls in `skip`
    /// are left out (to find the one an item not in them comes from).
    pub(super) fn select_specific(&mut self, t: Ty, tr: DefId, targs: &[Ty], skip: &[usize]) -> Option<(usize, Vec<Ty>)> {
        let tcx = self.tcx;
        let ti = self.index.trait_impls.get(&tr)?;
        let cands: Vec<usize> = match head(tcx, t) {
            Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
            None => ti.blanket.clone(),
        };
        let cands = self.visible_impls(cands);
        let matching: Vec<usize> = cands
            .into_iter()
            .filter(|&i| {
                if skip.contains(&i) {
                    return false;
                }
                let s = self.probe();
                let ok = self.impl_matches(i, t, targs, 0).is_some();
                self.rollback(s);
                ok
            })
            .collect();
        let best: Vec<usize> = matching
            .iter()
            .copied()
            .filter(|&i| {
                // Each other impl matches impl `i`'s header, its parameters
                // left as they are and its `where` clauses assumed.
                let imp = &tcx.impls[i];
                let Some(itr) = imp.trait_ref.as_ref() else { return false };
                let iargs = tcx.tys(itr.args);
                let mut env = Vec::new();
                for p in &tcx.predicates[imp.def.0 as usize] {
                    match p {
                        Pred::Trait(pt, ptr) => self.elaborate(*pt, ptr, &mut env),
                        _ => env.push(p.clone()),
                    }
                }
                let saved = std::mem::replace(&mut self.env_preds, env);
                let strict = std::mem::replace(&mut self.params_strict, true);
                let ok = matching.iter().all(|&j| {
                    if j == i {
                        return true;
                    }
                    let s = self.probe();
                    let ok = self.impl_matches(j, imp.self_ty, &iargs, 0).is_some();
                    self.rollback(s);
                    ok
                });
                self.env_preds = saved;
                self.params_strict = strict;
                ok
            })
            .collect();
        // Impls whose headers match each other may differ only in `Sized`
        // (`impl<W: Write + ?Sized> S for &mut W` and `impl<W: Write> S for
        // &mut W`): the one that does not relax it is the more specific, by
        // the implicit `Sized` bounds the predicates do not record.
        let fewest = best.iter().map(|&i| self.relaxes_sized(i)).min();
        let best: Vec<usize> = best.into_iter().filter(|&i| Some(self.relaxes_sized(i)) == fewest).collect();
        let [i] = best[..] else { return None };
        let args = self.impl_matches(i, t, targs, 0)?;
        Some((i, args))
    }

    /// How many `?Sized` bounds impl `i` writes, in its generics and
    /// `where` clause.
    fn relaxes_sized(&self, i: usize) -> usize {
        let def = &self.r.defs[self.tcx.impls[i].def.0 as usize];
        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        let mut n = 0;
        let mut stack: Vec<NodeId> = ast
            .children(def.node)
            .iter()
            .copied()
            .filter(|&c| matches!(ast.kind(c), Kind::Generics | Kind::WhereClause))
            .collect();
        while let Some(c) = stack.pop() {
            if ast.kind(c) == Kind::TraitBound && ast.children(c).first().is_some_and(|&o| ast.kind(o) == Kind::Op && ast.token(o).0 == "?") {
                n += 1;
            }
            stack.extend(ast.children(c).iter().copied());
        }
        n
    }

    /// A trait's arguments (after `Self`) with defaults filled in for those
    /// not written (`Add` is `Add<Self>`), or variables if none.
    pub(super) fn full_trait_args(&mut self, tr: DefId, self_ty: Ty, mut args: Vec<Ty>) -> Vec<Ty> {
        let tcx = self.tcx;
        let g = &tcx.generics[tr.0 as usize];
        let n = g.own.len().saturating_sub(1);
        if args.len() >= n {
            return args;
        }
        let params = tcx.all_params(tr);
        for i in args.len()..n {
            let t = match g.defaults.get(i + 1).copied().flatten() {
                Some(d) => {
                    let mut all = vec![self_ty];
                    all.extend(args.iter().copied());
                    while all.len() < params.len() {
                        all.push(self.infer.fresh());
                    }
                    subst(tcx, d, &params, &all)
                }
                None => self.infer.fresh(),
            };
            args.push(t);
        }
        args
    }

    /// Whether some type and arguments might be matched by both impl `i`
    /// and impl `j` of a trait, in a program whose crate is `k`: their
    /// headers can be made the same, and no `where` clause of either is
    /// certain never to hold.
    pub(super) fn overlaps(&mut self, i: usize, j: usize, k: u32, negative: bool) -> bool {
        let tcx = self.tcx;
        let s = self.probe();
        let limit = [i, j].iter().map(|&x| self.region_limits(tcx.impls[x].def)).max().unwrap_or(0);
        // Two impls of function pointers that differ in their regions (`for<'a, 'b> fn(&'a u8, &'b u8)` and
        // `for<'a> fn(&'a u8, &'a u8)`) are said to conflict by a lint, not an error; regions are not kept in types.
        {
            let head = |x: usize| {
                let d = &self.r.defs[tcx.impls[x].def.0 as usize];
                let text = self.env.crates[d.krate as usize].files[d.file as usize].ast.text(d.node).to_string();
                text.split('{').next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")
            };
            let (a, b) = (head(i), head(j));
            if a != b && a.contains("fn(") && b.contains("fn(") && tcx.all_params(tcx.impls[i].def).is_empty() && tcx.all_params(tcx.impls[j].def).is_empty() {
                return false;
            }
        }
        let mut headers = Vec::new();
        let mut preds = Vec::new();
        for x in [i, j] {
            let imp = &tcx.impls[x];
            let Some(tr) = imp.trait_ref.as_ref() else { return false };
            let params = tcx.all_params(imp.def);
            let args = self.infer.instantiate(&params);
            let st = subst(tcx, imp.self_ty, &params, &args);
            let targs: Vec<Ty> = tcx.tys(tr.args).into_iter().map(|a| subst(tcx, a, &params, &args)).collect();
            let mut header = self.full_trait_args(tr.def, st, targs);
            header.insert(0, st);
            headers.push(header);
            preds.push((imp.def, params, args));
        }
        // Constants written as expressions: whether they are equal is not
        // known here.
        let unread = |t: &Ty| matches!(tcx.kind(*t), TyKind::ConstArg(c) if matches!(tcx.const_of(c), crate::ty::Const::Expr(..)));
        let mut both = headers[0].len() == headers[1].len() && !headers.iter().flatten().any(unread);
        for (a, b) in headers[0].clone().into_iter().zip(headers[1].clone()) {
            if !both {
                break;
            }
            let (a, b) = (self.blurred(a, 0), self.blurred(b, 0));
            // (Nothing can be said of a type that is in error.)
            if tcx.has_error(self.infer.resolve(a)) || tcx.has_error(self.infer.resolve(b)) {
                both = false;
                break;
            }
            // (`impl<T> From<!> for T` is only reserved.)
            if (tcx.kind(a) == TyKind::Never) != (tcx.kind(b) == TyKind::Never) {
                both = false;
                break;
            }
            both = self.infer.unify(a, b);
        }
        // What an opaque type stands for has its bounds: a type that lacks one, for sure, is not it.
        for (v, o) in std::mem::take(&mut self.opaque_blurs) {
            let (v, TyKind::Opaque(oid, _)) = (self.infer.resolve(v), tcx.kind(o)) else { continue };
            if both && self.infer.var_kind(v).is_none() {
                for b in tcx.opaque(oid).bounds.clone() {
                    let ba = tcx.tys(b.args).to_vec();
                    if !self.select(v, b.def, &ba, 1).holds() && self.settled_here(v, &ba, b.def, k) {
                        both = false;
                    }
                }
            }
        }
        // A parameter is `Sized` unless it says `?Sized`: what is not sized is no argument for it.
        for (_, params, args) in &preds {
            for (&q, &a) in params.iter().zip(args) {
                if both
                    && !tcx.params[q.0 as usize].is_const
                    && !super::wf::relaxed(tcx, &self.env, q)
                    && super::wf::is_unsized(tcx, &self.env, self.owner, self.infer.resolve(a), 0)
                {
                    both = false;
                }
            }
        }
        // `where (): Mirror<Assoc = T>`: the projection, as it comes out, is that type.
        for (def, params, args) in &preds {
            for p in &tcx.predicates[def.0 as usize] {
                if both && let Pred::Projection(pt, assoc, pargs, ty) = p {
                    let pt = self.infer.resolve(subst(tcx, *pt, params, args));
                    if self.infer.var_kind(pt).is_some() {
                        continue;
                    }
                    let pargs: Vec<Ty> = tcx.tys(*pargs).into_iter().map(|x| subst(tcx, x, params, args)).collect();
                    let want = subst(tcx, *ty, params, args);
                    let proj = self.mk(TyKind::Projection(*assoc, tcx.list(pargs)));
                    let got = self.normalize(proj, 1);
                    let got = self.infer.shallow(got);
                    if !matches!(tcx.kind(got), TyKind::Projection(..)) && !self.infer.unify(got, want) {
                        both = false;
                    }
                }
            }
        }
        for (def, params, args) in &preds {
            for p in &expand_assoc_bounds(tcx, &tcx.predicates[def.0 as usize]) {
                if both && let Pred::Trait(pt, ptr) = p {
                    let pt = subst(tcx, *pt, params, args);
                    let pt = self.infer.resolve(pt);
                    // (Of a type not known at all, anything may be so.)
                    if self.infer.var_kind(pt).is_some() {
                        continue;
                    }
                    let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, params, args)).collect();
                    // (`Q: PartialOrd` is `Q: PartialOrd<Q>`: the defaults of what is left out.)
                    let pa = self.full_trait_args(ptr.def, pt, pa);
                    // (An auto trait is taken to hold by selection; whether it does is judged by what impls say.)
                    let alias = self.r.defs[ptr.def.0 as usize].kind == DefKind::TraitAlias;
                    let holds = if alias {
                        // (`trait AB = A + B`: all of what it says.)
                        let aparams = tcx.all_params(ptr.def);
                        let mut aargs = vec![pt];
                        aargs.extend(pa.iter().copied());
                        tcx.predicates[ptr.def.0 as usize].iter().all(|q| match q {
                            Pred::Trait(qt, qtr) if aparams.len() == aargs.len() => {
                                let qt = subst(tcx, *qt, &aparams, &aargs);
                                let qa: Vec<Ty> = tcx.tys(qtr.args).into_iter().map(|x| subst(tcx, x, &aparams, &aargs)).collect();
                                self.select(qt, qtr.def, &qa, 1).holds()
                            }
                            _ => true,
                        })
                    } else if tcx.traits.get(&ptr.def).is_some_and(|x| x.is_auto) { !self.auto_fails(pt, ptr.def, &mut Vec::new()) } else { self.select(pt, ptr.def, &pa, 1).holds() };
                    if !holds && (self.settled_here(pt, &pa, ptr.def, k) || pa.iter().any(|&a| self.names_local(a, k, 0))) {
                        both = false;
                    }
                    // What the bound brings with it (`U: Sub<T>` is `U: Super`): one of those that fails for sure
                    // is as good.
                    if both && !alias {
                        let mut more = Vec::new();
                        self.elaborate(pt, &TraitRef { def: ptr.def, args: tcx.list(pa.clone()), bindings: Vec::new(), assoc_bounds: Vec::new() }, &mut more);
                        for q in more.into_iter().skip(1) {
                            let Pred::Trait(qt, qtr) = q else { continue };
                            let qa = tcx.tys(qtr.args).to_vec();
                            if tcx.traits.get(&qtr.def).is_some_and(|x| x.is_auto) || self.infer.var_kind(self.infer.shallow(qt)).is_some() {
                                continue;
                            }
                            if !self.select(qt, qtr.def, &qa, 1).holds() && self.settled_here(qt, &qa, qtr.def, k) {
                                both = false;
                            }
                        }
                    }
                    // (With `with_negative_coherence`, a negative impl says it does not hold.)
                    if both && negative && self.negated(pt, &pa, ptr.def, limit) {
                        both = false;
                    }
                }
            }
        }
        self.rollback(s);
        both
    }

    /// How many region requirements an impl's header and bounds write:
    /// `'static` and `T: 'a`. Regions are not kept in types, so a negative
    /// impl that asks more of its regions than an impl it is weighed
    /// against does is taken not to apply to what that one covers
    /// (`impl<T> !Foo for &'static T` says nothing of `&'a T`).
    fn region_limits(&self, def: DefId) -> usize {
        let d = &self.r.defs[def.0 as usize];
        let ast = &self.env.crates[d.krate as usize].files[d.file as usize].ast;
        let text = ast.text(d.node);
        let head: Vec<char> = text.split('{').next().unwrap_or("").chars().collect();
        let mut count = 0;
        for i in 0..head.len() {
            if head[i] != '\'' || !head.get(i + 1).is_some_and(|c| c.is_alphabetic() || *c == '_') {
                continue;
            }
            let name: String = head[i + 1..].iter().take_while(|c| c.is_alphanumeric() || **c == '_').collect();
            let before = head[..i].iter().rev().find(|c| !c.is_whitespace());
            if name == "static" || matches!(before, Some(':' | '+')) {
                count += 1;
            }
        }
        count
    }

    /// Whether some negative impl of `tr` covers `t: tr<args>`, its own
    /// bounds not certain to fail and asking no more of regions than `limit`.
    fn negated(&mut self, t: Ty, args: &[Ty], tr: DefId, limit: usize) -> bool {
        let tcx = self.tcx;
        let negative = self.index.negative_impls.get(&tr).cloned().unwrap_or_default();
        for n in negative {
            let imp = &tcx.impls[n];
            let Some(ntr) = imp.trait_ref.as_ref() else { continue };
            if self.region_limits(imp.def) > limit {
                continue;
            }
            let s = self.probe();
            let params = tcx.all_params(imp.def);
            let made = self.infer.instantiate(&params);
            let st = subst(tcx, imp.self_ty, &params, &made);
            let targs: Vec<Ty> = tcx.tys(ntr.args).into_iter().map(|a| subst(tcx, a, &params, &made)).collect();
            let header = self.full_trait_args(ntr.def, st, targs);
            let mut ok = self.infer.unify(st, t);
            for (x, &y) in header.into_iter().zip(args) {
                ok = ok && self.infer.unify(x, y);
            }
            if ok {
                for p in &expand_assoc_bounds(tcx, &tcx.predicates[imp.def.0 as usize]) {
                    if let Pred::Trait(pt, ptr) = p {
                        let pt = self.infer.resolve(subst(tcx, *pt, &params, &made));
                        if self.infer.var_kind(pt).is_some() {
                            continue;
                        }
                        let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, &params, &made)).collect();
                        if matches!(self.select(pt, ptr.def, &pa, 1), Select::No) {
                            ok = false;
                        }
                    }
                }
            }
            self.rollback(s);
            if ok {
                return true;
            }
        }
        false
    }

    /// The type written for a constant parameter.
    fn const_param_type(&self, p: crate::ty::ParamId) -> Option<String> {
        let (k, f, node) = self.tcx.params[p.0 as usize].at;
        let ast = &self.env.crates[k as usize].files[f as usize].ast;
        ast.children(node).iter().copied().find(|&t| crate::lower::is_type(ast.kind(t))).map(|t| ast.text(t).to_string())
    }

    /// Whether impl `a` specializes impl `b`: `b`'s header can be made `a`'s
    /// (with `a`'s parameters as they are), and what `b` asks of its
    /// parameters holds given what `a` does. The solver is for `a`'s owner.
    pub(super) fn specializes(&mut self, a: usize, b: usize) -> bool {
        let tcx = self.tcx;
        let (ia, ib) = (&tcx.impls[a], &tcx.impls[b]);
        let (Some(ta), Some(tb)) = (ia.trait_ref.as_ref(), ib.trait_ref.as_ref()) else { return false };
        let s = self.probe();
        let mut ha = self.full_trait_args(ta.def, ia.self_ty, tcx.tys(ta.args).to_vec());
        ha.insert(0, ia.self_ty);
        let params = tcx.all_params(ib.def);
        let args = self.infer.instantiate(&params);
        let st = subst(tcx, ib.self_ty, &params, &args);
        let targs: Vec<Ty> = tcx.tys(tb.args).into_iter().map(|x| subst(tcx, x, &params, &args)).collect();
        let mut hb = self.full_trait_args(tb.def, st, targs);
        hb.insert(0, st);
        let mut ok = ha.len() == hb.len() && !ha.iter().chain(&hb).any(|&t| tcx.has_error(t));
        // (A header with a projection that stays one is no header to specialize by.)
        if ok {
            let stuck: Vec<Ty> = ha.clone();
            ok = !stuck.into_iter().any(|t| {
                let n = self.normalize(t, 1);
                super::check::has_projection_ty(tcx, self.infer.resolve(n))
            });
        }
        if ok {
            for (x, y) in ha.into_iter().zip(hb) {
                if !self.infer.unify(x, y) {
                    ok = false;
                    break;
                }
            }
        }
        // A constant parameter takes a constant parameter of the same type only
        // (`impl<const N: i32> Copy for S<N>` is no specialization of one for `S<M>`, `M: usize`).
        if ok {
            for (&q, &v) in params.iter().zip(&args) {
                if !tcx.params[q.0 as usize].is_const {
                    continue;
                }
                let r = self.infer.resolve(v);
                let pa = match tcx.kind(r) {
                    TyKind::Param(p) => Some(p),
                    TyKind::ConstArg(c) => match tcx.const_of(c) {
                        crate::ty::Const::Param(p) => Some(p),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(pa) = pa
                    && tcx.params[pa.0 as usize].is_const
                    && self.const_param_type(pa) != self.const_param_type(q)
                {
                    ok = false;
                }
            }
        }
        if ok {
            for p in &expand_assoc_bounds(tcx, &tcx.predicates[ib.def.0 as usize]) {
                if let Pred::Trait(pt, ptr) = p {
                    let pt = self.infer.resolve(subst(tcx, *pt, &params, &args));
                    let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, &params, &args)).collect();
                    if self.infer.var_kind(pt).is_none() && !self.select(pt, ptr.def, &pa, 1).holds() {
                        ok = false;
                        break;
                    }
                }
            }
        }
        self.rollback(s);
        ok
    }

    /// `t`, with a variable for each part that cannot be worked out: a
    /// projection that stays one, an opaque type.
    fn blurred(&mut self, t: Ty, depth: u32) -> Ty {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        if depth > 8 {
            return t;
        }
        match tcx.kind(t) {
            TyKind::Projection(..) => {
                let n = self.normalize(t, 1);
                let n = self.infer.shallow(n);
                match tcx.kind(n) {
                    // Through an impl that leaves the item out: an error.
                    TyKind::Projection(a, l) if self.item_left_out(a, tcx.tys(l).first().copied()) => self.mk(TyKind::Error),
                    TyKind::Projection(..) => self.infer.fresh(),
                    _ => self.blurred(n, depth + 1),
                }
            }
            TyKind::Opaque(..) => {
                let v = self.infer.fresh();
                self.opaque_blurs.push((v, t));
                v
            }
            TyKind::Adt(d, l) => {
                let l: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.blurred(x, depth + 1)).collect();
                self.mk(TyKind::Adt(d, tcx.list(l)))
            }
            TyKind::Tuple(l) => {
                let l: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.blurred(x, depth + 1)).collect();
                self.mk(TyKind::Tuple(tcx.list(l)))
            }
            TyKind::Ref(m, x) => {
                let x = self.blurred(x, depth + 1);
                self.mk(TyKind::Ref(m, x))
            }
            TyKind::Slice(x) => {
                let x = self.blurred(x, depth + 1);
                self.mk(TyKind::Slice(x))
            }
            _ => t,
        }
    }

    /// Whether the impl of associated type `a`'s trait for types like `t`
    /// does not define it.
    fn item_left_out(&mut self, a: DefId, t: Option<Ty>) -> bool {
        let tcx = self.tcx;
        let (Some(t), Some(tr)) = (t, tcx.generics[a.0 as usize].parent) else { return false };
        let t = self.infer.shallow(t);
        let Some(h) = head(tcx, t) else { return false };
        let Some(own) = self.index.trait_impls.get(&tr).and_then(|x| x.by_head.get(&h)) else { return false };
        let name = self.r.defs[a.0 as usize].name;
        own.iter().any(|&i| {
            let imp = tcx.impls[i].def;
            !self.r.defs.iter().enumerate().any(|(d, def)| def.name == name && tcx.generics[d].parent == Some(imp))
        })
    }

    /// Whether, `t: tr` not holding now, no other crate than `k` could make
    /// it hold: the trait is `k`'s, or `t` names a type of `k`'s, or the
    /// trait is one whose impls will not be added to.
    fn settled_here(&mut self, t: Ty, args: &[Ty], tr: DefId, k: u32) -> bool {
        let tcx = self.tcx;
        // (A local trait: no crate downstream can implement it for what is
        // not theirs, unless a type of theirs may be inside a `Box` or a
        // reference.)
        self.r.defs[tr.0 as usize].krate == k && !self.open_in_fundamental(t, 0) && !args.iter().any(|&a| self.open_in_fundamental(a, 0))
            || ["sized", "fn", "fn_mut", "fn_once", "copy"].iter().any(|l| tcx.lang.get(l) == Some(&tr)) && self.is_primitive(t)
            // (No impl of these can be written: the compiler gives them.)
            || ["tuple_trait", "fn_ptr_trait"].iter().any(|l| tcx.lang.get(l) == Some(&tr))
            // (A trait that needs `Self: Sized`, of what is not.)
            || super::wf::implies_sized(tcx, tr, 0) && super::wf::is_unsized(tcx, &self.env, self.owner, self.infer.resolve(t), 0)
            // (A local type: unless a downstream crate's own type is to come in an argument
            // behind a `Box` or reference, `A: Trait2<Box<_>>`.)
            || self.names_local(t, k, 0) && !args.iter().any(|&a| self.open_in_fundamental(a, 0))
    }

    /// Whether `t` is, behind `Box`, `Pin` and references, a type not known
    /// yet (a downstream crate's own type may be there).
    fn open_in_fundamental(&mut self, t: Ty, depth: u32) -> bool {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        if depth > 6 {
            return false;
        }
        match tcx.kind(t) {
            TyKind::Infer(_) => true,
            // (What a projection comes to may be a downstream crate's type.)
            TyKind::Projection(..) => true,
            TyKind::Ref(_, x) => self.open_in_fundamental(x, depth + 1),
            TyKind::Adt(d, l) if tcx.lang.get("owned_box") == Some(&d) || tcx.lang.get("pin") == Some(&d) => {
                tcx.tys(l).first().is_some_and(|&x| self.open_in_fundamental(x, depth + 1))
            }
            _ => false,
        }
    }

    /// Whether the ADT `d` is `#[fundamental]`.
    fn is_fundamental(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        crate::session::has_attribute(ast, def.node, "fundamental")
    }

    fn is_primitive(&self, t: Ty) -> bool {
        matches!(self.tcx.kind(t), TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Str)
    }

    fn names_local(&mut self, t: Ty, k: u32, depth: u32) -> bool {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        depth < 8
            && match tcx.kind(t) {
                // (As the orphan rule has it: a local type, or what is `#[fundamental]` around one.
                // `(Local,)` and `Vec<Local>` are not: their crates may implement more for them.)
                TyKind::Adt(d, l) => {
                    self.r.defs[d.0 as usize].krate == k
                        || (tcx.lang.get("owned_box") == Some(&d) || tcx.lang.get("pin") == Some(&d) || self.is_fundamental(d)) && tcx.tys(l).first().is_some_and(|&x| self.names_local(x, k, depth + 1))
                }
                TyKind::Ref(_, x) => self.names_local(x, k, depth + 1),
                TyKind::Closure(..) => true,
                TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().any(|x| self.r.defs[x.def.0 as usize].krate == k),
                _ => false,
            }
    }

    /// Whether some type is that of both inherent impls `i` and `j`, as far
    /// as their bounds can be judged.
    pub(super) fn self_types_overlap(&mut self, i: usize, j: usize) -> bool {
        let tcx = self.tcx;
        let s = self.probe();
        let mut made = Vec::new();
        for x in [i, j] {
            let imp = &tcx.impls[x];
            let params = tcx.all_params(imp.def);
            let args = self.infer.instantiate(&params);
            made.push((subst(tcx, imp.self_ty, &params, &args), params, args, imp.def));
        }
        let mut both = !has_projection(tcx, made[0].0) && !has_projection(tcx, made[1].0) && self.infer.unify(made[0].0, made[1].0);
        for (_, params, args, def) in &made {
            for p in &expand_assoc_bounds(tcx, &tcx.predicates[def.0 as usize]) {
                if both && let Pred::Trait(pt, ptr) = p {
                    let pt = subst(tcx, *pt, params, args);
                    let pt = self.infer.resolve(pt);
                    if !tcx.has_infer(pt) {
                        let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, params, args)).collect();
                        both = self.select(pt, ptr.def, &pa, 1).holds();
                    }
                }
            }
        }
        self.rollback(s);
        both
    }

    /// Whether impl `i` makes `t: tr<targs>`: its arguments if so. Binds
    /// variables; the caller probes.
    pub(super) fn impl_matches(&mut self, i: usize, t: Ty, targs: &[Ty], depth: u32) -> Option<Vec<Ty>> {
        let tcx = self.tcx;
        let imp = &tcx.impls[i];
        let params = tcx.all_params(imp.def);
        let preds = expand_assoc_bounds(tcx, &tcx.predicates[imp.def.0 as usize]);
        let args = self.infer.instantiate(&params);
        let mut st = subst(tcx, imp.self_ty, &params, &args);
        // `(C, T, <C as Trait<T>>::Assoc)`: the plain parts first, which
        // say what the projections' are.
        let parts = match (tcx.kind(st), tcx.kind(self.infer.shallow(t))) {
            (TyKind::Tuple(x), TyKind::Tuple(y)) => Some((x, y)),
            (TyKind::Adt(a, x), TyKind::Adt(b, y)) if a == b => Some((x, y)),
            _ => None,
        };
        if has_projection(tcx, st)
            && let Some((x, y)) = parts
            && tcx.tys(x).len() == tcx.tys(y).len()
        {
            let (xs, ys) = (tcx.tys(x), tcx.tys(y));
            for (&a, &b) in xs.iter().zip(&ys) {
                if !has_projection(tcx, a) && !self.infer.unify(a, b) {
                    return None;
                }
            }
        }
        // A self type through a projection (`Matrix<R, <A as Alloc<R>>::
        // Buffer>`): worked out where it can be. A parameter only the `where`
        // clauses give (`impl<T, U> Copy for G<T, U::B> where T: A<B = U>`)
        // is found by them first.
        if has_projection(tcx, st) && depth < MAX_DEPTH {
            // (What the trait's arguments say first: `impl<I: IntoIterator>
            // Ex<I> for List<I::Item>` knows `I` from them.)
            if parts.is_some()
                && let Some(tr) = imp.trait_ref.as_ref()
            {
                for (x, &want) in tcx.tys(tr.args).into_iter().zip(targs) {
                    let x = subst(tcx, x, &params, &args);
                    if !has_projection(tcx, x) && !self.infer.unify(x, want) {
                        return None;
                    }
                }
            }
            for p in &preds {
                if let Pred::Projection(_, a, l, ty) = p {
                    let pl: Vec<Ty> = tcx.tys(*l).into_iter().map(|x| subst(tcx, x, &params, &args)).collect();
                    let pl: Vec<Ty> = pl.into_iter().map(|x| self.normalize(x, depth + 1)).collect();
                    let ty = subst(tcx, *ty, &params, &args);
                    if let Some(got) = self.project(*a, &pl, depth + 1) {
                        let _ = self.infer.unify(got, ty);
                    }
                }
            }
            st = self.normalize(st, depth + 1);
        }
        if !self.infer.unify(st, t) {
            return None;
        }
        let tr = imp.trait_ref.as_ref()?;
        let iargs: Vec<Ty> = tcx.tys(tr.args).into_iter().map(|x| subst(tcx, x, &params, &args)).collect();
        let iargs = self.full_trait_args(tr.def, st, iargs);
        // A default may be a projection (`FromResidual<R = <Self as
        // Try>::Residual>`).
        let iargs: Vec<Ty> = iargs.into_iter().map(|x| self.normalize(x, depth + 1)).collect();
        if !self.args_unify(&iargs, targs) {
            return None;
        }
        // `where I: Iterator<Item = &'a T>`: what settles `T`; deeper than
        // the other `where` clauses are checked, as a parameter only these
        // name (`B` of `Map<I, F>`'s `F: FnMut(I::Item) -> B`) would be
        // left unknown.
        if depth < MAX_DEPTH {
            // One clause may name what another settles, whichever comes
            // first: `Fut: Future<Output = R>` before `F: FnMut() -> Fut`
            // (`AsyncFn`'s blanket impl) says nothing until the second has
            // given `Fut`. So the clauses that could not be worked out are
            // tried again while any makes progress.
            let mut done = vec![false; preds.len()];
            loop {
                let mut progress = false;
                for (k, p) in preds.iter().enumerate() {
                    let Pred::Projection(_, a, l, ty) = p else { continue };
                    if done[k] {
                        continue;
                    }
                    let pl: Vec<Ty> = tcx.tys(*l).into_iter().map(|x| subst(tcx, x, &params, &args)).collect();
                    let pl: Vec<Ty> = pl.into_iter().map(|x| self.normalize(x, depth + 1)).collect();
                    let ty = subst(tcx, *ty, &params, &args);
                    if let Some(got) = self.project(*a, &pl, depth + 1) {
                        done[k] = true;
                        progress = true;
                        if !self.infer.unify(got, ty) {
                            // `Item = U::Item`: `U` may be known by now; while
                            // it cannot be worked out it says nothing.
                            let n = self.normalize(ty, depth + 1);
                            if !has_projection(tcx, self.infer.resolve(n)) && !self.infer.unify(got, n) {
                                return None;
                            }
                        }
                    }
                }
                if !progress {
                    break;
                }
            }
        }
        if depth < self.where_depth {
            for p in &preds {
                if let Pred::Trait(pt, ptr) = p {
                    if Some(&ptr.def) == tcx.lang.get("sized") {
                        continue;
                    }
                    let pt = subst(tcx, *pt, &params, &args);
                    let pt = self.normalize(pt, depth + 1);
                    let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, &params, &args)).collect();
                    let pa: Vec<Ty> = pa.into_iter().map(|x| self.normalize(x, depth + 1)).collect();
                    // `T: PartialEq` is `T: PartialEq<T>`.
                    let pa = self.full_trait_args(ptr.def, pt, pa);
                    // (Selection takes an auto trait to hold: `impl<T: Send> Foo for T` does not apply to `*mut ()`.)
                    if tcx.traits.get(&ptr.def).is_some_and(|x| x.is_auto) && pa.is_empty() && !self.in_auto && {
                        self.in_auto = true;
                        let f = self.auto_fails(pt, ptr.def, &mut Vec::new());
                        self.in_auto = false;
                        f
                    } {
                        return None;
                    }
                    if !self.select(pt, ptr.def, &pa, depth + 1).holds() {
                        return None;
                    }
                }
            }
        }
        Some(args)
    }

    // ---- associated types ----

    /// The trait an associated item belongs to.
    pub(super) fn trait_of(&self, item: DefId) -> Option<DefId> {
        let m = self.r.defs[item.0 as usize].parent?;
        let d = self.r.modules[m.0 as usize].def?;
        (self.r.defs[d.0 as usize].kind == DefKind::Trait).then_some(d)
    }

    /// Trait `tr`'s associated item `name` (in `ns`).
    pub(super) fn trait_item(&self, tr: DefId, name: &str, ns: Ns) -> Option<DefId> {
        let m = self.r.defs[tr.0 as usize].module?;
        match self.r.modules[m.0 as usize].names.get(&(name, ns)).map(|b| &b.res) {
            Some(Res::Def(d)) => Some(*d),
            _ => None,
        }
    }

    /// Impl `i`'s item `name` (in `ns`).
    /// The impls of `tr` that could apply to `t`, by its head.
    fn head_impls(&self, tr: DefId, t: Ty) -> Vec<usize> {
        let Some(ti) = self.index.trait_impls.get(&tr) else { return Vec::new() };
        let v: Vec<usize> = match head(self.tcx, t) {
            Some(h) => ti.by_head.get(&h).into_iter().flatten().chain(&ti.blanket).copied().collect(),
            None => ti.blanket.clone(),
        };
        self.visible_impls(v)
    }

    /// Whether impl `i` is in a crate that has specialization on.
    fn impl_specializing(&self, i: usize) -> bool {
        static CACHE: std::sync::OnceLock<std::sync::Mutex<FastMap<(usize, u32), bool>>> = std::sync::OnceLock::new();
        let k = self.r.defs[self.tcx.impls[i].def.0 as usize].krate;
        let key = (self.crates.as_ptr() as usize, k);
        let cache = CACHE.get_or_init(Default::default);
        if let Some(&b) = cache.lock().unwrap().get(&key) {
            return b;
        }
        let b = self.crates[k as usize].files.first().is_some_and(|f| {
            let a = &f.ast;
            a.children(a.root).iter().any(|&c| a.kind(c) == Kind::InnerAttribute && a.text(c).contains("specialization"))
        });
        cache.lock().unwrap().insert(key, b);
        b
    }

    fn impl_item(&self, i: usize, name: &str, ns: Ns) -> Option<DefId> {
        let m = self.r.defs[self.tcx.impls[i].def.0 as usize].module?;
        match self.r.modules[m.0 as usize].names.get(&(name, ns)).map(|b| &b.res) {
            Some(Res::Def(d)) => Some(*d),
            _ => None,
        }
    }

    /// `<args[0] as Trait<args[1..]>>::assoc` if it can be worked out now.
    /// Whether the body is an item of an impl of `tr` for `t`.
    fn in_impl_of(&self, t: Ty, tr: DefId) -> bool {
        let tcx = self.tcx;
        let Some(p) = tcx.generics[self.owner.0 as usize].parent else { return false };
        self.r.defs[p.0 as usize].kind == DefKind::Impl
            && tcx.impl_index.get(&p).is_some_and(|&n| {
                let i = &tcx.impls[n];
                i.self_ty == t && i.trait_ref.as_ref().is_some_and(|x| x.def == tr)
            })
    }

    /// Whether the body assumes `X: tr` for an `X` that is written with a
    /// projection and works out to `t`.
    fn bound_names_projected(&mut self, t: Ty, tr: DefId, depth: u32) -> bool {
        let tcx = self.tcx;
        if tcx.has_infer(t) {
            return false;
        }
        for i in 0..self.env_preds.len() {
            let Pred::Trait(pt, r) = &self.env_preds[i] else { continue };
            let (pt, def) = (*pt, r.def);
            if def == tr && pt != t && has_projection(tcx, pt) && self.normalize(pt, depth + 1) == t {
                return true;
            }
        }
        false
    }

    pub(super) fn project(&mut self, assoc: DefId, args: &[Ty], depth: u32) -> Option<Ty> {
        let tcx = self.tcx;
        if depth > MAX_DEPTH || args.is_empty() {
            return None;
        }
        let t = self.infer.shallow(args[0]);
        // What the body assumes, obligations, and `dyn`/`impl` bindings.
        let bounds = self.type_bounds(t);
        let n = self.env_preds.len() + self.obligations.len();
        for i in 0..n + bounds.len() {
            let p = if i < self.env_preds.len() {
                &self.env_preds[i]
            } else if i < n {
                &self.obligations[i - self.env_preds.len()]
            } else {
                &bounds[i - n]
            };
            let Pred::Projection(pt, a, l, ty) = p else { continue };
            if *a != assoc {
                continue;
            }
            let (pt, l, ty) = (*pt, *l, *ty);
            let obligation = i >= self.env_preds.len() && i < n;
            if obligation && self.infer.var_kind(self.infer.shallow(pt)).is_none() {
                continue;
            }
            let s = self.probe();
            let pl = tcx.tys(l);
            // A binding written without a generic associated type's own
            // arguments (`Tr<Gat<u8> = X>` keeps none): the trait's only.
            let (pl, al) = if pl.len() == args.len() {
                (&pl[1..], &args[1..])
            } else {
                let ntr = self.trait_of(assoc).map_or(1, |tr| tcx.all_params(tr).len());
                (&pl[1..ntr.min(pl.len()).max(1)], &args[1..ntr.min(args.len()).max(1)])
            };
            let (pa, aa) = match self.trait_of(assoc) {
                Some(tr) => (self.full_trait_args(tr, pt, pl.to_vec()), self.full_trait_args(tr, t, al.to_vec())),
                None => (pl.to_vec(), al.to_vec()),
            };
            if self.self_matches(pt, t) && self.args_unify(&pa, &aa) {
                // What a bound binds may be a projection of its own
                // (`type IntoIter: Iterator<Item = Self::Item>`): followed.
                if matches!(tcx.kind(ty), TyKind::Projection(..)) {
                    return Some(self.normalize(ty, depth + 1));
                }
                return Some(ty);
            }
            self.rollback(s);
        }
        if tcx.lang.get("metadata_type") == Some(&assoc) {
            return self.pointee_metadata(t, 0);
        }
        // `FieldRepresentingType<T, V, F>`: the base, and the field's type.
        if tcx.lang.get("field_base") == Some(&assoc) {
            return self.field_of(t).map(|x| x.0);
        }
        if tcx.lang.get("field_type") == Some(&assoc) {
            return self.field_of(t).map(|x| x.1);
        }
        // A `gen` block's `Item`.
        if let TyKind::GenBlock(_, y, _, a) = tcx.kind(t)
            && let Some(tr) = self.trait_of(assoc)
            && tcx.lang.get(if a { "async_iterator" } else { "iterator" }) == Some(&tr)
            && self.r.defs[assoc.0 as usize].name == "Item"
        {
            return Some(y);
        }
        // A coroutine's `Yield` and `Return`.
        if let TyKind::Coroutine(_, parts, _) = tcx.kind(t)
            && let TyKind::Tuple(l) = tcx.kind(parts)
        {
            if tcx.lang.get("coroutine_yield") == Some(&assoc) {
                return Some(tcx.tys(l)[1]);
            }
            if tcx.lang.get("coroutine_return") == Some(&assoc) {
                return Some(tcx.tys(l)[2]);
            }
        }
        if tcx.lang.get("discriminant_type") == Some(&assoc) {
            return self.discriminant_type(t);
        }
        // `<FieldRepresentingType<T, V, F> as Field>::{Base, Type}`, which the compiler implements.
        if let Some(&ftr) = tcx.lang.get("field")
            && self.trait_of(assoc) == Some(ftr)
            && let TyKind::Adt(d, l) = tcx.kind(self.infer.shallow(t))
            && tcx.lang.get("field_representing_type") == Some(&d)
        {
            let args = tcx.tys(l);
            let base = self.infer.shallow(args[0]);
            match self.r.defs[assoc.0 as usize].name {
                "Base" => return Some(base),
                "Type" => {
                    let num = |x: Ty| match tcx.kind(self.infer.shallow(x)) {
                        TyKind::ConstArg(k) => match tcx.const_of(k) {
                            crate::ty::Const::Value(v) => Some(v as usize),
                            _ => None,
                        },
                        _ => None,
                    };
                    let (v, f) = (num(args[1])?, num(args[2])?);
                    return match tcx.kind(base) {
                        TyKind::Tuple(tl) => tcx.tys(tl).get(f).copied(),
                        TyKind::Adt(bd, bl) => {
                            let field = tcx.adts.get(&bd)?.variants.get(v)?.fields.get(f)?;
                            Some(subst(tcx, field.ty, &tcx.all_params(bd), &tcx.tys(bl)))
                        }
                        _ => None,
                    };
                }
                _ => {}
            }
        }
        let tr = self.trait_of(assoc)?;
        // A `where` clause naming this type by a projection of its own
        // (`(<() as Id>::This,): Id`) goes before an impl, as any does.
        if depth < MAX_DEPTH && self.bound_names_projected(t, tr, depth) {
            return None;
        }
        // A generic associated type's own arguments follow the trait's.
        let ntr = tcx.all_params(tr).len().min(args.len());
        let (args, own_args) = args.split_at(ntr);
        let mut sel = self.select_projecting(t, tr, &args[1..], depth);
        // An integer variable's own obligation (`{integer}: SliceIndex<[u8]>`)
        // says nothing of the impl: that is looked for.
        if matches!(sel, Select::Yes(Source::Bound))
            && matches!(self.infer.var_kind(t), Some(VarKind::Int | VarKind::Float))
        {
            let saved = std::mem::take(&mut self.obligations);
            sel = self.select_projecting(t, tr, &args[1..], depth);
            self.obligations = saved;
        }
        // Within `impl Tr for S`, its associated types are what it says,
        // whatever `where` clause also gives `S: Tr` (`Self: Back`).
        if matches!(sel, Select::Yes(Source::Bound)) && self.in_impl_of(t, tr) {
            self.skip_assumed = true;
            sel = self.select_projecting(t, tr, &args[1..], depth);
        }
        // Two impls that both seem to apply, with every type known: their
        // `where` clauses checked deeper may rule one out (`u8:
        // TryFrom<u16>` has core's impl, and the blanket one through `u16:
        // Into<u8>`, which needs `u8: From<u16>`, which does not hold).
        // With unknowns in them too, when the self type is known at the
        // top (`Vec<?X>: IntoIterator`, not the blanket impl for
        // iterators), if that leaves one.
        if matches!(sel, Select::Ambiguous) && self.where_depth < DEEP_WHERE {
            let known = !args.iter().any(|&x| tcx.has_infer(self.infer.resolve(x)));
            if known || self.infer.var_kind(t).is_none() {
                let s = self.probe();
                let saved = std::mem::replace(&mut self.where_depth, DEEP_WHERE);
                let deeper = self.select_projecting(t, tr, &args[1..], depth);
                self.where_depth = saved;
                match deeper {
                    Select::Yes(_) => sel = deeper,
                    _ if known => sel = deeper,
                    _ => self.rollback(s),
                }
            }
        }
        // A bound the body assumes says nothing of the associated type
        // unless it binds it (that was looked for above): the impl that
        // gives it does (`DefaultAlloc: Allocator<Ure, R1>` assumed, and
        // `impl<N> Allocator<N, R1> for DefaultAlloc { type Buffer = ..; }`).
        // (Not for a type with a parameter in it, where the bound is all
        // that is known: `&V: IntoIterator`.)
        if matches!(sel, Select::Yes(Source::Bound)) && !mentions_rigid(tcx, self.infer.resolve(t)) {
            self.skip_assumed = true;
            let by_impl = self.select_projecting(t, tr, &args[1..], depth);
            self.skip_assumed = false;
            if matches!(by_impl, Select::Yes(Source::Impl(..))) {
                sel = by_impl;
            }
        }
        // Impls of a specialising family that all apply, some of which
        // leave the type out (`Zip`'s `ZipImpl::Item`, given by the
        // general one): the one that gives it.
        if matches!(sel, Select::Ambiguous) && !args.iter().any(|&x| tcx.has_infer(self.infer.resolve(x))) && self.head_impls(tr, t).iter().any(|&j| self.impl_specializing(j)) {
            let name = self.r.defs[assoc.0 as usize].name;
            let all = self.head_impls(tr, t);
            let mut giving = None;
            let mut leaving = false;
            for j in all {
                let s = self.probe();
                let ok = self.impl_matches(j, t, &args[1..], depth);
                self.rollback(s);
                if ok.is_none() {
                    continue;
                }
                if self.impl_item(j, name, Ns::Type).is_some() {
                    giving.get_or_insert(j);
                } else {
                    leaving = true;
                }
            }
            if leaving && let Some(j) = giving {
                let s = self.probe();
                match self.impl_matches(j, t, &args[1..], depth) {
                    Some(a) => sel = Select::Yes(Source::Impl(j, a)),
                    None => self.rollback(s),
                }
            }
        }
        // Two impls of the program's own that both apply to a type that is
        // fully known overlap (E0119, said once), and what they would give
        // is an error, not a guess.
        if matches!(sel, Select::Ambiguous) {
            let rt = self.infer.resolve(t);
            if !tcx.has_infer(rt) && !args.iter().any(|&x| tcx.has_infer(self.infer.resolve(x))) && !mentions_rigid(tcx, rt) {
                let all = self.head_impls(tr, t);
                let specializing = all.iter().any(|&j| self.impl_specializing(j));
                let mut n = 0;
                for j in all {
                    let user = !matches!(self.crates[self.r.defs[tcx.impls[j].def.0 as usize].krate as usize].name.as_str(), "core" | "alloc" | "std");
                    let s = self.probe();
                    let ok = user && self.impl_matches(j, t, &args[1..], depth).is_some();
                    self.rollback(s);
                    n += ok as u32;
                }
                if n >= 2 && !specializing {
                    return Some(tcx.error());
                }
            }
        }
        match sel {
            Select::Yes(Source::Impl(i, iargs)) => {
                let name = self.r.defs[assoc.0 as usize].name;
                let mut found = self.impl_item(i, name, Ns::Type).map(|it| (it, iargs.clone()));
                if found.is_none() && self.impl_specializing(i) {
                    // A specialising impl leaves out what the impl it
                    // specialises gives (`Zip`'s `ZipImpl::Item`).
                    let all = self.head_impls(tr, t);
                    for j in all {
                        if j == i {
                            continue;
                        }
                        let Some(it) = self.impl_item(j, name, Ns::Type) else { continue };
                        let s = self.probe();
                        if let Some(a) = self.impl_matches(j, t, &args[1..], depth) {
                            found = Some((it, a));
                            break;
                        }
                        self.rollback(s);
                    }
                }
                let Some((item, iargs)) = found else {
                    // The impl leaves it out: the trait's default (`type A = ();`).
                    // (No default either: the impl is wrong, and is said to be.)
                    if tcx.type_of(assoc).is_none() && !matches!(self.crates[self.r.defs[tcx.impls[i].def.0 as usize].krate as usize].name.as_str(), "core" | "alloc" | "std") {
                        return Some(tcx.error());
                    }
                    let it = tcx.type_of(assoc).filter(|&t| !tcx.has_error(t) && !matches!(tcx.kind(t), TyKind::Projection(a, _) if a == assoc))?;
                    let params = tcx.all_params(assoc);
                    let mut a: Vec<Ty> = args.to_vec();
                    a.extend_from_slice(own_args);
                    if a.len() != params.len() {
                        return None;
                    }
                    let it = subst(tcx, it, &params, &a);
                    return Some(self.normalize(it, depth + 1));
                };
                // A `default type` stays what it is called: a more specific
                // impl may give another.
                {
                    let d = &self.r.defs[item.0 as usize];
                    if self.impl_specializing(i)
                        && !self.reveal_defaults
                        && !matches!(self.crates[d.krate as usize].name.as_str(), "core" | "alloc" | "std")
                        && {
                            let a = &self.crates[d.krate as usize].files[d.file as usize].ast;
                            a.children(d.node).iter().any(|&c| a.kind(c) == Kind::Keyword && a.token(c).0 == "default")
                        }
                    {
                        return None;
                    }
                }
                let it = tcx.type_of(item)?;
                let params = tcx.all_params(item);
                let mut a = iargs;
                if own_args.len() == tcx.generics[item.0 as usize].own.len() {
                    a.extend_from_slice(own_args);
                }
                while a.len() < params.len() {
                    a.push(self.infer.fresh());
                }
                let it = subst(tcx, it, &params, &a);
                // An associated type that is another projection
                // (`type Assoc = T::Assoc`, `W<W<W<()>>>` through every
                // level) is followed to its end, up to a nesting of its own:
                // not the depth that bounds selection.
                if matches!(tcx.kind(it), TyKind::Projection(..)) {
                    if self.proj_nest >= MAX_PROJ_NEST {
                        return None;
                    }
                    self.proj_nest += 1;
                    let n = self.normalize(it, depth);
                    self.proj_nest -= 1;
                    return Some(n);
                }
                Some(self.normalize(it, depth + 1))
            }
            Select::Yes(Source::Builtin(Some(out)))
                if ["fn_once_output", "future_output", "call_once_future", "call_ref_future"]
                    .iter()
                    .any(|l| tcx.lang.get(l) == Some(&assoc)) =>
            {
                Some(out)
            }
            // An async closure's `Output`: its future's.
            Select::Yes(Source::Builtin(Some(out))) if tcx.lang.get("async_fn_once_output") == Some(&assoc) => {
                self.await_output(out)
            }
            _ => None,
        }
    }

    /// `assoc` projected from `args`, or a variable standing for it until
    /// it can be (a pending obligation), or the projection itself when it
    /// names no variable (`<T as Iterator>::Item` in a generic body).
    pub(super) fn project_or_var(&mut self, assoc: DefId, args: &[Ty]) -> Ty {
        if let Some(t) = self.project(assoc, args, 0) {
            return t;
        }
        let tcx = self.tcx;
        let p = self.mk(TyKind::Projection(assoc, tcx.list(args.to_vec())));
        if !tcx.has_infer(self.infer.resolve(p)) {
            return p;
        }
        // Unknowns only in a generic associated type's own arguments
        // (`T::Assoc<_>`): a rigid projection, whose arguments unify.
        let ntr = self.trait_of(assoc).map_or(args.len(), |tr| tcx.all_params(tr).len());
        if ntr < args.len() && !args[..ntr].iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) {
            return p;
        }
        let v = self.infer.fresh();
        self.pending.push((assoc, tcx.list(args.to_vec()), v));
        if let Some(c) = self.cur_expr { self.pending_at.entry(v).or_insert(c); }
        self.obligations.push(Pred::Projection(args[0], assoc, tcx.list(args.to_vec()), v));
        v
    }

    /// `t` with the projections in it worked out where they can be.
    /// `<t as DiscriminantKind>::Discriminant`, which the compiler
    /// implements: an enum's `repr` integer (`isize` without one), `u8`
    /// for anything else. `None` while `t` is not known.
    fn discriminant_type(&mut self, t: Ty) -> Option<Ty> {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        let named = |name: &str| crate::consteval::prim_named(name).map(|k| tcx.mk(k));
        match tcx.kind(t) {
            TyKind::Param(_) | TyKind::Infer(_) | TyKind::Projection(..) | TyKind::Opaque(..) | TyKind::Error => None,
            TyKind::Adt(d, _) if tcx.adts.get(&d).is_some_and(|a| a.kind == crate::ty::AdtKind::Enum) => {
                let def = &self.r.defs[d.0 as usize];
                let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                let repr = crate::session::attributes(ast, def.node)
                    .filter(|(n, _)| n == "repr")
                    .flat_map(|(_, a)| ast.tokens_of(a).iter().map(|t| t.0).collect::<Vec<_>>())
                    .find(|w| matches!(*w, "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"));
                named(repr.unwrap_or("isize"))
            }
            _ => named("u8"),
        }
    }

    /// `<t as Pointee>::Metadata`, which the compiler implements: `usize`
    /// for slices and `str`, `DynMetadata<t>` for `dyn Trait`, `()` for a
    /// sized type, and a struct's or tuple's last field's for one ending
    /// in an unsized field. `None` while `t` is not known well enough.
    fn pointee_metadata(&mut self, t: Ty, depth: u32) -> Option<Ty> {
        let tcx = self.tcx;
        if depth > 8 {
            return None;
        }
        let t = self.infer.shallow(t);
        match tcx.kind(t) {
            TyKind::Slice(_) | TyKind::Str => Some(self.mk(TyKind::Uint(crate::ty::UintTy::Usize))),
            TyKind::Dyn(_) => {
                let d = *tcx.lang.get("dyn_metadata")?;
                Some(self.mk(TyKind::Adt(d, tcx.list(vec![t]))))
            }
            TyKind::Param(_) | TyKind::Infer(_) | TyKind::Projection(..) | TyKind::Opaque(..) | TyKind::Error => None,
            TyKind::Adt(d, l) => {
                let adt = tcx.adts.get(&d)?;
                let last = match adt.kind {
                    crate::ty::AdtKind::Struct => adt.variants.first().and_then(|v| v.fields.last()),
                    _ => None,
                };
                match last {
                    Some(f) => {
                        let ft = subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
                        let ft = self.normalize(ft, depth + 1);
                        self.pointee_metadata(ft, depth + 1)
                    }
                    None => Some(self.unit()),
                }
            }
            TyKind::Tuple(l) => match tcx.tys(l).last() {
                Some(&x) => self.pointee_metadata(x, depth + 1),
                None => Some(self.unit()),
            },
            _ => Some(self.unit()),
        }
    }

    pub(super) fn normalize(&mut self, t: Ty, depth: u32) -> Ty {
        let tcx = self.tcx;
        if !has_projection(tcx, t) && !super::check::has_opaque(tcx, t) {
            return t;
        }
        match tcx.kind(t) {
            TyKind::Projection(a, l) => {
                let args: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                if depth <= MAX_DEPTH
                    && let Some(n) = self.project(a, &args, depth)
                {
                    return n;
                }
                if depth == 0 {
                    return self.project_or_var(a, &args);
                }
                self.mk(TyKind::Projection(a, tcx.list(args)))
            }
            TyKind::Tuple(l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                self.mk(TyKind::Tuple(tcx.list(v)))
            }
            TyKind::Adt(d, l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                self.mk(TyKind::Adt(d, tcx.list(v)))
            }
            TyKind::FnDef(d, l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                self.mk(TyKind::FnDef(d, tcx.list(v)))
            }
            TyKind::Ref(m, x) => {
                let x = self.normalize(x, depth);
                self.mk(TyKind::Ref(m, x))
            }
            TyKind::Ptr(m, x) => {
                let x = self.normalize(x, depth);
                self.mk(TyKind::Ptr(m, x))
            }
            TyKind::Slice(x) => {
                let x = self.normalize(x, depth);
                self.mk(TyKind::Slice(x))
            }
            TyKind::Array(x, c) => {
                let x = self.normalize(x, depth);
                self.mk(TyKind::Array(x, c))
            }
            // `dyn HttpService<F, S = <F as Framing>::F>`.
            TyKind::Dyn(d) => {
                let mut data = tcx.dyn_of(d);
                for tr in &mut data.traits {
                    let v = tcx.tys(tr.args).into_iter().map(|x| self.normalize(x, depth)).collect();
                    tr.args = tcx.list(v);
                    for b in &mut tr.bindings {
                        b.1 = self.normalize(b.1, depth);
                    }
                }
                self.mk(TyKind::Dyn(tcx.dyn_(data)))
            }
            TyKind::FnPtr(s) | TyKind::Closure(_, s, _) => {
                let mut sig = tcx.sig_of(s);
                let inputs = tcx.tys(sig.inputs).into_iter().map(|x| self.normalize(x, depth)).collect();
                sig.inputs = tcx.list(inputs);
                sig.output = self.normalize(sig.output, depth);
                let sig = tcx.sig(sig);
                match tcx.kind(t) {
                    TyKind::Closure(c, _, l) => {
                        let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                        self.mk(TyKind::Closure(c, sig, tcx.list(v)))
                    }
                    _ => self.mk(TyKind::FnPtr(sig)),
                }
            }
            TyKind::AsyncBlock(c, o, l) => {
                let o = self.normalize(o, depth);
                let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                self.mk(TyKind::AsyncBlock(c, o, tcx.list(v)))
            }
            TyKind::Coroutine(c, o, l) => {
                let o = self.normalize(o, depth);
                let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                self.mk(TyKind::Coroutine(c, o, tcx.list(v)))
            }
            TyKind::GenBlock(c, y, l, a) => {
                let y = self.normalize(y, depth);
                let v = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                self.mk(TyKind::GenBlock(c, y, tcx.list(v), a))
            }
            TyKind::Opaque(o, l) => {
                let v: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.normalize(x, depth)).collect();
                if let Some(r) = self.reveal_trait_opaque(o, &v, depth) {
                    return r;
                }
                self.mk(TyKind::Opaque(o, tcx.list(v)))
            }
            _ => t,
        }
    }

    /// Whether an impl of `tr` is one of a specialising family.
    fn impl_specializing_any(&self, tr: DefId) -> bool {
        self.index.trait_impls.get(&tr).is_some_and(|x| x.all.iter().any(|&j| self.impl_specializing(j)))
    }

    /// The `impl Trait` a trait method returns, for a known impl: what the
    /// impl's method returns.
    fn reveal_trait_opaque(&mut self, o: crate::ty::OpaqueId, args: &[Ty], depth: u32) -> Option<Ty> {
        let tcx = self.tcx;
        let f = tcx.opaque(o).owner;
        if self.r.defs[f.0 as usize].kind != DefKind::AssocFn || depth > MAX_DEPTH || args.is_empty() {
            return None;
        }
        let tr = self.trait_of(f)?;
        let ntr = tcx.all_params(tr).len();
        if args.len() < ntr {
            return None;
        }
        let t = self.infer.shallow(args[0]);
        if self.infer.var_kind(t).is_some() || matches!(tcx.kind(t), TyKind::Infer(_) | TyKind::Param(_) | TyKind::Projection(..) | TyKind::Opaque(..)) {
            return None;
        }
        let name = self.r.defs[f.0 as usize].name;
        let s = self.probe();
        let sel = self.select(t, tr, &args[1..ntr], depth + 1);
        let (i, iargs) = match sel {
            Select::Yes(Source::Impl(i, iargs)) => (i, iargs),
            // Specialising impls that all apply: the one that gives the method (below).
            Select::Ambiguous if !tcx.has_infer(self.infer.resolve(t)) && self.impl_specializing_any(tr) => (usize::MAX, Vec::new()),
            _ => {
                self.rollback(s);
                return None;
            }
        };
        let (mut item, mut iargs) = (if i == usize::MAX { None } else { self.impl_item(i, name, Ns::Value) }, iargs);
        // A specialising impl that leaves the method out: the impl it specialises gives it.
        if item.is_none() {
            let all = self.index.trait_impls.get(&tr).map(|x| x.all.clone()).unwrap_or_default();
            for j in all {
                if j == i {
                    continue;
                }
                let Some(it) = self.impl_item(j, name, Ns::Value) else { continue };
                let s = self.probe();
                if let Some(a) = self.impl_matches(j, t, &args[1..ntr], depth) {
                    (item, iargs) = (Some(it), a);
                    break;
                }
                self.rollback(s);
            }
        }
        let item = item?;
        if self.r.defs[item.0 as usize].kind != DefKind::AssocFn {
            return None;
        }
        let sig = tcx.sig_of(tcx.fn_sig[item.0 as usize]?);
        let params = tcx.all_params(item);
        let mut a = iargs;
        a.extend_from_slice(&args[ntr..]);
        if a.len() != params.len() {
            return None;
        }
        let impl_out = subst(tcx, sig.output, &params, &a);
        // The opaque stands for the part of the return type at its place: that part of the impl's.
        let trait_out = tcx.sig_of(tcx.fn_sig[f.0 as usize]?).output;
        let out = opaque_counterpart(tcx, trait_out, impl_out, o)?;
        if super::check::has_opaque(tcx, out) {
            return None;
        }
        Some(self.normalize(out, depth + 1))
    }

    /// Tries the pending projections again: those whose types are now
    /// known enough give their variable a type.
    pub(super) fn process_pending(&mut self) {
        // A projection settled may settle a trait obligation's arguments,
        // and the other way round: until neither changes.
        loop {
            let before = (self.pending_traits.len(), self.pending.len());
            self.process_pending_once();
            if (self.pending_traits.len(), self.pending.len()) == before {
                break;
            }
        }
    }

    /// Where exactly one impl fits `t: tr<args>`, takes it: what its
    /// `where` clauses then ask.
    pub(super) fn only_impl(&mut self, t: Ty, tr: DefId, args: &[Ty]) -> Option<Vec<(Ty, DefId, Vec<Ty>)>> {
        let tcx = self.tcx;
        let cands = self.index.trait_impls.get(&tr)?.all.clone();
        let mut only = None;
        // (With the `where` clauses checked deeper: a blanket impl through `Into` and `From` does not fit what no impl gives.)
        let deeper = self.where_depth.max(4);
        let saved_depth = std::mem::replace(&mut self.where_depth, deeper);
        for i in cands {
            let s = self.probe();
            let fits = self.impl_matches(i, t, args, 1).is_some();
            self.rollback(s);
            if fits && only.replace(i).is_some() {
                self.where_depth = saved_depth;
                return None;
            }
        }
        self.where_depth = saved_depth;
        let i = only?;
        let iargs = self.impl_matches(i, t, args, 1)?;
        let def = tcx.impls[i].def;
        let params = tcx.all_params(def);
        let mut more = Vec::new();
        for p in &tcx.predicates[def.0 as usize] {
            let Pred::Trait(pt, ptr) = p else { continue };
            if Some(&ptr.def) == tcx.lang.get("sized") {
                continue;
            }
            let pt = subst(tcx, *pt, &params, &iargs);
            let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, &params, &iargs)).collect();
            let pa = self.full_trait_args(ptr.def, pt, pa);
            more.push((pt, ptr.def, pa));
        }
        Some(more)
    }

    /// The variables in `t` (through the shapes a residual or an argument
    /// list is made of).
    fn vars_of(&self, t: Ty, out: &mut Vec<Ty>) {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        match tcx.kind(t) {
            TyKind::Infer(_) => out.push(t),
            TyKind::Tuple(l) | TyKind::Adt(_, l) => {
                for x in tcx.tys(l) {
                    self.vars_of(x, out);
                }
            }
            TyKind::Ref(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.vars_of(x, out),
            _ => {}
        }
    }

    /// Whether the only unknowns in `t` are integer or float variables.
    /// As `only_numeric_infer`, and unknowns that are only arguments of an associated type (`T::Assoc<_>`) count too.
    pub(super) fn only_numeric_or_alias_infer(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        match tcx.kind(t) {
            TyKind::Projection(..) => true,
            TyKind::Tuple(l) | TyKind::Adt(_, l) => tcx.tys(l).into_iter().all(|x| self.only_numeric_or_alias_infer(x)),
            TyKind::Ref(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.only_numeric_or_alias_infer(x),
            _ => self.only_numeric_infer(t),
        }
    }

    pub(super) fn only_numeric_infer(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        match tcx.kind(t) {
            TyKind::Infer(_) => matches!(self.infer.var_kind(t), Some(VarKind::Int | VarKind::Float)),
            TyKind::Tuple(l) | TyKind::Adt(_, l) => tcx.tys(l).into_iter().all(|x| self.only_numeric_infer(x)),
            TyKind::Ref(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.only_numeric_infer(x),
            k => !tcx.has_infer(self.infer.resolve(t)) || matches!(k, TyKind::Infer(_)),
        }
    }

    fn process_pending_once(&mut self) {
        let tcx = self.tcx;
        // Trait predicates whose arguments are variables: one impl
        // matching settles them.
        // (Those an impl's `where` clauses have added this time round, as
        // they were then: a cycle back to one (`(U, T): Trait` from `(T,
        // U): Trait`, and again) is not added a second time.)
        let mut seen: Vec<(Ty, DefId, Vec<Ty>)> = Vec::new();
        let mut i = 0;
        while i < self.pending_traits.len() {
            let (t, tr, l) = self.pending_traits[i];
            let args: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.infer.resolve(x)).collect();
            let rt = self.infer.resolve(t);
            if !args.iter().any(|&a| tcx.has_infer(a)) && !tcx.has_infer(rt) {
                self.pending_traits.swap_remove(i);
                continue;
            }
            // An argument that a projection still waiting gives (`E` of
            // `FromResidual<Result<Infallible, E>>`, from `<R as
            // Try>::Residual`) is that projection's to settle, not an
            // impl's to guess from the one that fits.
            if !self.pending.is_empty() && self.trait_item(tr, "from_residual", Ns::Value).is_some() && {
                let waiting: Vec<Ty> = self.pending.iter().map(|p| self.infer.shallow(p.2)).collect();
                let mut vars = Vec::new();
                for &a in &args {
                    self.vars_of(a, &mut vars);
                }
                vars.iter().any(|v| waiting.contains(v))
            } {
                i += 1;
                continue;
            }
            // Its type not known yet (not even what type it is): later.
            // One known at the top with unknowns inside (`C<?N>: Foo<3>`)
            // is tried: the impl that fits may settle them.
            if self.infer.var_kind(self.infer.shallow(t)).is_some() {
                i += 1;
                continue;
            }
            // (An opaque or `dyn` type's bounds may settle both sides.)
            // (Unless what is known of the arguments leaves only numbers
            // open: `VecDeque<?T, ?A>: From<Vec<{integer}>>` has one impl.)
            if tcx.has_infer(rt)
                && args.iter().any(|&a| tcx.has_infer(a))
                && !matches!(tcx.kind(rt), TyKind::Opaque(..) | TyKind::Dyn(_))
                && !args.iter().all(|&a| self.only_numeric_infer(a))
                // (An argument that is a type with unknowns inside, as `S<?C>`
                // in `T<?U>: From<S<?C>>`, rules impls out by its head.)
                && (args.iter().any(|&a| self.infer.var_kind(self.infer.shallow(a)).is_some() || !matches!(tcx.kind(self.infer.shallow(a)), TyKind::Adt(..)))
                    || !tcx.lang.get("from").is_some_and(|f| tcx.generics[f.0 as usize].parent == Some(tr)))
            {
                i += 1;
                continue;
            }
            match self.select(t, tr, &args, 1) {
                Select::Ambiguous if !self.settle_by_agreement(t, tr, &args) => i += 1,
                // The impl chosen: its `where` clauses with unknowns in
                // them may settle those in turn (`Result<(), ()>:
                // FromResidual<Result<!, ?E>>` needs `(): From<?E>`).
                Select::Yes(Source::Impl(imp, iargs)) => {
                    self.pending_traits.swap_remove(i);
                    seen.push((rt, tr, args.iter().map(|&a| self.infer.resolve(a)).collect()));
                    let def = tcx.impls[imp].def;
                    let params = tcx.all_params(def);
                    for p in &tcx.predicates[def.0 as usize] {
                        let Pred::Trait(pt, ptr) = p else { continue };
                        // (Nor one impl after another without end: `S: Set<&T>`
                        // from `S: Set<T>`, each time with a new `T`.)
                        if Some(&ptr.def) == tcx.lang.get("sized") || self.pending_traits.len() > 64 || seen.len() > 64 {
                            continue;
                        }
                        let pt = subst(tcx, *pt, &params, &iargs);
                        let pa: Vec<Ty> = tcx.tys(ptr.args).into_iter().map(|x| subst(tcx, x, &params, &iargs)).collect();
                        let rpt = self.infer.resolve(pt);
                        let unknown_args = pa.iter().any(|&a| tcx.has_infer(self.infer.resolve(a)));
                        // A type with unknowns in it (`(?U, u32): Trait`)
                        // is queued as well: once the rest settles `?U`
                        // it settles the others, as in a cycle. (Not a
                        // bare variable, which says nothing yet.)
                        let partly = tcx.has_infer(rpt) && self.infer.var_kind(self.infer.shallow(pt)).is_none();
                        if (!tcx.has_infer(rpt) && unknown_args) || partly {
                            let pa = self.full_trait_args(ptr.def, pt, pa);
                            let key = (rpt, ptr.def, pa.iter().map(|&a| self.infer.resolve(a)).collect::<Vec<_>>());
                            if partly && seen.contains(&key) {
                                continue;
                            }
                            self.pending_traits.push((pt, ptr.def, tcx.list(pa)));
                        }
                    }
                }
                _ => {
                    self.pending_traits.swap_remove(i);
                }
            }
        }
        let mut i = 0;
        while i < self.pending.len() {
            let (a, l, v) = self.pending[i];
            let origin = self.pending_at.get(&v).copied();
            let args: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.infer.shallow(x)).collect();
            // A variable is known only by its obligations (an `impl
            // FnMut` result's, say): not from this one itself.
            let v = self.infer.shallow(v);
            let saved = self.obligations.clone();
            // (The obligation's variable may since have been made the
            // same as another: compared as resolved.)
            let infer = &self.infer;
            let others: Vec<Pred> = saved
                .iter()
                .filter(|p| !matches!(p, Pred::Projection(.., t) if infer.shallow(*t) == v))
                .cloned()
                .collect();
            self.obligations = others;
            let got = self.project(a, &args, 1);
            self.obligations = saved;
            // (Of an unknown type, an answer that only repeats the question
                // is another copy of this obligation: nothing is settled.)
            let echo = self.infer.var_kind(self.infer.shallow(args[0])) == Some(VarKind::General)
                && got.is_some_and(|t| self.infer.resolve(t) == self.infer.resolve(v))
                && self.tcx.has_infer(self.infer.resolve(v));
            match got.filter(|_| !echo) {
                Some(t) => {
                    // (What it must be may have projections of its own:
                    // `Output = Result<R, I::Item>`.)
                    let v = self.infer.resolve(v);
                    let v = if has_projection(self.tcx, v) { self.normalize(v, 1) } else { v };
                    self.infer.unify(t, v);
                    self.pending.swap_remove(i);
                }
                None => {
                    // Known now, but not projectable: a projection the
                    // body cannot see through (`<I as Iterator>::Item`).
                    let rigid = args.iter().any(|&x| mentions_rigid(tcx, self.infer.resolve(x)));
                    let p = self.mk(TyKind::Projection(a, tcx.list(args.clone())));
                    let p = self.infer.resolve(p);
                    // (Unknowns only in a generic associated type's own
                    // arguments: the projection stays, as a rigid one.)
                    let ntr = self.trait_of(a).map_or(usize::MAX, |tr| tcx.all_params(tr).len());
                    let own_only = ntr < args.len() && !args[..ntr].iter().any(|&x| tcx.has_infer(self.infer.resolve(x)));
                    if rigid && (!tcx.has_infer(p) || own_only) && !tcx.has_error(p) {
                        if !self.infer.unify(p, v)
                            && let Some(at) = origin.or(self.cur_expr)
                        {
                            let rv = self.infer.resolve(v);
                            if !tcx.has_infer(rv) && !tcx.has_error(rv) && !tcx.has_infer(p) && !matches!(tcx.kind(rv), TyKind::Projection(..))
                                && matches!(tcx.kind(self.infer.shallow(args[0])), TyKind::Param(_))
                                && self.trait_of(a).is_some_and(|tr| {
                                    let n = tcx.all_params(tr).len();
                                    let rest: Vec<Ty> = args[1..n.min(args.len())].to_vec();
                                    self.select(args[0], tr, &rest, 1).holds()
                                })
                            {
                                self.err(at, crate::error::ErrorKind::MismatchedTypes);
                            }
                        }
                        self.pending.swap_remove(i);
                    } else {
                        i += 1;
                    }
                }
            }
        }
    }

    /// The type at the top of `t` once known: variables followed, and a
    /// projection worked out (trying pending ones if `t` is a variable).
    pub(super) fn norm(&mut self, t: Ty) -> Ty {
        let mut t = self.infer.shallow(t);
        if self.infer.var_kind(t) == Some(VarKind::General) && !self.pending.is_empty() {
            self.process_pending();
            t = self.infer.shallow(t);
        }
        if let TyKind::Projection(..) = self.tcx.kind(t) {
            let n = self.normalize(t, 0);
            return self.infer.shallow(n);
        }
        t
    }

    // ---- built on the above ----

    /// The lang item `name`.
    pub(super) fn lang(&self, name: &str) -> Option<DefId> {
        self.tcx.lang.get(name).copied()
    }

    /// `*t`, built in or through `Deref`, if `t` can be dereferenced: the
    /// type, and which.
    pub(super) fn deref_once(&mut self, t: Ty) -> Option<(Ty, Adjust)> {
        let tcx = self.tcx;
        let t = self.norm(t);
        match tcx.kind(t) {
            TyKind::Ref(_, x) => return Some((x, Adjust::Deref)),
            TyKind::Adt(d, l) if Some(d) == self.lang("owned_box") => return Some((tcx.tys(l)[0], Adjust::Deref)),
            TyKind::Infer(_) | TyKind::Error => return None,
            _ => {}
        }
        let deref = self.lang("deref")?;
        let target = self.lang("deref_target")?;
        match self.select(t, deref, &[], 0) {
            Select::Yes(_) => Some((self.project_or_var(target, &[t]), Adjust::OverloadedDeref)),
            _ => None,
        }
    }

    /// `t`, `*t`, `**t`, ...: the types autoderef goes through, each with
    /// how it was reached from the one before (none for `t`), then an
    /// array's slice (reached by `Unsize`).
    pub(super) fn autoderef(&mut self, t: Ty) -> Vec<(Ty, Option<Adjust>)> {
        let tcx = self.tcx;
        let mut steps = vec![(self.norm(t), None)];
        // (std calls `&str` methods through twelve references.)
        while steps.len() < 128 {
            let last = steps.last().unwrap().0;
            match self.deref_once(last) {
                Some((n, how)) => {
                    let n = self.norm(n);
                    // (A blanket `Deref` impl that gives no `Target`: a
                    // projection of a projection, without end.)
                    if steps.iter().any(|s| s.0 == n) || (matches!(tcx.kind(n), TyKind::Projection(..)) && matches!(tcx.kind(last), TyKind::Projection(..))) {
                        break;
                    }
                    steps.push((n, Some(how)));
                }
                None => break,
            }
        }
        if let TyKind::Array(e, _) = tcx.kind(steps.last().unwrap().0) {
            steps.push((self.mk(TyKind::Slice(e)), Some(Adjust::Unsize)));
        }
        steps
    }

    /// The adjustments that reach step `k` of `steps`, then `borrow` (an
    /// autoref) if any. Unsizing an array comes after the borrow: it is
    /// the pointer that is unsized.
    pub(super) fn step_adjustments(steps: &[(Ty, Option<Adjust>)], k: usize, borrow: Option<Mutbl>) -> Vec<Adjust> {
        let mut out = Vec::new();
        let mut unsize = false;
        for s in &steps[1..=k] {
            match s.1 {
                Some(Adjust::Unsize) => unsize = true,
                Some(a) => out.push(a),
                None => {}
            }
        }
        if let Some(m) = borrow {
            out.push(Adjust::Borrow(m));
        }
        if unsize {
            out.push(Adjust::Unsize);
        }
        out
    }

    /// Traits with an item named `name`, those the body is more likely to
    /// mean first: bounds, then traits in scope, then the rest.
    pub(super) fn trait_candidates(&mut self, name: &str) -> Vec<(DefId, DefId)> {
        self.trait_candidates_in(name, false)
    }

    /// The traits with an item `name`, and those items: what the body
    /// assumes first, then those in scope, then (unless `scoped`) the
    /// rest.
    fn trait_candidates_in(&mut self, name: &str, scoped: bool) -> Vec<(DefId, DefId)> {
        let Some(c) = self.index.trait_items.get(name) else { return Vec::new() };
        let mut c = c.clone();
        c.retain(|&(tr, _)| self.can_use(tr));
        if c.len() > 1 || scoped {
            let tcx = self.tcx;
            // (A bound on a rigid projection is no inherent candidate: the trait is to be in scope.)
            let bound: Vec<DefId> = self
                .env_preds
                .iter()
                .chain(&self.obligations)
                .filter_map(|p| match p {
                    Pred::Trait(t, tr) if !matches!(tcx.kind(*t), TyKind::Projection(..)) => Some(tr.def),
                    _ => None,
                })
                .collect();
            let rank: Vec<u8> = c
                .iter()
                .map(|&(tr, _)| {
                    if bound.contains(&tr) {
                        0
                    } else if self.in_scope(tr) {
                        1
                    } else {
                        2
                    }
                })
                .collect();
            let mut ranked: Vec<(u8, (DefId, DefId))> = rank.into_iter().zip(c).collect();
            ranked.sort_by_key(|x| x.0);
            c = ranked.into_iter().filter(|x| !scoped || x.0 < 2).map(|x| x.1).collect();
        }
        c
    }

    /// Whether trait `tr` is in scope in the body: by name in its module
    /// (or the blocks and impls around it), or in the prelude.
    pub(super) fn in_scope(&mut self, tr: DefId) -> bool {
        if self.in_scope_by_name(tr) {
            return true;
        }
        // A trait alias in scope brings in the traits it names.
        let aliases: Vec<DefId> = (0..self.r.defs.len() as u32).map(DefId).filter(|d| self.r.defs[d.0 as usize].kind == DefKind::TraitAlias).collect();
        aliases.into_iter().any(|a| self.alias_names(a, tr, 0) && self.in_scope_by_name(a))
    }

    /// Whether trait alias `a` names `tr`, through aliases too.
    fn alias_names(&self, a: DefId, tr: DefId, depth: u32) -> bool {
        let def = &self.r.defs[a.0 as usize];
        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        let Some(bounds) = ast.child(def.node, Kind::Bounds) else { return false };
        depth < 6
            && ast.children(bounds).iter().any(|&b| {
                ast.child(b, Kind::Path).is_some_and(|p| match self.r.res_of(def.krate as usize, def.file as usize, p) {
                    Some(&Res::Def(t)) if t == tr => true,
                    Some(&Res::Def(t)) if self.r.defs[t.0 as usize].kind == DefKind::TraitAlias => self.alias_names(t, tr, depth + 1),
                    _ => false,
                })
            })
    }

    fn in_scope_by_name(&mut self, tr: DefId) -> bool {
        let r = self.r;
        let name = r.defs[tr.0 as usize].name;
        let mut found = false;
        if let Some(&b) = self.scope_cache.get(&tr) {
            found = b;
        }
        if !found && !self.scope_cache.contains_key(&tr) {
        let mut cur = r.defs[self.owner.0 as usize].parent;
        while let Some(m) = cur {
            let module = &r.modules[m.0 as usize];
            // (Inside `impl Trait for T`, or `trait Trait`, it is in scope.)
            if let Some(d) = module.def {
                let own = match r.defs[d.0 as usize].kind {
                    DefKind::Trait => d == tr,
                    DefKind::Impl => self.tcx.impl_index.get(&d).is_some_and(|&i| self.tcx.impls[i].trait_ref.as_ref().is_some_and(|t| t.def == tr)),
                    _ => false,
                };
                if own {
                    found = true;
                    break;
                }
            }
            // (By its name, under another (`use Trait as T`), or as `_`.)
            if r.lookup(m, name, Ns::Type, m) == Some(Res::Def(tr)) || module.anon_traits.contains(&tr) || module.names.values().any(|b| b.res == Res::Def(tr)) || anon_through_globs(r, m, tr, 0) {
                found = true;
                break;
            }
            if module.normal == m {
                break;
            }
            cur = module.parent;
        }
        self.scope_cache.insert(tr, found);
        }
        if found {
            return true;
        }
        // The prelude: unless the module the code is written in (a macro's
        // body is of where the macro is defined) has no implicit prelude.
        let site = self.cur_expr.and_then(|n| self.ast.tokens_of(n).first().and_then(|t| r.def_site_module(t.0)));
        let here = site.or(r.defs[self.owner.0 as usize].parent);
        if let Some(p) = r.preludes[self.k as usize]
            && !here.is_some_and(|m| r.without_prelude(m))
        {
            return r.lookup(p, name, Ns::Type, p) == Some(Res::Def(tr));
        }
        false
    }

    /// Whether a `use` of trait `tr` in a block inside the body's container
    /// (the blocks of any body there: where the body's own is not known).
    pub(super) fn in_some_block(&mut self, tr: DefId) -> bool {
        let r = self.r;
        let Some(top) = r.defs[self.owner.0 as usize].parent else { return false };
        let name = r.defs[tr.0 as usize].name;
        let owner_krate = r.defs[self.owner.0 as usize].krate;
        r.modules.iter().enumerate().any(|(i, m)| {
            if !m.block || m.krate != owner_krate {
                return false;
            }
            let mut cur = m.parent;
            let mut depth = 0;
            let mut inside = false;
            while let Some(p) = cur {
                if p == top || p == r.modules[top.0 as usize].normal {
                    inside = true;
                    break;
                }
                depth += 1;
                if depth > 12 {
                    break;
                }
                cur = r.modules[p.0 as usize].parent;
            }
            // (A glob import, such as `use std::os::unix::prelude::*`, is
            // found by looking the name up.)
            inside && (r.lookup(ModId(i as u32), name, Ns::Type, ModId(i as u32)) == Some(Res::Def(tr)) || m.anon_traits.contains(&tr) || anon_through_globs(r, ModId(i as u32), tr, 0) || m.names.get(&(name, Ns::Type)).is_some_and(|b| b.res == Res::Def(tr)) || m.names.values().any(|b| b.res == Res::Def(tr)))
        })
    }

    /// A trait method `name` whose receiver is `recv`: the method, the
    /// other parameters' types and the result.
    /// With `scoped`, only traits the body assumes or has in scope.
    pub(super) fn trait_method(&mut self, recv: Ty, name: &str, scoped: bool) -> Option<(DefId, Vec<Ty>, Vec<Ty>, Ty)> {
        let tcx = self.tcx;
        for (tr, item) in self.trait_candidates_in(name, scoped) {
            if self.r.defs[item.0 as usize].kind != DefKind::AssocFn || !self.has_self(item) {
                continue;
            }
            let s = self.probe();
            let params = tcx.all_params(item);
            let args = self.infer.instantiate(&params);
            let own = tcx.generics[item.0 as usize].own.len();
            let self_ty = args[0];
            let targs = args[1..params.len() - own].to_vec();
            let skipped = self.skip_during_dispatch(tr, recv);
            if skipped {
                self.rollback(s);
                continue;
            }
            let (inputs, output) = match self.callable_sig(item, tcx.list(args.clone())) {
                Some(x) => x,
                None => {
                    self.rollback(s);
                    continue;
                }
            };
            if inputs.is_empty() || !self.infer.unify(inputs[0], recv) {
                self.rollback(s);
                continue;
            }
            // A trait with `Sized` as a supertrait (`TryInto`, `Into`) is not a
            // method of a slice, `str` or `dyn` (its receiver is then
            // borrowed: `s[..4].try_into()` is `(&s[..4]).try_into()`).
            if let Some(sized) = self.lang("sized")
                && tcx.traits.get(&tr).is_some_and(|td| td.supertraits.iter().any(|s| s.def == sized))
                && matches!(tcx.kind(self.infer.shallow(self_ty)), TyKind::Slice(_) | TyKind::Str | TyKind::Dyn(_))
            {
                self.rollback(s);
                continue;
            }
            // A blanket impl's bounds checked deeper than other places do
            // (`impl<T: ToTokens> Ext for T` on `W<&Vec<u8>>` fails three
            // impls down), as a candidate that cannot apply is not the method.
            let deeper = self.where_depth.max(DEEP_WHERE);
            let saved_depth = std::mem::replace(&mut self.where_depth, deeper);
            let picked = self.select(self_ty, tr, &targs, 0);
                self.where_depth = saved_depth;
            match picked {
                // A closure is `Clone` by a builtin impl whatever it holds: the method is
                // found and the bound on what it captured is what fails.
                Select::No
                    if tcx.lang.get("clone") == Some(&tr)
                        && matches!(tcx.kind(self.infer.shallow(self_ty)), TyKind::Closure(..)) =>
                {
                    self.pending_traits.push((self_ty, tr, tcx.list(targs.clone())));
                }
                Select::No => {
                    self.rollback(s);
                    continue;
                }
                // Its trait's arguments may be settled later.
                Select::Ambiguous if targs.iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) => {
                    self.pending_traits.push((self_ty, tr, tcx.list(targs.clone())));
                }
                _ => {}
            }
            // An impl's parameter is `Sized` unless relaxed: where the receiver names a
            // trait's `Self` (no size known) for such a parameter, in every impl for its
            // type, the impl does not apply and the method is not there.
            if let TyKind::Adt(d, l) = tcx.kind(self.infer.resolve(self_ty))
                && let Some(h) = head(tcx, self.infer.resolve(self_ty))
                && let Some(ti) = self.index.trait_impls.get(&tr)
                && let Some(own) = ti.by_head.get(&h)
                && !own.is_empty()
                && own.iter().all(|&i| {
                    let imp = &tcx.impls[i];
                    let TyKind::Adt(_, il) = tcx.kind(imp.self_ty) else { return false };
                    tcx.tys(il).iter().zip(tcx.tys(l)).any(|(&ip, a)| {
                        matches!(tcx.kind(a), TyKind::Param(sp) if tcx.params[sp.0 as usize].name == "Self") && !super::wf::said_sized(tcx, self.owner, a)
                            && matches!(tcx.kind(ip), TyKind::Param(p) if !super::wf::relaxed(tcx, &self.env, p))
                    })
                })
            {
                let _ = d;
                self.rollback(s);
                continue;
            }
            return Some((item, args, inputs[1..].to_vec(), output));
        }
        None
    }

    /// `IntoIterator` says (`#[rustc_skip_during_method_dispatch(array,
    /// boxed_slice)]`) not to be a method of an array, before edition 2021, or
    /// of a boxed slice, before 2024: `boxed.into_iter()` borrows it.
    fn skip_during_dispatch(&mut self, tr: DefId, recv: Ty) -> bool {
        let tcx = self.tcx;
        // The receiver is a reference to the self type, or the self type.
        let mut t = self.infer.shallow(recv);
        if let TyKind::Ref(_, x) = tcx.kind(t) {
            t = self.infer.shallow(x);
        }
        let which = match tcx.kind(t) {
            TyKind::Array(..) => "array",
            TyKind::Adt(d, l)
                if tcx.lang.get("owned_box") == Some(&d)
                    && tcx.tys(l).first().is_some_and(|&x| matches!(tcx.kind(self.infer.shallow(x)), TyKind::Slice(_))) =>
            {
                "boxed_slice"
            }
            _ => return false,
        };
        let edition = self.env.crates[self.k as usize].edition;
        let old = if which == "array" { edition < crate::lexer::Edition::E2021 } else { edition < crate::lexer::Edition::E2024 };
        if !old {
            return false;
        }
        let def = &self.r.defs[tr.0 as usize];
        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        crate::session::attributes(ast, def.node)
            .filter(|(n, _)| n == "rustc_skip_during_method_dispatch")
            .any(|(_, a)| ast.tokens_of(a).iter().any(|tk| tk.0 == which))
    }

    /// Whether function `item` takes `self`: only those are methods
    /// (`Sum::sum(iter)` is not).
    pub(super) fn has_self(&self, item: DefId) -> bool {
        let def = &self.r.defs[item.0 as usize];
        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        // A `reuse` with a block takes the block's value for the target's first argument: a method of the impl.
        if ast.kind(def.node) == crate::ast::Kind::Delegation {
            return ast.child(def.node, crate::ast::Kind::Block).is_some() && self.tcx.fn_sig[item.0 as usize].is_some_and(|s| !self.tcx.tys(self.tcx.sig_of(s).inputs).is_empty());
        }
        ast.child(def.node, crate::ast::Kind::Params).is_some_and(|p| ast.child(p, crate::ast::Kind::SelfParam).is_some())
    }

    /// `T::name` where `T` implements a trait with an item `name` (a
    /// function or constant): its type.
    pub(super) fn trait_assoc_value(&mut self, n: crate::ast::NodeId, t: Ty, name: &str) -> Option<Ty> {
        let tcx = self.tcx;
        // (Of a type that is no parameter, only the traits in scope are looked in.)
        let by_scope = !matches!(tcx.kind(self.infer.shallow(t)), TyKind::Dyn(_) | TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Projection(..) | TyKind::Infer(_) | TyKind::Error)
            && self.ast.is_original(n);
        let is_param = matches!(tcx.kind(self.infer.shallow(t)), TyKind::Param(_));
        for (tr, item) in self.trait_candidates(name) {
            if by_scope && !self.in_scope(tr) && !self.in_some_block(tr) {
                continue;
            }
            // (Of a parameter: the traits it is bound by, and those in scope.)
            if is_param
                && self.ast.is_original(n)
                && !self.env_preds.iter().any(|p| matches!(p, Pred::Trait(_, r) if r.def == tr))
                && !self.in_scope(tr)
                && !self.in_some_block(tr)
            {
                continue;
            }
            let s = self.probe();
            let params = tcx.all_params(item);
            let mut args = self.infer.instantiate(&params);
            args[0] = t;
            let own = tcx.generics[item.0 as usize].own.len();
            let targs = args[1..params.len() - own].to_vec();
            // (Of two bounds that fit, `From<u8> + From<A>`, neither yet: the
            // argument says which.)
            if !self.select_projecting(t, tr, &targs, 0).holds() {
                self.rollback(s);
                continue;
            }
            match self.r.defs[item.0 as usize].kind {
                DefKind::AssocFn => {
                    self.const_uses.push((n, item, args.clone()));
                    // (`A::from(x)`: `A: From<?T>` is judged once `x` has settled `?T`.)
                    return Some(self.mk(TyKind::FnDef(item, tcx.list(args))));
                }
                DefKind::AssocConst => {
                    if let Some(ct) = tcx.type_of(item) {
                        self.consts.push((n, item, args.clone()));
                        let ct = subst(tcx, ct, &params, &args);
                        return Some(self.normalize(ct, 0));
                    }
                }
                _ => {}
            }
            self.rollback(s);
        }
        None
    }

    /// Whether the impl a selection found has a `where` clause `X: Sized` of
    /// a type that is not (`(dyn Trait): Sized`), so that it is no impl for this.
    pub(super) fn sized_unmet(&self, sel: &Select) -> bool {
        let tcx = self.tcx;
        let Select::Yes(Source::Impl(i, args)) = sel else { return false };
        let Some(&sized) = tcx.lang.get("sized") else { return false };
        let imp = &tcx.impls[*i];
        let params = tcx.all_params(imp.def);
        tcx.predicates[imp.def.0 as usize].iter().any(|p| match p {
            Pred::Trait(t, b) if b.def == sized => {
                let t = self.infer.resolve(subst(tcx, *t, &params, args));
                matches!(tcx.kind(t), TyKind::Dyn(_) | TyKind::Str | TyKind::Slice(_))
            }
            _ => false,
        })
    }

    /// An operator through its trait (lang item `lang`): `Output` of
    /// `a: Trait<b>` (or of `a: Trait` for a unary operator). Records that
    /// `n` calls the trait's method `method`.
    pub(super) fn op_trait(&mut self, n: crate::ast::NodeId, lang: &str, method: &str, a: Ty, b: Option<Ty>) -> Option<Ty> {
        let tr = self.lang(lang)?;
        let targs: Vec<Ty> = b.into_iter().collect();
        let sel = self.select(a, tr, &targs, 0);
        if !sel.holds() || self.sized_unmet(&sel) {
            return None;
        }
        self.record_trait_method(n, tr, method, a, &targs);
        let Some(out) = self.trait_item(tr, "Output", Ns::Type) else { return Some(self.unit()) };
        let mut args = vec![a];
        args.extend(targs);
        Some(self.project_or_var(out, &args))
    }

    /// Records that node `n` calls trait `tr`'s method `method` with
    /// `Self` = `self_ty` and the trait's other arguments `targs`.
    pub(super) fn record_trait_method(&mut self, n: crate::ast::NodeId, tr: DefId, method: &str, self_ty: Ty, targs: &[Ty]) {
        if let Some(m) = self.trait_item(tr, method, Ns::Value) {
            let mut args = vec![self_ty];
            let full = self.full_trait_args(tr, self_ty, targs.to_vec());
            args.extend(full);
            self.methods.push((n, m, args));
        }
    }

    /// Calling a value of type `t` through the `Fn` traits with `n`
    /// arguments: the parameter types and result. Records the trait
    /// method the call node `call` calls.
    pub(super) fn call_fn_traits(&mut self, call: crate::ast::NodeId, t: Ty, n: usize) -> Option<(Vec<Ty>, Ty)> {
        let tcx = self.tcx;
        let output = self.lang("fn_once_output")?;
        if let Some(sig) = self.call_fn_traits_sync(call, t, n, output) {
            return Some(sig);
        }
        // What a bound says can be called, with other arguments: the count is what is wrong.
        if matches!(tcx.kind(self.infer.shallow(t)), TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Dyn(_) | TyKind::Adt(..)) {
            for k in (0..6).filter(|&k| k != n) {
                if let Some(sig) = self.call_fn_traits_sync(call, t, k, output) {
                    return Some(sig);
                }
            }
        }
        // `f()` with `f: impl AsyncFnOnce()`: a call gives its future.
        let fut = self.lang("call_once_future")?;
        for (l, method) in
            [("async_fn", "async_call"), ("async_fn_mut", "async_call_mut"), ("async_fn_once", "async_call_once")]
        {
            let Some(tr) = self.lang(l) else { continue };
            let s = self.probe();
            let inputs: Vec<Ty> = (0..n).map(|_| self.infer.fresh()).collect();
            let tuple = self.mk(TyKind::Tuple(tcx.list(inputs.clone())));
            match self.select(t, tr, &[tuple], 0) {
                Select::Yes(Source::Builtin(Some(out))) => {
                    self.record_trait_method(call, tr, method, t, &[tuple]);
                    return Some((inputs, out));
                }
                Select::Yes(_) => {
                    self.record_trait_method(call, tr, method, t, &[tuple]);
                    let out = self.project_or_var(fut, &[t, tuple]);
                    return Some((inputs, out));
                }
                _ => self.rollback(s),
            }
        }
        None
    }

    fn call_fn_traits_sync(
        &mut self,
        call: crate::ast::NodeId,
        t: Ty,
        n: usize,
        output: DefId,
    ) -> Option<(Vec<Ty>, Ty)> {
        let tcx = self.tcx;
        for l in ["fn", "fn_mut", "fn_once"] {
            let Some(tr) = self.lang(l) else { continue };
            let s = self.probe();
            let inputs: Vec<Ty> = (0..n).map(|_| self.infer.fresh()).collect();
            let tuple = self.mk(TyKind::Tuple(tcx.list(inputs.clone())));
            let method = match l {
                "fn" => "call",
                "fn_mut" => "call_mut",
                _ => "call_once",
            };
            match self.select(t, tr, &[tuple], 0) {
                Select::Yes(Source::Builtin(Some(out))) => {
                    self.record_trait_method(call, tr, method, t, &[tuple]);
                    return Some((inputs, out));
                }
                Select::Yes(_) => {
                    self.record_trait_method(call, tr, method, t, &[tuple]);
                    let out = self.project_or_var(output, &[t, tuple]);
                    return Some((inputs, out));
                }
                _ => self.rollback(s),
            }
        }
        None
    }

    /// What iterating over `t` (in a `for`) gives.
    pub(super) fn iterated_item(&mut self, t: Ty) -> Option<Ty> {
        let f = self.lang("into_iter")?;
        let tr = self.trait_of(f)?;
        let item = self.trait_item(tr, "Item", Ns::Type)?;
        if !self.select(t, tr, &[], 0).holds() {
            return None;
        }
        Some(self.project_or_var(item, &[t]))
    }

    /// Records the calls `for` (node `n`) makes on what it iterates, `t`:
    /// `IntoIterator::into_iter(t)`, then `Iterator::next` on the result.
    pub(super) fn record_for(&mut self, n: crate::ast::NodeId, t: Ty) {
        let t = self.norm(t);
        let (Some(f), Some(it)) = (self.lang("into_iter"), self.lang("iterator")) else { return };
        let Some(tr) = self.trait_of(f) else { return };
        self.implicit_call(n, tr, "into_iter", vec![t]);
        if let Some(a) = self.trait_item(tr, "IntoIter", Ns::Type) {
            let iter = self.project_or_var(a, &[t]);
            self.implicit_call(n, it, "next", vec![iter]);
        }
    }

    /// Records the calls `t?` (node `n`) makes: `Try::branch(t)`, and
    /// `FromResidual::from_residual` of the function's result type.
    pub(super) fn record_try(&mut self, n: crate::ast::NodeId, t: Ty) {
        let tcx = self.tcx;
        let t = self.norm(t);
        let Some(tr) = self.lang("Try") else { return };
        self.implicit_call(n, tr, "branch", vec![t]);
        let Some(res) = self.trait_item(tr, "Residual", Ns::Type) else { return };
        let residual = self.project_or_var(res, &[t]);
        let from = tcx.traits.get(&tr).and_then(|d| d.supertraits.iter().find(|s| self.trait_item(s.def, "from_residual", Ns::Value).is_some()).map(|s| s.def));
        if let Some(fr) = from {
            // In a `try` block, the `?` goes to it, not out of the function.
            let ret = self.try_blocks.last().copied().unwrap_or(self.ret);
            self.implicit_call(n, fr, "from_residual", vec![ret, residual]);
            // `R: FromResidual<Result<Infallible, E>>`, where the one impl
            // that fits settles `E` (`Ok(())?` in a `Result<(), ()>`).
            self.pending_traits.push((ret, fr, tcx.list(vec![residual])));
            // (A closure's result not yet known is not judged: what
            // falls back to it says nothing.)
            if self.infer.var_kind(self.infer.shallow(ret)).is_none() {
                self.require(n, ret, fr, vec![residual]);
            } else if self.try_blocks.is_empty() && self.async_rets.iter().any(|&a| self.infer.shallow(a) == self.infer.shallow(ret)) {
                self.late_try.push((n, ret, fr, residual));
            }
        }
    }

    /// What `t?` gives: `<t as Try>::Output`.
    pub(super) fn try_output_trait(&mut self, t: Ty) -> Option<Ty> {
        let tr = self.lang("Try")?;
        let out = self.trait_item(tr, "Output", Ns::Type)?;
        if !self.select(t, tr, &[], 0).holds() {
            return None;
        }
        Some(self.project_or_var(out, &[t]))
    }

    /// What `t.await` gives: `<t as Future>::Output`.
    pub(super) fn await_output(&mut self, t: Ty) -> Option<Ty> {
        let out = self.lang("future_output")?;
        let tr = self.trait_of(out)?;
        if !self.select(t, tr, &[], 0).holds() {
            return None;
        }
        Some(self.project_or_var(out, &[t]))
    }

    /// What a closure expected as `t` (a variable a generic function's
    /// `F: Fn(A) -> B` bound is on) should take and give.
    pub(super) fn closure_expectation(&mut self, t: Ty) -> Option<(Vec<Ty>, Option<Ty>)> {
        self.closure_expectation_of(t, false)
    }

    /// The same through `AsyncFn` bounds (`asyncness`): what an async
    /// closure takes, and the output of the future it gives.
    pub(super) fn closure_expectation_of(&mut self, t: Ty, asyncness: bool) -> Option<(Vec<Ty>, Option<Ty>)> {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        let (traits, out) = if asyncness {
            (["async_fn", "async_fn_mut", "async_fn_once"], "async_fn_once_output")
        } else {
            (["fn", "fn_mut", "fn_once"], "fn_once_output")
        };
        let fns: Vec<DefId> = traits.iter().filter_map(|l| self.lang(l)).collect();
        let output = self.lang(out);
        let mut inputs = None;
        let mut ret = None;
        let mut bounds = self.type_bounds(t);
        // Bounds of other traits, through their supertraits (`F:
        // Receive<T, E>` where `Receive<T, E>: FnOnce(Result<T, E>)`).
        let others: Vec<TraitRef> = self
            .obligations
            .iter()
            .chain(&self.env_preds)
            .filter_map(|p| match p {
                Pred::Trait(pt, tr) if !fns.contains(&tr.def) && self.infer.shallow(*pt) == t => Some(tr.clone()),
                _ => None,
            })
            .collect();
        for tr in others {
            let mut sup = Vec::new();
            self.elaborate(t, &tr, &mut sup);
            bounds.extend(sup);
        }
        // A trait alias's `where` clauses on its parameters (`T:
        // Confusing<F>` with `trait Confusing<F> = Fn(i32) where F:
        // Fn(u32)`).
        let aliases: Vec<(Ty, TraitRef)> = self
            .obligations
            .iter()
            .chain(&self.env_preds)
            .filter_map(|p| match p {
                Pred::Trait(pt, tr) if self.r.defs[tr.def.0 as usize].kind == DefKind::TraitAlias => {
                    Some((*pt, tr.clone()))
                }
                _ => None,
            })
            .collect();
        for (pt, tr) in aliases {
            let params = tcx.all_params(tr.def);
            let mut args = vec![pt];
            args.extend(tcx.tys(tr.args));
            if args.len() != params.len() {
                continue;
            }
            for q in &tcx.predicates[tr.def.0 as usize] {
                match q {
                    Pred::Trait(x, qtr) if fns.contains(&qtr.def) => {
                        let x = subst(tcx, *x, &params, &args);
                        if self.infer.shallow(x) == t {
                            bounds.push(Pred::Trait(x, subst_trait_ref(tcx, qtr, &params, &args)));
                        }
                    }
                    Pred::Projection(x, a, l, ty) if Some(*a) == output => {
                        let sub = |y: Ty| subst(tcx, y, &params, &args);
                        let l = tcx.list(tcx.tys(*l).into_iter().map(sub).collect());
                        bounds.push(Pred::Projection(sub(*x), *a, l, sub(*ty)));
                    }
                    _ => {}
                }
            }
        }
        // Through an impl: `Wrap<F>: Foo` with `impl<T> Foo for Wrap<T>
        // where T: Fn(i32)`, the one impl that applies.
        let around: Vec<(Ty, TraitRef)> = self
            .obligations
            .iter()
            .filter_map(|p| match p {
                Pred::Trait(pt, tr) if self.infer.shallow(*pt) != t && self.mentions(*pt, t) => Some((*pt, tr.clone())),
                _ => None,
            })
            .collect();
        for (pt, tr) in around {
            let args = tcx.tys(tr.args);
            if let Select::Yes(Source::Impl(i, iargs)) = self.select(pt, tr.def, &args, 0) {
                let params = tcx.all_params(tcx.impls[i].def);
                for p in &tcx.predicates[tcx.impls[i].def.0 as usize] {
                    match p {
                        Pred::Trait(x, ptr) if fns.contains(&ptr.def) => {
                            let x = subst(tcx, *x, &params, &iargs);
                            bounds.push(Pred::Trait(x, subst_trait_ref(tcx, ptr, &params, &iargs)));
                        }
                        Pred::Projection(x, a, l, ty) if Some(*a) == output => {
                            let sub = |y: Ty| subst(tcx, y, &params, &iargs);
                            let l = tcx.list(tcx.tys(*l).into_iter().map(sub).collect());
                            bounds.push(Pred::Projection(sub(*x), *a, l, sub(*ty)));
                        }
                        _ => {}
                    }
                }
            }
        }
        for p in self.obligations.iter().chain(&self.env_preds).chain(&bounds) {
            match p {
                Pred::Trait(pt, tr) if fns.contains(&tr.def) && self.infer.shallow(*pt) == t => {
                    if let Some(&a) = tcx.tys(tr.args).first()
                        && let TyKind::Tuple(l) = tcx.kind(self.infer.shallow(a))
                    {
                        // Not what names the closure's own type (`F:
                        // Fn(<F as Trait>::Assoc)`), which says nothing yet
                        // when another bound (`F: Fn(u32)`) does.
                        // (Or a variable standing for such a projection,
                        // which is what it already is once registered.)
                        let own = tcx.tys(l).iter().any(|&x| {
                            let x = self.infer.shallow(x);
                            self.projects_from(x, t)
                                || self.infer.var_kind(x).is_some()
                                    && self.pending.iter().any(|&(_, pl, v)| {
                                        self.infer.shallow(v) == x && tcx.tys(pl).first().is_some_and(|&s| self.mentions(s, t))
                                    })
                        });
                        if !own || inputs.is_none() {
                            inputs = Some(tcx.tys(l).to_vec());
                        }
                    }
                }
                // Not a projection on the closure's own type (`Fn0: Fn(i32)
                // -> Self::Out`), whose value would need the closure's.
                Pred::Projection(pt, a, _, ty)
                    if Some(*a) == output && self.infer.shallow(*pt) == t && !self.projects_from(*ty, t) =>
                {
                    ret = Some(*ty)
                }
                _ => {}
            }
        }
        inputs.map(|i| (i, ret))
    }

    /// Whether `t` has a projection on `v` in it.
    fn projects_from(&self, t: Ty, v: Ty) -> bool {
        let tcx = self.tcx;
        match tcx.kind(self.infer.shallow(t)) {
            TyKind::Projection(_, l) => tcx.tys(l).first().is_some_and(|&s| self.mentions(s, v)),
            TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| self.projects_from(x, v)),
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.projects_from(x, v),
            _ => false,
        }
    }

    /// Whether type `t` has `v` (a variable) in it.
    fn mentions(&self, t: Ty, v: Ty) -> bool {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        if t == v {
            return true;
        }
        match tcx.kind(t) {
            TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| self.mentions(x, v)),
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.mentions(x, v),
            _ => false,
        }
    }

    /// Whether `t` (a reference's or `Box`'s target) can be coerced to
    /// `want` by unsizing: to a `dyn` it implements, or from an array to a
    /// slice.
    /// Whether pointer type `x` unsizes to `y` (`Box<T>` to `Box<dyn Tr>`,
    /// `&[T; 3]` to `&[T]`): what a `Pin` wraps.
    pub(super) fn pointer_unsizes(&mut self, x: Ty, y: Ty) -> bool {
        let tcx = self.tcx;
        let (x, y) = (self.infer.shallow(x), self.infer.shallow(y));
        match (tcx.kind(x), tcx.kind(y)) {
            (TyKind::Ref(m, a), TyKind::Ref(n, b)) | (TyKind::Ptr(m, a), TyKind::Ptr(n, b)) if m == n || m == crate::ty::Mutbl::Mut => self.unsizes_to(a, b),
            (TyKind::Adt(d, l), TyKind::Adt(e, k)) if d == e && (Some(d) == self.lang("owned_box") || self.coerce_unsized_adt(d)) => {
                let (xs, ys) = (tcx.tys(l), tcx.tys(k));
                xs[1..].iter().zip(&ys[1..]).all(|(&a, &b)| self.infer.unify(a, b))
                    && if self.wraps_pointer(d) { self.pointer_unsizes(xs[0], ys[0]) } else { self.unsizes_to(xs[0], ys[0]) }
            }
            _ => false,
        }
    }

    pub(super) fn unsizes_to(&mut self, t: Ty, want: Ty) -> bool {
        let tcx = self.tcx;
        let (t, w) = (self.infer.shallow(t), self.infer.shallow(want));
        match (tcx.kind(t), tcx.kind(w)) {
            (TyKind::Array(e, _), TyKind::Slice(f)) => self.infer.unify(e, f),
            (TyKind::Dyn(a), TyKind::Dyn(b)) => {
                // Upcasting: the target's trait is the source's or one it has as a
                // supertrait, and it adds no auto trait the source has not (or has
                // from a supertrait).
                let (da, db) = (tcx.dyn_of(a), tcx.dyn_of(b));
                let is_auto = |d: DefId| tcx.traits.get(&d).is_some_and(|x| x.is_auto);
                let mut closure: Vec<DefId> = Vec::new();
                let mut work: Vec<DefId> = da.traits.iter().map(|x| x.def).collect();
                while let Some(d) = work.pop() {
                    if closure.contains(&d) || closure.len() > 64 {
                        continue;
                    }
                    closure.push(d);
                    if let Some(td) = tcx.traits.get(&d) {
                        work.extend(td.supertraits.iter().map(|x| x.def));
                    }
                }
                if !db.traits.iter().all(|x| closure.contains(&x.def)) {
                    return false;
                }
                // The supertrait as the source has it, with its arguments and
                // bindings (`dyn Foo: Bar<i32> + Bar<u32>` is `dyn Bar<i32>`
                // or `dyn Bar<u32>`, not `dyn Bar<usize>`; where the target
                // leaves the argument open and several fit, it is ambiguous).
                let bounds = self.type_bounds(t);
                let has_proj = |cx: &Self, x: Ty| has_projection(cx.tcx, cx.infer.resolve(x));
                for x in db.traits.iter().filter(|x| !is_auto(x.def)) {
                    let xargs = tcx.tys(x.args);
                    if xargs.iter().any(|&a| has_proj(self, a)) {
                        continue;
                    }
                    let mut found: Vec<TraitRef> = Vec::new();
                    for b in &bounds {
                        let Pred::Trait(bt, r) = b else { continue };
                        if *bt != t || r.def != x.def || found.iter().any(|f| f.args == r.args) {
                            continue;
                        }
                        let rargs = tcx.tys(r.args);
                        if rargs.len() != xargs.len() || rargs.iter().any(|&a| has_proj(self, a)) {
                            found.clear();
                            found.push(r.clone());
                            found.push(r.clone());
                            break;
                        }
                        let s = self.probe();
                        let fits = rargs.iter().zip(&xargs).all(|(&a, &b)| self.infer.unify(a, b));
                        self.rollback(s);
                        if fits {
                            found.push(r.clone());
                        }
                    }
                    match found.len() {
                        0 => return false,
                        1 => {
                            let r = &found[0];
                            for (&a, &b) in tcx.tys(r.args).iter().zip(&xargs) {
                                self.infer.unify(a, b);
                            }
                            for &(assoc, want_b) in &x.bindings {
                                for b in &bounds {
                                    if let Pred::Projection(bt, a2, _, got) = b
                                        && *bt == t
                                        && *a2 == assoc
                                        && !has_proj(self, got.clone())
                                        && !has_proj(self, want_b)
                                    {
                                        let s = self.probe();
                                        if !self.infer.unify(*got, want_b) {
                                            self.rollback(s);
                                            return false;
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            // Several fit: ambiguous where the target is not settled.
                            if xargs.iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) && found.len() == 2 && found[0].args != found[1].args {
                                return false;
                            }
                        }
                    }
                }
                true
            }
            // A struct whose last field unsizes: `S<[T; N]>` to `S<[T]>`,
            // the other arguments the same.
            (TyKind::Adt(a, x), TyKind::Adt(b, y)) if a == b && tcx.adts.get(&a).is_some_and(|d| d.kind == crate::ty::AdtKind::Struct) => {
                let (xs, ys) = (tcx.tys(x), tcx.tys(y));
                let mut unsized_at = None;
                for (i, (&p, &q)) in xs.iter().zip(&ys).enumerate() {
                    let s = self.probe();
                    if self.infer.unify(p, q) {
                        continue;
                    }
                    self.rollback(s);
                    if unsized_at.is_some() {
                        return false;
                    }
                    unsized_at = Some(i);
                }
                // (Only the last field may hold what changes: `Foo<T>(Box<T>, T)` does not unsize.)
                if unsized_at.is_some() {
                    let params = tcx.all_params(a);
                    if params.len() == xs.len()
                        && let Some(adt) = tcx.adts.get(&a)
                        && let Some(v) = adt.variants.first()
                        && v.fields.len() >= 2
                        && v.fields[..v.fields.len() - 1].iter().any(|f| {
                            let (a, b) = (subst(tcx, f.ty, &params, &xs), subst(tcx, f.ty, &params, &ys));
                            self.infer.resolve(a) != self.infer.resolve(b)
                        })
                    {
                        return false;
                    }
                }
                match unsized_at {
                    Some(i) => self.unsizes_to(xs[i], ys[i]),
                    None => false,
                }
            }
            (_, TyKind::Dyn(_)) if super::wf::is_unsized(tcx, &self.env, self.owner, t, 0) => false,
            (_, TyKind::Dyn(d)) => {
                let dy = tcx.dyn_of(d);
                if dy.traits.is_empty() {
                    return true;
                }
                // Every trait of the object (`dyn Tr + Send`) must hold of the type.
                for tr in dy.traits.iter() {
                    let args = tcx.tys(tr.args);
                    if tcx.traits.get(&tr.def).is_some_and(|x| x.is_auto) && !tcx.has_infer(self.infer.resolve(t)) {
                        // (`Rc<_>` as `dyn Send`.)
                        if self.auto_fails(t, tr.def, &mut Vec::new()) {
                            return false;
                        }
                        continue;
                    }
                    if !self.select(t, tr.def, &args, 0).holds() {
                        return false;
                    }
                    // Its bindings are the type's (`async { vec![] }` as a
                    // `dyn Future<Output = Vec<u32>>`).
                    for &(assoc, b) in &tr.bindings {
                        let mut pa = vec![t];
                        pa.extend(args.iter().copied());
                        let p = self.project_or_var(assoc, &pa);
                        self.infer.unify(p, b);
                    }
                }
                true
            }
            // `U: Unsize<T>` is given by a bound.
            _ => tcx.lang.get("unsize").copied().is_some_and(|u| !tcx.has_infer(self.infer.resolve(w)) && self.assumed(t, u, &[w])),
        }
    }

    /// Coercing `&x` to `&y` (or `&mut y`, `m`) through `Deref`: `&String`
    /// to `&str`. The adjustments if so: the reference's `*`, the steps to
    /// `y`, and a new borrow.
    pub(super) fn deref_coerces(&mut self, x: Ty, y: Ty, m: Mutbl) -> Option<Vec<Adjust>> {
        let steps = self.autoderef(x);
        for k in 1..steps.len() {
            if steps[k].1 == Some(Adjust::Unsize) {
                break;
            }
            let p = self.probe();
            if self.infer.unify(steps[k].0, y) {
                let mut adj = vec![Adjust::Deref];
                adj.extend(Self::step_adjustments(&steps, k, Some(m)));
                return Some(adj);
            }
            self.rollback(p);
        }
        None
    }

    /// `T::name` for an associated type `name` of a trait `T` implements
    /// (or is bound by): the projection, normalised.
    pub(super) fn assoc_type_of(&mut self, t: Ty, name: &str) -> Option<Ty> {
        let tcx = self.tcx;
        let mut preds = self.env_preds.clone();
        preds.extend(self.type_bounds(t));
        for p in preds {
            let Pred::Trait(pt, tr) = p else { continue };
            if self.infer.shallow(pt) != t {
                continue;
            }
            if let Some(a) = self.trait_item(tr.def, name, Ns::Type) {
                let mut args = vec![t];
                args.extend(tcx.tys(tr.args));
                return Some(self.project_or_var(a, &args));
            }
        }
        // Any trait with such an associated type that `t` implements, in
        // the order they are defined (not the map's, which other crates'
        // traits change).
        let mut traits: Vec<DefId> = tcx
            .traits
            .keys()
            .copied()
            .filter(|&tr| self.can_use(tr) && self.trait_item(tr, name, Ns::Type).is_some())
            .collect();
        traits.sort();
        for tr in traits {
            let n = tcx.generics[tr.0 as usize].own.len().saturating_sub(1);
            let targs: Vec<Ty> = (0..n).map(|_| self.infer.fresh()).collect();
            if let Select::Yes(_) = self.select(t, tr, &targs, 0) {
                let a = self.trait_item(tr, name, Ns::Type)?;
                let mut args = vec![t];
                args.extend(targs);
                return Some(self.project_or_var(a, &args));
            }
        }
        None
    }

    /// Whether the body's crate may use `d`: it is its own, or of a crate
    /// it depends on (`CrateRoot::deps`).
    /// The impls among `v` that the body's crate can see: the tests of one
    /// session share an index, and a test's impls are not another's.
    /// Whether the features impl `i` is bound to (`#[unstable_feature_bound]`) are all enabled by this crate.
    fn impl_feature_on(&self, i: usize) -> bool {
        let fs = super::gates::impl_features(self.env.crates, self.r, self.tcx.impls[i].def, self.k);
        if fs.is_empty() {
            return true;
        }
        let Some(root) = self.env.crates[self.k as usize].files.first() else { return true };
        let a = &root.ast;
        let inner: Vec<String> = a.children(a.root).iter().filter(|&&c| a.kind(c) == Kind::InnerAttribute).map(|&c| a.text(c)).collect();
        fs.iter().all(|f| inner.iter().any(|t| t.contains(f.as_str())))
    }

    pub(super) fn visible_impls(&self, mut v: Vec<usize>) -> Vec<usize> {
        let tcx = self.tcx;
        v.retain(|&i| self.can_use(tcx.impls[i].def));
        v
    }

    pub(super) fn can_use(&self, d: DefId) -> bool {
        let crates = self.env.crates;
        let c = self.r.defs[d.0 as usize].krate;
        // (A library crate that lists no dependencies, as `hashbrown` under `std`, is a dependency of the `std` a test names: its impls apply.)
        c == self.k
            || crates[c as usize].deps.is_none()
            || crates[self.k as usize].deps.as_ref().is_none_or(|deps| deps.contains(&crates[c as usize].name))
    }

    /// A `&` or `&mut` of `t`.
    pub(super) fn mk_ref(&self, m: Mutbl, t: Ty) -> Ty {
        self.mk(TyKind::Ref(m, t))
    }
}

/// `tr` with `params` replaced by `args`.
pub(super) fn subst_trait_ref(tcx: &crate::ty::TyCtxt, tr: &TraitRef, params: &[crate::ty::ParamId], args: &[Ty]) -> TraitRef {
    let a: Vec<Ty> = tcx.tys(tr.args).into_iter().map(|x| subst(tcx, x, params, args)).collect();
    TraitRef {
        def: tr.def,
        args: tcx.list(a),
        bindings: tr.bindings.iter().map(|&(d, t)| (d, subst(tcx, t, params, args))).collect(),
        assoc_bounds: tr.assoc_bounds.iter().map(|(d, b)| (*d, subst_trait_ref(tcx, b, params, args))).collect(),
    }
}

/// Whether a type mentions something a body cannot see through: a
/// parameter, `dyn`, `impl Trait`, or a projection on one of those.
fn mentions_rigid(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Dyn(_) | TyKind::Projection(..) => true,
        TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) => tcx.tys(l).into_iter().any(|x| mentions_rigid(tcx, x)),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) | TyKind::Pat(x, ..) => mentions_rigid(tcx, x),
        _ => false,
    }
}

/// Whether a type has a projection in it.
fn has_projection(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Projection(..) => true,
        TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::Opaque(_, l) | TyKind::FnDef(_, l) => tcx.tys(l).into_iter().any(|x| has_projection(tcx, x)),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => has_projection(tcx, x),
        TyKind::FnPtr(s) => {
            let s = tcx.sig_of(s);
            has_projection(tcx, s.output) || tcx.tys(s.inputs).into_iter().any(|x| has_projection(tcx, x))
        }
        TyKind::Closure(_, s, l) => {
            let s = tcx.sig_of(s);
            has_projection(tcx, s.output)
                || tcx.tys(s.inputs).into_iter().any(|x| has_projection(tcx, x))
                || tcx.tys(l).into_iter().any(|x| has_projection(tcx, x))
        }
        TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().any(|tr| {
            tcx.tys(tr.args).into_iter().any(|x| has_projection(tcx, x))
                || tr.bindings.iter().any(|b| has_projection(tcx, b.1))
        }),
        TyKind::AsyncBlock(_, o, l) | TyKind::Coroutine(_, o, l) | TyKind::GenBlock(_, o, l, _) => {
            has_projection(tcx, o) || tcx.tys(l).into_iter().any(|x| has_projection(tcx, x))
        }
        _ => false,
    }
}

/// `preds` with their associated type bounds spelled out: `I:
/// Iterator<Item: IntoIterator<IntoIter = U>>` also gives `I::Item:
/// IntoIterator` and `<I::Item as IntoIterator>::IntoIter == U`.
fn expand_assoc_bounds(tcx: &crate::ty::TyCtxt, preds: &[Pred]) -> Vec<Pred> {
    let mut out = preds.to_vec();
    let mut i = 0;
    while i < out.len() && out.len() < 64 {
        if let Pred::Trait(t, tr) = out[i].clone() {
            let mut args = vec![t];
            args.extend(tcx.tys(tr.args));
            // A bound's own bindings, for those made here (the written
            // ones are predicates of their own already).
            if i >= preds.len() {
                for &(a, b) in &tr.bindings {
                    out.push(Pred::Projection(t, a, tcx.list(args.clone()), b));
                }
            }
            for (assoc, b) in &tr.assoc_bounds {
                let p = tcx.mk(TyKind::Projection(*assoc, tcx.list(args.clone())));
                out.push(Pred::Trait(p, b.clone()));
            }
        }
        i += 1;
    }
    out
}

fn pargs_list(p: &Pred) -> crate::ty::List {
    match p {
        Pred::Trait(_, r) => r.args,
        _ => unreachable!(),
    }
}

/// The part of `have` at the place where `shape` has opaque type `o`.
fn opaque_counterpart(tcx: &crate::ty::TyCtxt, shape: Ty, have: Ty, o: crate::ty::OpaqueId) -> Option<Ty> {
    match (tcx.kind(shape), tcx.kind(have)) {
        (TyKind::Opaque(p, _), _) if p == o => Some(have),
        (TyKind::Adt(d, x), TyKind::Adt(e, y)) if d == e => tcx.tys(x).into_iter().zip(tcx.tys(y)).find_map(|(a, b)| opaque_counterpart(tcx, a, b, o)),
        (TyKind::Tuple(x), TyKind::Tuple(y)) => tcx.tys(x).into_iter().zip(tcx.tys(y)).find_map(|(a, b)| opaque_counterpart(tcx, a, b, o)),
        (TyKind::Ref(_, a), TyKind::Ref(_, b)) | (TyKind::Ptr(_, a), TyKind::Ptr(_, b)) | (TyKind::Slice(a), TyKind::Slice(b)) | (TyKind::Array(a, _), TyKind::Array(b, _)) => opaque_counterpart(tcx, a, b, o),
        _ => None,
    }
}

/// Whether a glob import of `m` (or of a module that one names) fetches the trait `tr` imported as `_`.
fn anon_through_globs(r: &crate::resolve::Resolver<'_>, m: ModId, tr: DefId, depth: u32) -> bool {
    // (A name a glob brings that another glob's trait of the same name took is not in scope: the first wins.)
    let named = !matches!(r.lookup(m, r.defs[tr.0 as usize].name, Ns::Type, m), Some(Res::Def(d)) if d != tr && r.defs[d.0 as usize].kind == DefKind::Trait);
    depth < 6
        && r.modules[m.0 as usize].globs.iter().any(|&(g, _)| g != m && (r.modules[g.0 as usize].anon_traits.contains(&tr) || named && r.modules[g.0 as usize].names.values().any(|b| b.res == Res::Def(tr)) || anon_through_globs(r, g, tr, depth + 1)))
}
