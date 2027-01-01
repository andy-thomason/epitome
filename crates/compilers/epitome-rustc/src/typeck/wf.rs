//! E0277 for types that must have a size known at compile time: fields,
//! statics, constants, parameters, return types, and the arguments of
//! type parameters not declared `?Sized`.

use crate::hash::{FastMap, FastSet};
use crate::ast::{Ast, Kind, NodeId};
use crate::error::ErrorKind;
use crate::resolve::{DefId, DefKind};
use super::{Index, Solver};
use super::obligations::bounds_at;
use crate::ty::collect::subst;
use crate::ty::lower::{Env, is_type};
use crate::ty::{AdtKind, ParamId, Pred, Ty, TyCtxt, TyKind};

/// Whether parameter `p` is declared `?Sized`, where it is or in its
/// owner's `where` clause.
pub(crate) fn relaxed(tcx: &TyCtxt, env: &Env, p: ParamId) -> bool {
    let def = &tcx.params[p.0 as usize];
    let (k, f, node) = def.at;
    // A trait's `Self` has no size unless a bound gives it one.
    if def.name == "Self" {
        return true;
    }
    let ast = env.ast(k, f);
    // `?Sized`, or one of the weaker bounds that stand in its place on a
    // trait's parameter (`PartialEq<Rhs: PointeeSized>`).
    if writes_maybe(ast, node)
        || env.r.defs[def.owner.0 as usize].kind == crate::resolve::DefKind::Trait && ast.text(node).contains("PointeeSized")
    {
        return true;
    }
    let (k, f, owner) = env.at_of(def.owner);
    let ast = env.ast(k, f);
    ast.children(owner).iter().filter(|&&c| ast.kind(c) == Kind::WhereClause).any(|&w| {
        ast.children(w)
            .iter()
            .any(|&pred| ast.children(pred).first().is_some_and(|&t| ast.text(t).trim() == def.name) && writes_maybe(ast, pred))
    })
}

/// Whether a `?Trait` bound is written under `n`.
fn writes_maybe(ast: &Ast, n: NodeId) -> bool {
    let mut stack = vec![n];
    while let Some(c) = stack.pop() {
        if ast.kind(c) == Kind::TraitBound && ast.children(c).first().is_some_and(|&o| ast.kind(o) == Kind::Op && ast.token(o).0 == "?") {
            return true;
        }
        stack.extend(ast.children(c).iter().copied());
    }
    false
}

/// Whether trait `tr` is `Sized` or has it as a supertrait.
pub(super) fn implies_sized(tcx: &TyCtxt, tr: DefId, depth: u32) -> bool {
    tcx.lang.get("sized") == Some(&tr)
        || depth < 8 && tcx.traits.get(&tr).is_some_and(|t| t.supertraits.iter().any(|s| implies_sized(tcx, s.def, depth + 1)))
}

/// Whether `t`, in item `context`, certainly has no size known at compile
/// time. (`Self` of a trait and projections are not judged.)
pub(super) fn is_unsized(tcx: &TyCtxt, env: &Env, context: DefId, t: Ty, depth: u32) -> bool {
    // (`where Self: Sized` on an impl for `dyn Tr`: said, if not so.)
    if depth > 8 || said_sized(tcx, context, t) {
        return false;
    }
    match tcx.kind(t) {
        TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_) | TyKind::Foreign(_) => true,
        TyKind::Opaque(o, _) => tcx.opaque(o).maybe_sized,
        TyKind::Tuple(l) => tcx.tys(l).last().is_some_and(|&x| is_unsized(tcx, env, context, x, depth + 1)),
        TyKind::Adt(d, l) => {
            let Some(adt) = tcx.adts.get(&d).filter(|a| a.kind == AdtKind::Struct) else { return false };
            let Some(f) = adt.variants.first().and_then(|v| v.fields.last()) else { return false };
            let ft = subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
            is_unsized(tcx, env, context, ft, depth + 1)
        }
        TyKind::Param(p) => {
            if tcx.params[p.0 as usize].name == "Self" || !relaxed(tcx, env, p) {
                return false;
            }
            true
        }
        // An associated type declared `type T: ?Sized;`, of a parameter.
        TyKind::Projection(a, l) => {
            // (Of a parameter: of a type whose impl is missing, what it is is not known.)
            if !tcx.tys(l).first().is_some_and(|&x| matches!(tcx.kind(x), TyKind::Param(_))) {
                return false;
            }
            let (k, f, node) = env.at_of(a);
            env.r.defs[a.0 as usize].kind == crate::resolve::DefKind::AssocType && writes_maybe(env.ast(k, f), node)
        }
        _ => false,
    }
}

/// Whether item `context`, or one around it, bounds `t` by `Sized`.
pub(super) fn said_sized(tcx: &TyCtxt, context: DefId, t: Ty) -> bool {
    let mut o = Some(context);
    while let Some(x) = o {
        if tcx.predicates[x.0 as usize].iter().any(|q| matches!(q, Pred::Trait(s, tr) if *s == t && implies_sized(tcx, tr.def, 0))) {
            return true;
        }
        o = tcx.generics[x.0 as usize].parent;
    }
    false
}

/// Whether argument `t` for parameter `p` lacks the size `p` asks for.
pub(super) fn bad_argument(tcx: &TyCtxt, env: &Env, context: DefId, p: ParamId, t: Ty) -> bool {
    !tcx.params[p.0 as usize].is_const && (is_unsized(tcx, env, context, t, 0) || open_self(tcx, context, t)) && !takes_unsized(tcx, env, p, matches!(tcx.kind(t), TyKind::Foreign(_)))
}

/// Whether parameter `p` takes a type with no size: also one declared
/// `PointeeSized` or `MetaSized` (`PhantomData<T>`).
///
/// `pointee_only`: for an extern type, which has not even a size to be
/// known at run time, only `PointeeSized` will do (`?Sized` implies
/// `MetaSized`).
fn takes_unsized(tcx: &TyCtxt, env: &Env, p: ParamId, pointee_only: bool) -> bool {
    let (k, f, node) = tcx.params[p.0 as usize].at;
    let ast = env.ast(k, f);
    // (A bound the parameter is given by an alias's, `where (): Alias<T>`, says it has a size.)
    let owner_def = tcx.params[p.0 as usize].owner;
    if !pointee_only
        && tcx.predicates[owner_def.0 as usize].iter().any(|q| matches!(q, Pred::Trait(_, tr) if env.r.defs[tr.def.0 as usize].kind == crate::resolve::DefKind::TraitAlias))
        && tcx.predicates[owner_def.0 as usize].iter().any(|q| matches!(q, Pred::Trait(t, tr) if tcx.lang.get("sized") == Some(&tr.def) && matches!(tcx.kind(*t), TyKind::Param(x) if x == p)))
    {
        return false;
    }
    let weaker = |text: String| ["PointeeSized", "MetaSized"].iter().any(|b| text.contains(b) && (!pointee_only || *b == "PointeeSized"));
    if tcx.params[p.0 as usize].name == "Self" && pointee_only {
        return true;
    }
    if (!pointee_only && relaxed(tcx, env, p)) || ast.kind(node) == Kind::TypeParam && weaker(ast.text(node)) {
        return true;
    }
    // (Or in the `where` clause: `where U: PointeeSized`.)
    let def = &tcx.params[p.0 as usize];
    let (k, f, owner) = env.at_of(def.owner);
    let ast = env.ast(k, f);
    ast.children(owner).iter().filter(|&&c| ast.kind(c) == Kind::WhereClause).any(|&w| {
        ast.children(w)
            .iter()
            .any(|&pred| ast.children(pred).first().is_some_and(|&t| ast.text(t).trim() == def.name) && weaker(ast.text(pred)))
    })
}

/// Whether `t` is a trait's `Self`, with nothing in item `context` saying
/// it has a size.
fn open_self(tcx: &TyCtxt, context: DefId, t: Ty) -> bool {
    matches!(tcx.kind(t), TyKind::Param(p) if tcx.params[p.0 as usize].name == "Self" && tcx.traits.contains_key(&tcx.params[p.0 as usize].owner))
        && !said_sized(tcx, context, t)
}

/// Whether `t` is a function pointer returning what has no size.
pub(super) fn returns_unsized(tcx: &TyCtxt, env: &Env, context: DefId, t: Ty) -> bool {
    matches!(tcx.kind(t), TyKind::FnPtr(s) if is_unsized(tcx, env, context, tcx.sig_of(s).output, 0))
}

