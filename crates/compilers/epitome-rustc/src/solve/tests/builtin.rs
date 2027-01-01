//! Tests of the builtin candidates (`builtin.rs`): `Sized`, the auto traits, `Copy` and `Clone`,
//! the `Fn` family, the markers, and the bounds on inference variables. Each test pins one rule
//! of the new solver, or one place where it differs from the old one (`select_old`).

use super::parse::Toy;
use crate::solve::*;

fn amb() -> Option<Certainty> {
    Some(Certainty::Maybe(MaybeCause::Ambiguity))
}

/// The lang items and auto traits the tests use.
const PRELUDE: &str = "lang sized Sized
lang meta_sized MetaSized
lang pointee_sized PointeeSized
lang fn Fn
lang fn_mut FnMut
lang fn_once FnOnce
lang async_fn AsyncFn
lang clone Clone
lang copy Copy
lang tuple_trait Tuple
lang fn_ptr_trait FnPtr
lang destruct Destruct
lang unsize Unsize
lang future_trait Future
lang send Send
lang sync Sync
lang freeze Freeze
lang phantom_data PhantomData
lang unsafe_cell UnsafeCell
auto Send
auto Sync
auto Unpin
auto Freeze
struct PhantomData<1> { }
struct UnsafeCell<1> { $0 }
struct Vec<1> { $0 }
struct Box<1> { $0 }
struct Rc<1> { $0 }
";

fn toy(more: &str) -> Toy {
    Toy::real(&format!("{PRELUDE}{more}"))
}

fn builtin(k: BuiltinKind) -> Option<CandidateSource> {
    Some(CandidateSource::Builtin(k))
}

// ---- Sized ----

#[test]
fn sized_of_a_plain_type_is_yes_and_the_builtin_is_picked() {
    let mut t = toy("");
    assert!(t.eval("u8: Sized").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::Sized));
    assert!(t.eval("&str: Sized").is_yes());
    assert!(t.eval("(u8, bool): Sized").is_yes());
}

#[test]
fn str_slices_and_dyn_are_not_sized() {
    let mut t = toy("");
    assert!(t.eval("str: Sized").is_no());
    assert!(t.eval("[u8]: Sized").is_no());
    assert!(t.eval("dyn Tr: Sized").is_no());
}

#[test]
fn a_tuple_is_sized_by_its_last_element() {
    let mut t = toy("");
    assert!(t.eval("(u8, str): Sized").is_no());
    assert!(t.eval("(str, u8): Sized").is_yes());
    assert!(t.eval("(): Sized").is_yes());
}

#[test]
fn a_struct_is_sized_by_its_last_field() {
    let mut t = toy("struct Tail<1> { u8, $0 }\nstruct Head<1> { $0, u8 }");
    assert!(t.eval("Tail<str>: Sized").is_no());
    assert!(t.eval("Tail<u8>: Sized").is_yes());
    assert!(t.eval("Head<str>: Sized").is_yes());
    // (A struct of a struct: the tail's tail.)
    assert!(t.eval("Tail<Tail<[u8]>>: Sized").is_no());
}

#[test]
fn an_unknown_tail_makes_sized_ambiguous() {
    let mut t = toy("struct Tail<1> { u8, $0 }");
    assert_eq!(t.eval("Tail<?0>: Sized").certainty(), amb());
    assert_eq!(t.eval("?0: Sized").certainty(), amb());
    // A number is known to be sized.
    assert!(t.eval("?i0: Sized").is_yes());
}

#[test]
fn a_sized_where_clause_of_an_impl_is_checked_now() {
    // (The stage-2 hack skipped it.)
    let mut t = toy("impl<1> Tr for Vec<$0> where $0: Sized");
    assert!(t.eval("Vec<u8>: Tr").is_yes());
    assert!(t.eval("Vec<str>: Tr").is_no());
}

#[test]
fn a_sized_impl_does_not_make_sized_ambiguous() {
    // The trivial builtin is preferred before any impl.
    let mut t = toy("impl Sized for u8");
    assert!(t.eval("u8: Sized").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::Sized));
}

#[test]
fn meta_sized_and_pointee_sized() {
    let mut t = toy("");
    assert!(t.eval("str: MetaSized").is_no());
    assert!(t.eval("u8: MetaSized").is_yes());
    assert!(t.eval("str: PointeeSized").is_yes());
}

