//! Canonicalization: keys, numbering, round trips (design 4.4; the guide's
//! canonicalization page).

use super::parse::Toy;
use crate::solve::*;
use crate::ty::{Ty, TyKind};
use std::collections::HashSet;

fn canon(t: &mut Toy, text: &str) -> (CanonicalGoal, Vec<Ty>) {
    let g = t.goal(text);
    canonicalize_goal(t.tcx, &t.inf, g)
}

fn key(t: &mut Toy, text: &str) -> String {
    let (c, _) = canon(t, text);
    t.render_goal(&c)
}

#[test]
fn guide_walkthrough_u32_trait_x() {
    // The guide's example: `u32: Trait<?x>` with `impl<T> Trait<Vec<T>> for u32`.
    let mut t = Toy::new("impl<1> Tr<Vec<$0>> for u32");
    let (cg, originals) = canon(&mut t, "u32: Tr<?0>");
    // 1. `?x` becomes an existentially bound variable; the caller remembers it.
    assert_eq!(t.render_goal(&cg), "u32: #1<?0> /1");
    assert_eq!(originals.len(), 1);
    assert_eq!(t.inf.var_of(originals[0]), Some(0));
    // 2-4. Solve, canonicalize the response, instantiate it: `?x` is `Vec<?z>`.
    assert!(t.eval_canon("u32: Tr<?0>").is_yes());
    let shown = t.show("?0");
    assert!(shown.starts_with('#') && shown.contains("<?"), "{shown}");
}

#[test]
fn guide_vec_vec_x_debug_is_a_key_with_one_bound_variable() {
    // The task's walk-through (the guide page itself uses `u32: Trait<?x>`;
    // see the test above): `Vec<Vec<?x>>: Debug`.
    let mut t = Toy::new("impl<1> Debug for Vec<$0> where $0: Debug\nimpl Debug for u8");
    assert_eq!(key(&mut t, "Vec<Vec<?7>>: Debug"), key(&mut t, "Vec<Vec<?0>>: Debug"));
    assert!(key(&mut t, "Vec<Vec<?7>>: Debug").ends_with("/1"));
    let r = t.eval_canon("Vec<Vec<?0>>: Debug");
    assert_eq!(r.certainty(), Some(Certainty::Maybe(MaybeCause::Ambiguity)));
    assert_eq!(t.show("?0"), "?0");
    // Once `?x` is known, the key is the ground one and the answer is `Yes`.
    let mut t2 = Toy::new("impl<1> Debug for Vec<$0> where $0: Debug\nimpl Debug for u8");
    assert_eq!(key(&mut t2, "Vec<Vec<u8>>: Debug"), "#2<#2<u8>>: #1<> /0");
    assert!(t2.eval_canon("Vec<Vec<u8>>: Debug").is_yes());
}

#[test]
fn renamed_variables_give_equal_keys() {
    let mut t = Toy::new("");
    assert_eq!(canon(&mut t, "?0: Tr<?1>").0, canon(&mut t, "?5: Tr<?3>").0);
}

#[test]
fn a_shared_variable_gives_a_different_key() {
    let mut t = Toy::new("");
    assert_ne!(canon(&mut t, "?0: Tr<?0>").0, canon(&mut t, "?0: Tr<?1>").0);
    assert_eq!(canon(&mut t, "?0: Tr<?0>").0, canon(&mut t, "?9: Tr<?9>").0);
    assert_eq!(canon(&mut t, "?0: Tr<?0>").0.vars.len(), 1);
}

#[test]
fn numbered_by_first_occurrence_and_originals_in_that_order() {
    let mut t = Toy::new("");
    let (c, orig) = canon(&mut t, "(?3, ?1, ?3): Tr<?2>");
    assert_eq!(t.render_goal(&c), "(?0, ?1, ?0): #1<?2> /3");
    let want: Vec<Option<u32>> = orig.iter().map(|&o| t.inf.var_of(o)).collect();
    assert_eq!(want, vec![Some(3), Some(1), Some(2)]);
}

#[test]
fn placeholders_stay_universal() {
    let mut t = Toy::new("");
    let (c, _) = canon(&mut t, "$0: Tr<?1>");
    assert_eq!(t.render_goal(&c), "$0: #1<?0> /1");
    assert_ne!(canon(&mut t, "$0: Tr<?1>").0, canon(&mut t, "?0: Tr<?1>").0);
    assert_ne!(canon(&mut t, "$0: Tr").0, canon(&mut t, "$1: Tr").0);
    assert_eq!(canon(&mut t, "$0: Tr").0.vars.len(), 0);
}

#[test]
fn known_variables_are_resolved_first() {
    let mut t = Toy::new("");
    let (x, u8t) = (t.parse_ty("?0"), t.parse_ty("u8"));
    t.inf.unify(x, u8t).unwrap();
    assert_eq!(canon(&mut t, "?0: Tr<?1>").0, canon(&mut t, "u8: Tr<?4>").0);
    // Two variables made equal are one bound variable.
    let (a, b) = (t.parse_ty("?10"), t.parse_ty("?11"));
    t.inf.unify(a, b).unwrap();
    assert_eq!(canon(&mut t, "?10: Tr<?11>").0, canon(&mut t, "?20: Tr<?20>").0);
}