/// How many places in the type `t` need a size and are given a type
/// without one.
pub(super) fn violations(tcx: &TyCtxt, env: &Env, context: DefId, t: Ty) -> usize {
    let inner = |x: Ty| violations(tcx, env, context, x);
    let needs = |x: Ty| usize::from(is_unsized(tcx, env, context, x, 0));
    match tcx.kind(t) {
        TyKind::Adt(d, l) => {
            let args = tcx.tys(l);
            let params = tcx.all_params(d);
            let own = if params.len() == args.len() {
                params.iter().zip(&args).filter(|&(&p, &a)| bad_argument(tcx, env, context, p, a)).count()
            } else {
                0
            };
            own + args.into_iter().map(inner).sum::<usize>()
        }
        TyKind::Slice(x) | TyKind::Array(x, _) => needs(x) + inner(x),
        TyKind::Tuple(l) => {
            let v = tcx.tys(l);
            let n = v.len();
            v.iter().take(n.saturating_sub(1)).map(|&x| needs(x)).sum::<usize>() + v.into_iter().map(inner).sum::<usize>()
        }
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) => inner(x),
        TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().map(|r| tcx.tys(r.args).into_iter().map(inner).sum::<usize>()).sum(),
        _ => 0,
    }
}

/// Whether crate `k` allows unsized parameters and locals.
pub(super) fn unsized_locals_allowed(env: &Env, k: u32) -> bool {
    let c = &env.crates[k as usize];
    c.files.iter().any(|f| {
        let ast = &f.ast;
        (0..ast.nodes.len() as u32)
            .map(NodeId)
            .filter(|&n| ast.kind(n) == Kind::InnerAttribute)
            .any(|n| ast.text(n).contains("unsized_fn_params") || ast.text(n).contains("unsized_locals"))
    })
}

fn kids(ast: &Ast, n: NodeId, of: impl Fn(Kind) -> bool) -> Vec<NodeId> {
    ast.children(n).iter().copied().filter(|&c| of(ast.kind(c))).collect()
}

/// The types naming a definition, with its arguments, anywhere in `t`.
pub(super) fn named(tcx: &TyCtxt, t: Ty, out: &mut Vec<(DefId, Vec<Ty>)>) {
    match tcx.kind(t) {
        TyKind::Adt(d, l) => {
            let args = tcx.tys(l);
            for &a in &args {
                named(tcx, a, out);
            }
            out.push((d, args.to_vec()));
        }
        TyKind::Tuple(l) => tcx.tys(l).into_iter().for_each(|x| named(tcx, x, out)),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => named(tcx, x, out),
        // An associated type with parameters of its own (`<S as D>::P<String>`):
        // their bounds hold of what is given.
        TyKind::Projection(a, l) => {
            let args = tcx.tys(l);
            for &x in &args {
                named(tcx, x, out);
            }
            let own = tcx.generics[a.0 as usize].own.len();
            if own > 0 && tcx.all_params(a).len() == args.len() {
                out.push((a, args.to_vec()));
            }
        }
        TyKind::FnPtr(s) => {
            let s = tcx.sig_of(s);
            tcx.tys(s.inputs).into_iter().for_each(|x| named(tcx, x, out));
            named(tcx, s.output, out);
        }
        TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().for_each(|r| tcx.tys(r.args).into_iter().for_each(|x| named(tcx, x, out))),
        _ => {}
    }
}

/// The type aliases an `impl Trait` in `t` stands for, with their arguments.
fn alias_uses(tcx: &TyCtxt, env: &Env, t: Ty, out: &mut Vec<(DefId, Vec<Ty>)>) {
    match tcx.kind(t) {
        TyKind::Opaque(o, l) => {
            let owner = tcx.opaque(o).owner;
            if env.r.defs[owner.0 as usize].kind == DefKind::TypeAlias {
                out.push((owner, tcx.tys(l).to_vec()));
            }
        }
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => alias_uses(tcx, env, x, out),
        TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().for_each(|x| alias_uses(tcx, env, x, out)),
        _ => {}
    }
}

/// The `impl Trait` types in `t`.
fn opaques_in(tcx: &TyCtxt, t: Ty, out: &mut Vec<crate::ty::OpaqueId>) {
    match tcx.kind(t) {
        TyKind::Opaque(o, _) => out.push(o),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => opaques_in(tcx, x, out),
        TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().for_each(|x| opaques_in(tcx, x, out)),
        _ => {}
    }
}

/// Whether `t` is, or refers to, an `impl Trait` or a projection.
fn unfollowed(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Opaque(..) | TyKind::Projection(..) => true,
        TyKind::Param(p) => tcx.params[p.0 as usize].name == "impl",
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => unfollowed(tcx, x),
        TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| unfollowed(tcx, x)),
        _ => false,
    }
}

/// Whether `t` is, or refers to, an `impl Trait` (a projection is followed through its arguments).
fn opaque_inside(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Opaque(..) => true,
        TyKind::Param(p) => tcx.params[p.0 as usize].name == "impl",
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => opaque_inside(tcx, x),
        TyKind::Adt(_, l) | TyKind::Tuple(l) | TyKind::Projection(_, l) => tcx.tys(l).into_iter().any(|x| opaque_inside(tcx, x)),
        _ => false,
    }
}

/// `X: Trait` for each `<X as Trait<..>>::Assoc` anywhere in `t`.
pub(super) fn projections(tcx: &TyCtxt, env: &Env, t: Ty, out: &mut Vec<(Ty, DefId, Vec<Ty>)>) {
    let mut each = |l: crate::ty::List| tcx.tys(l).into_iter().for_each(|x| projections(tcx, env, x, out));
    match tcx.kind(t) {
        TyKind::Adt(_, l) | TyKind::Tuple(l) => each(l),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => projections(tcx, env, x, out),
        TyKind::FnPtr(s) => {
            let s = tcx.sig_of(s);
            tcx.tys(s.inputs).into_iter().for_each(|x| projections(tcx, env, x, out));
            projections(tcx, env, s.output, out);
        }
        // `dyn for<'a> Tr<<() as Other<'a>>::Ty>`: the arguments of its traits.
        TyKind::Dyn(d) => {
            for tr in tcx.dyn_of(d).traits {
                for x in tcx.tys(tr.args) {
                    projections(tcx, env, x, out);
                }
                for (_, b) in &tr.bindings {
                    projections(tcx, env, *b, out);
                }
            }
        }
        TyKind::Projection(a, l) => {
            each(l);
            let Some(tr) = tcx.generics[a.0 as usize].parent.filter(|&p| env.r.defs[p.0 as usize].kind == DefKind::Trait) else { return };
            let args = tcx.tys(l);
            let n = tcx.all_params(tr).len();
            // (Not of an `impl Trait` or another projection, whose own
            // bounds are not all followed.)
            // (A projection as the self type is judged by what its associated type declares: `type_bounds`.)
            let followed = n >= 1 && args.len() >= n && match tcx.kind(args[0]) {
                TyKind::Projection(..) => !opaque_inside(tcx, args[0]),
                _ => !unfollowed(tcx, args[0]),
            };
            if n >= 1 && args.len() >= n && followed {
                out.push((args[0], tr, args[1..n].to_vec()));
            }
        }
        _ => {}
    }
}

/// The self types of the associated types in `t` that say `where Self: Sized`: they are for
/// types with a size only.
fn sized_projections(tcx: &TyCtxt, env: &Env, t: Ty, out: &mut Vec<Ty>) {
    let mut each = |l: crate::ty::List| tcx.tys(l).into_iter().for_each(|x| sized_projections(tcx, env, x, out));
    match tcx.kind(t) {
        TyKind::Adt(_, l) | TyKind::Tuple(l) => each(l),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => sized_projections(tcx, env, x, out),
        TyKind::Projection(a, l) => {
            each(l);
            let Some(&first) = tcx.tys(l).first() else { return };
            let (k, f, node) = env.at_of(a);
            let toks: Vec<&str> = env.ast(k, f).tokens_of(node).iter().map(|t| t.0).take_while(|&t| t != "=" && t != ";").collect();
            if env.r.defs[a.0 as usize].kind == DefKind::AssocType && toks.windows(3).any(|w| w == ["Self", ":", "Sized"]) && !unfollowed(tcx, first) {
                out.push(first);
            }
        }
        _ => {}
    }
}

/// A bound an item must satisfy: where it is written, in which item, and
/// `ty: Trait<args>`.
struct Bound {
    at: (u32, u32, NodeId),
    owner: DefId,
    ty: Ty,
    tr: DefId,
    args: Vec<Ty>,
    why: ErrorKind,
    /// Judged with nothing assumed (a bound of the item's own that names no parameter).
    bare: bool,
}

/// The `where` clauses of definition `d` at `args`, as bounds of `owner`
/// written at `at`.
fn bounds_of(tcx: &TyCtxt, at: (u32, u32, NodeId), owner: DefId, d: DefId, args: &[Ty], out: &mut Vec<Bound>) {
    for (ty, tr, args) in bounds_at(tcx, d, &tcx.all_params(d), args) {
        out.push(Bound { at, owner, ty, tr, args, why: ErrorKind::TraitNotImplemented, bare: false });
    }
}