#[test]
fn a_parameter_is_taken_to_be_sized() {
    // (The predicates do not record the implicit bound, nor `?Sized`: taken to hold, as the old solver does.)
    let mut t = toy("");
    assert!(t.eval("#0: Sized").is_yes());
}

// ---- auto traits ----

#[test]
fn an_auto_trait_holds_through_the_parts() {
    let mut t = toy("");
    assert!(t.eval("u8: Send").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::Auto));
    assert!(t.eval("(u8, &[bool]): Send").is_yes());
    assert!(t.eval("Vec<Rc<u8>>: Send").is_yes());
}

#[test]
fn a_negative_impl_overrides_the_structure() {
    let mut t = toy("impl<1> !Send for Rc<$0>");
    assert!(t.eval("Rc<u8>: Send").is_no());
    assert!(t.eval("Vec<Rc<u8>>: Send").is_no());
    assert!(t.eval("(u8, Rc<u8>): Send").is_no());
    assert!(t.eval("&[Rc<u8>]: Send").is_no());
    assert!(t.eval("Vec<u8>: Send").is_yes());
    // It is one trait only.
    assert!(t.eval("Rc<u8>: Sync").is_yes());
}

#[test]
fn an_explicit_impl_is_the_answer_not_a_doubt() {
    // Stage 2 merged the builtin stub with the impl: `u8: Send` gave doubt. The builtin gives way now.
    let mut t = toy("impl Send for u8");
    assert!(t.eval("u8: Send").is_yes());
    assert!(matches!(t.picked, Some(CandidateSource::Impl(_))));
    // The builtin is still a candidate, and says it does not apply.
    let c = t.candidates("u8: Send");
    assert_eq!(c.len(), 2);
    assert!(c.iter().any(|c| c.source == CandidateSource::Builtin(BuiltinKind::Auto) && c.response.is_no()));
}

#[test]
fn an_explicit_impl_whose_clause_fails_says_no() {
    // The impls for a type say all there is: no structural fallback.
    let mut t = toy("impl Send for u8 where u8: Other");
    assert!(t.eval("u8: Send").is_no());
}

#[test]
fn an_explicit_impl_with_a_where_clause_holds_when_it_does() {
    let mut t = toy("impl<1> Send for Tagged<$0> where $0: Sync\nstruct Tagged<1> { Rc<u8> }");
    assert!(t.eval("Tagged<u8>: Send").is_yes());
}

#[test]
fn a_recursive_type_is_an_auto_trait_by_coinduction() {
    let mut t = toy("struct List<1> { $0, Box<List<$0>> }");
    assert!(t.eval("List<u8>: Send").is_yes());
    assert!(t.eval("List<Rc<u8>>: Send").is_yes());
}

#[test]
fn a_recursive_type_with_a_part_that_lacks_the_trait() {
    let mut t = toy("impl<1> !Send for Rc<$0>\nstruct List<1> { $0, Box<List<$0>> }");
    assert!(t.eval("List<Rc<u8>>: Send").is_no());
    assert!(t.eval("List<u8>: Send").is_yes());
}

#[test]
fn a_parameter_has_an_auto_trait_only_by_a_bound() {
    let mut t = toy("");
    assert!(t.eval("#0: Send").is_no());
    assert!(t.eval("Vec<#0>: Send").is_no());
    t.env("#0: Send");
    assert!(t.eval("#0: Send").is_yes());
    assert!(matches!(t.picked, Some(CandidateSource::ParamEnv { .. })));
    assert!(t.eval("Vec<#0>: Send").is_yes());
    // (Not another trait.)
    assert!(t.eval("#0: Sync").is_no());
}

#[test]
fn a_dyn_has_the_auto_traits_it_names() {
    let mut t = toy("");
    assert!(t.eval("dyn Tr: Send").is_no());
    assert!(t.eval("dyn Send: Send").is_yes());
    assert!(t.eval("Box<dyn Tr>: Send").is_no());
}

#[test]
fn phantom_data_holds_its_parameter_for_an_auto_trait() {
    let mut t = toy("impl<1> !Send for Rc<$0>");
    assert!(t.eval("PhantomData<Rc<u8>>: Send").is_no());
    assert!(t.eval("PhantomData<u8>: Send").is_yes());
}

