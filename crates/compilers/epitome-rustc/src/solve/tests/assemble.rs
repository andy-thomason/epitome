//! Tests of candidate assembly over the real tables (`assemble.rs`), the
//! preference rules (`prefer.rs`), the checker's inference delegate and the
//! differential mode's answers.

use super::parse::Toy;
use crate::solve::assemble::{elaborate, env_clauses, full_args, has_param};
use crate::solve::diff::Answer;
use crate::solve::prefer::{Reduced, reduce};
use crate::solve::*;
use crate::ty::{ParamDef, ParamId, Pred, TraitDef, TraitRef, TyCtxt, TyKind};
use crate::typeck::infer::Infer;
use crate::typeck::solver_bridge::{CheckerInfer, answer_of};

fn amb() -> Option<Certainty> {
    Some(Certainty::Maybe(MaybeCause::Ambiguity))
}

fn cand(source: CandidateSource, response: Response) -> Candidate {
    Candidate { source, response }
}

const ENV_N: CandidateSource = CandidateSource::ParamEnv { idx: 0, global: false };
const ENV_G: CandidateSource = CandidateSource::ParamEnv { idx: 0, global: true };

// ---- impls ----

#[test]
fn real_impl_for_a_concrete_type() {
    let mut t = Toy::real("impl Clone for u8");
    assert!(t.eval("u8: Clone").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::Impl(0)));
    assert!(t.eval("u16: Clone").is_no());
    assert!(t.eval("u8: Copy").is_no());
}

#[test]
fn real_impl_where_clauses_are_nested_goals() {
    let mut t = Toy::real("impl<1> Clone for Vec<$0> where $0: Clone\nimpl Clone for u8");
    assert!(t.eval("Vec<Vec<u8>>: Clone").is_yes());
    assert!(t.eval("Vec<u16>: Clone").is_no());
}

#[test]
fn real_impl_parameters_are_fresh_for_every_use() {
    // `$0` of the impl is a new variable each time: `Vec<u8>` then `Vec<u16>` do not clash.
    let mut t = Toy::real("impl<1> Tr for Vec<$0>");
    assert!(t.eval("Vec<u8>: Tr").is_yes());
    assert!(t.eval("Vec<u16>: Tr").is_yes());
    assert!(t.eval("Vec<Vec<bool>>: Tr").is_yes());
}

#[test]
fn a_single_real_impl_fixes_the_variable() {
    let mut t = Toy::real("impl Into<u32> for u8");
    assert!(t.eval("u8: Into<?0>").is_yes());
    assert_eq!(t.show("?0"), "u32");
}

#[test]
fn two_real_impls_that_say_different_things_are_ambiguous_and_change_nothing() {
    let mut t = Toy::real("impl Into<u32> for u8\nimpl Into<u64> for u8");
    assert_eq!(t.eval("u8: Into<?0>").certainty(), amb());
    assert_eq!(t.show("?0"), "?0");
    assert!(t.eval("u8: Into<u64>").is_yes());
    assert!(t.eval("u8: Into<bool>").is_no());
}

#[test]
fn two_impls_that_say_the_same_merge_to_yes() {
    // (`impl<T> Tr for T` and `impl Tr for u8`: with no specialization this is overlap, but the answers agree.)
    let mut t = Toy::real("impl<1> Tr for $0\nimpl Tr for u8");
    assert_eq!(t.candidates("u8: Tr").len(), 2);
    assert!(t.eval("u8: Tr").is_yes());
}

#[test]
fn impls_that_fail_are_no_candidates_and_the_goal_is_no() {
    let mut t = Toy::real("impl<1> Tr for $0 where $0: Bar\nimpl Tr for u8");
    let c = t.candidates("u16: Tr");
    // (Both are tried: the blanket impl's `where` clause fails, the other's header does not fit.)
    assert_eq!(c.len(), 2);
    assert!(c.iter().all(|c| c.response.is_no()));
    assert!(t.eval("u16: Tr").is_no());
    assert!(t.eval("u8: Tr").is_yes());
}