/// What each impl of a trait must satisfy: the trait's `where` clauses
/// and supertraits, and the bounds of its associated types. A bound on an
/// associated type is reported at the type the impl gives it.
fn impl_bounds(tcx: &TyCtxt, env: &Env, out: &mut Vec<Bound>) {
    let mut assoc_types: FastMap<DefId, Vec<DefId>> = FastMap::default();
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.kind == DefKind::AssocType
            && let Some(p) = tcx.generics[d.0 as usize].parent
        {
            assoc_types.entry(p).or_default().push(d);
        }
    }
    for i in &tcx.impls {
        // An inherent impl's self type must be well formed (`impl<T> Foo<T>`
        // where `Foo<T: Trait>`).
        if i.trait_ref.is_none() && !i.negative {
            let (k, f, node) = env.at_of(i.def);
            let ast = env.ast(k, f);
            if !kids(ast, node, |k| k == Kind::Attribute).iter().any(|&a| ast.text(a).contains("automatically_derived"))
                && let Some(n) = kids(ast, node, is_type).pop()
            {
                let mut types = Vec::new();
                named(tcx, i.self_ty, &mut types);
                for (d, a) in types {
                    bounds_of(tcx, (k, f, n), i.def, d, &a, out);
                }
            }
            continue;
        }
        let Some(tr) = i.trait_ref.as_ref().filter(|_| !i.negative) else { continue };
        let (k, f, node) = env.at_of(i.def);
        let ast = env.ast(k, f);
        let Some(n) = kids(ast, node, is_type).pop() else { continue };
        let mut args = vec![i.self_ty];
        args.extend(tcx.tys(tr.args));
        let params = tcx.all_params(tr.def);
        if params.len() != args.len() {
            continue;
        }
        // The types the header names must be well formed.
        let mut types = Vec::new();
        args.iter().for_each(|&a| named(tcx, a, &mut types));
        for (d, a) in types {
            bounds_of(tcx, (k, f, n), i.def, d, &a, out);
        }
        // `<X as Trait>::A` in the header needs `X: Trait`.
        let mut projected = Vec::new();
        args.iter().for_each(|&a| projections(tcx, env, a, &mut projected));
        for (ty, tr, a) in projected {
            out.push(Bound { at: (k, f, n), owner: i.def, ty, tr, args: a, why: ErrorKind::TraitNotImplemented, bare: false });
        }
        // A projection a `where` clause of the impl names needs its trait too.
        let mut clause_projected = Vec::new();
        for p in &tcx.predicates[i.def.0 as usize] {
            if let Pred::Trait(t, b) = p {
                projections(tcx, env, *t, &mut clause_projected);
                tcx.tys(b.args).into_iter().for_each(|a| projections(tcx, env, a, &mut clause_projected));
            }
            if let Pred::Projection(_, _, l, v) = p {
                projections(tcx, env, *v, &mut clause_projected);
                tcx.tys(*l).into_iter().for_each(|a| projections(tcx, env, a, &mut clause_projected));
            }
        }
        for (ty, tr, a) in clause_projected {
            out.push(Bound { at: (k, f, n), owner: i.def, ty, tr, args: a, why: ErrorKind::TraitNotImplemented, bare: false });
        }
        let s = |t: Ty| subst(tcx, t, &params, &args);
        // `Reborrow` of a struct: each field is `&mut`, `Copy`, or itself `Reborrow`.
        if tcx.lang.get("reborrow") == Some(&tr.def)
            && let TyKind::Adt(d, l) = tcx.kind(i.self_ty)
            && let Some(adt) = tcx.adts.get(&d)
            && let Some(&copy) = tcx.lang.get("copy")
        {
            let dp = tcx.all_params(d);
            let da = tcx.tys(l);
            if dp.len() == da.len() {
                let (dk, df, dn) = env.at_of(d);
                let dast = env.ast(dk, df);
                let nodes: Vec<NodeId> = if env.r.defs[d.0 as usize].kind == DefKind::Enum {
                    dast.children(dn).iter().copied().filter(|&c| dast.kind(c) == Kind::Variant).collect()
                } else {
                    vec![dn]
                };
                let fnodes: Vec<NodeId> = nodes
                    .iter()
                    .flat_map(|&v| dast.children(v).iter().copied().filter(|&c| matches!(dast.kind(c), Kind::NamedFields | Kind::TupleFields)).collect::<Vec<_>>())
                    .flat_map(|x| dast.children(x).iter().copied().filter(|&c| matches!(dast.kind(c), Kind::FieldDef | Kind::TupleField)).collect::<Vec<_>>())
                    .collect();
                let total = adt.variants.iter().map(|v| v.fields.len()).sum::<usize>();
                for (fi, fld) in adt.variants.iter().flat_map(|v| &v.fields).enumerate() {
                    let ft = subst(tcx, fld.ty, &dp, &da);
                    let ok = match tcx.kind(ft) {
                        TyKind::Ref(m, _) => m == crate::ty::Mutbl::Mut,
                        TyKind::Adt(fd, _) => tcx.impls.iter().any(|x| !x.negative && x.trait_ref.as_ref().is_some_and(|y| y.def == tr.def) && matches!(tcx.kind(x.self_ty), TyKind::Adt(z, _) if z == fd)),
                        TyKind::Param(_) | TyKind::Projection(..) | TyKind::Error | TyKind::Infer(_) | TyKind::Opaque(..) => true,
                        _ => false,
                    };
                    // (An `Adt` with no `Reborrow` impl may still be `Copy`: the bound is judged.)
                    if ok {
                        continue;
                    }
                    let at = if fnodes.len() == total && dk == k && df == f { (dk, df, fnodes[fi]) } else { (k, f, n) };
                    out.push(Bound { at, owner: i.def, ty: ft, tr: copy, args: Vec::new(), why: ErrorKind::TraitNotImplemented, bare: false });
                }
            }
        }
        // The type this impl gives each associated type, and where.
        let given: Vec<(DefId, Ty, (u32, u32, NodeId))> = assoc_types
            .get(&tr.def)
            .into_iter()
            .flatten()
            .filter_map(|&a| {
                let name = env.r.defs[a.0 as usize].name;
                let item = *assoc_types.get(&i.def)?.iter().find(|x| env.r.defs[x.0 as usize].name == name)?;
                let (k, f, node) = env.at_of(item);
                let n = kids(env.ast(k, f), node, is_type).pop()?;
                Some((a, tcx.type_of(item)?, (k, f, n)))
            })
            .collect();
        let anchor = |t: Ty| match tcx.kind(t) {
            TyKind::Projection(a, _) => given.iter().find(|g| g.0 == a).map(|g| g.2),
            _ => None,
        };
        // (The supertraits of a derived `ConstParamTy_` are said at the type's name.)
        let sup_at = match tcx.kind(i.self_ty) {
            TyKind::Adt(a, _) if tcx.lang.get("const_param_ty") == Some(&tr.def) && kids(ast, node, |k| k == Kind::Attribute).iter().any(|&x| ast.text(x).contains("automatically_derived")) && env.r.defs[a.0 as usize].krate == k && env.r.defs[a.0 as usize].file == f => {
                let (_, _, an) = env.at_of(a);
                ast.child(an, Kind::Name).map_or((k, f, n), |nm| (k, f, nm))
            }
            _ => (k, f, n),
        };
        let mut here = 0u32;
        for p in &tcx.predicates[tr.def.0 as usize] {
            let Pred::Trait(t, b) = p else { continue };
            // (A bound written with the wrong count of arguments, E0107, is no bound to meet.)
            if tcx.all_params(b.def).len() != 1 + tcx.tys(b.args).len() && tcx.generics[b.def.0 as usize].defaults.iter().all(Option::is_none) {
                continue;
            }
            let found = anchor(*t);
            let at = found.unwrap_or(sup_at);
            let targs = tcx.tys(b.args).into_iter().map(s).collect();
            // (Each one unmet at the impl itself is an error of its own.)
            let why = if found.is_none() && here > 0 { ErrorKind::TraitAlsoNotImplemented(here) } else { ErrorKind::TraitNotImplemented };
            here += found.is_none() as u32;
            out.push(Bound { at, owner: i.def, ty: s(*t), tr: b.def, args: targs, why, bare: false });
        }
        for (si, sup) in tcx.traits.get(&tr.def).into_iter().flat_map(|t| &t.supertraits).enumerate() {
            let targs: Vec<Ty> = tcx.tys(sup.args).into_iter().map(s).collect();
            // (A supertrait written with the wrong count of arguments, E0107, is no bound to meet.)
            if tcx.all_params(sup.def).len() != 1 + targs.len() && tcx.generics[sup.def.0 as usize].defaults.iter().all(Option::is_none) {
                continue;
            }
            if !tcx.predicates[tr.def.0 as usize].iter().any(|p| matches!(p, Pred::Trait(_, b) if b.def == sup.def)) {
                // (Each supertrait it lacks is an error of its own, at the one place.)
                let why = if si == 0 { ErrorKind::TraitNotImplemented } else { ErrorKind::TraitAlsoNotImplemented(si as u32) };
                out.push(Bound { at: sup_at, owner: i.def, ty: i.self_ty, tr: sup.def, args: targs.clone(), why, bare: false });
            }
            // Its own supertraits too (`Complete: Partial: Copy` wants `T: Copy`).
            let mut work = vec![(sup.def, targs, 0u8)];
            while let Some((d, a, depth)) = work.pop() {
                if depth >= 6 {
                    continue;
                }
                let mut full = vec![i.self_ty];
                full.extend(a.iter().copied());
                let ps = tcx.all_params(d);
                if ps.len() != full.len() {
                    continue;
                }
                for sup2 in tcx.traits.get(&d).into_iter().flat_map(|t| &t.supertraits) {
                    let a2: Vec<Ty> = tcx.tys(sup2.args).into_iter().map(|t| subst(tcx, t, &ps, &full)).collect();
                    out.push(Bound { at: sup_at, owner: i.def, ty: i.self_ty, tr: sup2.def, args: a2.clone(), why: ErrorKind::TraitNotImplemented, bare: false });
                    work.push((sup2.def, a2, depth + 1));
                }
            }
        }
        // `-Zexperimental-default-bounds`: a trait that does not write `?Default` has it as a supertrait.
        if let Some(name) = super::gates::default_trait_name(tcx, env.r)
            && let Some(&dt) = tcx.lang.get("default_trait1")
            && dt != tr.def
            && !super::has_param(tcx, i.self_ty)
            && !super::gates::trait_relaxes_default(env.crates, env.r, tr.def, &name)
            && {
                let td = &env.r.defs[tr.def.0 as usize];
                let tast = &env.crates[td.krate as usize].files[td.file as usize].ast;
                !tast.children(td.node).iter().any(|&c| tast.kind(c) == Kind::Keyword && tast.token(c).0 == "auto")
            }
        {
            out.push(Bound { at: sup_at, owner: i.def, ty: i.self_ty, tr: dt, args: Vec::new(), why: ErrorKind::TraitNotImplemented, bare: false });
        }
        // `type A: Bound;`, for the types given without parameters of
        // their own.
        for &(a, value, at) in &given {
            if tcx.all_params(a).len() != params.len() {
                continue;
            }
            for p in &tcx.predicates[a.0 as usize] {
                let Pred::Trait(t, b) = p else { continue };
                if !matches!(tcx.kind(*t), TyKind::Projection(x, _) if x == a) {
                    continue;
                }
                let targs = tcx.tys(b.args).into_iter().map(s).collect();
                out.push(Bound { at, owner: i.def, ty: value, tr: b.def, args: targs, why: ErrorKind::TraitNotImplemented, bare: false });
            }
        }
    }
}