#[test]
fn freeze_is_not_had_by_an_unsafe_cell() {
    let mut t = toy("");
    assert!(t.eval("UnsafeCell<u8>: Freeze").is_no());
    assert!(t.eval("(u8, UnsafeCell<u8>): Freeze").is_no());
    assert!(t.eval("Vec<u8>: Freeze").is_yes());
    // Another auto trait does not care.
    assert!(t.eval("UnsafeCell<u8>: Sync").is_yes());
}

#[test]
fn an_auto_trait_of_a_part_not_known_is_ambiguous() {
    // The old solver says yes for `Vec<?0>: Send` (a leniency): a variable may become a type without it.
    let mut t = toy("");
    assert_eq!(t.eval("Vec<?0>: Send").certainty(), amb());
    assert_eq!(t.eval("?0: Send").certainty(), amb());
}

#[test]
fn a_closure_has_an_auto_trait_by_what_it_holds() {
    let mut t = toy("impl<1> !Send for Rc<$0>");
    t.upvars("closure1(u8) -> u8", &["Rc<u8>"]);
    t.upvars("closure2(u8) -> u8", &["u8", "&bool"]);
    assert!(t.eval("closure1(u8) -> u8: Send").is_no());
    assert!(t.eval("closure2(u8) -> u8: Send").is_yes());
    // Nothing is known of this one.
    assert_eq!(t.eval("closure3(u8) -> u8: Send").certainty(), amb());
}

#[test]
fn an_async_block_has_an_auto_trait_by_what_it_holds() {
    let mut t = toy("impl<1> !Send for Rc<$0>");
    t.upvars("asyncblock1 -> u8", &["Rc<u8>"]);
    assert!(t.eval("asyncblock1 -> u8: Send").is_no());
}

#[test]
fn function_items_and_pointers_have_every_auto_trait() {
    let mut t = toy("fn 1(Rc<u8>) -> u8");
    assert!(t.eval("fndef1: Send").is_yes());
    assert!(t.eval("fnptr(Rc<u8>) -> u8: Sync").is_yes());
    assert!(t.eval("!: Send").is_yes());
}

#[test]
fn an_opaque_type_has_an_auto_trait_by_leakage() {
    // Its hidden type is not looked at: taken to have it (as the old solver does).
    let mut t = toy("opaque Name: Tr");
    assert!(t.eval("opaque:Name: Send").is_yes());
    assert!(t.eval("opaque:Name: Tr").is_yes());
}

#[test]
fn arrays_and_pointers_hold_their_element_for_an_auto_trait() {
    let mut t = toy("impl<1> !Send for Rc<$0>");
    assert!(t.eval("[Rc<u8>; 3]: Send").is_no());
    assert!(t.eval("[u8; 3]: Send").is_yes());
}

#[test]
fn unpin_is_an_auto_trait_too() {
    let mut t = toy("impl<1> !Unpin for Rc<$0>");
    assert!(t.eval("Vec<Rc<u8>>: Unpin").is_no());
    assert!(t.eval("Vec<u8>: Unpin").is_yes());
}

// ---- Copy and Clone ----

#[test]
fn a_tuple_is_clone_when_its_elements_are() {
    let mut t = toy("impl Clone for u8\nimpl Clone for u16");
    assert!(t.eval("(u8, u16): Clone").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::CopyClone));
    assert!(t.eval("(u8, Vec<u8>): Clone").is_no());
    assert!(t.eval("(): Clone").is_yes());
    assert!(t.eval("((u8,), (u16, u8)): Clone").is_yes());
}

#[test]
fn a_tuple_of_an_unknown_is_ambiguous() {
    let mut t = toy("impl Clone for u8");
    assert_eq!(t.eval("(?0, u8): Clone").certainty(), amb());
}

#[test]
fn a_tuple_is_copy_when_its_elements_are() {
    let mut t = toy("impl Copy for u8");
    assert!(t.eval("(u8, (u8, u8)): Copy").is_yes());
    assert!(t.eval("(u8, Vec<u8>): Copy").is_no());
}

#[test]
fn an_array_is_copy_by_its_element() {
    let mut t = toy("impl Copy for u8");
    assert!(t.eval("[u8; 3]: Copy").is_yes());
    assert!(t.eval("[Vec<u8>; 3]: Copy").is_no());
}