#[test]
fn a_header_that_fails_halfway_leaves_no_bindings() {
    // `P<?0, u8>` against `P<u8, u16>`: `?0 = u8` is made, then the second argument fails.
    let mut t = Toy::real("impl Tr for P<u8, u16>");
    assert!(t.eval("P<?0, u8>: Tr").is_no());
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn wrong_number_of_trait_arguments_is_no() {
    let mut t = Toy::real("impl Into<u32> for u8");
    assert!(t.eval("u8: Into").is_no());
    assert!(t.eval("u8: Into<u32, u32>").is_no());
}

#[test]
fn a_chain_of_impls_is_followed() {
    let mut t = Toy::real("impl<1> Tr for W<$0> where $0: Tr\nimpl Tr for u8");
    assert!(t.eval("W<W<W<W<W<W<W<W<u8>>>>>>>>: Tr").is_yes());
}

#[test]
fn a_cyclic_real_impl_overflows() {
    let mut t = Toy::real("impl<1> Tr for $0 where Wrap<$0>: Tr");
    assert_eq!(t.eval("u8: Tr").certainty(), Some(Certainty::Maybe(MaybeCause::Overflow)));
}

#[test]
fn running_out_of_fuel_overflows() {
    let mut t = Toy::real("impl<1> Tr for W<$0> where $0: Tr\nimpl Tr for u8");
    t.fuel = Some(3);
    assert_eq!(t.eval("W<W<W<W<W<u8>>>>>: Tr").certainty(), Some(Certainty::Maybe(MaybeCause::Overflow)));
}

#[test]
fn nested_goals_are_tried_again_once_another_has_made_progress() {
    // `?0: Fix` flounders until `u8: Single<?0>` has said `?0 = u32`.
    let mut t = Toy::real("impl<2> Tr for W<$0, $1> where $1: Fix, $0: Single<$1>\nimpl Single<u32> for u8\nimpl Fix for u32");
    assert!(t.eval("W<u8, ?0>: Tr").is_yes());
    assert_eq!(t.show("?0"), "u32");
}

#[test]
fn nested_goals_that_never_settle_are_ambiguous() {
    let mut t = Toy::real("impl<2> Tr for W<$0, $1> where $1: Fix\nimpl Fix for u32");
    assert_eq!(t.eval("W<u8, ?0>: Tr").certainty(), amb());
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn a_general_variable_as_self_type_flounders() {
    let mut t = Toy::real("impl Tr for u8");
    assert_eq!(t.eval("?0: Tr").certainty(), amb());
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn an_integer_variable_is_not_a_flounder() {
    // Only `u8` of the two impls can be an integer: the variable becomes it.
    let mut t = Toy::real("impl Tr for u8\nimpl Tr for bool");
    assert!(t.eval("?i0: Tr").is_yes());
    assert_eq!(t.show("?i0"), "u8");
}

#[test]
fn an_integer_variable_with_two_integer_impls_is_ambiguous() {
    let mut t = Toy::real("impl Tr for u8\nimpl Tr for u16");
    assert_eq!(t.eval("?i0: Tr").certainty(), amb());
    assert_eq!(t.show("?i0"), "?0");
}

#[test]
fn a_float_variable_does_not_match_integer_impls() {
    let mut t = Toy::real("impl Tr for u8\nimpl Tr for i32");
    assert!(t.eval("?f0: Tr").is_no());
    let mut t = Toy::real("impl Tr for u8\nimpl Tr for f64");
    assert!(t.eval("?f0: Tr").is_yes());
    assert_eq!(t.show("?f0"), "Float(F64)");
}

#[test]
fn an_error_self_type_is_ambiguous_not_no() {
    let t = Toy::real("impl Tr for u8");
    let tcx = t.tcx();
    let mut t = t;
    let goal = Goal::trait_goal(t.goal("u8: Tr").env, tcx.error(), t.id("Tr"), tcx.list(vec![]));
    let scan = ScanImpls(tcx);
    let mut inf = FakeInfer::new(tcx);
    let envs = EnvInterner::new();
    let _ = &envs;
    let mut e2 = EnvInterner::new();
    let env = e2.empty();
    let goal = Goal { env, ..goal };
    let mut ev = Evaluator::real(tcx, &mut inf, &e2, &scan);
    assert_eq!(ev.evaluate(goal).certainty(), amb());
}

// ---- the environment ----

#[test]
fn a_param_env_clause_is_a_candidate() {
    let mut t = Toy::real("impl<1> Clone for Vec<$0> where $0: Clone");
    t.env("#0: Clone");
    assert!(t.eval("#0: Clone").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::ParamEnv { idx: 0, global: false }));
    assert!(t.eval("Vec<#0>: Clone").is_yes());
    assert!(t.eval("#0: Copy").is_no());
    assert!(t.eval("#1: Clone").is_no());
}

#[test]
fn a_non_global_clause_beats_an_impl_that_would_fail() {
    let mut t = Toy::real("impl<1> Foo for $0 where $0: Bar");
    t.env("#0: Foo");
    assert_eq!(t.candidates("#0: Foo").len(), 2);
    assert!(t.eval("#0: Foo").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::ParamEnv { idx: 0, global: false }));
}

#[test]
fn a_non_global_clause_settles_variables_over_an_impl() {
    let mut t = Toy::real("impl<1> Into<u64> for $0");
    t.env("#0: Into<u32>");
    assert!(t.eval("#0: Into<?0>").is_yes());
    assert_eq!(t.show("?0"), "u32");
}

#[test]
fn a_global_clause_gets_no_preference() {
    // The same, with a clause naming no parameter: it and the impl disagree, so it is ambiguous.
    let mut t = Toy::real("impl Into<u64> for u8");
    t.env("u8: Into<u32>");
    let c = t.candidates("u8: Into<?0>");
    assert!(matches!(c[0].source, CandidateSource::ParamEnv { global: true, .. }));
    assert_eq!(t.eval("u8: Into<?0>").certainty(), amb());
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn supertraits_of_a_clause_are_clauses() {
    let mut t = Toy::real("trait Sub: Super\ntrait Super: Root\nimpl Tr for u8");
    t.env("#0: Sub");
    assert!(t.eval("#0: Sub").is_yes());
    assert!(t.eval("#0: Super").is_yes());
    assert!(t.eval("#0: Root").is_yes());
    assert!(t.eval("#0: Other").is_no());
}

#[test]
fn elaborate_adds_each_supertrait_once() {
    let mut t = Toy::real("trait A: B + C\ntrait B: C");
    let tcx = t.tcx();
    let (a, b, c) = (t.id("A"), t.id("B"), t.id("C"));
    let x = t.ty_of("#0");
    let mut out = Vec::new();
    elaborate(tcx, x, &TraitRef { def: a, args: tcx.list(vec![]), bindings: vec![], assoc_bounds: vec![] }, &mut out);
    let defs: Vec<_> = out.iter().map(|p| if let Pred::Trait(_, r) = p { r.def } else { panic!() }).collect();
    assert_eq!(defs, vec![a, b, c]);
}

#[test]
fn env_clauses_of_an_item_and_its_parents() {
    // A method of a trait: its own predicates, the trait's, `Self: Trait`, and the supertraits.
    let mut t = Toy::real("trait Tr: Super");
    let tcx = t.tcx();
    let (tr, sup) = (t.id("Tr"), t.id("Super"));
    let (method, other) = (crate::resolve::DefId(3000), t.id("Other"));
    let mut_tcx = t.tcx_mut();
    let self_p = ParamId(mut_tcx.params.len() as u32);
    mut_tcx.params.push(ParamDef { owner: tr, index: 0, name: "Self", is_const: false, at: (0, 0, crate::ast::NodeId(0)) });
    mut_tcx.generics[tr.0 as usize].own = vec![self_p];
    mut_tcx.generics[method.0 as usize].parent = Some(tr);
    let x = tcx.mk(TyKind::Param(self_p));
    mut_tcx.predicates[method.0 as usize].push(Pred::Trait(x, TraitRef { def: other, args: tcx.list(vec![]), bindings: vec![], assoc_bounds: vec![] }));
    let clauses = env_clauses(tcx, method);
    let defs: Vec<_> = clauses.iter().map(|p| if let Pred::Trait(_, r) = p { r.def } else { panic!() }).collect();
    assert_eq!(defs, vec![other, tr, sup]);
}

#[test]
fn a_default_trait_argument_is_filled() {
    // `PartialEq<Rhs = Self>`: `T: PartialEq` is `T: PartialEq<T>`.
    let mut t = Toy::real("impl PartialEq<u8> for u8");
    let tcx = t.tcx();
    let eq = t.id("PartialEq");
    let m = t.tcx_mut();
    let (s, r) = (ParamId(m.params.len() as u32), ParamId(m.params.len() as u32 + 1));
    for _ in 0..2 {
        m.params.push(ParamDef { owner: eq, index: 0, name: "P", is_const: false, at: (0, 0, crate::ast::NodeId(0)) });
    }
    m.generics[eq.0 as usize].own = vec![s, r];
    m.generics[eq.0 as usize].defaults = vec![None, Some(tcx.mk(TyKind::Param(s)))];
    let u8t = t.ty_of("u8");
    let mut inf = FakeInfer::new(tcx);
    assert_eq!(full_args(tcx, &mut inf, eq, u8t, vec![]), vec![u8t]);
    // Written, it stays; with no default it is a new variable.
    let u16t = t.ty_of("u16");
    assert_eq!(full_args(tcx, &mut inf, eq, u8t, vec![u16t]), vec![u16t]);
    assert!(t.eval("u8: PartialEq").is_yes());
    assert!(t.eval("u16: PartialEq").is_no());
}

// ---- aliases, opaque and dyn types ----

#[test]
fn a_rigid_alias_has_its_item_bounds() {
    let mut t = Toy::real("assoc A: Tr\nimpl Other for u8");
    assert!(t.eval("@A<#0>: Tr").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::AliasBound(0)));
}

#[test]
fn an_alias_nothing_is_known_of_is_ambiguous_not_no() {
    // It may still be normalized (stage 3): `No` would be wrong.
    let mut t = Toy::real("assoc A: Tr\nimpl Other for u8");
    assert_eq!(t.eval("@A<#0>: Other").certainty(), amb());
    assert_eq!(t.eval("@A<#0>: Tr").certainty(), Some(Certainty::Yes));
}

#[test]
fn an_alias_bound_beats_an_impl() {
    let mut t = Toy::real("assoc A: Into<u32>\nimpl<1> Into<u64> for $0");
    assert_eq!(t.candidates("@A<#0>: Into<?0>").len(), 2);
    assert!(t.eval("@A<#0>: Into<?0>").is_yes());
    assert_eq!(t.show("?0"), "u32");
}

#[test]
fn an_alias_in_the_environment_is_matched_structurally() {
    let mut t = Toy::real("assoc A: Tr");
    t.env("@A<#0>: Other");
    assert!(t.eval("@A<#0>: Other").is_yes());
    assert_eq!(t.eval("@A<#1>: Other").certainty(), amb());
}

#[test]
fn an_opaque_type_has_its_bounds() {
    let mut t = Toy::real("opaque O: Tr\nimpl Other for u8");
    assert!(t.eval("opaque:O: Tr").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::AliasBound(0)));
    assert!(t.eval("opaque:O: Other").is_no());
}

