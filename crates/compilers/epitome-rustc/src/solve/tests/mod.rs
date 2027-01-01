//! Unit tests of the solver skeleton, on a toy environment.
//! Goals and impls are written as text (`parse.rs`), or built with constructors.

mod builtin;
mod canon;
mod eval_canon;
mod graph;
mod parse;

use super::*;
use crate::ty::{Mutbl, TyCtxt, TyKind};
use parse::Toy;

#[test]
fn constructors_and_env_interning() {
    let tcx = TyCtxt::new(0);
    let u8t = tcx.mk(TyKind::Uint(crate::ty::UintTy::U8));
    let mut envs = EnvInterner::new();
    let (a, b) = (envs.empty(), envs.empty());
    assert_eq!(a, b);
    let tr = crate::resolve::DefId(1);
    let clause = crate::ty::Pred::Trait(u8t, crate::ty::TraitRef { def: tr, args: tcx.list(vec![]), bindings: vec![], assoc_bounds: vec![] });
    let c = envs.intern(vec![clause.clone(), clause.clone()]);
    assert_ne!(a, c);
    assert_eq!(envs.clauses(c).len(), 1);
    assert_eq!(c, envs.intern(vec![clause]));
    let g = Goal::trait_goal(c, u8t, tr, tcx.list(vec![]));
    assert_eq!(g.env, c);
}

#[test]
fn certainty_combines() {
    use Certainty::*;
    use MaybeCause::*;
    assert_eq!(Yes.and(Yes), Yes);
    assert_eq!(Yes.and(Maybe(Ambiguity)), Maybe(Ambiguity));
    assert_eq!(Maybe(Ambiguity).and(Maybe(Overflow)), Maybe(Overflow));
    assert!(Response::yes().is_yes());
    assert!(Response::No.is_no());
    assert_eq!(Response::No.certainty(), None);
}

#[test]
fn fake_infer_binds_and_resolves() {
    let tcx = TyCtxt::new(0);
    let mut inf = FakeInfer::new(&tcx);
    let (x, y) = (inf.fresh_ty(Universe(0)), inf.fresh_ty(Universe(0)));
    let u8t = tcx.mk(TyKind::Uint(crate::ty::UintTy::U8));
    let pair = tcx.mk(TyKind::Tuple(tcx.list(vec![x, y])));
    let want = tcx.mk(TyKind::Tuple(tcx.list(vec![u8t, u8t])));
    assert!(inf.unify(pair, want).is_ok());
    assert_eq!(inf.resolve(pair), want);
    assert_eq!(inf.resolve(x), u8t);
    let bool_t = tcx.mk(TyKind::Bool);
    assert_eq!(inf.unify(x, bool_t), Err(NoSolution));
}

#[test]
fn fake_infer_snapshots_roll_back() {
    let tcx = TyCtxt::new(0);
    let mut inf = FakeInfer::new(&tcx);
    let x = inf.fresh_ty(Universe(0));
    let b = tcx.mk(TyKind::Bool);
    let s = inf.snapshot();
    inf.unify(x, b).unwrap();
    assert_eq!(inf.shallow(x), b);
    inf.rollback(s);
    assert_eq!(inf.shallow(x), x);
    let s = inf.snapshot();
    inf.unify(x, b).unwrap();
    inf.commit(s);
    assert_eq!(inf.shallow(x), b);
}

#[test]
fn fake_infer_occurs_check_and_heads() {
    let tcx = TyCtxt::new(0);
    let mut inf = FakeInfer::new(&tcx);
    let x = inf.fresh_ty(Universe(0));
    let r = tcx.mk(TyKind::Ref(Mutbl::Not, x));
    assert_eq!(inf.unify(x, r), Err(NoSolution));
    let m = tcx.mk(TyKind::Ref(Mutbl::Mut, x));
    assert_eq!(inf.unify(r, m), Err(NoSolution));
    let s = tcx.mk(TyKind::Slice(x));
    assert!(inf.unify(s, s).is_ok());
    assert_eq!(inf.enter_universe(), Universe(1));
}