#[test]
fn an_impl_for_arrays_is_the_answer_and_the_builtin_gives_way() {
    // (The library's `Clone for [T; N]`: the builtin is a fallback only.)
    let mut t = toy("impl Clone for u8\nimpl<1> Clone for [$0; 3] where $0: Clone");
    assert!(t.eval("[u8; 3]: Clone").is_yes());
    assert!(matches!(t.picked, Some(CandidateSource::Impl(_))));
    assert!(t.eval("[Vec<u8>; 3]: Clone").is_no());
}

#[test]
fn functions_never_and_pattern_types_are_copy_and_clone() {
    let mut t = toy("impl Copy for u8\nimpl Clone for u8\nfn 1(u8) -> u8\nfn 2<1>($0) -> $0");
    for ty in ["fnptr(u8) -> u8", "fndef1", "fndef2<Vec<u8>>", "!"] {
        assert!(t.eval(&format!("{ty}: Copy")).is_yes(), "{ty}");
        assert!(t.eval(&format!("{ty}: Clone")).is_yes(), "{ty}");
    }
    assert!(t.eval("pat(u8): Copy").is_yes());
    assert!(t.eval("pat(Vec<u8>): Clone").is_no());
}

#[test]
fn a_closure_is_clone_and_copy_by_what_it_holds() {
    let mut t = toy("impl Copy for u8\nimpl Clone for u8");
    t.upvars("closure1(u8) -> u8", &["u8", "u8"]);
    t.upvars("closure2(u8) -> u8", &["Vec<u8>"]);
    t.upvars("closure3() -> u8", &[]);
    assert!(t.eval("closure1(u8) -> u8: Copy").is_yes());
    assert!(t.eval("closure1(u8) -> u8: Clone").is_yes());
    assert!(t.eval("closure2(u8) -> u8: Copy").is_no());
    assert!(t.eval("closure3() -> u8: Copy").is_yes());
    // A closure nothing is known of.
    assert_eq!(t.eval("closure9(u8) -> u8: Copy").certainty(), amb());
}

#[test]
fn a_blanket_impl_does_not_make_the_builtin_give_way() {
    // The blanket impl fits every header but its clause fails: the builtin still answers.
    let mut t = toy("impl Clone for u8\nimpl<1> Clone for $0 where $0: Marker");
    assert!(t.eval("(u8,): Clone").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::CopyClone));
}

#[test]
fn copy_of_a_reference_or_an_integer_is_left_to_impls() {
    let mut t = toy("impl<1> Copy for &$0\nimpl Copy for u8");
    assert!(t.eval("&str: Copy").is_yes());
    assert!(t.eval("u16: Copy").is_no());
    assert!(t.eval("&mut u8: Copy").is_no());
}

// ---- the Fn family ----

#[test]
fn a_closure_is_fn_fnmut_fnonce() {
    let mut t = toy("");
    for tr in ["Fn", "FnMut", "FnOnce"] {
        assert!(t.eval(&format!("closure1(u8, bool) -> u16: {tr}<(u8, bool)>")).is_yes(), "{tr}");
        assert_eq!(t.picked, builtin(BuiltinKind::Fn));
    }
}

#[test]
fn a_closure_called_with_other_arguments_is_no() {
    let mut t = toy("");
    assert!(t.eval("closure1(u8, bool) -> u16: FnOnce<(u8,)>").is_no());
    assert!(t.eval("closure1(u8, bool) -> u16: FnOnce<(u16, bool)>").is_no());
    assert!(t.eval("closure1(u8, bool) -> u16: FnOnce<(bool, u8)>").is_no());
    assert!(t.eval("closure1() -> u16: FnOnce<(u8,)>").is_no());
}

#[test]
fn the_arguments_of_a_call_are_unified_with_the_goals() {
    let mut t = toy("");
    assert!(t.eval("closure1(u8, bool) -> u16: FnOnce<?0>").is_yes());
    assert_eq!(t.show("?0"), "(u8, bool)");
    assert!(t.eval("closure1(u8, bool) -> u16: FnMut<(?1, ?2)>").is_yes());
    assert_eq!(t.show("(?1, ?2)"), "(u8, bool)");
    // (Only the first goal's variable: one answer fixes it.)
    assert!(t.eval("closure1(u8, bool) -> u16: Fn<(?3, u16)>").is_no());
    assert_eq!(t.show("?3"), "?3");
}