/// Whether `of` is a supertrait of `tr`, however far up.
fn supertrait_of(tcx: &TyCtxt, tr: DefId, of: DefId, depth: u32) -> bool {
    depth < 8 && tcx.traits.get(&tr).is_some_and(|t| t.supertraits.iter().any(|s| s.def == of || supertrait_of(tcx, s.def, of, depth + 1)))
}

/// E0277 for the bounds no impl or assumption satisfies.
fn check_bounds<'s>(tcx: &TyCtxt<'s>, env: &Env<'_, 's>, index: &Index<'s>, mut bounds: Vec<Bound>, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    bounds.sort_by_key(|b| b.owner);
    let mut solver: Option<(DefId, Solver)> = None;
    let mut failed: Vec<((u32, u32, NodeId), Ty, DefId, Vec<Ty>, ErrorKind)> = Vec::new();
    for b in bounds {
        let known = |t: Ty| !tcx.has_infer(t) && !tcx.has_error(t);
        if !known(b.ty) || !b.args.iter().all(|&a| known(a)) {
            continue;
        }
        let mut fresh;
        let s = if b.bare {
            fresh = Solver::for_owner(tcx, env.r, env.crates, index, b.owner);
            fresh.cx.env_preds.clear();
            &mut fresh
        } else {
            if solver.as_ref().is_none_or(|s| s.0 != b.owner) {
                solver = Some((b.owner, Solver::for_owner(tcx, env.r, env.crates, index, b.owner)));
            }
            let Some((_, s)) = &mut solver else { continue };
            s
        };
        s.cx.reveal_defaults = true;
        let t = s.normalize(b.ty);
        let args: Vec<Ty> = b.args.iter().map(|&a| s.normalize(a)).collect();
        if s.cx.fails(t, b.tr, &args) {
            // (Each distinct bound unmet at one place is an error of its own.)
            let key = (b.at, t, b.tr, args, b.why.clone());
            if failed.iter().any(|f| *f == key) {
                continue;
            }
            // (A supertrait of one already unmet there follows from it.)
            if tcx.impls.iter().any(|x| x.def == b.owner && x.trait_ref.as_ref().is_some_and(|t| tcx.lang.get("const_param_ty") == Some(&t.def))) && failed.iter().any(|f| f.0 == b.at && f.1 == t && f.2 != b.tr && supertrait_of(tcx, f.2, b.tr, 0)) {
                continue;
            }
            let before = failed.iter().filter(|f| f.0 == b.at && f.1 == t && f.4 == ErrorKind::TraitNotImplemented).count() as u32;
            let why = if b.why == ErrorKind::TraitNotImplemented && before > 0 && env.r.defs[b.owner.0 as usize].kind != DefKind::Impl { ErrorKind::TraitAlsoNotImplemented(before) } else { b.why.clone() };
            failed.push(key);
            let why = if why == ErrorKind::TraitNotImplemented && super::obligations::only_constants_differ(tcx, t, b.tr) { ErrorKind::MismatchedTypes } else { why };
            out.push((b.at.0, b.at.1, b.at.2, why));
        }
    }
}

/// What impl headers name: the arguments of the self type and the trait.
fn impl_headers(tcx: &TyCtxt, env: &Env, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    for i in &tcx.impls {
        let (k, f, node) = env.at_of(i.def);
        let ast = env.ast(k, f);
        if kids(ast, node, |k| k == Kind::Attribute).iter().any(|&a| ast.text(a).contains("automatically_derived")) {
            continue;
        }
        let Some(n) = kids(ast, node, is_type).pop() else { continue };
        let mut bad = violations(tcx, env, i.def, i.self_ty) > 0;
        if let Some(tr) = &i.trait_ref {
            let params = tcx.all_params(tr.def);
            let args = tcx.tys(tr.args);
            if params.len() == args.len() + 1 {
                bad |= params[1..].iter().zip(&args).any(|(&p, &a)| bad_argument(tcx, env, i.def, p, a) || violations(tcx, env, i.def, a) > 0);
            }
        }
        if bad {
            out.push((k, f, n, ErrorKind::TraitNotImplemented));
        }
    }
}

/// The functions the compiler calls itself must have the signature it
/// calls them with: `#[panic_handler]`, `#[alloc_error_handler]` and
/// `#[lang = "start"]`.
fn handler_signatures(env: &Env, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    for (i, def) in env.r.defs.iter().enumerate() {
        if def.kind != DefKind::Fn || def.parent.is_none() {
            continue;
        }
        let (k, f, node) = env.at_of(DefId(i as u32));
        let ast = env.ast(k, f);
        let squeeze = |n: NodeId| ast.text(n).chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let attrs: Vec<String> = kids(ast, node, |k| k == Kind::Attribute).into_iter().map(squeeze).collect();
        let has = |a: &str| attrs.iter().any(|x| x == a);
        let (panic, alloc, start) = (has("#[panic_handler]"), has("#[alloc_error_handler]"), has("#[lang=\"start\"]"));
        if !(panic || alloc || start) {
            continue;
        }
        let Some(name) = ast.child(node, Kind::Name) else { continue };
        let params: Vec<NodeId> = ast.child(node, Kind::Params).map(|p| kids(ast, p, |k| k == Kind::Param)).unwrap_or_default();
        let types: Vec<String> = params.iter().filter_map(|&p| kids(ast, p, is_type).pop()).map(squeeze).collect();
        let result = ast.child(node, Kind::RetType).and_then(|r| kids(ast, r, is_type).pop());
        let ret = result.map(squeeze).unwrap_or_default();
        let mut wrong = |n: NodeId, why: ErrorKind| out.push((k, f, n, why));
        if panic {
            let info = |t: &String| t.starts_with('&') && !t.starts_with("&mut") && t.contains("PanicInfo") && !t.contains("'static");
            if types.len() != 1 || !info(&types[0]) || ret != "!" {
                wrong(name, ErrorKind::MismatchedTypes);
            }
        } else if alloc {
            if types.len() != 1 {
                wrong(name, ErrorKind::WrongArgCount);
                continue;
            }
            if !types[0].ends_with("Layout") || types[0].starts_with('&') {
                wrong(name, ErrorKind::MismatchedTypes);
            }
            if ret != "!" {
                wrong(params[0], ErrorKind::MismatchedTypes);
            }
        } else {
            let main = types.first().is_some_and(|t| t.starts_with("fn()->") && !t[6..].starts_with(['u', 'i']));
            if types.len() != 4 || !main || types[1..] != ["isize", "*const*constu8", "u8"] || ret != "isize" {
                wrong(name, ErrorKind::MismatchedTypes);
            }
        }
    }
}

