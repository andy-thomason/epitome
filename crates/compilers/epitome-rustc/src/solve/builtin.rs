//! What the compiler implements itself (`CandidateSource::Builtin`, design
//! 4.3), and the bounds on inference variables.
//!
//! * `Sized` and kin: by the shape of the type (`str`, slices, `dyn`, and a
//!   struct or tuple whose last field is one are not `Sized`).
//! * Auto traits (`Send`, `Sync`, `Unpin`, `Freeze`, ...): structural, through
//!   the parts of the type, a cycle being coinductive (`auto_stack`). An
//!   explicit impl of the trait for the type, positive or negative, says all
//!   there is: the builtin then gives way (answers `No`, so that it cannot make
//!   the impl ambiguous). A `dyn`, a parameter and an alias hold an auto
//!   trait only by a bound (the other candidates), so the builtin says `No`.
//! * `Copy`/`Clone` of tuples, arrays, pattern types, closures (by what they
//!   hold), function items and pointers, and `!`; a fallback as well: an impl
//!   for the type that is not a blanket one wins.
//! * `Fn`, `FnMut`, `FnOnce` (and `AsyncFn*`) of closures, function items
//!   and pointers: the arguments are the inputs as a tuple. The closure's
//!   kind is not looked at (the old solver does not either), and only the
//!   signature's `unsafe`/ABI make a function not callable.
//! * `Tuple`, `FnPtr`, `Destruct` and the other markers, `Unsize`, `Coroutine`,
//!   `Future` of an `async` block, `Iterator` of a `gen` block.
//!
//! The variable case (`var_bound_answer`): a goal whose self type is an
//! unbound variable holds if a bound registered on that variable says so
//! (`InferDelegate::var_bounds`), else it is ambiguous.

use super::assemble::{BuiltinKind, elaborate};
use super::eval::Evaluator;
use super::goal::Goal;
use super::infer_api::{InferDelegate, Universe};
use super::response::{Certainty, MaybeCause, Response};
use crate::resolve::DefId;
use crate::ty::collect::subst;
use crate::ty::{Abi, AdtKind, Pred, Ty, TyCtxt, TyKind};

/// What a type is made of, for a structural trait.
enum Parts {
    /// These types must have the trait.
    Of(Vec<Ty>),
    /// The type cannot have it (by structure).
    No,
    /// Not known yet.
    Unknown,
}

/// The inputs and output of a callable `FnDef`, and whether calling it is not plain safe Rust.
pub fn callable_sig(tcx: &TyCtxt, d: DefId, l: crate::ty::List) -> Option<(Vec<Ty>, Ty, bool)> {
    let params = tcx.all_params(d);
    let args = tcx.tys(l);
    if let Some(Some(s)) = tcx.fn_sig.get(d.0 as usize) {
        let s = tcx.sig_of(*s);
        let inputs = tcx.tys(s.inputs).iter().map(|&x| subst(tcx, x, &params, &args)).collect();
        return Some((inputs, subst(tcx, s.output, &params, &args), s.unsafety || s.abi != Abi::Rust));
    }
    // A tuple struct's or variant's constructor.
    let (adt, variant) = match tcx.adts.get(&d) {
        Some(a) if a.kind == AdtKind::Struct => (d, a.variants.first()?.clone()),
        _ => {
            let e = tcx.generics.get(d.0 as usize)?.parent?;
            let v = tcx.adts.get(&e)?.variants.iter().find(|v| v.def == Some(d))?.clone();
            (e, v)
        }
    };
    let params = tcx.all_params(adt);
    let inputs = variant.fields.iter().map(|f| subst(tcx, f.ty, &params, &args)).collect();
    Some((inputs, tcx.mk(TyKind::Adt(adt, l)), false))
}

impl<'a, 's, D: InferDelegate> Evaluator<'a, 's, D> {
    /// The goal `all[0]: tr<all[1..]>` by the compiler's own rule `b`, or `None` if the type does not fit.
    pub(super) fn run_builtin(&mut self, goal: Goal, all: &[Ty], tr: DefId, b: BuiltinKind, vars: &[u32], depth: u32) -> Option<Response> {
        let t = self.delegate.shallow(all[0]);
        let is = |n: &str| self.tcx.lang.get(n) == Some(&tr);
        let certainty = match b {
            BuiltinKind::Sized => {
                if is("pointee_sized") {
                    Certainty::Yes
                } else {
                    match self.is_sized(t, 0) {
                        Some(true) => Certainty::Yes,
                        Some(false) => return None,
                        None => Certainty::Maybe(MaybeCause::Ambiguity),
                    }
                }
            }
            BuiltinKind::Auto => return self.run_auto(goal, t, tr, vars, depth),
            BuiltinKind::CopyClone => return self.run_copy_clone(goal, t, tr, vars, depth),
            BuiltinKind::Fn | BuiltinKind::AsyncFn => return self.run_fn(goal, all, t, b == BuiltinKind::AsyncFn, vars, depth),
            BuiltinKind::Shape | BuiltinKind::Marker => Certainty::Yes,
            BuiltinKind::Unsize => return self.run_unsize(goal, all, t, vars, depth),
            BuiltinKind::Generated => {
                if let TyKind::Coroutine(_, parts, _) = self.tcx.kind(t) {
                    // `Coroutine<R>` for the resume type `R`.
                    let TyKind::Tuple(l) = self.tcx.kind(parts) else { return None };
                    let resume = *self.tcx.tys(l).first()?;
                    self.unify_part(all[1], resume)?;
                }
                Certainty::Yes
            }
        };
        Some(self.answer(vars, certainty))
    }