#[test]
fn universes_are_part_of_the_key() {
    let mut t = Toy::new("");
    let u1 = t.inf.enter_universe();
    let (x0, y0) = (t.inf.fresh_ty(Universe(0)), t.inf.fresh_ty(Universe(0)));
    let y1 = t.inf.fresh_ty(u1);
    let env = EnvId(0);
    let tr = crate::resolve::DefId(1);
    let g = |x, y| Goal::trait_goal(env, x, tr, t.tcx.list(vec![y]));
    let (a, _) = canonicalize_goal(t.tcx, &t.inf, g(x0, y0));
    let (b, _) = canonicalize_goal(t.tcx, &t.inf, g(x0, y1));
    assert_ne!(a, b);
    assert_eq!(b.vars, vec![CanonicalVarKind::Ty(Universe(0)), CanonicalVarKind::Ty(u1)]);
    // And instantiating gives variables in those universes.
    let (_, fresh) = instantiate_goal(t.tcx, &mut t.inf, &b);
    assert_eq!(t.inf.universe_of(fresh[1]), u1);
    assert_eq!(t.inf.universe_of(fresh[0]), Universe(0));
}

#[test]
fn keys_hash_consistently() {
    let mut t = Toy::new("");
    let mut set = HashSet::new();
    for s in ["?0: Tr<?1>", "?4: Tr<?2>", "?0: Tr<?0>", "u8: Tr<?0>", "u8: Tr<?1>", "u8: Tr<u8>"] {
        set.insert(canon(&mut t, s).0);
    }
    assert_eq!(set.len(), 4);
}

#[test]
fn instantiate_then_canonicalize_is_the_identity() {
    let mut t = Toy::new("");
    for s in ["?0: Tr<?1>", "(?0, [?1], &?0): Tr<Vec<?2>>", "Vec<Vec<?0>>: Debug", "u8: Tr", "$0: Tr<?1>"] {
        let (c, _) = canon(&mut t, s);
        let (g, fresh) = instantiate_goal(t.tcx, &mut t.inf, &c);
        assert_eq!(fresh.len(), c.vars.len());
        let (c2, orig2) = canonicalize_goal(t.tcx, &t.inf, g);
        assert_eq!(c, c2, "{s}");
        assert_eq!(orig2, fresh);
    }
}

#[test]
fn projection_goals_number_alias_then_term() {
    let mut t = Toy::new("");
    let (x, y) = (t.parse_ty("?4"), t.parse_ty("?2"));
    let alias = AliasTy { item: crate::resolve::DefId(9), args: t.tcx.list(vec![y, x]) };
    let g = Goal::new(EnvId(0), PredKind::Projection { alias, term: x });
    let (c, orig) = canonicalize_goal(t.tcx, &t.inf, g);
    let PredKind::Projection { alias, term } = c.goal.pred else { panic!() };
    let args: Vec<_> = t.tcx.tys(alias.args).iter().map(|&a| t.tcx.kind(a)).collect();
    assert_eq!(args, vec![TyKind::Infer(0), TyKind::Infer(1)]);
    assert_eq!(t.tcx.kind(term), TyKind::Infer(1));
    assert_eq!(orig, vec![y, x]);
}

#[test]
fn other_predicates_canonicalize_their_types() {
    let mut t = Toy::new("");
    let (x, y) = (t.parse_ty("?3"), t.parse_ty("?3"));
    let z = t.parse_ty("?8");
    for p in [PredKind::WellFormed(x), PredKind::Subtype(x, z), PredKind::Coerce(y, z), PredKind::AliasRelate { a: x, b: z, dir: Dir::Sub }] {
        let (c, orig) = canonicalize_goal(t.tcx, &t.inf, Goal::new(EnvId(0), p));
        assert!(orig.len() >= 1);
        assert_eq!(c.vars.len(), orig.len());
    }
}

#[test]
fn response_round_trip_binds_the_original() {
    // `?x := Vec<?z>` with `?z` new: the guide's step 4.
    let mut t = Toy::new("");
    let x = t.parse_ty("?0");
    let vec_z = t.parse_ty("Vec<?50>");
    // Make the response's own variable a bound one by hand: `Vec<Infer(0)>`.
    let vec_b = {
        let b = t.tcx.mk(TyKind::Infer(0));
        let TyKind::Adt(d, _) = t.tcx.kind(vec_z) else { panic!() };
        t.tcx.mk(TyKind::Adt(d, t.tcx.list(vec![b])))
    };
    let cr = CanonicalResponse { resp: Response::Ok(Solution { certainty: Certainty::Yes, var_values: vec![(0, vec_b)], nested: vec![] }), vars: vec![CanonicalVarKind::Ty(Universe(0))] };
    let r = instantiate_response(t.tcx, &mut t.inf, &[x], &cr).unwrap();
    assert!(r.is_yes());
    let shown = t.inf.resolve(x);
    let TyKind::Adt(_, args) = t.tcx.kind(shown) else { panic!("{:?}", t.tcx.kind(shown)) };
    let inner = t.tcx.tys(args)[0];
    assert!(t.inf.var_of(inner).is_some(), "a fresh, unresolved variable");
    assert_ne!(t.inf.var_of(inner), Some(0));
}