/// The errors in the items of every crate, by where they are.
/// `#[repr(packed)]` on `item`.
fn is_packed(ast: &Ast, item: NodeId) -> bool {
    kids(ast, item, |k| k == Kind::Attribute).into_iter().any(|a| {
        let t = ast.text(a);
        t.contains("repr") && t.contains("packed")
    })
}

/// The types written in `where` clauses must be well formed, and so must
/// the arguments a trait gives its supertraits.
fn clauses<'s>(tcx: &TyCtxt<'s>, env: &Env<'_, 's>, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.parent.is_none() || !matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::Struct | DefKind::Enum | DefKind::Trait | DefKind::TypeAlias | DefKind::Const | DefKind::AssocConst) {
            continue;
        }
        let (k, f, node) = env.at_of(d);
        let ast = env.ast(k, f);
        let written = ast.child(node, Kind::WhereClause).map(|w| kids(ast, w, |k| k == Kind::WherePredicate)).unwrap_or_default();
        // `where Dst: From<Self>`: the arguments of a written bound need the size their trait asks.
        if matches!(def.kind, DefKind::Fn | DefKind::AssocFn) {
            let bad = tcx.predicates[i]
                .iter()
                .filter(|p| match p {
                    Pred::Trait(_, b) => {
                        let params = tcx.all_params(b.def);
                        let args = tcx.tys(b.args);
                        params.len() == args.len() + 1 && params[1..].iter().zip(&args).any(|(&p, &a)| bad_argument(tcx, env, d, p, a))
                    }
                    _ => false,
                })
                .count();
            for &pred in written.iter().filter(|&&p| ast.text(p).contains("Self")).take(bad) {
                out.push((k, f, pred, ErrorKind::TraitNotImplemented));
            }
        }
        for pred in written {
            let Some(n) = kids(ast, pred, is_type).first().copied() else { continue };
            // (A binder's variables are not in scope here.)
            if ast.child(pred, Kind::ForLifetimes).is_some() || ast.child(n, Kind::Path).is_some_and(|p| ast.child(p, Kind::QSelf).is_some()) {
                continue;
            }
            let mut l = crate::ty::lower::Lower { tcx, env, expanding: FastSet::default(), impl_self: None, holes: false, k, file: f, owner: d, failed: false };
            let t = l.ty(n);
            if !l.failed && violations(tcx, env, d, t) > 0 {
                out.push((k, f, n, ErrorKind::TraitNotImplemented));
            }
        }
        let Some(tr) = tcx.traits.get(&d) else { continue };
        let me = tcx.all_params(d);
        let Some(&me) = me.first() else { continue };
        let me = tcx.mk(TyKind::Param(me));
        for sup in &tr.supertraits {
            let params = tcx.all_params(sup.def);
            let args = tcx.tys(sup.args);
            if params.len() < args.len() + 1 {
                continue;
            }
            // (Others are judged as the types they are.)
            let mut bad = params[1..].iter().zip(&args).any(|(&p, &a)| a == me && bad_argument(tcx, env, d, p, a));
            // A parameter left to its default, `Rhs = Self`.
            let defaults = &tcx.generics[sup.def.0 as usize].defaults;
            for i in args.len()..params.len() - 1 {
                if let Some(Some(def)) = defaults.get(i + 1)
                    && matches!(tcx.kind(*def), TyKind::Param(x) if x == params[0])
                    && bad_argument(tcx, env, d, params[i + 1], me)
                {
                    bad = true;
                }
            }
            if bad && let Some(n) = ast.child(node, Kind::Bounds) {
                out.push((k, f, n, ErrorKind::TraitNotImplemented));
            }
        }
    }
}

/// The trait bounds written under `n`, in order.
fn trait_bounds(ast: &Ast, n: NodeId, out: &mut Vec<NodeId>) {
    if ast.kind(n) == Kind::TraitBound {
        out.push(n);
    }
    for &c in ast.children(n) {
        trait_bounds(ast, c, out);
    }
}

/// A bound that is written must be well formed: in `T: Trait<U>`, `T` and
/// `U` must be what `Trait` asks of its parameters.
fn written_bounds(tcx: &TyCtxt, env: &Env, out: &mut Vec<Bound>) {
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.parent.is_none()
            || !matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TraitAlias | DefKind::Impl | DefKind::AssocType)
        {
            continue;
        }
        let (k, f, node) = env.at_of(d);
        let ast = env.ast(k, f);
        if kids(ast, node, |k| k == Kind::Attribute).iter().any(|&a| ast.text(a).contains("automatically_derived")) {
            continue;
        }
        let mut nodes = Vec::new();
        for c in kids(ast, node, |k| matches!(k, Kind::Generics | Kind::WhereClause | Kind::Bounds)) {
            trait_bounds(ast, c, &mut nodes);
        }
        for p in &tcx.predicates[i] {
            let Pred::Trait(t, tr) = p else { continue };
            let params = tcx.all_params(tr.def);
            let mut args = vec![*t];
            args.extend(tcx.tys(tr.args));
            if params.len() != args.len() || args[1..].iter().any(|&a| unfollowed(tcx, a)) {
                continue;
            }
            // Where it is written: a bound naming the trait.
            let name = env.r.defs[tr.def.0 as usize].name;
            let written = nodes.iter().copied().find(|&n| {
                let text = ast.text(n);
                let path = text.split(['<', '(']).next().unwrap_or("");
                path.rsplit("::").next().map(|x| x.trim()) == Some(name) && !text.starts_with("for")
            });
            let Some(n) = written else { continue };
            // A bound of a function that names no parameter and does not hold is an error where
            // it is written (`fn f() where String: Copy`), unless `trivial_bounds` allows it.
            if matches!(def.kind, DefKind::Fn | DefKind::AssocFn)
                && !crate::mono::has_param_or_infer(tcx, *t)
                && args[1..].iter().all(|&a| !crate::mono::has_param_or_infer(tcx, a) && !tcx.has_error(a))
                && std::iter::once(t).chain(&args[1..]).all(|&a| plain_consts(tcx, a))
                && !ast.text(n).starts_with("for")
                && !nodes.iter().any(|&b| ast.text(b).contains("for<"))
                // (A lifetime parameter in the clause makes it no global one: `Wrap<'a>: Associate` is assumed.)
                && !ast.child(node, Kind::WhereClause).is_some_and(|w| ast.text(w).replace("'static", "").contains('\''))
                // (Nor one written through `Self::Assoc`, which an impl gives a type of its own.)
                && !ast.child(node, Kind::WhereClause).is_some_and(|w| ast.text(w).contains("Self::"))
                // (An impl of the trait for the same sort of type may still hold, or be ambiguous: not judged.)
                && !tcx.impls.iter().any(|x| {
                    x.trait_ref.as_ref().is_some_and(|r| r.def == tr.def)
                        && match (tcx.kind(x.self_ty), tcx.kind(*t)) {
                            (TyKind::Param(_), _) => true,
                            (TyKind::Adt(a, _), TyKind::Adt(b, _)) => a == b && (!tcx.generics[x.def.0 as usize].own.is_empty() || !tcx.predicates[x.def.0 as usize].is_empty()),
                            (a, b) => std::mem::discriminant(&a) == std::mem::discriminant(&b) && !tcx.predicates[x.def.0 as usize].is_empty(),
                        }
                })
                && !env.crates[def.krate as usize].files.iter().any(|fl| {
                    let a = &fl.ast;
                    (0..a.nodes.len() as u32).map(NodeId).any(|x| a.kind(x) == Kind::InnerAttribute && a.text(x).contains("trivial_bounds"))
                })
            {
                out.push(Bound { at: (k, f, n), owner: d, ty: *t, tr: tr.def, args: args[1..].to_vec(), why: ErrorKind::TraitNotImplemented, bare: true });
            }
            // The types it names must be well formed too (`Bar<Self>: Copy`).
            if !unfollowed(tcx, *t) {
                let mut types = Vec::new();
                named(tcx, *t, &mut types);
                for (a, args) in types {
                    bounds_of(tcx, (k, f, n), d, a, &args, out);
                }
            }
            // (`Self` bounds are the supertraits, judged of each impl.)
            let own = tcx.mk(TyKind::Param(params[0]));
            // (A trait alias's other clauses are not asked of a bound that names it.)
            if env.r.defs[tr.def.0 as usize].kind == DefKind::TraitAlias {
                continue;
            }
            for q in &tcx.predicates[tr.def.0 as usize] {
                let Pred::Trait(s, b) = q else { continue };
                if *s == own || !matches!(tcx.kind(*s), TyKind::Param(_)) || tcx.lang.get("sized") == Some(&b.def) {
                    continue;
                }
                let at = |t: Ty| subst(tcx, t, &params, &args);
                let targs = tcx.tys(b.args).into_iter().map(at).collect();
                out.push(Bound { at: (k, f, n), owner: d, ty: at(*s), tr: b.def, args: targs, why: ErrorKind::TraitNotImplemented, bare: false });
            }
        }
    }
}