#[test]
fn impl_for_a_concrete_type() {
    let mut t = Toy::new("impl Clone for u8");
    assert!(t.eval("u8: Clone").is_yes());
    assert!(t.eval("u16: Clone").is_no());
    assert!(t.eval("u8: Copy").is_no());
}

#[test]
fn impl_with_a_where_clause() {
    let mut t = Toy::new("impl<1> Clone for Vec<$0> where $0: Clone\nimpl Clone for u8");
    assert!(t.eval("Vec<u8>: Clone").is_yes());
    assert!(t.eval("Vec<Vec<u8>>: Clone").is_yes());
    assert!(t.eval("Vec<u16>: Clone").is_no());
}

#[test]
fn param_env_supplies_a_bound() {
    let mut t = Toy::new("impl<1> Clone for Vec<$0> where $0: Clone");
    t.env("P: Clone");
    assert!(t.eval("P: Clone").is_yes());
    assert!(t.eval("Vec<P>: Clone").is_yes());
    assert!(t.eval("P: Copy").is_no());
    assert!(t.eval("Vec<Q>: Clone").is_no());
}

#[test]
fn param_env_beats_a_general_impl() {
    // The blanket impl needs `Bar`, which `P` lacks; the assumption alone makes it hold.
    let mut t = Toy::new("impl<1> Foo for $0 where $0: Bar");
    t.env("P: Foo");
    assert!(t.eval("P: Foo").is_yes());
    assert!(t.eval("Q: Foo").is_no());
}

#[test]
fn unknown_self_type_is_ambiguous() {
    let mut t = Toy::new("impl Clone for u8");
    assert_eq!(t.eval("?0: Clone").certainty(), Some(Certainty::Maybe(MaybeCause::Ambiguity)));
}

#[test]
fn a_single_impl_fixes_the_variable() {
    let mut t = Toy::new("impl Into<u32> for u8");
    assert!(t.eval("u8: Into<?0>").is_yes());
    assert_eq!(t.show("?0"), "u32");
}

#[test]
fn two_impls_are_ambiguous_and_change_nothing() {
    let mut t = Toy::new("impl Into<u32> for u8\nimpl Into<u64> for u8");
    assert_eq!(t.eval("u8: Into<?0>").certainty(), Some(Certainty::Maybe(MaybeCause::Ambiguity)));
    assert_eq!(t.show("?0"), "?0");
    assert!(t.eval("u8: Into<u64>").is_yes());
    assert!(t.eval("u8: Into<bool>").is_no());
}

#[test]
fn an_ambiguous_where_clause_is_maybe() {
    let mut t = Toy::new("impl<1> Tr for Wrap<$0> where $0: Tr\nimpl Tr for u8\nimpl Tr for u16");
    let r = t.eval("Wrap<?0>: Tr");
    assert_eq!(r.certainty(), Some(Certainty::Maybe(MaybeCause::Ambiguity)));
    assert!(t.eval("Wrap<u8>: Tr").is_yes());
}

#[test]
fn a_cyclic_impl_overflows() {
    let mut t = Toy::new("impl<1> Tr for $0 where Wrap<$0>: Tr");
    assert_eq!(t.eval("u8: Tr").certainty(), Some(Certainty::Maybe(MaybeCause::Overflow)));
}

#[test]
fn tuples_and_references_unify_through_impls() {
    let mut t = Toy::new("impl<2> Tr for (&$0, [$1]) where $0: Tr\nimpl Tr for bool");
    assert!(t.eval("(&bool, [u8]): Tr").is_yes());
    assert!(t.eval("(bool, [u8]): Tr").is_no());
    assert!(t.eval("(&u8, [u8]): Tr").is_no());
}

#[test]
fn other_predicates_are_not_evaluated_yet() {
    let tcx = TyCtxt::new(0);
    let mut inf = FakeInfer::new(&tcx);
    let mut envs = EnvInterner::new();
    let env = envs.empty();
    let mut ev = Evaluator::new(&tcx, &mut inf, &envs, &[]);
    let b = tcx.mk(TyKind::Bool);
    let r = ev.evaluate(Goal::new(env, PredKind::WellFormed(b)));
    assert_eq!(r.certainty(), Some(Certainty::Maybe(MaybeCause::Ambiguity)));
}

mod assemble;
mod normalize;