#[test]
fn a_dyn_type_has_its_traits_and_their_supertraits() {
    let mut t = Toy::real("trait Tr: Super\nimpl Other for u8");
    assert!(t.eval("dyn Tr: Tr").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::Object(0)));
    assert!(t.eval("dyn Tr: Super").is_yes());
    assert!(t.eval("dyn Tr: Other").is_no());
}

#[test]
fn a_dyn_bound_beats_a_blanket_impl() {
    let mut t = Toy::real("impl<1> Into<u64> for $0");
    let _ = &mut t;
    let mut t = Toy::real("trait Tr\nimpl<1> Tr for $0 where $0: Bar");
    assert!(t.eval("dyn Tr: Tr").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::Object(0)));
}

#[test]
fn has_param_sees_parameters_and_dyn() {
    let mut t = Toy::real("impl Tr for u8");
    let tcx = t.tcx();
    for (text, want) in [("u8", false), ("(u8, Vec<u16>)", false), ("(u8, Vec<#0>)", true), ("&[#1]", true), ("dyn Tr", true), ("@A<u8>", false)] {
        let x = t.ty_of(text);
        assert_eq!(has_param(tcx, x), want, "{text}");
    }
}

#[test]
fn an_unnormalized_alias_in_a_trait_argument_is_ambiguous_not_no() {
    // `Filter<I, P>: Iterator` needs `P: FnMut(&I::Item)`: the alias may become what fits.
    let mut t = Toy::real("assoc A: Tr\nimpl Tr2<u8> for u16");
    assert!(t.eval("u16: Tr2<u8>").is_yes());
    let v = t.ty_of("?0");
    assert_eq!(t.eval("u16: Tr2<@A<u32>>").certainty(), amb());
    assert_eq!(t.show("?0"), t.render(v));
}