#[test]
fn a_function_pointer_is_fn() {
    let mut t = toy("");
    assert!(t.eval("fnptr(u8) -> bool: Fn<(u8,)>").is_yes());
    assert!(t.eval("fnptr(u8) -> bool: FnOnce<(u16,)>").is_no());
    assert!(t.eval("fnptr() -> bool: FnMut<()>").is_yes());
}

#[test]
fn an_unsafe_function_is_not_callable_through_fn() {
    let mut t = toy("unsafe fn 1(u8) -> u8");
    assert!(t.eval("unsafe_fnptr(u8) -> u8: FnOnce<(u8,)>").is_no());
    assert!(t.eval("fndef1: FnOnce<(u8,)>").is_no());
}

#[test]
fn a_function_item_is_fn() {
    let mut t = toy("fn 1(u8) -> bool");
    assert!(t.eval("fndef1: Fn<(u8,)>").is_yes());
    assert!(t.eval("fndef1: FnOnce<(bool,)>").is_no());
}

#[test]
fn a_generic_function_item_substitutes_its_arguments() {
    let mut t = toy("fn 3<1>($0, u8) -> $0");
    assert!(t.eval("fndef3<u16>: FnOnce<(u16, u8)>").is_yes());
    assert!(t.eval("fndef3<u16>: FnOnce<(u8, u8)>").is_no());
    // An unresolved argument of the item is fixed by the call.
    assert!(t.eval("fndef3<?0>: FnOnce<(bool, u8)>").is_yes());
    assert_eq!(t.show("?0"), "bool");
}

#[test]
fn a_tuple_struct_constructor_is_fn() {
    // `Some`, `Wrapper`: a function item of the struct itself.
    let mut t = toy("struct Wrapper<1> { $0, u8 }");
    let w = t.id("Wrapper");
    let tcx = t.tcx();
    let u16t = t.ty_of("u16");
    let f = tcx.mk(crate::ty::TyKind::FnDef(w, tcx.list(vec![u16t])));
    let goal = t.goal("u8: FnOnce<(u16, u8)>");
    let fn_once = t.id("FnOnce");
    let args = t.ty_of("(u16, u8)");
    let g = Goal::trait_goal(goal.env, f, fn_once, tcx.list(vec![args]));
    assert!(t.eval_goal(g).is_yes());
}

#[test]
fn something_else_is_not_callable() {
    let mut t = toy("");
    assert!(t.eval("u8: FnOnce<(u8,)>").is_no());
    assert!(t.eval("Vec<u8>: Fn<()>").is_no());
    assert!(t.eval("&u8: FnMut<()>").is_no());
}

#[test]
fn a_reference_to_a_callable_is_callable_through_the_forwarding_impls() {
    // (`impl<A, F: Fn<A>> FnOnce<A> for &F` of the library.)
    let mut t = toy("impl<2> FnOnce<$1> for &$0 where $0: Fn<$1>\nimpl<2> FnMut<$1> for &$0 where $0: Fn<$1>\nimpl<2> Fn<$1> for &$0 where $0: Fn<$1>");
    assert!(t.eval("&closure1(u8) -> u8: FnOnce<(u8,)>").is_yes());
    assert!(t.eval("&closure1(u8) -> u8: Fn<(?0,)>").is_yes());
    assert_eq!(t.show("?0"), "u8");
    assert!(t.eval("&closure1(u8) -> u8: Fn<(u16,)>").is_no());
    assert!(t.eval("&&fnptr(u8) -> u8: FnMut<(u8,)>").is_yes());
    assert!(t.eval("&u8: FnOnce<(u8,)>").is_no());
}

#[test]
fn a_mutable_reference_to_a_parameter_that_is_fnmut_is_fnmut() {
    // The ambiguity seen in the stage-2 log (`&mut F: FnMut<(?9,)>` old=Yes): with the bound `F: FnMut<(u8,)>` in the
    // environment and the forwarding impl, the answer is yes and the variable is `u8`.
    let mut t = toy("impl<2> FnMut<$1> for &mut $0 where $0: FnMut<$1>\nimpl<2> FnOnce<$1> for &mut $0 where $0: FnMut<$1>");
    t.env("#0: FnMut<(u8,)>");
    assert!(t.eval("&mut #0: FnMut<(?0,)>").is_yes());
    assert_eq!(t.show("?0"), "u8");
}