/// A type alias that is, or holds, an `impl Trait` is well formed by its own where clauses
/// (`type Foo<T: Debug> = (impl Debug, Struct<T>)` needs `T` to meet `Struct`'s bounds).
fn alias_opaque_bounds(tcx: &TyCtxt, env: &Env, out: &mut Vec<Bound>) {
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.parent.is_none() || def.kind != DefKind::TypeAlias {
            continue;
        }
        let Some(value) = tcx.type_of(d) else { continue };
        let mut aliased = Vec::new();
        alias_uses(tcx, env, value, &mut aliased);
        let (k, f, node) = env.at_of(d);
        let ast = env.ast(k, f);
        // (`#[rustc_dump_layout]` asks for the layout of the alias, so the alias must be well formed.)
        let dumped = kids(ast, node, |k| k == Kind::Attribute).iter().any(|&a| ast.text(a).contains("rustc_dump_layout"));
        if !dumped && !aliased.iter().any(|(a, _)| *a == d) {
            continue;
        }
        let Some(n) = kids(ast, node, is_type).first().copied() else { continue };
        let mut types = Vec::new();
        named(tcx, value, &mut types);
        for (x, xargs) in types {
            bounds_of(tcx, (k, f, n), d, x, &xargs, out);
        }
    }
}

/// A parameter's default (`struct S<T: Copy = String>`) must be well
/// formed, and meet the bounds the parameter has.
fn default_bounds(tcx: &TyCtxt, env: &Env, out: &mut Vec<Bound>) {
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.parent.is_none() || !matches!(def.kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TypeAlias) {
            continue;
        }
        let generics = &tcx.generics[i];
        if generics.defaults.iter().all(|x| x.is_none()) {
            continue;
        }
        let (k, f, node) = env.at_of(d);
        let ast = env.ast(k, f);
        let Some(g) = ast.child(node, Kind::Generics) else { continue };
        let written = kids(ast, g, |k| matches!(k, Kind::TypeParam | Kind::ConstParam));
        if written.len() != generics.own.len() || generics.defaults.len() != generics.own.len() {
            continue;
        }
        let all = tcx.all_params(d);
        let identity: Vec<Ty> = all.iter().map(|&q| tcx.mk(TyKind::Param(q))).collect();
        for (j, &p) in generics.own.iter().enumerate() {
            let Some(dt) = generics.defaults[j] else { continue };
            let Some(at) = kids(ast, written[j], is_type).pop() else { continue };
            let at = (k, f, at);
            let mut types = Vec::new();
            named(tcx, dt, &mut types);
            for (a, args) in types {
                bounds_of(tcx, at, d, a, &args, out);
            }
            // (Clauses with lifetimes are not checked.)
            let lifetimes = ast.text(written[j]).contains('\'');
            let given: Vec<Ty> = all.iter().zip(&identity).map(|(&q, &t)| if q == p { dt } else { t }).collect();
            let before = bounds_at(tcx, d, &all, &identity);
            for (b, a) in bounds_at(tcx, d, &all, &given).into_iter().zip(before) {
                // (Clauses that name other parameters, or depend on them, are not checked.)
                if b != a && !lifetimes && !crate::mono::has_param_or_infer(tcx, b.0) && !crate::mono::has_param_or_infer_list(tcx, &b.2) {
                    out.push(Bound { at, owner: d, ty: b.0, tr: b.1, args: b.2, why: ErrorKind::TraitNotImplemented, bare: false });
                }
            }
        }
    }
}

/// A default for a parameter that must be `Sized` (`P = [Self]`) is itself sized.
fn default_sized(tcx: &TyCtxt, env: &Env, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.parent.is_none() || !matches!(def.kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TypeAlias) {
            continue;
        }
        let generics = &tcx.generics[i];
        let (k, f, node) = env.at_of(d);
        let ast = env.ast(k, f);
        let Some(g) = ast.child(node, Kind::Generics) else { continue };
        let written = kids(ast, g, |k| matches!(k, Kind::TypeParam | Kind::ConstParam));
        // (A trait's own parameters start with its `Self`, which is not written.)
        let off = usize::from(matches!(def.kind, DefKind::Trait));
        if written.len() + off != generics.own.len() || generics.defaults.len() != generics.own.len() {
            continue;
        }
        for (j, &p) in generics.own.iter().enumerate().skip(off) {
            let Some(dt) = generics.defaults[j] else { continue };
            let j = j - off;
            if tcx.params[p.0 as usize].is_const || relaxed(tcx, env, p) || crate::mono::has_param_or_infer(tcx, dt) {
                continue;
            }
            if matches!(tcx.kind(dt), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_))
                && let Some(at) = kids(ast, written[j], is_type).pop()
            {
                out.push((k, f, at, ErrorKind::TraitNotImplemented));
            }
        }
    }
}

/// An impl's trait reference, with a default filled in (`impl Tsized for ()` of `P = [Self]`), gives each
/// parameter a type of the size it asks for.
fn impl_trait_sizes(tcx: &TyCtxt, env: &Env, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    for i in &tcx.impls {
        let Some(tr) = i.trait_ref.as_ref().filter(|_| !i.negative) else { continue };
        let params = tcx.all_params(tr.def);
        let mut args = vec![i.self_ty];
        args.extend(tcx.tys(tr.args));
        // (A default not written is filled in: `impl Tsized for ()` of `P = [Self]`.)
        while args.len() < params.len() {
            let Some(d) = tcx.generics[tr.def.0 as usize].defaults.get(args.len()).copied().flatten() else { break };
            let d = subst(tcx, d, &params[..args.len()], &args);
            args.push(d);
        }
        if params.len() != args.len() {
            continue;
        }
        for (&p, &a) in params.iter().zip(&args).skip(1) {
            if matches!(tcx.kind(a), TyKind::Slice(_) | TyKind::Str | TyKind::Dyn(_)) && bad_argument(tcx, env, i.def, p, a) {
                let (k, f, node) = env.at_of(i.def);
                let ast = env.ast(k, f);
                if let Some(n) = kids(ast, node, is_type).pop() {
                    out.push((k, f, n, ErrorKind::TraitNotImplemented));
                }
            }
        }
    }
}

