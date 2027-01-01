//! Tests of projection goals (`normalize.rs`): `NormalizesTo`, `Projection`,
//! `AliasRelate`, alias-aware unification, and impl `where` clauses that
//! are projections. Text format: see `parse.rs` (`assoc A of Tr`,
//! `implty N A = T`, `deftype A = T`, `@A<T>`, `dyn Tr{A=u8}`, `where @A<$0> == u8`).

use super::parse::Toy;
use crate::solve::*;
use crate::ty::{TyKind, UintTy};

fn amb() -> Option<Certainty> {
    Some(Certainty::Maybe(MaybeCause::Ambiguity))
}

/// Whether `var` resolves to the type `want`.
fn is(t: &mut Toy, var: &str, want: &str) -> bool {
    let v = t.ty_of(var);
    let w = t.ty_of(want);
    t.inf.resolve(v) == t.inf.resolve(w)
}

const TA: &str = "assoc A of Tr\n";

// ---- NormalizesTo: impls ----

#[test]
fn an_impl_gives_the_associated_type() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<u8> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u16"));
}

#[test]
fn no_impl_for_a_concrete_type_is_no() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<bool> => ?0").is_no());
}

#[test]
fn the_impls_parameters_are_instantiated() {
    let mut t = Toy::real(&format!("{TA}impl<1> Tr for Vec<$0>\nimplty 0 A = ($0, $0)"));
    assert!(t.eval_norm("@A<Vec<u8>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "(u8, u8)"));
}

#[test]
fn an_impls_where_clauses_are_nested_goals() {
    let mut t = Toy::real(&format!("{TA}impl<1> Tr for Vec<$0> where $0: Clone\nimpl Clone for u8\nimplty 0 A = $0"));
    assert!(t.eval_norm("@A<Vec<u8>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    // The where clause fails: no impl applies to a type that names no parameter.
    assert!(t.eval_norm("@A<Vec<u16>> => ?1").is_no());
}

#[test]
fn an_impl_that_leaves_it_out_takes_the_traits_default() {
    let mut t = Toy::real(&format!("{TA}deftype A = u32\nimpl Tr for u8"));
    assert!(t.eval_norm("@A<u8> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u32"));
}

#[test]
fn the_default_may_name_self() {
    let mut t = Toy::real(&format!("{TA}deftype A = ($0, u8)\nimpl Tr for bool"));
    assert!(t.eval_norm("@A<bool> => ?0").is_yes());
    assert!(is(&mut t, "?0", "(bool, u8)"));
}

#[test]
fn an_impls_own_type_beats_the_default() {
    let mut t = Toy::real(&format!("{TA}deftype A = u32\nimpl Tr for u8\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<u8> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u16"));
}

#[test]
fn no_value_and_no_default_is_not_an_answer() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8"));
    assert_eq!(t.eval_norm("@A<u8> => ?0").certainty(), amb());
}

#[test]
fn the_term_given_is_checked() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<u8> => u16").is_yes());
    assert!(t.eval_norm("@A<u8> => u32").is_no());
}

#[test]
fn a_known_part_of_the_self_type_is_learnt() {
    let mut t = Toy::real(&format!("{TA}impl Tr for Vec<u8>\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<Vec<?1>> => ?0").is_yes());
    assert!(is(&mut t, "?1", "u8"));
    assert!(is(&mut t, "?0", "u16"));
}

#[test]
fn a_variable_self_type_is_ambiguous() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = u16"));
    assert_eq!(t.eval_norm("@A<?1> => ?0").certainty(), amb());
    assert_eq!(t.eval_norm("@A<?i0> => ?2").certainty(), amb());
    assert!(is(&mut t, "?0", "?0"));
}

#[test]
fn two_impls_that_differ_are_ambiguous_and_change_nothing() {
    let mut t = Toy::real(&format!("{TA}impl Tr for Vec<u8>\nimpl Tr for Vec<u16>\nimplty 0 A = u32\nimplty 1 A = u64"));
    assert_eq!(t.eval_norm("@A<Vec<?1>> => ?0").certainty(), amb());
    assert!(is(&mut t, "?1", "?1"));
    assert!(is(&mut t, "?0", "?0"));
    assert!(t.eval_norm("@A<Vec<u16>> => ?2").is_yes());
    assert!(is(&mut t, "?2", "u64"));
}

#[test]
fn the_value_may_be_an_alias_and_one_step_leaves_it() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimpl Tr for u16\nimplty 0 A = @A<u16>\nimplty 1 A = bool"));
    assert!(t.eval_norm("@A<u8> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@A<u16>"));
    // The relating goal goes on to the end.
    assert!(t.eval_rel("@A<u8> == bool").is_yes());
    assert!(t.eval_rel("@A<u8> == u8").is_no());
}