#[test]
fn an_alias_does_not_hide_a_mismatch_elsewhere() {
    let mut t = Toy::real("assoc A: Tr\nimpl Tr2<u8> for u16");
    assert!(t.eval("u8: Tr2<@A<u32>>").is_no());
    assert!(t.eval("u16: Tr2<bool>").is_no());
}

#[test]
fn an_alias_in_a_where_clause_leaves_the_impl_in_doubt() {
    let mut t = Toy::real("assoc A: Tr\nimpl<1> Tr3 for W<$0> where $0: Tr2<@A<u32>>\nimpl Tr2<u8> for u16");
    assert_eq!(t.eval("W<u16>: Tr3").certainty(), amb());
    assert!(t.eval("W<bool>: Tr3").is_no());
}

#[test]
fn a_reference_impl_checks_what_it_refers_to() {
    // (The old solver takes `&str: Error` in a body, checking `where` clauses shallowly; the new one does not.)
    let mut t = Toy::real("impl<1> Error for &$0 where $0: Error\nimpl Error for u8");
    assert!(t.eval("&u8: Error").is_yes());
    assert!(t.eval("&&u8: Error").is_yes());
    assert!(t.eval("&str: Error").is_no());
    assert!(t.eval("&[u16]: Error").is_no());
}

// ---- builtin stub and where clauses left out ----

