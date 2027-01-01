//! The toy evaluator through canonicalization and the search graph.

use super::parse::Toy;
use crate::solve::*;

const AMBIG: Option<Certainty> = Some(Certainty::Maybe(MaybeCause::Ambiguity));
const OVERFLOW: Option<Certainty> = Some(Certainty::Maybe(MaybeCause::Overflow));

const LIST: &str = "impl<1> Send for List<$0> where $0: Send, Box<List<$0>>: Send\nimpl<1> Send for Box<$0> where $0: Send\nimpl Send for u8";

#[test]
fn the_existing_toy_tests_agree_in_canonical_mode() {
    let mut t = Toy::new("impl<1> Clone for Vec<$0> where $0: Clone\nimpl Clone for u8");
    assert!(t.both("u8: Clone").is_yes());
    assert!(t.both("u16: Clone").is_no());
    assert!(t.both("u8: Copy").is_no());
    assert!(t.both("Vec<u8>: Clone").is_yes());
    assert!(t.both("Vec<Vec<u8>>: Clone").is_yes());
    assert!(t.both("Vec<u16>: Clone").is_no());
    t.env("P: Clone");
    assert!(t.both("P: Clone").is_yes());
    assert!(t.both("Vec<P>: Clone").is_yes());
    assert!(t.both("P: Copy").is_no());
    assert!(t.both("Vec<Q>: Clone").is_no());
}

#[test]
fn param_env_beats_an_impl_in_canonical_mode() {
    let mut t = Toy::new("impl<1> Foo for $0 where $0: Bar");
    t.env("P: Foo");
    assert!(t.both("P: Foo").is_yes());
    assert!(t.both("Q: Foo").is_no());
}