#[test]
fn an_alias_that_normalizes_to_itself_overflows() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = @A<u8>"));
    assert_eq!(t.eval_rel("@A<u8> == bool").certainty(), Some(Certainty::Maybe(MaybeCause::Overflow)));
}

// ---- NormalizesTo: the environment, rigid aliases ----

#[test]
fn a_rigid_alias_normalizes_to_itself() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = u16"));
    t.env("#0: Tr");
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@A<#0>"));
}

#[test]
fn an_alias_of_a_parameter_with_no_bound_is_rigid_too() {
    let mut t = Toy::real(TA);
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@A<#0>"));
}

#[test]
fn a_rigid_alias_equals_only_itself_or_a_variable() {
    let mut t = Toy::real(TA);
    t.env("#0: Tr");
    assert!(t.eval_rel("@A<#0> == @A<#0>").is_yes());
    assert!(t.eval_rel("@A<#0> == u8").is_no());
    assert!(t.eval_rel("u8 == @A<#0>").is_no());
    assert!(t.eval_rel("@A<#0> == ?0").is_yes());
    assert!(is(&mut t, "?0", "@A<#0>"));
    assert!(t.eval_proj("@A<#0> == u8").is_no());
}

#[test]
fn rigid_aliases_of_different_items_differ() {
    let mut t = Toy::real("assoc A of Tr\nassoc B of Tr");
    t.env("#0: Tr");
    assert!(t.eval_rel("@A<#0> == @B<#0>").is_no());
    assert!(t.eval_rel("@A<#0> == @A<#1>").is_no());
}

#[test]
fn an_environment_projection_gives_the_type() {
    let mut t = Toy::real(TA);
    t.env("#0: Tr");
    t.env_proj("@A<#0> == u8");
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    assert!(t.eval_proj("@A<#0> == u8").is_yes());
    assert!(t.eval_proj("@A<#0> == u16").is_no());
    // Another parameter is not covered.
    assert!(t.eval_norm("@A<#1> => ?1").is_yes());
    assert!(is(&mut t, "?1", "@A<#1>"));
}

#[test]
fn a_where_bound_that_names_the_type_beats_an_impl() {
    let mut t = Toy::real(&format!("{TA}impl<1> Tr for $0\nimplty 0 A = u16"));
    t.env("#0: Tr");
    t.env_proj("@A<#0> == u8");
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    // Without it, the blanket impl applies to a parameter.
    let mut t = Toy::real(&format!("{TA}impl<1> Tr for $0\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u16"));
}

#[test]
fn a_where_bound_without_the_type_shadows_the_impl() {
    // `T: Tr` is assumed and says nothing of `A`: the alias is rigid, not the blanket impl's type.
    let mut t = Toy::real(&format!("{TA}impl<1> Tr for $0\nimplty 0 A = u16"));
    t.env("#0: Tr");
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@A<#0>"));
    // A type the bound does not name still has the impl.
    assert!(t.eval_norm("@A<u8> => ?1").is_yes());
    assert!(is(&mut t, "?1", "u16"));
}