#[test]
fn a_box_of_a_callable_is_callable_through_its_impl() {
    let mut t = toy("impl<2> FnOnce<$1> for Box<$0> where $0: FnOnce<$1>");
    assert!(t.eval("Box<closure1(u8) -> u8>: FnOnce<(u8,)>").is_yes());
    assert!(t.eval("Box<u8>: FnOnce<(u8,)>").is_no());
}

#[test]
fn a_parameter_is_callable_by_its_bound_only() {
    let mut t = toy("");
    assert!(t.eval("#0: Fn<(u8,)>").is_no());
    t.env("#0: Fn<(u8,)>");
    assert!(t.eval("#0: Fn<(u8,)>").is_yes());
    assert!(t.eval("#0: Fn<(u16,)>").is_no());
}

#[test]
fn an_async_closure_needs_a_future_result() {
    let mut t = toy("impl Future for u8");
    assert!(t.eval("closure1(bool) -> u8: AsyncFn<(bool,)>").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::AsyncFn));
    assert!(t.eval("closure1(bool) -> bool: AsyncFn<(bool,)>").is_no());
}

// ---- markers ----

#[test]
fn tuple_and_fn_ptr_shapes() {
    let mut t = toy("");
    assert!(t.eval("(u8, bool): Tuple").is_yes());
    assert!(t.eval("(): Tuple").is_yes());
    assert!(t.eval("u8: Tuple").is_no());
    assert!(t.eval("fnptr(u8) -> u8: FnPtr").is_yes());
    assert!(t.eval("u8: FnPtr").is_no());
}

#[test]
fn destruct_and_other_markers_hold() {
    let mut t = toy("lang discriminant_kind DiscriminantKind");
    assert!(t.eval("u8: Destruct").is_yes());
    assert!(t.eval("Vec<Rc<u8>>: Destruct").is_yes());
    assert!(t.eval("str: Destruct").is_yes());
    assert!(t.eval("Vec<u8>: DiscriminantKind").is_yes());
}

#[test]
fn unsize_of_an_array_to_a_slice() {
    let mut t = toy("");
    assert!(t.eval("[u8; 3]: Unsize<[u8]>").is_yes());
    assert!(t.eval("[u8; 3]: Unsize<[u16]>").is_no());
    assert!(t.eval("[u8; 3]: Unsize<[?0]>").is_yes());
    assert_eq!(t.show("?0"), "u8");
}

#[test]
fn unsize_to_a_dyn_needs_the_trait() {
    let mut t = toy("impl Tr for u8");
    assert!(t.eval("u8: Unsize<dyn Tr>").is_yes());
    assert!(t.eval("u16: Unsize<dyn Tr>").is_no());
    assert!(t.eval("[u8]: Unsize<dyn Tr>").is_no());
    assert!(t.eval("dyn Tr: Unsize<dyn Other>").is_yes());
}

#[test]
fn unsize_to_an_unknown_is_ambiguous() {
    let mut t = toy("");
    assert_eq!(t.eval("u8: Unsize<?0>").certainty(), amb());
}

#[test]
fn an_async_block_is_a_future() {
    let mut t = toy("");
    assert!(t.eval("asyncblock1 -> u8: Future").is_yes());
    assert_eq!(t.picked, builtin(BuiltinKind::Generated));
    assert!(t.eval("u8: Future").is_no());
}

// ---- bounds on inference variables ----

#[test]
fn a_bound_on_a_variable_is_assumed() {
    let mut t = toy("");
    assert_eq!(t.eval("?0: Tr").certainty(), amb());
    t.var_bound("?0: Tr");
    assert!(t.eval("?0: Tr").is_yes());
}

#[test]
fn a_bound_on_a_variable_fixes_the_trait_arguments() {
    let mut t = toy("");
    t.var_bound("?0: Tr<u8>");
    assert!(t.eval("?0: Tr<?1>").is_yes());
    assert_eq!(t.show("?1"), "u8");
}

#[test]
fn a_bound_is_for_its_own_variable_and_trait() {
    let mut t = toy("");
    t.var_bound("?1: Tr");
    t.var_bound("?0: Other");
    assert_eq!(t.eval("?0: Tr").certainty(), amb());
    assert_eq!(t.eval("?0: Tr2").certainty(), amb());
}

#[test]
fn a_bound_with_other_arguments_does_not_fit() {
    // (It does not say yes; the variable may yet be another type: still ambiguous.)
    let mut t = toy("");
    t.var_bound("?0: Tr<u8>");
    assert_eq!(t.eval("?0: Tr<u16>").certainty(), amb());
}