pub(super) fn check_items<'s>(tcx: &TyCtxt<'s>, env: &Env<'_, 's>, index: &Index<'s>) -> Vec<(u32, u32, NodeId, ErrorKind)> {
    let mut out = Vec::new();
    let mut bounds = Vec::new();
    impl_bounds(tcx, env, &mut bounds);
    impl_headers(tcx, env, &mut out);
    handler_signatures(env, &mut out);
    clauses(tcx, env, &mut out);
    default_sized(tcx, env, &mut out);
    impl_trait_sizes(tcx, env, &mut out);
    written_bounds(tcx, env, &mut bounds);
    // `S::<String>::X`, `Ty::Pr<Vec<()>>`: the bounds of an inherent associated type's impl and of the type.
    for (&at, (owner, a, imp, args)) in tcx.iat_uses.lock().unwrap().iter() {
        let ip = tcx.all_params(*imp);
        let n = ip.len().min(args.len());
        if n == ip.len() {
            bounds_of(tcx, at, *owner, *imp, &args[..n], &mut bounds);
        }
        let ap = tcx.all_params(*a);
        if ap.len() == args.len() {
            bounds_of(tcx, at, *owner, *a, args, &mut bounds);
        }
    }
    // Where the alias is lazy, its bounds hold of what it is given.
    for (&at, (owner, a, args)) in tcx.alias_uses.lock().unwrap().iter() {
        let (ak, _, _) = env.at_of(*a);
        let lazy = env.crates[ak as usize].files.iter().any(|f| {
            let ast = &f.ast;
            (0..ast.nodes.len() as u32).map(NodeId).filter(|&n| ast.kind(n) == Kind::InnerAttribute).any(|n| {
                let t = ast.text(n);
                t.contains("checked_type_aliases") || t.contains("lazy_type_alias")
            })
        });
        if lazy {
            bounds_of(tcx, at, *owner, *a, args, &mut bounds);
        }
    }
    // What an `unsafe<> T` binds is `Copy`.
    if let Some(&copy) = tcx.lang.get("copy") {
        for (&at, &(owner, inner)) in tcx.binder_uses.lock().unwrap().iter() {
            bounds.push(Bound { at, owner, ty: inner, tr: copy, args: Vec::new(), why: ErrorKind::TraitNotImplemented, bare: false });
        }
    }
    default_bounds(tcx, env, &mut bounds);
    alias_opaque_bounds(tcx, env, &mut bounds);
    let allowed: Vec<bool> = (0..env.crates.len() as u32).map(|k| unsized_locals_allowed(env, k)).collect();
    for (i, def) in env.r.defs.iter().enumerate() {
        let d = DefId(i as u32);
        if def.parent.is_none() || !matches!(def.kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Static | DefKind::ForeignStatic | DefKind::Const | DefKind::Fn | DefKind::ForeignFn | DefKind::AssocFn | DefKind::AssocType) {
            continue;
        }
        let (k, f, node) = env.at_of(d);
        let ast = env.ast(k, f);
        // An associated type's value, in an impl or as a trait's default,
        // and the bounds a default must meet.
        let mut relaxed_item = false;
        if def.kind == DefKind::AssocType {
            let Some(parent) = tcx.generics[i].parent else { continue };
            let maybe = |node: NodeId, ast: &Ast| ast.child(node, Kind::Bounds).is_some_and(|b| writes_maybe(ast, b));
            relaxed_item = maybe(node, ast);
            if let Some(tr) = tcx.impls.iter().find(|x| x.def == parent).and_then(|x| x.trait_ref.as_ref()) {
                relaxed_item = env.r.defs.iter().enumerate().any(|(j, o)| {
                    o.kind == DefKind::AssocType && o.name == def.name && tcx.generics[j].parent == Some(tr.def) && {
                        let (k, f, n) = env.at_of(DefId(j as u32));
                        maybe(n, env.ast(k, f))
                    }
                });
            }
            if tcx.traits.contains_key(&parent)
                && let (Some(value), Some(n)) = (tcx.type_of(d), kids(ast, node, is_type).pop())
            {
                for p in &tcx.predicates[i] {
                    let Pred::Trait(t, b) = p else { continue };
                    if matches!(tcx.kind(*t), TyKind::Projection(x, _) if x == d) {
                        bounds.push(Bound { at: (k, f, n), owner: d, ty: value, tr: b.def, args: tcx.tys(b.args).to_vec(), why: ErrorKind::TraitNotImplemented, bare: false });
                    }
                }
                // A default has the crate's default trait unless the type relaxes it.
                if let Some(&dt) = tcx.lang.get("default_trait1")
                    && !relaxed_item
                    && !super::has_param(tcx, value)
                {
                    bounds.push(Bound { at: (k, f, n), owner: d, ty: value, tr: dt, args: Vec::new(), why: ErrorKind::TraitNotImplemented, bare: false });
                }
                // The trait's own `where Self::A: Bound` holds of the default too.
                for p in &tcx.predicates[parent.0 as usize] {
                    let Pred::Trait(t, b) = p else { continue };
                    if matches!(tcx.kind(*t), TyKind::Projection(x, _) if x == d) && tcx.lang.get("sized") != Some(&b.def) {
                        let args = tcx.tys(b.args).into_iter().map(|a| if a == *t { value } else { a }).collect();
                        bounds.push(Bound { at: (k, f, n), owner: d, ty: value, tr: b.def, args, why: ErrorKind::TraitNotImplemented, bare: false });
                    }
                }
            }
        }
        // `where <X as Trait>::A: ..` needs `X: Trait` too.
        if matches!(def.kind, DefKind::Fn | DefKind::AssocFn) {
            let written = ast.child(node, Kind::WhereClause).map(|w| kids(ast, w, |k| k == Kind::WherePredicate)).unwrap_or_default();
            for pred in written {
                let Some(n) = kids(ast, pred, is_type).first().copied() else { continue };
                let Some(path) = ast.child(n, Kind::Path).filter(|&p| ast.child(p, Kind::QSelf).is_some()) else { continue };
                let Some(name) = kids(ast, path, |k| k == Kind::Segment).last().map(|&x| ast.text(x)) else { continue };
                let mut asked = Vec::new();
                for p in &tcx.predicates[i] {
                    if let Pred::Trait(t, _) = p
                        && matches!(tcx.kind(*t), TyKind::Projection(a, _) if env.r.defs[a.0 as usize].name == name)
                    {
                        projections(tcx, env, *t, &mut asked);
                    }
                }
                for (ty, tr, args) in asked {
                    // (rustc says it of the function, not the clause.)
                    let n = ast.child(node, Kind::Name).unwrap_or(n);
                    bounds.push(Bound { at: (k, f, n), owner: d, ty, tr, args, why: ErrorKind::TraitNotImplemented, bare: false });
                }
            }
        }
        // `must`: the type itself needs a size, besides what is in it.
        let mut judge = |n: NodeId, t: Ty, must: bool| {
            let mut types = Vec::new();
            named(tcx, t, &mut types);
            // `Alias<T>` of a `type Alias<T: Bound> = impl Trait`: its parameters' bounds hold of what it is given.
            let mut aliased = Vec::new();
            alias_uses(tcx, env, t, &mut aliased);
            for (a, args) in aliased {
                bounds_of(tcx, (k, f, n), d, a, &args, &mut bounds);
                if matches!(def.kind, DefKind::Fn | DefKind::AssocFn) && ast.child(node, Kind::Block).is_some() {
                    for (ty, tr, bargs) in bounds_at(tcx, a, &tcx.all_params(a), &args) {
                        bounds.push(Bound { at: (k, f, n), owner: d, ty, tr, args: bargs, why: ErrorKind::TraitAlsoNotImplemented(1), bare: false });
                    }
                }
            }
            for (a, args) in types {
                bounds_of(tcx, (k, f, n), d, a, &args, &mut bounds);
                // A struct given a projection for an argument: what its fields' projections ask of it, of
                // that (`AuthSession<<U as Authz>::Backend>`'s `<<B as Authn>::User as AuthUser>::Id` needs `U: AuthUser`).
                if let Some(adt) = tcx.adts.get(&a)
                    && args.iter().any(|&x| matches!(tcx.kind(x), TyKind::Projection(..)))
                    && tcx.all_params(a).len() == args.len()
                {
                    let ap = tcx.all_params(a);
                    let mut field_asked = Vec::new();
                    for fld in adt.variants.iter().flat_map(|v| &v.fields) {
                        projections(tcx, env, subst(tcx, fld.ty, &ap, &args), &mut field_asked);
                    }
                    for (ty, tr, bargs) in field_asked {
                        bounds.push(Bound { at: (k, f, n), owner: d, ty, tr, args: bargs, why: ErrorKind::TraitNotImplemented, bare: false });
                    }
                }
            }
            // The bounds of the associated types with parameters of their own (`G::Gat<T::A>`: `T::A: Clone`),
            // in the fields of the structs it names, and theirs.
            if matches!(def.kind, DefKind::Fn | DefKind::AssocFn) {
                let mut todo: Vec<(DefId, Vec<Ty>, u32)> = Vec::new();
                let mut top = Vec::new();
                named(tcx, t, &mut top);
                todo.extend(top.into_iter().map(|(a, b)| (a, b, 0)));
                let mut seen = 0;
                while let Some((a, args, depth)) = todo.pop() {
                    seen += 1;
                    if seen > 32 || depth > 3 {
                        break;
                    }
                    let Some(adt) = tcx.adts.get(&a) else { continue };
                    let ap = tcx.all_params(a);
                    if ap.len() != args.len() {
                        continue;
                    }
                    for fld in adt.variants.iter().flat_map(|v| &v.fields) {
                        let ft = subst(tcx, fld.ty, &ap, &args);
                        let mut inner = Vec::new();
                        named(tcx, ft, &mut inner);
                        for (ia, iargs) in inner {
                            if matches!(env.r.defs[ia.0 as usize].kind, DefKind::AssocType) {
                                bounds_of(tcx, (k, f, n), d, ia, &iargs, &mut bounds);
                            } else {
                                todo.push((ia, iargs, depth + 1));
                            }
                        }
                    }
                }
            }
            let mut asked = Vec::new();
            projections(tcx, env, t, &mut asked);
            let signature = matches!(def.kind, DefKind::Fn | DefKind::AssocFn) && ast.child(node, Kind::Block).is_some();
            // In the signature of a function with a body, rustc says it
            // twice: of the signature, and of the body's own types.
            for (ty, tr, args) in asked {
                if signature {
                    bounds.push(Bound { at: (k, f, n), owner: d, ty, tr, args: args.clone(), why: ErrorKind::TraitAlsoNotImplemented(1), bare: false });
                    // (A method of a trait impl is compared with the trait's, which says it once more.)
                    if tcx.generics[i].parent.is_some_and(|p| tcx.impls.iter().any(|x| x.def == p && x.trait_ref.is_some())) {
                        bounds.push(Bound { at: (k, f, n), owner: d, ty, tr, args: args.clone(), why: ErrorKind::TraitAlsoNotImplemented(2), bare: false });
                    }
                }
                bounds.push(Bound { at: (k, f, n), owner: d, ty, tr, args, why: ErrorKind::TraitNotImplemented, bare: false });
            }
            let mut sized_only = Vec::new();
            sized_projections(tcx, env, t, &mut sized_only);
            let unsized_given = sized_only.into_iter().filter(|&x| is_unsized(tcx, env, d, x, 0)).count();
            let count = unsized_given + violations(tcx, env, d, t) + usize::from(must && (is_unsized(tcx, env, d, t, 0) || open_self(tcx, d, t)));
            if count > 0 {
                // (A field's: said as the size not being known, which a derive's errors do not hide.)
                let fields = matches!(def.kind, DefKind::Struct | DefKind::Enum | DefKind::Union);
                out.push((k, f, n, if fields { ErrorKind::FieldSizeUnknown } else { ErrorKind::TraitNotImplemented }));
            }
        };
        match def.kind {
            DefKind::AssocType => {
                if let (Some(t), Some(n)) = (tcx.type_of(d), kids(ast, node, is_type).pop()) {
                    judge(n, t, !relaxed_item);
                }
            }
            DefKind::Struct | DefKind::Enum | DefKind::Union => {
                let Some(adt) = tcx.adts.get(&d) else { continue };
                let nodes = if def.kind == DefKind::Enum { kids(ast, node, |k| k == Kind::Variant) } else { vec![node] };
                if nodes.len() != adt.variants.len() {
                    continue;
                }
                for (&v, var) in nodes.iter().zip(&adt.variants) {
                    let fields: Vec<NodeId> = kids(ast, v, |k| matches!(k, Kind::NamedFields | Kind::TupleFields))
                        .into_iter()
                        .flat_map(|l| kids(ast, l, |k| matches!(k, Kind::FieldDef | Kind::TupleField)))
                        .collect();
                    if fields.len() != var.fields.len() {
                        continue;
                    }
                    for (j, (&n, field)) in fields.iter().zip(&var.fields).enumerate() {
                        let Some(ty) = kids(ast, n, is_type).pop() else { continue };
                        // (A packed struct moves its fields to drop
                        // them, so even the last needs a size.)
                        let last = def.kind == DefKind::Struct && j + 1 == fields.len();
                        let moved = matches!(tcx.kind(field.ty), TyKind::Param(_)) && is_packed(ast, node);
                        judge(ty, field.ty, !last || moved);
                    }
                }
            }
            DefKind::Static | DefKind::ForeignStatic | DefKind::Const => {
                if let (Some(t), Some(&n)) = (tcx.type_of(d), kids(ast, node, is_type).first()) {
                    judge(n, t, true);
                }
            }
            _ => {
                if ast.kind(node) != Kind::Fn {
                    continue;
                }
                let Some(sig) = tcx.fn_sig[i] else { continue };
                let sig = tcx.sig_of(sig);
                // (An `async fn` still wants sized parameters.)
                let is_async = ast.children(node).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "async");
                let body = ast.child(node, Kind::Block).is_some() && (!allowed[k as usize] || is_async);
                if let Some(params) = ast.child(node, Kind::Params) {
                    let params = kids(ast, params, |k| matches!(k, Kind::Param | Kind::SelfParam));
                    for (&p, t) in params.iter().zip(tcx.tys(sig.inputs)) {
                        // (A bare `self` of a type that is not a parameter, which a trait's own `Self` is.)
                        let bare = (ast.kind(p) == Kind::SelfParam && !matches!(tcx.kind(t), TyKind::Param(_) | TyKind::Ref(..) | TyKind::Ptr(..))).then_some(p);
                        if let Some(n) = kids(ast, p, is_type).pop().or(bare) {
                            judge(n, t, body);
                        }
                    }
                }
                if let Some(n) = ast.child(node, Kind::RetType).and_then(|r| kids(ast, r, is_type).pop()) {
                    judge(n, sig.output, ast.child(node, Kind::Block).is_some());
                    // `-> impl Wf<[u8]>` of a function with no body (a trait's): what its bounds name must be well formed.
                    if ast.child(node, Kind::Block).is_none() {
                        let mut opaques = Vec::new();
                        opaques_in(tcx, sig.output, &mut opaques);
                        for o in opaques {
                            for tr in tcx.opaque(o).bounds {
                                let params = tcx.all_params(tr.def);
                                let args = tcx.tys(tr.args);
                                let mut count = 0;
                                for (j, &a) in args.iter().enumerate() {
                                    if let Some(&p) = params.get(j + 1) {
                                        count += usize::from(bad_argument(tcx, env, d, p, a));
                                    }
                                    count += violations(tcx, env, d, a);
                                    let mut types = Vec::new();
                                    named(tcx, a, &mut types);
                                    for (x, xargs) in types {
                                        bounds_of(tcx, (k, f, n), d, x, &xargs, &mut bounds);
                                    }
                                }
                                for _ in 0..count {
                                    out.push((k, f, n, ErrorKind::TraitNotImplemented));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    check_bounds(tcx, env, index, bounds, &mut out);
    out
}

/// What `#[derive]` needs of each field, reported at the field's type. The
/// errors in a derived impl's own body, which would be at the attribute,
/// are then dropped.
pub(super) fn check_derives<'s>(tcx: &TyCtxt<'s>, env: &Env<'_, 's>, index: &Index<'s>, errors: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    let mut out = Vec::new();
    let mut inside: FastSet<(u32, u32, NodeId)> = FastSet::default();
    for i in &tcx.impls {
        let Some(tr) = i.trait_ref.as_ref() else { continue };
        let TyKind::Adt(d, l) = tcx.kind(i.self_ty) else { continue };
        let (k, f, node) = env.at_of(i.def);
        let ast = env.ast(k, f);
        let derived = kids(ast, node, |k| k == Kind::Attribute)
            .iter()
            .any(|&a| ast.child(a, Kind::Path).is_some_and(|p| ast.text(p).trim() == "automatically_derived"));
        let name = env.r.defs[tr.def.0 as usize].name;
        if !derived || !["Clone", "Debug", "Default", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd"].contains(&name) {
            continue;
        }
        let Some(adt) = tcx.adts.get(&d).filter(|a| a.kind != AdtKind::Union || name == "Eq") else { continue };
        if name == "Default" && adt.kind != AdtKind::Struct {
            continue;
        }
        let (params, args) = (tcx.all_params(d), tcx.tys(l));
        if params.len() != args.len() {
            continue;
        }
        let (ak, af, anode) = env.at_of(d);
        let user = env.ast(ak, af);
        let variants = if adt.kind == AdtKind::Enum { kids(user, anode, |k| k == Kind::Variant) } else { vec![anode] };
        if variants.len() != adt.variants.len() {
            continue;
        }
        let mut solver = Solver::for_owner(tcx, env.r, env.crates, index, i.def);
        let mut failed = false;
        for (&v, var) in variants.iter().zip(&adt.variants) {
            let fields: Vec<NodeId> = kids(user, v, |k| matches!(k, Kind::NamedFields | Kind::TupleFields))
                .into_iter()
                .flat_map(|l| kids(user, l, |k| matches!(k, Kind::FieldDef | Kind::TupleField)))
                .collect();
            if fields.len() != var.fields.len() {
                continue;
            }
            for (&n, field) in fields.iter().zip(&var.fields) {
                let Some(written) = kids(user, n, is_type).pop() else { continue };
                let t = solver.normalize(subst(tcx, field.ty, &params, &args));
                // rustc's derive bounds an associated type's field itself,
                // so its body has no error for one.
                if matches!(tcx.kind(t), TyKind::Projection(..)) {
                    failed = true;
                    continue;
                }
                if solver.cx.fails(t, tr.def, &[]) {
                    let why = if name == "PartialEq" { ErrorKind::BinaryOpNotImplemented } else { ErrorKind::TraitNotImplemented };
                    out.push((ak, af, written, why));
                    failed = true;
                }
            }
        }
        if failed {
            let mut stack = vec![node];
            while let Some(c) = stack.pop() {
                inside.insert((k, f, c));
                stack.extend(ast.children(c).iter().copied());
            }
        }
    }
    errors.retain(|e| {
        !matches!(e.3, ErrorKind::TraitNotImplemented | ErrorKind::BinaryOpNotImplemented | ErrorKind::MismatchedTypes) || !inside.contains(&(e.0, e.1, e.2))
    });
    errors.extend(out);
}

/// Whether the type has no array length that is not a plain value.
fn plain_consts(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Array(x, c) => matches!(tcx.const_of(c), crate::ty::Const::Value(_)) && plain_consts(tcx, x),
        TyKind::Tuple(l) | TyKind::Adt(_, l) => tcx.tys(l).into_iter().all(|x| plain_consts(tcx, x)),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) => plain_consts(tcx, x),
        TyKind::ConstArg(_) | TyKind::FnPtr(_) | TyKind::Closure(..) => false,
        _ => true,
    }
}