#[test]
fn a_global_environment_clause_gets_no_preference() {
    let mut t = Toy::real(&format!("{TA}impl Tr for u8\nimplty 0 A = u32"));
    t.env_proj("@A<u8> == u16");
    assert_eq!(t.eval_norm("@A<u8> => ?0").certainty(), amb());
    assert!(is(&mut t, "?0", "?0"));
}

#[test]
fn two_environment_clauses_that_differ_are_ambiguous() {
    let mut t = Toy::real(TA);
    t.env("#0: Tr");
    t.env_proj("@A<#0> == u8");
    t.env_proj("@A<#0> == u16");
    assert_eq!(t.eval_norm("@A<#0> => ?0").certainty(), amb());
}

#[test]
fn the_same_clause_twice_is_one() {
    let mut t = Toy::real(TA);
    t.env("#0: Tr");
    t.env_proj("@A<#0> == u8");
    t.env_proj("@A<#0> == u8");
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
}

#[test]
fn an_environment_projection_may_name_another_alias() {
    let mut t = Toy::real("assoc A of Tr\nassoc B of Tr");
    t.env("#0: Tr");
    t.env_proj("@A<#0> == @B<#0>");
    assert!(t.eval_norm("@A<#0> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@B<#0>"));
    assert!(t.eval_rel("@A<#0> == @B<#0>").is_yes());
    assert!(t.eval_rel("@B<#0> == @A<#0>").is_yes());
    assert!(t.eval_rel("@A<#0> == u8").is_no());
}

// ---- nested aliases (the guide's `<<T as A>::B as C>::D`) ----