#[test]
fn response_conflicting_with_the_original_fails() {
    let mut t = Toy::new("");
    let (x, u8t) = (t.parse_ty("?0"), t.parse_ty("u8"));
    t.inf.unify(x, u8t).unwrap();
    let cr = CanonicalResponse { resp: Response::Ok(Solution { certainty: Certainty::Yes, var_values: vec![(0, t.parse_ty("bool"))], nested: vec![] }), vars: vec![] };
    assert_eq!(instantiate_response(t.tcx, &mut t.inf, &[x], &cr), Err(NoSolution));
    // Nothing changed.
    assert_eq!(t.inf.resolve(x), u8t);
}

#[test]
fn canonicalize_response_drops_unconstrained_variables() {
    let mut t = Toy::new("");
    let (x, y) = (t.parse_ty("?0"), t.parse_ty("?1"));
    let u8t = t.parse_ty("u8");
    t.inf.unify(y, u8t).unwrap();
    let cr = canonicalize_response(t.tcx, &t.inf, &[x, y], &Response::yes());
    let Response::Ok(s) = &cr.resp else { panic!() };
    // `?x` is untouched: no entry, no bound variable. `?y := u8`.
    assert_eq!(s.var_values, vec![(1, u8t)]);
    assert!(cr.vars.is_empty());
    // An untouched answer is equal to the bare `Yes`.
    let cr = canonicalize_response(t.tcx, &t.inf, &[x], &Response::yes());
    assert_eq!(cr, CanonicalResponse::new(Response::yes()));
}

#[test]
fn canonicalize_response_keeps_aliasing() {
    let mut t = Toy::new("");
    let (x, y) = (t.parse_ty("?0"), t.parse_ty("?1"));
    t.inf.unify(x, y).unwrap();
    let cr = canonicalize_response(t.tcx, &t.inf, &[x, y], &Response::yes());
    let Response::Ok(s) = &cr.resp else { panic!() };
    assert_eq!(s.var_values.len(), 2);
    assert_eq!(s.var_values[0].1, s.var_values[1].1);
    assert_eq!(cr.vars.len(), 1);
    // Into a fresh context: two originals become equal, without new variables.
    let (a, b) = (t.inf.fresh_ty(Universe(0)), t.inf.fresh_ty(Universe(0)));
    instantiate_response(t.tcx, &mut t.inf, &[a, b], &cr).unwrap();
    assert_eq!(t.inf.resolve(a), t.inf.resolve(b));
    // A response can also force two originals already apart to clash.
    let (c, d) = (t.parse_ty("u8"), t.parse_ty("bool"));
    assert_eq!(instantiate_response(t.tcx, &mut t.inf, &[c, d], &cr), Err(NoSolution));
}

#[test]
fn no_is_its_own_canonical_response() {
    let mut t = Toy::new("");
    let cr = canonicalize_response(t.tcx, &t.inf, &[], &Response::No);
    assert_eq!(cr.resp, Response::No);
    assert_eq!(instantiate_response(t.tcx, &mut t.inf, &[], &cr), Ok(Response::No));
}

#[test]
fn nested_goals_round_trip_through_a_response() {
    let mut t = Toy::new("");
    let (x, z) = (t.parse_ty("?0"), t.parse_ty("?1"));
    let env = EnvId(0);
    let tr = crate::resolve::DefId(3);
    let nested = Goal::trait_goal(env, z, tr, t.tcx.list(vec![x]));
    let resp = Response::Ok(Solution { certainty: Certainty::Maybe(MaybeCause::Ambiguity), var_values: vec![], nested: vec![nested] });
    let cr = canonicalize_response(t.tcx, &t.inf, &[x], &resp);
    // `?x` (0) is in the nested goal once, so it is kept, and `?z` becomes a bound variable.
    assert_eq!(cr.vars.len(), 2);
    let (a, z2) = (t.inf.fresh_ty(Universe(0)), ());
    let _ = z2;
    let Response::Ok(s) = instantiate_response(t.tcx, &mut t.inf, &[a], &cr).unwrap() else { panic!() };
    assert_eq!(s.certainty, Certainty::Maybe(MaybeCause::Ambiguity));
    assert_eq!(s.nested.len(), 1);
    let PredKind::Trait { self_ty, args, .. } = s.nested[0].pred else { panic!() };
    // The nested goal is over the caller's variable `a`, and a new one.
    assert_eq!(t.tcx.tys(args)[0], a);
    assert_ne!(self_ty, a);
    assert!(t.inf.var_of(self_ty).is_some());
}

#[test]
fn ground_goals_have_no_variables() {
    let mut t = Toy::new("");
    let (c, orig) = canon(&mut t, "Vec<u8>: Tr<(bool, u16)>");
    assert!(c.vars.is_empty() && orig.is_empty());
}