#[test]
fn a_bound_brings_its_supertraits() {
    let mut t = toy("trait Sub: Super");
    t.var_bound("?0: Sub");
    assert!(t.eval("?0: Super").is_yes());
    assert!(t.eval("?0: Sub").is_yes());
}

#[test]
fn a_bound_on_a_variable_inside_a_type_satisfies_a_where_clause() {
    let mut t = toy("impl<1> Tr2 for Vec<$0> where $0: Tr");
    assert_eq!(t.eval("Vec<?0>: Tr2").certainty(), amb());
    t.var_bound("?0: Tr");
    assert!(t.eval("Vec<?0>: Tr2").is_yes());
}

#[test]
fn a_bound_on_a_variable_that_is_callable() {
    // `?2: FnOnce<?0>` of the stage-2 log.
    let mut t = toy("");
    t.var_bound("?2: FnOnce<(u8,)>");
    assert!(t.eval("?2: FnOnce<?0>").is_yes());
    assert_eq!(t.show("?0"), "(u8)");
}

#[test]
fn a_bound_does_not_apply_once_the_variable_is_known() {
    // The impl that satisfies it is needed then.
    let mut t = toy("");
    t.var_bound("?0: Tr");
    assert!(t.eval("?0: Tr").is_yes());
    let v = t.parse_ty("?0");
    let u8t = t.parse_ty("u8");
    t.inf.unify(v, u8t).unwrap();
    assert!(t.eval("?0: Tr").is_no());
}

#[test]
fn a_bound_on_one_variable_is_not_a_bound_on_an_equal_one() {
    // Variables unified are one variable: the bound follows.
    let mut t = toy("");
    t.var_bound("?0: Tr");
    let (a, b) = (t.parse_ty("?0"), t.parse_ty("?1"));
    t.inf.unify(a, b).unwrap();
    assert!(t.eval("?1: Tr").is_yes());
}

// ---- where the old solver is lenient (each a line of the differential log) ----

#[test]
fn two_environment_clauses_with_different_arguments_are_ambiguous() {
    // The old solver says it holds and fixes nothing (`assumed_with`); the solver of the guide floats.
    let mut t = toy("");
    t.env("#0: Tr<u8>");
    t.env("#0: Tr<u16>");
    assert_eq!(t.eval("#0: Tr<?0>").certainty(), amb());
    assert_eq!(t.show("?0"), "?0");
    assert!(t.eval("#0: Tr<u8>").is_yes());
    assert!(t.eval("#0: Tr<u16>").is_yes());
}

#[test]
fn a_reference_to_something_that_is_not_an_error_is_not_an_error() {
    // Log: `&str: Error` old=Yes. The blanket `impl Error for &T where T: Error` needs `str: Error`, which nothing gives.
    let mut t = toy("impl<1> Error for &$0 where $0: Error\nimpl Error for u8");
    assert!(t.eval("&str: Error").is_no());
    assert!(t.eval("&u8: Error").is_yes());
}

#[test]
fn a_mutable_reference_to_a_slice_is_not_an_iterator() {
    // Log: `&mut [?N]: Iterator` old=Yes (the old solver did not look through `&mut I` with a variable inside).
    let mut t = toy("impl<1> Iterator for &mut $0 where $0: Iterator\nimpl<1> Iterator for Counter<$0>");
    assert!(t.eval("&mut [?0]: Iterator").is_no());
    assert!(t.eval("&mut Counter<u8>: Iterator").is_yes());
}

#[test]
fn never_is_not_try_from_an_integer() {
    // Log: `!: TryFrom<u64>` old=Yes. `u64: Into<!>` needs `!: From<u64>`, which only `From<!> for T` and `From<T> for T` could give.
    let mut t = toy("impl<2> TryFrom<$1> for $0 where $1: Into<$0>\nimpl<2> Into<$1> for $0 where $1: From<$0>\nimpl<1> From<!> for $0\nimpl<1> From<$0> for $0");
    assert!(t.eval("!: TryFrom<u64>").is_no());
    assert!(t.eval("!: TryFrom<!>").is_yes());
    assert!(t.eval("u8: TryFrom<u8>").is_yes());
}