#[test]
fn a_builtin_goal_is_ambiguous_for_now() {
    let mut t = Toy::real("lang sized Sized");
    assert_eq!(t.eval("u8: Sized").certainty(), amb());
    assert_eq!(t.picked, Some(CandidateSource::Builtin(BuiltinKind::Sized)));
}

#[test]
fn a_trivial_builtin_is_preferred_before_impls() {
    let mut t = Toy::real("lang sized Sized\nimpl Sized for u8");
    assert_eq!(t.candidates("u8: Sized").len(), 2);
    assert_eq!(t.eval("u8: Sized").certainty(), amb());
    assert_eq!(t.picked, Some(CandidateSource::Builtin(BuiltinKind::Sized)));
}

#[test]
fn an_auto_trait_is_builtin_beside_its_impls() {
    let mut t = Toy::real("auto Send\nimpl Send for u8");
    let c = t.candidates("u8: Send");
    assert_eq!(c.len(), 2);
    // (The impl holds, the builtin stub does not know: they disagree.)
    assert_eq!(t.eval("u8: Send").certainty(), amb());
    assert_eq!(t.picked, None);
}

#[test]
fn sized_where_clauses_of_impls_are_left_out() {
    let mut t = Toy::real("lang sized Sized\nimpl<1> Tr for Vec<$0> where $0: Sized");
    assert!(t.eval("Vec<u8>: Tr").is_yes());
}