#[test]
fn a_nested_alias_with_an_environment_clause() {
    let mut t = Toy::real("assoc B of TA\nassoc D of TC");
    t.env("#0: TA");
    t.env("@B<#0>: TC");
    t.env_proj("@D<@B<#0>> == u8");
    assert!(t.eval_norm("@D<@B<#0>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    assert!(t.eval_proj("@D<@B<#0>> == u8").is_yes());
}

#[test]
fn a_nested_alias_is_normalized_inside_out_through_impls() {
    let mut t = Toy::real("assoc B of TA\nassoc D of TC\nimpl TA for u8\nimpl TC for u16\nimplty 0 B = u16\nimplty 1 D = bool");
    assert!(t.eval_norm("@D<@B<u8>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "bool"));
    assert!(t.eval_proj("@D<@B<u8>> == bool").is_yes());
    assert!(t.eval_proj("@D<@B<u8>> == u8").is_no());
}

#[test]
fn a_nested_alias_whose_inside_is_rigid_stays_rigid_outside() {
    let mut t = Toy::real("assoc B of TA\nassoc D of TC");
    t.env("#0: TA");
    t.env("@B<#0>: TC");
    assert!(t.eval_norm("@D<@B<#0>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@D<@B<#0>>"));
}

#[test]
fn a_nested_alias_in_a_trait_argument() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u8\nimplty 0 B = u16\nimpl Tr2<u16> for bool");
    assert!(t.eval("bool: Tr2<@B<u8>>").is_yes());
    assert!(t.eval("bool: Tr2<@B<u16>>").is_no());
}

// ---- dyn, opaque, and alias bounds ----

#[test]
fn a_dyn_types_binding_gives_the_type() {
    let mut t = Toy::real(TA);
    assert!(t.eval_norm("@A<dyn Tr{A = u8}> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
}

#[test]
fn a_dyn_bound_beats_a_blanket_impl() {
    let mut t = Toy::real(&format!("{TA}impl<1> Tr for $0\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<dyn Tr{A = u8}> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
}

#[test]
fn an_opaque_types_bound_gives_the_type() {
    // `impl Tr<A = u8>`: the bound decides, whatever the impl says.
    let mut t = Toy::real(&format!("{TA}opaque O: Tr{{A = u8}}\nimpl<1> Tr for $0\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<opaque:O> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    assert!(t.eval_proj("@A<opaque:O> == u8").is_yes());
    assert!(t.eval_proj("@A<opaque:O> == u16").is_no());
}

#[test]
fn an_opaque_type_without_a_binding_is_rigid() {
    let mut t = Toy::real(&format!("{TA}opaque O: Tr\nimpl<1> Tr for $0\nimplty 0 A = u16"));
    assert!(t.eval_norm("@A<opaque:O> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@A<opaque:O>"));
}

#[test]
fn an_alias_bound_of_a_rigid_alias_gives_the_type() {
    // `type I: It<Item = u8>` of `Tr`.
    let mut t = Toy::real("assoc I of Tr: It{Item = u8}\nassoc Item of It");
    t.env("#0: Tr");
    assert!(t.eval_norm("@Item<@I<#0>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    assert!(t.eval_proj("@Item<@I<#0>> == u8").is_yes());
}

#[test]
fn an_alias_bound_without_the_type_shadows_a_blanket_impl() {
    let mut t = Toy::real("assoc I of Tr: It\nassoc Item of It\nimpl<1> It for $0\nimplty 0 Item = u16");
    t.env("#0: Tr");
    assert!(t.eval_norm("@Item<@I<#0>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@Item<@I<#0>>"));
}

// ---- trait goals whose self type is an alias ----

#[test]
fn a_trait_goal_normalizes_its_self_type_first() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u8\nimpl Clone for u16\nimplty 0 B = u16");
    assert!(t.eval("@B<u8>: Clone").is_yes());
    assert!(t.eval("@B<u8>: Copy").is_no());
}

#[test]
fn a_rigid_alias_with_no_such_bound_fails_the_trait_goal() {
    let mut t = Toy::real("assoc B of TA\nimpl Clone for u8");
    t.env("#0: TA");
    assert!(t.eval("@B<#0>: Clone").is_no());
}

#[test]
fn a_rigid_alias_has_its_declared_bound() {
    let mut t = Toy::real("assoc B of TA: Clone");
    t.env("#0: TA");
    assert!(t.eval("@B<#0>: Clone").is_yes());
    assert_eq!(t.picked, Some(CandidateSource::AliasBound(0)));
}

#[test]
fn an_ambiguous_alias_self_type_is_ambiguous() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u8\nimpl Clone for u16\nimplty 0 B = u16");
    assert_eq!(t.eval("@B<?0>: Clone").certainty(), amb());
}

#[test]
fn an_alias_that_cannot_normalize_fails_the_trait_goal() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u8\nimpl Clone for u16\nimplty 0 B = u16");
    assert!(t.eval("@B<bool>: Clone").is_no());
}

// ---- impl where clauses that are projections ----

#[test]
fn a_projection_where_clause_is_a_goal() {
    let mut t = Toy::real("assoc I of It\nimpl<1> Tr for W<$0> where @I<$0> == u8\nimpl It for u16\nimpl It for bool\nimplty 1 I = u8\nimplty 2 I = u32");
    assert!(t.eval("W<u16>: Tr").is_yes());
    assert!(t.eval("W<bool>: Tr").is_no());
}

#[test]
fn a_projection_where_clause_on_an_unknown_is_ambiguous() {
    let mut t = Toy::real("assoc I of It\nimpl<1> Tr for W<$0> where @I<$0> == u8\nimpl It for u16\nimplty 1 I = u8");
    assert_eq!(t.eval("W<?0>: Tr").certainty(), amb());
    assert!(is(&mut t, "?0", "?0"));
}

#[test]
fn a_projection_where_clause_can_fix_a_variable() {
    // `where I: It<Item = &T>, T: Clone` (`Cloned<I>: Iterator`): `T` is known from the projection.
    let mut t = Toy::real(
        "assoc Item of It\nimpl<2> It for Cloned<$0> where $0: It, @Item<$0> == &$1, $1: Clone\nimpl<1> It for Iter<$0>\nimpl Clone for u32\nimplty 0 Item = $1\nimplty 1 Item = &$0",
    );
    assert!(t.eval("Cloned<Iter<u32>>: It").is_yes());
    assert!(t.eval("Cloned<Iter<u16>>: It").is_no());
    assert!(t.eval_norm("@Item<Cloned<Iter<u32>>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u32"));
}

#[test]
fn a_blanket_impl_with_projection_bounds_is_ambiguous_on_unknowns() {
    // The shape of `Into`/`TryInto`: `impl<T, U> Conv<U> for T where U: TF<T>, <U as TF<T>>::E == bool`.
    let mut t = Toy::real("assoc E of TF<1>\nimpl<2> Conv<$1> for $0 where $1: TF<$0>, @E<$1, $0> == bool\nimpl TF<u8> for u16\nimplty 1 E = bool");
    assert!(t.eval("u8: Conv<u16>").is_yes());
    assert!(t.eval("u8: Conv<u32>").is_no());
    assert_eq!(t.eval("u8: Conv<?0>").certainty(), amb());
    assert!(is(&mut t, "?0", "?0"));
}

#[test]
fn a_blanket_impl_whose_projection_fails_is_no() {
    let mut t = Toy::real("assoc E of TF<1>\nimpl<2> Conv<$1> for $0 where $1: TF<$0>, @E<$1, $0> == bool\nimpl TF<u8> for u16\nimplty 1 E = u32");
    assert!(t.eval("u8: Conv<u16>").is_no());
}

// ---- unification leaves goals (the stage-2 hack, replaced) ----

#[test]
fn an_alias_in_a_trait_argument_is_now_decided() {
    // Stage 2 left these in doubt (ambiguous); the alias is normalized now.
    let mut t = Toy::real("assoc A of TA\nimpl Tr2<u8> for u16\nimpl TA for u32\nimplty 1 A = u8");
    assert!(t.eval("u16: Tr2<@A<u32>>").is_yes());
    let mut t = Toy::real("assoc A of TA\nimpl Tr2<u8> for u16\nimpl TA for u32\nimplty 1 A = u16");
    assert!(t.eval("u16: Tr2<@A<u32>>").is_no());
}

#[test]
fn an_alias_of_a_variable_in_a_trait_argument_stays_ambiguous() {
    let mut t = Toy::real("assoc A of TA\nimpl Tr2<u8> for u16\nimpl TA for u32\nimplty 1 A = u8");
    assert_eq!(t.eval("u16: Tr2<@A<?0>>").certainty(), amb());
    assert!(is(&mut t, "?0", "?0"));
}

#[test]
fn the_classic_rule_is_still_there_behind_the_flag() {
    let mut t = Toy::real("assoc A of TA\nimpl Tr2<u8> for u16\nimpl TA for u32\nimplty 1 A = u16");
    assert_eq!(t.eval_classic("u16: Tr2<@A<u32>>").certainty(), amb());
    assert!(t.eval_classic("u8: Tr2<@A<u32>>").is_no());
}

#[test]
fn an_alias_does_not_hide_a_mismatch_elsewhere() {
    let mut t = Toy::real("assoc A of TA\nimpl Tr2<u8> for u16");
    assert!(t.eval("u8: Tr2<@A<#0>>").is_no());
    assert!(t.eval("u16: Tr2<bool>").is_no());
}

#[test]
fn an_alias_inside_a_structure_is_related_after_the_structure() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u16\nimplty 0 B = bool");
    assert!(t.eval_rel("Vec<@B<u16>> == Vec<bool>").is_yes());
    assert!(t.eval_rel("Vec<@B<u16>> == Vec<u8>").is_no());
    assert!(t.eval_rel("(@B<u16>, u8) == (bool, u16)").is_no());
    assert!(t.eval_rel("(@B<u16>, ?0) == (bool, u16)").is_yes());
    assert!(is(&mut t, "?0", "u16"));
}

#[test]
fn an_alias_against_a_variable_is_normalized_and_the_variable_takes_it() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u16\nimplty 0 B = bool");
    assert!(t.eval_rel("@B<u16> == ?0").is_yes());
    assert!(is(&mut t, "?0", "bool"));
    assert!(t.eval_proj("@B<u16> == ?1").is_yes());
    assert!(is(&mut t, "?1", "bool"));
}

#[test]
fn two_aliases_that_normalize_to_the_same_type_are_equal() {
    let mut t = Toy::real("assoc B of TA\nimpl TA for u16\nimpl TA for u8\nimplty 0 B = bool\nimplty 1 B = bool");
    assert!(t.eval_rel("@B<u16> == @B<u8>").is_yes());
    let mut t = Toy::real("assoc B of TA\nimpl TA for u16\nimpl TA for u8\nimplty 0 B = bool\nimplty 1 B = u32");
    assert!(t.eval_rel("@B<u16> == @B<u8>").is_no());
}

#[test]
fn an_alias_of_a_variable_against_an_alias_is_ambiguous() {
    let mut t = Toy::real(TA);
    t.env("#1: Tr");
    assert_eq!(t.eval_rel("@A<?0> == @A<#1>").certainty(), amb());
}

#[test]
fn an_alias_relate_of_equal_types_holds_at_once() {
    let mut t = Toy::real(TA);
    assert!(t.eval_rel("u8 == u8").is_yes());
    assert!(t.eval_rel("u8 == u16").is_no());
    assert!(t.eval_rel("?0 == u8").is_yes());
    assert!(is(&mut t, "?0", "u8"));
}

// ---- the unifier's own rule ----

#[test]
fn unify_leaves_an_alias_relate_goal() {
    let mut t = Toy::real(TA);
    let (a, b) = (t.ty_of("@A<u8>"), t.ty_of("u16"));
    let g = t.inf.unify(a, b).unwrap();
    assert_eq!(g.len(), 1);
    // The alias is replaced by a variable that took the other type; the goal relates the two.
    let PredKind::AliasRelate { a: alias, b: v, dir: Dir::Equate } = g[0].pred else { panic!("an AliasRelate goal wanted") };
    assert_eq!(alias, a);
    assert_eq!(t.inf.resolve(v), b);
    assert_eq!(g[0].env, crate::solve::normalize::NO_ENV);
}

#[test]
fn unify_of_types_without_aliases_is_as_before() {
    let mut t = Toy::real(TA);
    let (a, b) = (t.ty_of("(u8, ?0)"), t.ty_of("(u8, bool)"));
    assert!(t.inf.unify(a, b).unwrap().is_empty());
    assert!(is(&mut t, "?0", "bool"));
    let (a, b) = (t.ty_of("u8"), t.ty_of("u16"));
    assert_eq!(t.inf.unify(a, b), Err(NoSolution));
}

#[test]
fn unify_sorts_out_the_structure_around_an_alias() {
    let mut t = Toy::real(TA);
    let (a, b) = (t.ty_of("(@A<u8>, ?0)"), t.ty_of("(u16, bool)"));
    let g = t.inf.unify(a, b).unwrap();
    assert_eq!(g.len(), 1);
    assert!(is(&mut t, "?0", "bool"));
    // A mismatch elsewhere fails, and changes nothing.
    let (a, b) = (t.ty_of("(@A<u8>, ?1, u8)"), t.ty_of("(u16, bool, u16)"));
    assert_eq!(t.inf.unify(a, b), Err(NoSolution));
    assert!(is(&mut t, "?1", "?1"));
}

#[test]
fn unify_gives_a_variable_an_alias() {
    let mut t = Toy::real(TA);
    let (a, b) = (t.ty_of("?0"), t.ty_of("@A<u8>"));
    assert!(t.inf.unify(a, b).unwrap().is_empty());
    assert!(is(&mut t, "?0", "@A<u8>"));
}

#[test]
fn unify_gives_a_number_variable_no_alias() {
    let mut t = Toy::real(TA);
    let (a, b) = (t.ty_of("?i0"), t.ty_of("@A<u8>"));
    let g = t.inf.unify(a, b).unwrap();
    assert_eq!(g.len(), 1);
    assert!(is(&mut t, "?i0", "?i0"));
}

#[test]
fn unify_raw_is_structural() {
    let mut t = Toy::real(TA);
    let (a, b) = (t.ty_of("@A<u8>"), t.ty_of("u16"));
    assert_eq!(t.inf.unify_raw(a, b), Err(NoSolution));
    assert!(t.inf.unify_raw(a, a).is_ok());
}

#[test]
fn has_alias_sees_aliases_anywhere() {
    use crate::solve::normalize::has_alias;
    let mut t = Toy::real(TA);
    let tcx = t.tcx();
    for (text, want) in [("u8", false), ("(u8, Vec<@A<u8>>)", true), ("&[@A<#0>]", true), ("dyn Tr", false)] {
        let x = t.ty_of(text);
        assert_eq!(has_alias(tcx, x), want, "{text}");
    }
}

// ---- builtin projections: stubs ----

#[test]
fn pointee_metadata_is_a_stub() {
    // The compiler gives `<T as Pointee>::Metadata`; not done yet: ambiguous, with the builtin candidate picked.
    let mut t = Toy::real("lang metadata_type Metadata\nassoc Metadata of Pointee");
    assert_eq!(t.eval_norm("@Metadata<u8> => ?0").certainty(), amb());
    assert!(is(&mut t, "?0", "?0"));
}

#[test]
fn discriminant_kind_is_a_stub() {
    let mut t = Toy::real("lang discriminant_type Discriminant\nassoc Discriminant of DiscriminantKind");
    assert_eq!(t.eval_norm("@Discriminant<Vec<u8>> => ?0").certainty(), amb());
}

#[test]
fn the_output_of_a_function_item_closure_or_pointer_is_its_signature() {
    // (Was a stub answering `Maybe`; agent C's builtin fills it in: `norm_fn_output`.)
    let mut t = Toy::real("lang fn_once_output Output\nassoc Output of FnOnce<1>\nfn 1(u8) -> bool");
    let tcx = t.tcx();
    let item = t.id("Output");
    let args = t.ty_of("(u8,)");
    let wrong = t.ty_of("(u16,)");
    let f = t.ty_of("fndef1");
    let c = t.ty_of("closure2(u8) -> u16");
    let p = t.ty_of("fnptr(u8) -> u32");
    for (n, (ty, out)) in [(f, "bool"), (c, "u16"), (p, "u32")].into_iter().enumerate() {
        let v = t.var(n);
        let r = t.eval_norm_alias(item, vec![ty, args], v);
        assert!(r.is_yes(), "{r:?}");
        assert_eq!(t.show(&format!("?{n}")), out);
    }
    let v = t.var(5);
    assert!(t.eval_norm_alias(item, vec![f, wrong], v).is_no());
    let _ = tcx;
}

#[test]
fn the_builtin_stub_does_not_apply_to_other_types_or_items() {
    let mut t = Toy::real("lang fn_once_output Output\nassoc Output of FnOnce<1>\nassoc Other of FnOnce<1>");
    let tcx = t.tcx();
    let (out, other) = (t.id("Output"), t.id("Other"));
    let f = tcx.mk(TyKind::FnDef(crate::resolve::DefId(5), tcx.list(vec![])));
    let args = tcx.mk(TyKind::Tuple(tcx.list(vec![])));
    let u8t = tcx.mk(TyKind::Uint(UintTy::U8));
    let v = t.var(0);
    // A closure-less type has no such builtin: nothing applies, and it is no.
    assert!(t.eval_norm_alias(out, vec![u8t, args], v).is_no());
    // Another associated type of a function item: not the builtin's.
    assert!(t.eval_norm_alias(other, vec![f, args], v).is_no());
}

#[test]
fn unify_leaves_what_is_not_a_child_to_the_delegate() {
    // An array's length is no child type: the aliases are replaced by variables and the
    // delegate unifies the rest as it knows how (a zip of the children would drop the length).
    let mut t = Toy::real(TA);
    let tcx = t.tcx();
    let n3 = tcx.konst(crate::ty::Const::Value(3));
    let n4 = tcx.konst(crate::ty::Const::Value(4));
    let (alias, u16t) = (t.ty_of("@A<u8>"), t.ty_of("u16"));
    let (a3, b3, b4) = (tcx.mk(TyKind::Array(alias, n3)), tcx.mk(TyKind::Array(u16t, n3)), tcx.mk(TyKind::Array(u16t, n4)));
    assert_eq!(t.inf.unify(a3, b3).unwrap().len(), 1);
    assert_eq!(t.inf.unify(a3, b4), Err(NoSolution));
}

#[test]
fn unify_of_the_same_alias_leaves_no_goal() {
    let mut t = Toy::real(TA);
    let a = t.ty_of("(@A<#0>, ?0)");
    let b = t.ty_of("(@A<#0>, u8)");
    assert!(t.inf.unify(a, b).unwrap().is_empty());
    assert!(is(&mut t, "?0", "u8"));
}

#[test]
fn a_self_type_that_normalizes_to_another_alias_is_normalized_again() {
    // `<<I as IntoIterator>::IntoIter as Iterator>::Item` is `<I as IntoIterator>::Item`, which the environment gives:
    // the outer alias's self type is an alias for two steps, not one (`GenericShunt<I::IntoIter, R>: Iterator`).
    let mut t = Toy::real("assoc IntoIter of II: It{Item = @IItem<$0>}\nassoc Item of It\nassoc IItem of II\nassoc Res of Try\nimpl Try for Opt<u8>\nimplty 0 Res = bool");
    t.env("#0: II");
    t.env_proj("@IItem<#0> == Opt<u8>");
    assert!(t.eval_norm("@Item<@IntoIter<#0>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "@IItem<#0>"));
    assert!(t.eval_norm("@Res<@Item<@IntoIter<#0>>> => ?1").is_yes());
    assert!(is(&mut t, "?1", "bool"));
    assert!(t.eval("@Item<@IntoIter<#0>>: Try").is_yes());
}

#[test]
fn map_is_an_iterator_through_its_functions_output_bound() {
    // `impl<B, I: Iterator, F: FnMut(I::Item) -> B> Iterator for Map<I, F> { type Item = B; }`, in a body
    // that assumes `F: FnMut(I::Item) -> u8`: the projection clause of the environment gives `B`.
    let mut t = Toy::real(
        "assoc Item of It\nassoc Out of FnO<1>\nimpl<3> It for Map<$0, $1> where $0: It, $1: FnO<(@Item<$0>,)>, @Out<$1, (@Item<$0>,)> == $2\nimplty 0 Item = $2",
    );
    t.env("#0: It");
    t.env("#1: FnO<(@Item<#0>,)>");
    t.env_proj("@Out<#1, (@Item<#0>,)> == u8");
    assert!(t.eval("Map<#0, #1>: It").is_yes());
    assert!(t.eval_norm("@Item<Map<#0, #1>> => ?0").is_yes());
    assert!(is(&mut t, "?0", "u8"));
    // A `Flatten`-like adapter over it: its item is an iterator's (`I::Item: IntoIterator`).
}