#[test]
fn an_impl_with_an_ambiguous_clause_is_picked_and_doubtful() {
    // The old solver says yes (the impl is selected, its clause left pending); the new one says maybe and
    // names the impl: the differential mode counts that as agreeing (`selected`).
    let mut t = toy("impl<1> Tr for Vec<$0> where $0: Tr2");
    assert_eq!(t.eval("Vec<?0>: Tr").certainty(), amb());
    assert!(matches!(t.picked, Some(CandidateSource::Impl(_))));
    // Two impls that answer differently: merged, no pick.
    let mut t = toy("impl<1> Tr for Vec<$0> where $0: Tr2\nimpl<1> Tr for Vec<$0>");
    assert_eq!(t.eval("Vec<?0>: Tr").certainty(), amb());
    assert_eq!(t.picked, None);
}

#[test]
fn a_bound_is_not_assumed_while_the_obligations_are_themselves_checked() {
    // The checker's `skip_assumed` (the bridge gives no bounds then): without bounds a variable is ambiguous.
    let mut t = toy("impl Tr for u8");
    assert_eq!(t.eval("?0: Tr").certainty(), amb());
    t.var_bound("?0: Tr");
    assert!(t.eval("?0: Tr").is_yes());
    t.inf.bounds.clear();
    assert_eq!(t.eval("?0: Tr").certainty(), amb());
}

#[test]
fn a_bound_on_a_variable_gives_its_supertraits() {
    // `?0: FnMut<A>` is `?0: FnOnce<A>` (`FnMut: FnOnce`). The old solver only looks at the same trait: ambiguous there.
    let mut t = toy("trait Sub: Super");
    t.var_bound("?0: Sub");
    assert!(t.eval("?0: Super").is_yes());
    // (And nothing in the other direction.)
    let mut t = toy("trait Sub: Super");
    t.var_bound("?0: Super");
    assert_eq!(t.eval("?0: Sub").certainty(), amb());
}

#[test]
fn an_auto_trait_goes_deeper_than_the_nesting_of_impls() {
    // A chain of 40 structs: each part is one more level, the limit on impls (16) is not its.
    let mut decl = String::new();
    for i in 0..40 {
        decl.push_str(&format!("struct L{i}<0> {{ L{} }}\n", i + 1));
    }
    decl.push_str("struct L40<0> { u8 }\n");
    let mut t = toy(&decl);
    assert!(t.eval("L0: Send").is_yes());
}

#[test]
fn a_type_holding_the_same_part_many_times_is_proven_once() {
    // 2^30 paths without the memo of proven parts (the fuel would run out: overflow).
    let mut decl = String::new();
    for i in 0..30 {
        decl.push_str(&format!("struct D{i}<0> {{ D{}, D{} }}\n", i + 1, i + 1));
    }
    decl.push_str("struct D30<0> { u8 }\n");
    let mut t = toy(&decl);
    assert!(t.eval("D0: Send").is_yes());
    // A failing part fails the whole, memo or not.
    let mut t = toy(&format!("{decl}impl !Send for u8"));
    assert!(t.eval("D0: Send").is_no());
}

#[test]
fn a_proof_by_a_cycle_is_not_kept_for_another_question() {
    // `A` holds `B` and `C`; `B` holds `A` (the cycle, taken to hold while `A` is open); `C` lacks the trait.
    // `B` alone holds (it holds `A`, which holds `B`: no `C` in the way only if asked from `B`); asked after `A` failed, it must fail.
    let mut t = toy("impl !Send for Bad\nstruct A<0> { B, C }\nstruct B<0> { A }\nstruct C<0> { Bad }\nstruct Bad<0> { }");
    assert!(t.eval("A: Send").is_no());
    assert!(t.eval("B: Send").is_no());
}

#[test]
fn an_env_clause_with_an_unnormalized_alias_is_in_doubt_for_now() {
    // Log: `F: FnMut<(?N, ?N)>` old=Yes. The goal's argument is the normalized `u8`, the clause names the alias
    // `<#1 as Tr>::A`; the solver cannot tell they are one until projections are solved (stage 3): doubt.
    let mut t = toy("assoc A: Tr");
    t.env("#0: FnMut<(@A<#1>,)>");
    assert_eq!(t.eval("#0: FnMut<(u8,)>").certainty(), amb());
    assert!(t.eval("#0: FnMut<(@A<#1>,)>").is_yes());
}