#[test]
fn projection_where_clauses_are_assumed_in_classic_mode() {
    // `impl<I> Tr for W<I> where <I as It>::A == u8`: the stage-2 rule (`lazy_aliases` off) assumes it; stage 3 proves it (tests/normalize.rs).
    let mut t = Toy::real("assoc A: Tr\nimpl<1> Tr for W<$0>");
    let tcx = t.tcx();
    let a = t.id("A");
    let alias = tcx.mk(TyKind::Projection(a, tcx.list(vec![t.ty_of("u16")])));
    let u8t = t.ty_of("u8");
    t.add_impl_pred(0, Pred::Projection(alias, a, tcx.list(vec![alias]), u8t));
    assert!(t.eval_classic("W<u16>: Tr").is_yes());
}

// ---- preference ----

#[test]
fn reduce_of_nothing_is_empty() {
    assert_eq!(reduce(&[]), Reduced::Empty);
}

#[test]
fn reduce_takes_a_trivial_builtin_first() {
    let c = [cand(CandidateSource::Impl(0), Response::yes()), cand(CandidateSource::Builtin(BuiltinKind::Sized), Response::maybe(MaybeCause::Ambiguity))];
    assert_eq!(reduce(&c), Reduced::Pick(1));
    // Another builtin is no more than a candidate.
    let c = [cand(CandidateSource::Impl(0), Response::yes()), cand(CandidateSource::Builtin(BuiltinKind::Auto), Response::maybe(MaybeCause::Ambiguity))];
    assert_eq!(reduce(&c), Reduced::Merged(Response::maybe(MaybeCause::Ambiguity)));
}

#[test]
fn reduce_prefers_non_global_clauses_over_everything() {
    let c = [cand(CandidateSource::Impl(0), Response::yes()), cand(CandidateSource::AliasBound(0), Response::yes()), cand(ENV_N, Response::maybe(MaybeCause::Ambiguity))];
    assert_eq!(reduce(&c), Reduced::Pick(2));
    // All the clauses, global ones too, and they merge.
    let c = [cand(ENV_G, Response::yes()), cand(ENV_N, Response::maybe(MaybeCause::Ambiguity)), cand(CandidateSource::Impl(0), Response::yes())];
    assert_eq!(reduce(&c), Reduced::Merged(Response::maybe(MaybeCause::Ambiguity)));
}

#[test]
fn reduce_gives_a_global_clause_no_preference() {
    let c = [cand(ENV_G, Response::yes()), cand(CandidateSource::Impl(0), Response::maybe(MaybeCause::Ambiguity))];
    assert_eq!(reduce(&c), Reduced::Merged(Response::maybe(MaybeCause::Ambiguity)));
}

#[test]
fn reduce_prefers_alias_and_object_bounds_over_impls() {
    let c = [cand(CandidateSource::Impl(0), Response::maybe(MaybeCause::Ambiguity)), cand(CandidateSource::AliasBound(0), Response::yes())];
    assert_eq!(reduce(&c), Reduced::Pick(1));
    let c = [cand(CandidateSource::Impl(0), Response::maybe(MaybeCause::Ambiguity)), cand(CandidateSource::Object(0), Response::yes())];
    assert_eq!(reduce(&c), Reduced::Pick(1));
    // A builtin stays beside them.
    let c = [cand(CandidateSource::Builtin(BuiltinKind::Auto), Response::maybe(MaybeCause::Ambiguity)), cand(CandidateSource::AliasBound(0), Response::yes())];
    assert_eq!(reduce(&c), Reduced::Merged(Response::maybe(MaybeCause::Ambiguity)));
}