#[test]
fn an_unknown_self_type_is_ambiguous_in_canonical_mode() {
    let mut t = Toy::new("impl Clone for u8");
    assert_eq!(t.eval_canon("?0: Clone").certainty(), AMBIG);
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn a_single_impl_fixes_the_variable_through_the_response() {
    let mut t = Toy::new("impl Into<u32> for u8");
    assert!(t.eval_canon("u8: Into<?0>").is_yes());
    assert_eq!(t.show("?0"), "u32");
}

#[test]
fn two_impls_are_ambiguous_and_change_nothing_in_canonical_mode() {
    let mut t = Toy::new("impl Into<u32> for u8\nimpl Into<u64> for u8");
    assert_eq!(t.eval_canon("u8: Into<?0>").certainty(), AMBIG);
    assert_eq!(t.show("?0"), "?0");
    assert!(t.both("u8: Into<u64>").is_yes());
    assert!(t.both("u8: Into<bool>").is_no());
}

#[test]
fn an_ambiguous_where_clause_is_maybe_in_canonical_mode() {
    let mut t = Toy::new("impl<1> Tr for Wrap<$0> where $0: Tr\nimpl Tr for u8\nimpl Tr for u16");
    assert_eq!(t.eval_canon("Wrap<?0>: Tr").certainty(), AMBIG);
    assert!(t.both("Wrap<u8>: Tr").is_yes());
}

#[test]
fn structural_types_agree_in_canonical_mode() {
    let mut t = Toy::new("impl<2> Tr for (&$0, [$1]) where $0: Tr\nimpl Tr for bool");
    assert!(t.both("(&bool, [u8]): Tr").is_yes());
    assert!(t.both("(bool, [u8]): Tr").is_no());
    assert!(t.both("(&u8, [u8]): Tr").is_no());
}

#[test]
fn a_nested_goal_fixes_a_variable_in_canonical_mode() {
    // `Wrap<?0>: Tr` needs `?0: Tr`, which is ambiguous; but `Pair<?0>` pins it by the header.
    let mut t = Toy::new("impl Tr for Pair<u8>\nimpl<1> Tr2 for Holder<$0> where Pair<$0>: Tr");
    let r = t.eval_canon("Holder<?0>: Tr2");
    // The variable is fixed by the nested goal `Pair<?0>: Tr`, whose only impl is `Pair<u8>`.
    assert!(r.is_yes());
    assert_eq!(t.show("?0"), "u8");
    // Without the impl pinning it the variable stays open.
    let mut t = Toy::new("impl Tr for Pair<u8>\nimpl Tr for Pair<u16>\nimpl<1> Tr2 for Holder<$0> where Pair<$0>: Tr");
    assert_eq!(t.eval_canon("Holder<?0>: Tr2").certainty(), Some(Certainty::Maybe(MaybeCause::Ambiguity)));
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn a_cyclic_impl_overflows_in_canonical_mode() {
    let mut t = Toy::new("impl<1> Tr for $0 where Wrap<$0>: Tr");
    assert_eq!(t.eval_canon("u8: Tr").certainty(), OVERFLOW);
    // It stopped at the graph's depth, and the stack is empty again.
    assert_eq!(t.graph.stack_len(), 0);
    assert!(t.graph.stats.overflows >= 1);
}

#[test]
fn a_smaller_depth_overflows_sooner() {
    let mut t = Toy::new("impl<1> Tr for Wrap<$0> where $0: Tr\nimpl Tr for u8");
    t.graph = SearchGraph::new(3);
    // `Wrap<Wrap<Wrap<Wrap<u8>>>>` is 5 levels of goals.
    assert_eq!(t.eval_canon("Wrap<Wrap<Wrap<Wrap<u8>>>>: Tr").certainty(), OVERFLOW);
    let mut t = Toy::new("impl<1> Tr for Wrap<$0> where $0: Tr\nimpl Tr for u8");
    t.graph = SearchGraph::new(6);
    assert!(t.eval_canon("Wrap<Wrap<Wrap<Wrap<u8>>>>: Tr").is_yes());
}

#[test]
fn an_auto_trait_on_a_recursive_type_is_proven_by_coinduction() {
    let mut t = Toy::new(&format!("auto Send\n{LIST}"));
    assert!(t.eval_canon("List<u8>: Send").is_yes());
    // It needed the cycle `List<u8> -> Box<List<u8>> -> List<u8>`.
    assert!(t.graph.stats.cycles >= 1);
    // The root is cached, the participant is not.
    assert_eq!(t.graph.stack_len(), 0);
    assert_eq!(t.graph.provisional_len(), 0);
}

#[test]
fn the_same_cycle_without_an_auto_trait_is_no_proof() {
    // Same impls, `Send` not marked: the cycle is inductive, so overflow by the default policy.
    let mut t = Toy::new(LIST);
    assert_eq!(t.eval_canon("List<u8>: Send").certainty(), OVERFLOW);
    // With the policy `No` it is a plain failure.
    let mut t = Toy::new(LIST);
    t.graph = SearchGraph::default().with_policy(InductiveCycle::No);
    assert!(t.eval_canon("List<u8>: Send").is_no());
}

#[test]
fn the_plain_evaluator_cannot_do_coinduction() {
    // Recorded as a difference: the stage 1 evaluator overflows on what the graph proves.
    let mut t = Toy::new(&format!("auto Send\n{LIST}"));
    assert_eq!(t.eval("List<u8>: Send").certainty(), OVERFLOW);
    assert!(t.eval_canon("List<u8>: Send").is_yes());
}

#[test]
fn a_coinductive_cycle_still_fails_if_something_else_fails() {
    let mut t = Toy::new(&format!("auto Send\n{LIST}"));
    // `bool` is not `Send` in this toy: the cycle does not make it so.
    assert!(t.eval_canon("List<bool>: Send").is_no());
    assert!(t.eval_canon("List<List<u8>>: Send").is_yes());
    assert!(t.eval_canon("Box<List<u8>>: Send").is_yes());
}

#[test]
fn a_coinductive_result_is_cached_and_reused() {
    let mut t = Toy::new(&format!("auto Send\n{LIST}"));
    assert!(t.eval_canon("List<u8>: Send").is_yes());
    let hits = t.graph.stats.global_hits;
    assert!(t.eval_canon("List<u8>: Send").is_yes());
    assert_eq!(t.graph.stats.global_hits, hits + 1);
}

#[test]
fn isomorphic_goals_share_a_cache_entry() {
    let mut t = Toy::new("impl<1> Tr for Wrap<$0> where $0: Tr\nimpl Tr for u8\nimpl Tr for u16");
    assert_eq!(t.eval_canon("Wrap<?0>: Tr").certainty(), AMBIG);
    let hits = t.graph.stats.global_hits;
    assert_eq!(t.eval_canon("Wrap<?7>: Tr").certainty(), AMBIG);
    assert_eq!(t.graph.stats.global_hits, hits + 1);
    // `?x: Tr<?x>` is another goal.
    let mut t = Toy::new("impl Tr<u8> for u8");
    assert!(t.eval_canon("u8: Tr<?0>").is_yes());
    assert_eq!(t.show("?0"), "u8");
}

#[test]
fn guide_wrapper_example_is_a_cycle_only_after_canonicalization() {
    // `impl<T> Foo for Wrapper<Wrapper<T>> where Wrapper<T>: Foo`, goal `Wrapper<?0>: Foo`:
    // the impl gives `?0 = Wrapper<?1>` and needs `Wrapper<?1>: Foo`, the same canonical goal.
    // The ground goal has no cycle; the one with a variable has.
    let mut t = Toy::new("impl<1> Foo for Wrapper<Wrapper<$0>> where Wrapper<$0>: Foo\nimpl Foo for Wrapper<u8>");
    assert!(t.eval_canon("Wrapper<Wrapper<Wrapper<u8>>>: Foo").is_yes());
    assert_eq!(t.graph.stats.cycles, 0);
    // With two impls the variable goal is ambiguous (as it is in the guide's solver): no cycle is looked at.
    let _ = t.eval_canon("Wrapper<?0>: Foo");
}

#[test]
fn guide_wrapper_example_inductive_cycle_is_overflow() {
    let mut t = Toy::new("impl<1> Foo for Wrapper<Wrapper<$0>> where Wrapper<$0>: Foo");
    let r = t.eval_canon("Wrapper<?0>: Foo");
    assert_eq!(r.certainty(), OVERFLOW);
    assert!(t.graph.stats.cycles >= 1, "found a cycle after canonicalization");
    // The impl's header constraint `?0 = Wrapper<?1>` is kept by the overflow answer, as the
    // plain evaluator keeps it (an uncertain answer still carries what it learned).
    assert!(t.show("?0").starts_with("#"), "{}", t.show("?0"));
}

#[test]
fn guide_wrapper_example_coinductive_keeps_growing_and_gives_up() {
    // Coinductive `Foo`: the provisional result `Yes` is replaced by `Yes` with `?0 = Wrapper<Wrapper<..>>`,
    // which makes the next one bigger: no fixpoint. The graph stops after a bounded number of tries.
    let mut t = Toy::new("auto Foo\nimpl<1> Foo for Wrapper<Wrapper<$0>> where Wrapper<$0>: Foo");
    let r = t.eval_canon("Wrapper<?0>: Foo");
    assert_eq!(r.certainty(), OVERFLOW);
    assert_eq!(t.graph.stats.iterations, crate::solve::graph::MAX_ITERATIONS);
}

#[test]
fn a_cycle_that_constrains_nothing_is_a_fixpoint_at_once() {
    // `Wrapper<?0>: Foo` needs `Wrapper<?1>: Foo` for an unconstrained `?1`: the same canonical goal,
    // and the provisional `Yes` with no constraints is already the answer.
    let mut t = Toy::new("auto Foo\nimpl<1> Foo for Wrapper<$0> where Wrapper<$0>: Foo");
    assert!(t.eval_canon("Wrapper<?0>: Foo").is_yes());
    assert_eq!(t.graph.stats.iterations, 0);
    assert!(t.graph.stats.cycles >= 1);
    assert_eq!(t.show("?0"), "?0");
}

#[test]
fn evaluation_leaves_inference_state_alone_except_for_the_answer() {
    let mut t = Toy::new("impl Into<u32> for u8\nimpl<1> Tr for Wrap<$0> where $0: Tr\nimpl Tr for u8\nimpl Tr for u16");
    let _ = t.eval_canon("Wrap<?3>: Tr");
    assert_eq!(t.show("?3"), "?3");
    assert!(t.eval_canon("u8: Into<?4>").is_yes());
    assert_eq!(t.show("?4"), "u32");
    // Same again, now cached: the variable is bound the same way.
    assert!(t.eval_canon("u8: Into<?5>").is_yes());
    assert_eq!(t.show("?5"), "u32");
}
