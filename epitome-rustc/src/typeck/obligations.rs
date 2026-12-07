//! Bounds a program must satisfy: `ty: Trait<args>`, because of what is
//! written at a node. A body queues them as it is checked and judges them
//! once its types are known; items are judged with the same rule, `fails`.

use crate::ast::NodeId;
use crate::error::ErrorKind;
use crate::resolve::{DefId, DefKind};
use crate::ty::collect::subst;
use crate::ty::{ParamId, Pred, Ty, TyCtxt, TyKind};
use super::check::FnCtxt;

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

impl FnCtxt<'_, '_> {
    /// Queues `ty: tr<args>`, E0277 at `at` if it does not hold.
    pub(super) fn require(&mut self, at: NodeId, ty: Ty, tr: DefId, args: Vec<Ty>) {
        self.needed.push(Required { at, ty, tr, args, why: ErrorKind::TraitNotImplemented });
    }

    /// Queues the bounds of definition `d` at `args`.
    pub(super) fn require_item(&mut self, at: NodeId, d: DefId, args: &[Ty]) {
        for (ty, tr, args) in bounds_at(self.tcx, d, &self.tcx.all_params(d), args) {
            self.require(at, ty, tr, args);
        }
    }

    /// Reports the queued bounds that do not hold.
    pub(super) fn judge_required(&mut self) {
        for r in std::mem::take(&mut self.needed) {
            if self.fails(r.ty, r.tr, &r.args) {
                self.err(r.at, r.why);
            }
        }
    }

    /// Whether `t: tr<args>` is certainly not so. Only a bound whose types
    /// are all known, and are ones selection can be relied on for, is
    /// judged.
    pub(super) fn fails(&mut self, t: Ty, tr: DefId, args: &[Ty]) -> bool {
        let auto = self.tcx.traits.get(&tr).is_some_and(|x| x.is_auto);
        let settled = |cx: &mut Self, t: Ty| {
            let t = cx.infer.resolve(t);
            let t = cx.normalize(t, 1);
            let t = cx.infer.resolve(t);
            (!cx.tcx.has_infer(t) && !cx.tcx.has_error(t) && (auto || cx.is_judged(t))).then_some(t)
        };
        let Some(t) = settled(self, t) else { return false };
        // `T: PartialEq` is `T: PartialEq<T>`; a trait missing arguments
        // has them filled in here, and is judged only if they are known.
        let args = self.full_trait_args(tr, t, args.to_vec());
        let Some(args) = args.into_iter().map(|a| settled(self, a)).collect::<Option<Vec<Ty>>>() else { return false };
        self.unmet(t, tr, &args)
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
        // (A trait alias is not selected, and traits the compiler
        // implements itself are not judged.)
        if self.r.defs[tr.0 as usize].kind == DefKind::TraitAlias

            || ["sized", "meta_sized", "pointee_sized", "destruct", "freeze", "unsize", "tuple_trait", "discriminant_kind", "pointee_trait", "transmute_trait", "async_fn", "async_fn_mut", "async_fn_once"]
                .iter()
                .any(|l| tcx.lang.get(l) == Some(&tr))
        {
            return false;
        }
        // Of what is callable, only types that could not be are judged.
        if ["fn", "fn_mut", "fn_once"].iter().any(|l| tcx.lang.get(l) == Some(&tr))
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
        let no = matches!(self.select(t, tr, &targs, 0), super::traits::Select::No);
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
            TyKind::Projection(_, l) => tcx.tys(l).into_iter().all(|x| matches!(tcx.kind(x), TyKind::Param(_))),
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