#[test]
fn reduce_merges_equal_responses_and_doubts_different_ones() {
    let c = [cand(CandidateSource::Impl(0), Response::yes()), cand(CandidateSource::Impl(1), Response::yes())];
    assert_eq!(reduce(&c), Reduced::Pick(0));
    let c = [cand(CandidateSource::Impl(0), Response::yes()), cand(CandidateSource::Impl(1), Response::maybe(MaybeCause::Ambiguity))];
    assert_eq!(reduce(&c), Reduced::Merged(Response::maybe(MaybeCause::Ambiguity)));
    let c = [cand(CandidateSource::Impl(0), Response::yes()), cand(CandidateSource::Impl(1), Response::maybe(MaybeCause::Overflow))];
    assert_eq!(reduce(&c), Reduced::Merged(Response::maybe(MaybeCause::Overflow)));
}

// ---- the checker's inference delegate ----

#[test]
fn checker_infer_binds_and_resolves() {
    let tcx = TyCtxt::new(0);
    let mut inf = Infer::new(&tcx);
    let mut d = CheckerInfer::new(&mut inf);
    let (x, y) = (d.fresh_ty(Universe(0)), d.fresh_ty(Universe(0)));
    let u8t = tcx.mk(TyKind::Uint(crate::ty::UintTy::U8));
    let pair = tcx.mk(TyKind::Tuple(tcx.list(vec![x, y])));
    let want = tcx.mk(TyKind::Tuple(tcx.list(vec![u8t, u8t])));
    assert_eq!(d.unify(pair, want), Ok(Vec::new()));
    assert_eq!(d.resolve(pair), want);
    assert_eq!(d.var_of(x), None);
    assert_eq!(d.shallow(x), u8t);
}

#[test]
fn a_failed_checker_unify_binds_nothing() {
    // `Infer::unify` alone leaves `?0 = u8` behind; the delegate undoes it.
    let tcx = TyCtxt::new(0);
    let mut inf = Infer::new(&tcx);
    let mut d = CheckerInfer::new(&mut inf);
    let x = d.fresh_ty(Universe(0));
    let (u8t, u16t) = (tcx.mk(TyKind::Uint(crate::ty::UintTy::U8)), tcx.mk(TyKind::Uint(crate::ty::UintTy::U16)));
    let a = tcx.mk(TyKind::Tuple(tcx.list(vec![x, u16t])));
    let b = tcx.mk(TyKind::Tuple(tcx.list(vec![u8t, u8t])));
    assert_eq!(d.unify(a, b), Err(NoSolution));
    assert_eq!(d.var_of(x), Some(0));
}

#[test]
fn checker_infer_snapshots_nest() {
    let tcx = TyCtxt::new(0);
    let mut inf = Infer::new(&tcx);
    let mut d = CheckerInfer::new(&mut inf);
    let (x, y) = (d.fresh_ty(Universe(0)), d.fresh_ty(Universe(0)));
    let (b, c) = (tcx.mk(TyKind::Bool), tcx.mk(TyKind::Char));
    let outer = d.snapshot();
    d.unify(x, b).unwrap();
    let inner = d.snapshot();
    d.unify(y, c).unwrap();
    d.rollback(inner);
    assert_eq!(d.shallow(x), b);
    assert_eq!(d.var_of(y), Some(1));
    let inner = d.snapshot();
    d.unify(y, c).unwrap();
    d.commit(inner);
    assert_eq!(d.shallow(y), c);
    d.rollback(outer);
    assert_eq!(d.var_of(x), Some(0));
    assert_eq!(d.var_of(y), Some(1));
}