    /// Whether `t` is `Sized`: `None` if it depends on a variable.
    fn is_sized(&self, t: Ty, depth: u32) -> Option<bool> {
        let tcx = self.tcx;
        let t = self.delegate.shallow(t);
        if depth > 16 {
            return Some(true);
        }
        match tcx.kind(t) {
            TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_) | TyKind::Foreign(_) => Some(false),
            TyKind::Tuple(l) => match tcx.tys(l).last() {
                Some(&x) => self.is_sized(x, depth + 1),
                None => Some(true),
            },
            TyKind::Adt(d, l) => {
                let Some(adt) = tcx.adts.get(&d) else { return Some(true) };
                if adt.kind != AdtKind::Struct {
                    return Some(true);
                }
                let params = tcx.all_params(d);
                let args = tcx.tys(l);
                match adt.variants.first().and_then(|v| v.fields.last()) {
                    Some(f) if params.len() == args.len() => self.is_sized(subst(tcx, f.ty, &params, &args), depth + 1),
                    _ => Some(true),
                }
            }
            TyKind::Opaque(o, _) => Some(!tcx.opaque(o).maybe_sized),
            TyKind::Infer(_) if self.delegate.var_of(t).is_some() && !self.delegate.numeric_var(t) => None,
            _ => Some(true),
        }
    }

    /// Whether an impl of the trait (a negative one if `negative`) has a self type that unifies with `t`
    /// (a blanket one, its self type a parameter, only if `blanket`).
    fn impl_fits(&mut self, i: usize, t: Ty, blanket: bool) -> bool {
        let tcx = self.tcx;
        let imp = &tcx.impls[i];
        if !blanket && matches!(tcx.kind(imp.self_ty), TyKind::Param(_)) {
            return false;
        }
        let params = tcx.all_params(imp.def);
        let s = self.delegate.snapshot();
        let fresh: Vec<Ty> = params.iter().map(|_| self.delegate.fresh_ty(Universe(0))).collect();
        let st = subst(tcx, imp.self_ty, &params, &fresh);
        let ok = self.delegate.unify(st, t).is_ok();
        self.delegate.rollback(s);
        ok
    }

    /// An impl of `tr` for `t` (negative ones too, if `negative`).
    fn explicit_impl(&mut self, t: Ty, tr: DefId, negative: bool, blanket: bool) -> bool {
        let Some(l) = self.lookup else { return false };
        let mut ids = l.impls_of(tr, t);
        if negative {
            ids.extend(l.negative_impls_of(tr, t));
        }
        ids.into_iter().any(|i| self.impl_fits(i, t, blanket))
    }

    /// The parts of `t` a structural trait `tr` looks at.
    fn parts_of(&mut self, t: Ty, tr: DefId) -> Parts {
        let tcx = self.tcx;
        let t = self.delegate.shallow(t);
        match tcx.kind(t) {
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Str | TyKind::Never | TyKind::FnDef(..) | TyKind::FnPtr(_) | TyKind::Coroutine(..) | TyKind::GenBlock(..) => Parts::Of(Vec::new()),
            TyKind::Infer(_) if self.delegate.numeric_var(t) => Parts::Of(Vec::new()),
            TyKind::Foreign(_) => {
                if ["send", "sync"].iter().any(|n| tcx.lang.get(n) == Some(&tr)) {
                    Parts::No
                } else {
                    Parts::Of(Vec::new())
                }
            }
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) | TyKind::Pat(x, ..) => Parts::Of(vec![x]),
            TyKind::Tuple(l) => Parts::Of(tcx.tys(l).to_vec()),
            TyKind::Adt(d, l) => {
                let args = tcx.tys(l);
                // `PhantomData<T>` holds a `T`, for what these traits say.
                if tcx.lang.get("phantom_data") == Some(&d) {
                    return Parts::Of(args.first().copied().into_iter().collect());
                }
                // A `UnsafeCell` is not `Freeze`, whatever it holds.
                if tcx.lang.get("freeze") == Some(&tr) && tcx.lang.get("unsafe_cell") == Some(&d) {
                    return Parts::No;
                }
                let Some(adt) = tcx.adts.get(&d) else { return Parts::Of(Vec::new()) };
                let params = tcx.all_params(d);
                if params.len() != args.len() {
                    return Parts::Of(Vec::new());
                }
                Parts::Of(adt.variants.iter().flat_map(|v| &v.fields).map(|f| subst(tcx, f.ty, &params, &args)).collect())
            }
            TyKind::Closure(c, ..) | TyKind::AsyncBlock(c, ..) => match self.delegate.closure_upvars(c) {
                Some(v) => Parts::Of(v),
                None => Parts::Unknown,
            },
            // Only a bound says so (the other candidates).
            TyKind::Dyn(_) | TyKind::Param(_) => Parts::No,
            // The hidden type is not looked at: it is taken to have the trait.
            TyKind::Opaque(..) => Parts::Of(Vec::new()),
            TyKind::Projection(..) | TyKind::Infer(_) | TyKind::ConstArg(_) | TyKind::Error => Parts::Unknown,
        }
    }

    /// An auto trait: structural, coinductive, and overridden by an explicit impl.
    fn run_auto(&mut self, goal: Goal, t: Ty, tr: DefId, vars: &[u32], depth: u32) -> Option<Response> {
        let t = self.delegate.resolve(t);
        if self.auto_stack.contains(&(t, tr)) {
            self.auto_hits += 1;
            return Some(self.answer(vars, Certainty::Yes));
        }
        let key = (goal.env, t, tr);
        if self.auto_done.contains(&key) {
            return Some(self.answer(vars, Certainty::Yes));
        }
        // An impl for this type, for or against, says all there is.
        if self.explicit_impl(t, tr, true, true) {
            return None;
        }
        let nested: Vec<Goal> = match self.parts_of(t, tr) {
            Parts::No => return None,
            Parts::Unknown => return Some(self.answer(vars, Certainty::Maybe(MaybeCause::Ambiguity))),
            Parts::Of(v) => v.into_iter().map(|x| Goal::trait_goal(goal.env, x, tr, self.tcx.list(Vec::new()))).collect(),
        };
        // (The parts of a type go deeper than the nesting of impls: the cycle check and the fuel bound it.)
        if self.auto_stack.len() >= 256 {
            return Some(self.answer(vars, Certainty::Maybe(MaybeCause::Overflow)));
        }
        self.auto_stack.push((t, tr));
        let hits = self.auto_hits;
        let c = self.prove_all(nested, depth);
        self.auto_stack.pop();
        let c = c?;
        // (A proof that leaned on a cycle may be undone by what is proven after it: not kept.)
        if c == Certainty::Yes && hits == self.auto_hits && !self.tcx.has_infer(t) {
            self.auto_done.insert(key);
        }
        Some(self.answer(vars, c))
    }

    /// `Copy` and `Clone` of the types the compiler gives them to.
    fn run_copy_clone(&mut self, goal: Goal, t: Ty, tr: DefId, vars: &[u32], depth: u32) -> Option<Response> {
        let t = self.delegate.resolve(t);
        // An impl for the type (not a blanket one) is the answer: the array's `Clone`.
        if self.explicit_impl(t, tr, false, false) {
            return None;
        }
        let parts = match self.tcx.kind(t) {
            TyKind::FnDef(..) | TyKind::FnPtr(_) | TyKind::Never => Vec::new(),
            TyKind::Tuple(l) => self.tcx.tys(l).to_vec(),
            TyKind::Array(x, _) | TyKind::Pat(x, ..) => vec![x],
            TyKind::Closure(c, ..) => match self.delegate.closure_upvars(c) {
                Some(v) => v,
                None => return Some(self.answer(vars, Certainty::Maybe(MaybeCause::Ambiguity))),
            },
            _ => return None,
        };
        let nested = parts.into_iter().map(|x| Goal::trait_goal(goal.env, x, tr, self.tcx.list(Vec::new()))).collect();
        let c = self.prove_all(nested, depth + 1)?;
        Some(self.answer(vars, c))
    }

    /// The inputs, output and whether it is not plain safe Rust to call, of a closure, function item or pointer.
    fn callable(&self, t: Ty) -> Option<(Vec<Ty>, Ty, bool)> {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::FnDef(d, l) => callable_sig(tcx, d, l),
            TyKind::FnPtr(s) | TyKind::Closure(_, s, _) => {
                let s = tcx.sig_of(s);
                Some((tcx.tys(s.inputs).to_vec(), s.output, s.unsafety || s.abi != Abi::Rust))
            }
            _ => None,
        }
    }

    /// `<F as FnOnce<Args>>::Output == term` for a closure, function item or pointer: the signature's output.
    pub(super) fn norm_fn_output(&mut self, all: &[Ty], own: &[Ty], term: Ty, vars: &[u32], depth: u32) -> Option<Response> {
        let t = self.delegate.shallow(all[0]);
        let (inputs, output, odd) = self.callable(t)?;
        if odd {
            return None;
        }
        let tuple = self.tcx.mk(TyKind::Tuple(self.tcx.list(inputs)));
        // (A toy trait may declare no parameters: the arguments are then the alias's own.)
        let args = all.get(1).or(own.first()).copied()?;
        self.unify_part(args, tuple)?;
        self.unify_part(term, output)?;
        let pending = std::mem::take(&mut self.pending);
        let c = self.prove_all(pending, depth + 1)?;
        Some(self.answer(vars, c))
    }

    /// `Fn*` (or `AsyncFn*`) of a closure, function item or pointer: its inputs are the arguments.
    fn run_fn(&mut self, goal: Goal, all: &[Ty], t: Ty, asynchronous: bool, vars: &[u32], depth: u32) -> Option<Response> {
        let tcx = self.tcx;
        let (inputs, output, odd) = match tcx.kind(t) {
            TyKind::FnDef(d, l) => callable_sig(tcx, d, l)?,
            TyKind::FnPtr(s) | TyKind::Closure(_, s, _) => {
                let s = tcx.sig_of(s);
                (tcx.tys(s.inputs).to_vec(), s.output, s.unsafety || s.abi != Abi::Rust)
            }
            _ => return None,
        };
        if odd {
            return None;
        }
        let tuple = tcx.mk(TyKind::Tuple(tcx.list(inputs)));
        self.unify_part(*all.get(1)?, tuple)?;
        let mut nested = std::mem::take(&mut self.pending);
        if asynchronous {
            let fut = *tcx.lang.get("future_trait")?;
            nested.push(Goal::trait_goal(goal.env, output, fut, tcx.list(Vec::new())));
        }
        let c = self.prove_all(nested, depth + 1)?;
        Some(self.answer(vars, c))
    }

    /// `T: Unsize<U>`: an array to a slice, a sized type to a `dyn` it implements, a `dyn` to a `dyn`.
    fn run_unsize(&mut self, goal: Goal, all: &[Ty], t: Ty, vars: &[u32], depth: u32) -> Option<Response> {
        let tcx = self.tcx;
        let u = self.delegate.shallow(*all.get(1)?);
        if self.delegate.var_of(u).is_some() {
            return Some(self.answer(vars, Certainty::Maybe(MaybeCause::Ambiguity)));
        }
        match (tcx.kind(t), tcx.kind(u)) {
            (TyKind::Array(x, _), TyKind::Slice(y)) => {
                self.unify_part(x, y)?;
                Some(self.answer(vars, Certainty::Yes))
            }
            (TyKind::Dyn(_), TyKind::Dyn(_)) => Some(self.answer(vars, Certainty::Yes)),
            (TyKind::Slice(_) | TyKind::Str, TyKind::Dyn(_)) => None,
            (_, TyKind::Dyn(d)) => {
                if self.is_sized(t, 0) == Some(false) {
                    return None;
                }
                let nested: Vec<Goal> = tcx.dyn_of(d).traits.iter().map(|r| Goal::trait_goal(goal.env, t, r.def, r.args)).collect();
                let c = self.prove_all(nested, depth + 1)?;
                Some(self.answer(vars, c))
            }
            _ => Some(self.answer(vars, Certainty::Maybe(MaybeCause::Ambiguity))),
        }
    }

    /// A goal whose self type is an unbound variable: it holds if a bound on that variable says so.
    pub(super) fn var_bound_answer(&mut self, all: &[Ty], tr: DefId) -> Response {
        let self_ty = self.delegate.shallow(all[0]);
        let mut clauses = Vec::new();
        for p in self.delegate.var_bounds(self_ty) {
            if let Pred::Trait(t, r) = &p {
                elaborate(self.tcx, *t, r, &mut clauses);
            }
        }
        let vars = self.goal_vars(all);
        for c in clauses {
            let Pred::Trait(_, r) = &c else { continue };
            if r.def != tr {
                continue;
            }
            let s = self.delegate.snapshot();
            if let Some(resp) = self.run_clause(all, tr, &c, &vars, 0) {
                self.delegate.commit(s);
                return resp;
            }
            self.delegate.rollback(s);
        }
        Response::maybe(MaybeCause::Ambiguity)
    }
}