#[test]
fn checker_infer_rollback_forgets_new_variables() {
    // (The checker's snapshots drop the variables made since: a probe leaves no variable behind.)
    let tcx = TyCtxt::new(0);
    let mut inf = Infer::new(&tcx);
    let mut d = CheckerInfer::new(&mut inf);
    let s = d.snapshot();
    let v = d.fresh_ty(Universe(0));
    assert_eq!(d.var_of(v), Some(0));
    d.rollback(s);
    let w = d.fresh_ty(Universe(0));
    assert_eq!(d.var_of(w), Some(0));
}

#[test]
fn checker_infer_numeric_variables_and_universes() {
    let tcx = TyCtxt::new(0);
    let mut inf = Infer::new(&tcx);
    let i = inf.var(crate::typeck::infer::VarKind::Int);
    let g = inf.fresh();
    let mut d = CheckerInfer::new(&mut inf);
    assert!(d.numeric_var(i));
    assert!(!d.numeric_var(g));
    assert_eq!(d.var_of(i), Some(0));
    let f = tcx.mk(TyKind::Float(crate::ty::FloatTy::F64));
    assert_eq!(d.unify(i, f), Err(NoSolution));
    assert_eq!(d.enter_universe(), Universe(1));
    assert_eq!(d.enter_universe(), Universe(2));
}

#[test]
fn the_evaluator_runs_over_the_checker_delegate() {
    let mut t = Toy::real("impl Into<u32> for u8\nimpl<1> Tr for Vec<$0> where $0: Into<u32>");
    let tcx = t.tcx();
    let mut inf = Infer::new(tcx);
    let v = inf.fresh();
    let goal = t.goal("u8: Into<?0>");
    // (Toy's `?0` and the checker's first variable are the same type.)
    assert_eq!(v, t.ty_of("?0"));
    let scan = ScanImpls(tcx);
    {
        let mut d = CheckerInfer::new(&mut inf);
        let mut ev = Evaluator::real(tcx, &mut d, t.envs(), &scan);
        assert!(ev.evaluate(goal).is_yes());
    }
    assert_eq!(inf.resolve(v), t.ty_of("u32"));
    let g2 = t.goal("Vec<u8>: Tr");
    let mut d = CheckerInfer::new(&mut inf);
    let mut ev = Evaluator::real(tcx, &mut d, t.envs(), &scan);
    assert!(ev.evaluate(g2).is_yes());
}

// ---- the differential log ----

#[test]
fn answers_of_the_new_solver() {
    assert_eq!(answer_of(&Response::yes()), Answer::Yes);
    assert_eq!(answer_of(&Response::No), Answer::No);
    assert_eq!(answer_of(&Response::maybe(MaybeCause::Ambiguity)), Answer::Maybe("Ambiguity"));
    assert_eq!(answer_of(&Response::maybe(MaybeCause::Overflow)), Answer::Maybe("Overflow"));
}

#[test]
fn any_doubt_agrees_with_any_doubt_only() {
    assert!(Answer::Yes.agrees(Answer::Yes));
    assert!(Answer::Maybe("Ambiguous").agrees(Answer::Maybe("Overflow")));
    assert!(!Answer::Yes.agrees(Answer::Maybe("Ambiguity")));
    assert!(!Answer::No.agrees(Answer::Yes));
    assert!(!Answer::Panic.agrees(Answer::Panic));
    assert_eq!(Answer::Maybe("Ambiguity").to_string(), "Maybe(Ambiguity)");
}

#[test]
fn a_toy_trait_param_is_only_declared_when_used() {
    // (The tables of a new toy are empty: no impls, no traits, no lang items.)
    let t = Toy::real("");
    assert!(t.tcx().impls.is_empty());
    assert!(t.tcx().traits.is_empty());
    let _ = TraitDef::default();
}
