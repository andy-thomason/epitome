//! Checking one body.

use super::obligations::{Required, bounds_at};
use crate::error::ErrorKind;
use super::{Adjust, BindingMode, BodyResult};
use super::infer::{Infer, VarKind};
use super::traits::{Select, Source, TraitImpls};
use crate::ast::{Ast, Kind, NodeId};
use crate::hash::{FastMap, FastSet};
use crate::resolve::{DefId, DefKind, Ns, Res, Resolver};
use crate::session::ParsedCrate;
use crate::ty::collect::subst;
use crate::ty::lower::{Env, Lower, is_type};
use crate::ty::{Const, CtorKind, FloatTy, IntTy, Mutbl, Pred, Ty, TyCtxt, TyKind, UintTy};

/// The first type constructor of a type, to find impls by.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Head {
    Adt(DefId),
    Prim(TyKind),
    Str,
    Slice,
    Array,
    Ref(Mutbl),
    Ptr(Mutbl),
    Dyn(DefId),
    Foreign(DefId),
    Tuple,
    FnPtr,
    Never,
}

pub fn head(tcx: &TyCtxt, t: Ty) -> Option<Head> {
    Some(match tcx.kind(t) {
        TyKind::Adt(d, _) => Head::Adt(d),
        k @ (TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_)) => Head::Prim(k),
        TyKind::Str => Head::Str,
        TyKind::Slice(_) => Head::Slice,
        TyKind::Array(..) => Head::Array,
        TyKind::Ref(m, _) => Head::Ref(m),
        TyKind::Ptr(m, _) => Head::Ptr(m),
        TyKind::Dyn(d) => Head::Dyn(tcx.dyn_of(d).traits.first()?.def),
        TyKind::Foreign(d) => Head::Foreign(d),
        TyKind::Tuple(_) => Head::Tuple,
        TyKind::FnPtr(_) => Head::FnPtr,
        TyKind::Never => Head::Never,
        _ => return None,
    })
}

/// Impls indexed for lookup: inherent impls by their self type's head,
/// trait impls by trait and head, and traits' items by name.
pub struct Index<'s> {
    pub inherent: FastMap<Head, Vec<usize>>,
    pub trait_impls: FastMap<DefId, TraitImpls>,
    /// `impl !Tr for T`, by trait.
    pub negative_impls: FastMap<DefId, Vec<usize>>,
    /// Traits' functions and constants by name: (trait, item).
    pub trait_items: FastMap<&'s str, Vec<(DefId, DefId)>>,
    /// Whether each crate has specialization on (`impl_specializing`): per
    /// session, so that nothing leaks from one test crate to the next.
    pub specializing: std::sync::Mutex<FastMap<u32, bool>>,
}

impl<'s> Index<'s> {
    pub fn new(tcx: &TyCtxt, r: &Resolver<'s>) -> Self {
        let mut inherent: FastMap<Head, Vec<usize>> = FastMap::default();
        let mut trait_impls: FastMap<DefId, TraitImpls> = FastMap::default();
        let mut negative_impls: FastMap<DefId, Vec<usize>> = FastMap::default();
        for (i, imp) in tcx.impls.iter().enumerate() {
            // An impl of something not found would match anything.
            if tcx.has_error(imp.self_ty) {
                continue;
            }
            // (A `default impl` is no impl of its trait: only what specializes it is.)
            if imp.partial && imp.trait_ref.is_some() {
                continue;
            }
            match &imp.trait_ref {
                None => {
                    if let Some(h) = head(tcx, imp.self_ty) {
                        inherent.entry(h).or_default().push(i);
                    }
                }
                Some(t) => {
                    if tcx.trait_ref_has_error(t) {
                        continue;
                    }
                    if imp.negative {
                        negative_impls.entry(t.def).or_default().push(i);
                        continue;
                    }
                    let e = trait_impls.entry(t.def).or_default();
                    e.all.push(i);
                    match head(tcx, imp.self_ty) {
                        Some(h) => e.by_head.entry(h).or_default().push(i),
                        None => e.blanket.push(i),
                    }
                }
            }
        }
        let mut trait_items: FastMap<&'s str, Vec<(DefId, DefId)>> = FastMap::default();
        for (i, d) in r.defs.iter().enumerate() {
            if !matches!(d.kind, DefKind::AssocFn | DefKind::AssocConst) {
                continue;
            }
            let Some(m) = d.parent else { continue };
            let Some(t) = r.modules[m.0 as usize].def else { continue };
            if r.defs[t.0 as usize].kind == DefKind::Trait {
                trait_items.entry(d.name).or_default().push((t, DefId(i as u32)));
            }
        }
        Index { inherent, trait_impls, negative_impls, trait_items, specializing: Default::default() }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn check_body<'s>(
    tcx: &TyCtxt<'s>,
    r: &Resolver<'s>,
    crates: &[ParsedCrate<'s>],
    index: &Index<'s>,
    owner: DefId,
    k: u32,
    file: u32,
    item: NodeId,
) -> Option<BodyResult> {
    let ast = &crates[k as usize].files[file as usize].ast;
    let kind = r.defs[owner.0 as usize].kind;
    // A trait impl's `reuse`s define no functions of their own, but have calls to check.
    let reuses: Vec<NodeId> = if kind == DefKind::Impl && ast.child(item, Kind::ImplTrait).is_some() {
        ast.children(item)
            .iter()
            .copied()
            .filter(|&c| ast.kind(c) == Kind::Delegation && !ast.children(c).iter().any(|&x| ast.kind(x) == Kind::UseGlob))
            .flat_map(|c| match ast.child(c, Kind::UseGroup) {
                Some(g) => ast.children(g).to_vec(),
                None => vec![c],
            })
            .collect()
    } else {
        Vec::new()
    };
    if kind == DefKind::Impl && reuses.is_empty() {
        if ast.kind(item) != Kind::Delegation {
            return None;
        }
        // `reuse impl Tr for W { .. }`: what its functions return that holds `Self`
        // is made of the block's value by `From`.
        let mut cx = FnCtxt::new(tcx, r, crates, index, owner, k, file);
        cx.reuse_impl_outputs(owner, item);
        return Some(cx.finish());
    }
    let mut cx = FnCtxt::new(tcx, r, crates, index, owner, k, file);
    if kind == DefKind::Impl {
        for c in reuses {
            cx.delegation(owner, c);
        }
        return Some(cx.finish());
    }
    // A function a `reuse` defines has no body of its own: the call it
    // stands for is checked.
    if matches!(ast.kind(item), Kind::Delegation | Kind::UseTree) {
        cx.delegation(owner, item);
        return Some(cx.finish());
    }
    match kind {
        DefKind::Fn | DefKind::AssocFn => {
            let body = ast.children(item).iter().copied().find(|&c| ast.kind(c) == Kind::Block)?;
            let sig = tcx.sig_of(tcx.fn_sig[owner.0 as usize]?);
            let inputs = tcx.tys(sig.inputs);
            let inputs: Vec<Ty> = inputs.into_iter().map(|t| cx.fill_holes(t)).collect();
            let inputs: Vec<Ty> = inputs.into_iter().map(|t| cx.reveal_defined(t)).collect();
            // (`o: R::Offset` where `R: Reader<Offset = T>` is a `T`.)
            let inputs: Vec<Ty> = inputs
                .into_iter()
                .map(|t| {
                    let n = cx.normalize(t, 0);
                    if has_opaque(cx.tcx, n) && !has_opaque(cx.tcx, t) { t } else { n }
                })
                .collect();
            // An `async fn`'s body is checked against the declared return
            // type, the output of the future a call gives.
            let out = match tcx.kind(sig.output) {
                TyKind::AsyncBlock(c, o, _) if tcx.closure_at(c) == (k, file, item) => o,
                // A `gen fn`'s body yields the declared type and returns
                // `()`.
                TyKind::GenBlock(c, y, _, _) if tcx.closure_at(c) == (k, file, item) => {
                    let unit = tcx.unit();
                    cx.coroutine = Some((unit, y));
                    unit
                }
                _ => sig.output,
            };
            let out = cx.fill_holes(out);
            // `Self::Mask` of a supertrait's impl, whose value names more
            // projections: followed, so the body sees the type it returns.
            // (Not into an opaque type: only the item that defines it may
            // return its hidden type.)
            let normalized = cx.normalize(out, 0);
            let out = if has_opaque(cx.tcx, normalized) && !has_opaque(cx.tcx, out) { out } else { normalized };
            // `impl Trait`: a variable bound by its bounds, so that a
            // closure returned gets its signature from them.
            cx.ret = cx.opaque_vars(out, true);
            // A return type with no size is reported at the signature:
            // nothing is measured against it.
            if super::wf::is_unsized(cx.tcx, &cx.env, cx.owner, cx.ret, 0) {
                cx.ret = cx.tcx.error();
            }
            // Parameters: their patterns, in order.
            let params = ast.child(item, Kind::Params)?;
            let mut i = 0;
            for &p in ast.children(params) {
                let t = inputs.get(i).copied().unwrap_or_else(|| tcx.error());
                match ast.kind(p) {
                    Kind::SelfParam => {
                        cx.types.insert(p, t);
                        i += 1;
                    }
                    Kind::Param => {
                        let kids: Vec<NodeId> =
                            ast.children(p).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment)).collect();
                        if kids.len() == 2 {
                            cx.param_pats.insert(kids[0]);
                            cx.pat(kids[0], t, Mutbl::Not, false);
                        }
                        i += 1;
                    }
                    // `mut args: ...`: a `VaList`.
                    Kind::Variadic => {
                        if let Some(&pat) = ast.children(p).first()
                            && let Some(d) = cx.lang("va_list")
                        {
                            let t = cx.mk(TyKind::Adt(d, tcx.list(Vec::new())));
                            cx.param_pats.insert(pat);
                            cx.pat(pat, t, Mutbl::Not, false);
                        }
                    }
                    _ => {}
                }
            }
            let ret = cx.ret;
            let got = cx.expr(body, Some(ret));
            // A body with no tail is wrong where the return type is written.
            let tailless = !ast.children(body).iter().rev().find(|&&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword | Kind::InnerAttribute | Kind::EmptyStmt)).is_some_and(|&c| is_expr(ast.kind(c)));
            let written = ast.children(item).iter().copied().filter(|&c| crate::ty::lower::is_type(ast.kind(c))).last();
            let at = match written {
                Some(w) if tailless && ast.kind(item) != Kind::Closure => w,
                _ => body,
            };
            // A `!` pattern of a parameter is a value that cannot be: the body is never run.
            let never_param = ast.child(item, Kind::Params).is_some_and(|ps| {
                let mut stack = ast.children(ps).to_vec();
                while let Some(c) = stack.pop() {
                    if ast.kind(c) == Kind::NeverPat {
                        return true;
                    }
                    stack.extend_from_slice(ast.children(c));
                }
                false
            });
            if !never_param {
                cx.coerce(at, got, ret);
            }
        }
        _ => {
            // A constant or static: its value against its type.
            let value = ast.children(item).iter().rev().copied().find(|&c| is_expr(ast.kind(c)))?;
            let t = tcx.type_of(owner).unwrap_or_else(|| tcx.error());
            // `const A: &_ = 0_u32;`: the `_` is said (E0121) but the value is still checked against the rest.
            let t = match ast.children(item).iter().copied().filter(|&c| crate::ty::lower::is_type(ast.kind(c))).last() {
                Some(w) if tcx.has_error(t) && {
                    let mut stack = vec![w];
                    let mut hole = false;
                    while let Some(x) = stack.pop() {
                        hole |= ast.kind(x) == Kind::InferType;
                        stack.extend_from_slice(ast.children(x));
                    }
                    hole
                } =>
                {
                    cx.written_ty(w)
                }
                _ => t,
            };
            let t = cx.fill_holes(t);
            let t = if has_opaque(tcx, t) { cx.reveal_defined(t) } else { t };
            // (`const C: <T as Tr>::Ty = ..`: the type it is, as a function's is.)
            let t = if has_projection_ty(tcx, t) { cx.normalize(t, 0) } else { t };
            let got = cx.expr(value, Some(t));
            // (Of a type with no size, that it is not met by the value is not said: its size is.)
            let mut last = t;
            while let TyKind::Tuple(l) = tcx.kind(last)
                && let Some(&x) = tcx.tys(l).last()
            {
                last = x;
            }
            // (An array written out is not the slice, though: its type is said.)
            let array_for_slice = kind == DefKind::Const && matches!(tcx.kind(t), TyKind::Slice(_)) && matches!(ast.kind(value), Kind::Array | Kind::ArrayRepeat);
            if array_for_slice || !matches!(tcx.kind(last), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_)) {
                // (`const { .. }` as an item: wrong at its tail.)
                let at = if ast.kind(value) == Kind::ConstBlock || ast.kind(value) == Kind::Block && ast.children(value).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "const") {
                    match ast.children(value).iter().rev().find(|&&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword | Kind::InnerAttribute)) {
                        Some(&l) if is_expr(ast.kind(l)) => cx.value_node(l),
                        _ => value,
                    }
                } else {
                    value
                };
                cx.coerce(at, got, t);
            }
            // A static is shared by every thread.
            if kind == DefKind::Static
                // (Not a `static mut`, which is unsafe to touch instead.)
                && !ast.children(item).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "mut")
                && !ast.children(item).iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains("thread_local"))
                && let Some(sync) = cx.lang("sync")
                && let Some(&written) = ast.children(item).iter().find(|&&c| crate::ty::lower::is_type(ast.kind(c)))
            {
                cx.oblig().require(written, t, sync, Vec::new());
            }
        }
    }
    Some(cx.finish())
}

/// Checks the constant expressions that items write outside any body (an
/// enum's discriminants, the lengths of the array types in a signature, a
/// field or an impl's header), keeping only the errors.
pub(super) fn check_item_consts<'s>(tcx: &TyCtxt<'s>, r: &Resolver<'s>, crates: &[ParsedCrate<'s>], index: &Index<'s>, out: &mut Vec<(u32, u32, NodeId, ErrorKind)>) {
    let mut seen: FastSet<(u32, u32, NodeId)> = FastSet::default();
    // (The innermost items first: theirs are the generics in scope.)
    for i in (0..r.defs.len() as u32).rev() {
        let owner = DefId(i);
        let def = &r.defs[owner.0 as usize];
        let (k, file) = (def.krate, def.file);
        if def.parent.is_none() || !matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Impl | DefKind::Static | DefKind::Const | DefKind::TypeAlias) {
            continue;
        }
        let ast = &crates[k as usize].files[file as usize].ast;
        if matches!(ast.kind(def.node), Kind::Delegation | Kind::UseTree) {
            continue;
        }
        // (Each expression, and the type it is to have, if one is.)
        let mut wanted: Vec<(NodeId, Option<Ty>)> = Vec::new();
        // (With an integer `repr`, the discriminants are of that type.)
        let repr_int: Option<Ty> = if def.kind == DefKind::Enum {
            ast.children(def.node).iter().filter(|&&c| ast.kind(c) == Kind::Attribute).find_map(|&c| {
                let text = ast.text(c);
                if !text.contains("repr") {
                    return None;
                }
                text.split(|ch: char| !ch.is_alphanumeric()).find(|t| ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"].contains(t)).map(|t| crate::ty::lower::prim(tcx, t))
            })
        } else {
            None
        };
        let mut stack: Vec<NodeId> = ast.children(def.node).to_vec();
        while let Some(n) = stack.pop() {
            match ast.kind(n) {
                // Bodies, and items of their own.
                Kind::Block | Kind::Fn | Kind::Impl | Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::Mod | Kind::MacroCall | Kind::Attribute => continue,
                Kind::ArrayType => {
                    if let Some(&len) = ast.children(n).iter().rev().find(|&&c| is_expr(ast.kind(c))) {
                        wanted.push((len, Some(tcx.mk(TyKind::Uint(UintTy::Usize)))));
                    }
                }
                // A struct's field defaults are of the fields' types.
                Kind::NamedFields if def.kind == DefKind::Struct => {
                    if let Some(adt) = tcx.adts.get(&owner) {
                        let fs = ast.children(n).iter().copied().filter(|&c| ast.kind(c) == Kind::FieldDef);
                        for (i, f) in fs.enumerate() {
                            if let (Some(&v), Some(fd)) = (ast.children(f).iter().find(|&&c| is_expr(ast.kind(c))), adt.variants.first().and_then(|v| v.fields.get(i))) {
                                wanted.push((v, Some(fd.ty)));
                            }
                        }
                    }
                }
                Kind::Variant if def.kind == DefKind::Enum => {
                    if let Some(&v) = ast.children(n).iter().find(|&&c| is_expr(ast.kind(c))) {
                        wanted.push((v, Some(repr_int.unwrap_or_else(|| tcx.mk(TyKind::Int(IntTy::Isize))))));
                    }
                }
                _ => {}
            }
            stack.extend(ast.children(n).iter().copied());
        }
        for (e, expected) in wanted {
            if !seen.insert((k, file, e)) || matches!(ast.kind(e), Kind::Underscore) {
                continue;
            }
            let mut cx = FnCtxt::new(tcx, r, crates, index, owner, k, file);
            let got = cx.expr(e, expected);
            if let Some(t) = expected {
                cx.coerce(e, got, t);
            }
            out.extend(cx.finish().located.into_iter().map(|(n, why)| (k, file, n, why)));
        }
    }
}

/// Checks a constant expression written outside any body (an array
/// length), in `owner`, against type `t`.
#[allow(clippy::too_many_arguments)]
pub(super) fn check_const_expr<'s>(tcx: &TyCtxt<'s>, r: &Resolver<'s>, crates: &[ParsedCrate<'s>], index: &Index<'s>, owner: DefId, k: u32, file: u32, e: NodeId, t: Ty) -> super::BodyResult {
    let mut cx = FnCtxt::new(tcx, r, crates, index, owner, k, file);
    let got = cx.expr(e, Some(t));
    cx.coerce(e, got, t);
    cx.finish()
}

/// Whether a node kind is an expression.
fn is_expr(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        Literal
            | PathExpr
            | Binary
            | Unary
            | Borrow
            | Cast
            | Range
            | Call
            | MethodCall
            | Field
            | Index
            | Try
            | Await
            | Tuple
            | Paren
            | Array
            | ArrayRepeat
            | StructExpr
            | Block
            | If
            | Let
            | While
            | Loop
            | For
            | Match
            | Closure
            | Break
            | Continue
            | Return
            | Yield
            | Become
            | Underscore
            | ConstBlock
            | MacroCall
            | AttrExpr
            | Builtin
            | UseExpr
            | MoveExpr
            | Yeet
    )
}

struct Loop<'s> {
    label: Option<&'s str>,
    /// What `break value` gives; `None` for a `while` or `for`.
    ty: Option<Ty>,
    broke: bool,
}

pub(super) struct FnCtxt<'a, 's> {
    pub(super) tcx: &'a TyCtxt<'s>,
    pub(super) r: &'a Resolver<'s>,
    pub(super) env: Env<'a, 's>,
    pub(super) infer: Infer<'a, 's>,
    pub(super) index: &'a Index<'s>,
    pub(super) crates: &'a [ParsedCrate<'s>],
    pub(super) k: u32,
    pub(super) file: u32,
    pub(super) ast: &'a Ast<'s>,
    pub(super) owner: DefId,
    /// How deep impls' `where` clauses are checked in selection: shallow
    /// in bodies, deeper for concrete types after type checking.
    pub(super) where_depth: u32,
    /// What each `impl Trait` is (known when types are concrete): a function's opaque result then is that.
    pub(super) revealed: Option<&'a crate::hash::FastMap<crate::ty::OpaqueId, Ty>>,
    /// Auto-trait bounds met by taking an `impl Trait` to have the trait: judged again
    /// when what it hides is known (at the node, of the type, for the trait).
    pub(super) deferred_auto: Vec<(NodeId, Ty, DefId)>,
    /// What closures of other bodies hold, for judging auto traits of what they are.
    pub(super) foreign_captured: crate::hash::FastMap<crate::ty::ClosureId, Vec<Ty>>,
    /// How many `select`s are open, one in another.
    pub(super) select_nesting: u32,
    /// Selections left for the outermost one running (a blow-up is ambiguous).
    pub(super) select_fuel: u32,
    /// Coherence: the variables standing for opaque types, with the types they are.
    pub(super) opaque_blurs: Vec<(Ty, Ty)>,
    /// The `(type, trait)` selections in progress, and whether one came back to itself.
    pub(super) select_stack: Vec<(Ty, DefId)>,
    pub(super) select_cycle: bool,
    /// Selecting for a projection's trait: a bound that could be any of
    /// several is not taken (see `select`).
    pub(super) projecting: bool,
    /// How many projections that are another projection are being followed.
    pub(super) proj_nest: u32,
    /// The next `select` leaves out the bounds the body assumes.
    pub(super) skip_assumed: bool,
    /// Whether a `default type` is what it says (an impl's own bounds are met by it).
    pub(super) reveal_defaults: bool,
    /// Types of expressions and patterns, unresolved until the end.
    pub(super) types: FastMap<NodeId, Ty>,
    /// What each method call (or overloaded operator) calls, and the
    /// arguments, unresolved until the end.
    pub(super) methods: Vec<(NodeId, DefId, Vec<Ty>)>,
    /// The constant each path to one names, and its arguments.
    pub(super) consts: Vec<(NodeId, DefId, Vec<Ty>)>,
    adjustments: FastMap<NodeId, Vec<Adjust>>,
    pat_derefs: FastMap<NodeId, u32>,
    pat_eats: Vec<NodeId>,
    pat_smart: Vec<NodeId>,
    /// `#![feature(deref_patterns)]`: a pattern of what a `Box` holds matches the `Box`.
    deref_patterns: bool,
    /// `#![feature(yeet_expr)]`: without it `do yeet` is only the gate's error.
    yeet_expr: bool,
    /// The `impl Trait`s written in bindings that must be sized.
    sized_written: Vec<(NodeId, Ty)>,
    /// The `if` that initialises `let x: dyn Trait`, and whether its arms are being judged.
    bare_dyn_if: Option<NodeId>,
    dyn_arms: bool,
    /// The hidden types of a function's `impl Trait` return: judged only where they are plainly unsized.
    sized_returned: Vec<(NodeId, Ty)>,
    /// While an `impl Trait` written in a binding is made a variable: where its bounds are required.
    require_opaque_at: Option<NodeId>,
    impl_trait_in_bindings: bool,
    /// `#![feature(pin_ergonomics)]`: `Pin<&mut T>` is matched as the `&mut T` it holds.
    pin_ergonomics: bool,
    /// Inside a pattern matched through a `Pin<&mut T>` (`pin_ergonomics`): bindings by reference are `Pin`s.
    pin_peeled: Option<Mutbl>,
    /// `#![feature(ref_pat_eat_one_layer_2024)]` (not its `_structural`
    /// form): a `&` pattern may match a `&mut`, and eats an inherited reference.
    ref_pat_eat: bool,
    /// `#![feature(ref_pat_eat_one_layer_2024_structural)]`: a `&` pattern
    /// matches a reference type (even a `&mut`) when the value is one, and
    /// eats an inherited reference only otherwise.
    ref_pat_structural: bool,
    /// `#![feature(mut_ref)]`.
    mut_ref: bool,
    type_changing_struct_update: bool,
    /// Inside a `&` pattern of the structural form: bindings are at most shared.
    cap_shared: u32,
    bindings: FastMap<NodeId, BindingMode>,
    /// The patterns of the parameters, whose types are judged with the
    /// signature.
    param_pats: FastSet<NodeId>,
    /// The type of an adjusted expression after its adjustments.
    adjusted: FastMap<NodeId, Ty>,
    /// Types written that are an `impl Trait` this body defines, as written.
    opaque_written: Vec<(NodeId, Ty)>,
    /// Calls a node makes without writing them.
    implicit: FastMap<NodeId, Vec<(DefId, Vec<Ty>)>>,
    /// The `impl Trait` types this body defines, and the variables that
    /// stand for them.
    hidden: Vec<(crate::ty::OpaqueId, Ty)>,
    /// The closures written in this body.
    pub(super) closures: Vec<crate::ty::ClosureId>,
    /// For the borrow checker: what closures written in a body (the `DefId`) hold by value.
    pub(super) held_upvars: Option<std::rc::Rc<FastMap<crate::ty::ClosureId, (DefId, Vec<Ty>)>>>,
    /// Closures coerced to function pointers, with where.
    pub(super) fn_ptr_closures: Vec<(NodeId, crate::ty::ClosureId)>,
    cast_closures: Vec<(NodeId, crate::ty::ClosureId)>,
    /// Pointees of a pointer cast, the source's not yet known: the same if
    /// nothing else says what it is.
    pointer_casts: Vec<(Ty, Ty)>,
    /// Casts whose arrays' elements are to be matched once the target is
    /// known (`&[] as _`).
    array_casts: Vec<(Ty, Ty)>,
    pub(super) ret: Ty,
    /// In a coroutine: its resume and yield types, for `yield`.
    coroutine: Option<(Ty, Ty)>,
    /// The next closure checked is marked `#[coroutine]`.
    coroutine_attr: bool,
    /// Inside `auto_fails` (whose impl matching must not ask it again).
    pub(super) in_auto: bool,
    /// What `auto_fails` said of a type with no inference variable: an auto trait of a cyclic type is
    /// asked again and again by `impl_matches`, and the answers multiply.
    pub(super) auto_cache: FastMap<(Ty, DefId), bool>,
    /// The expression a call being checked calls (its path's `where`
    /// clauses are the call's to oblige).
    callee: Option<NodeId>,
    /// The types of the `try` blocks being checked, innermost last: where
    /// a `?` in them goes.
    pub(super) try_blocks: Vec<Ty>,
    /// The return type a `return` was found not to meet (the others are not said to).
    ret_failed: Option<Ty>,
    /// The variable standing for each opaque type this body defines (its
    /// hidden type), one for all its uses, and the opaque type.
    pub(super) defined: FastMap<crate::ty::OpaqueId, (Ty, Ty)>,
    /// Further uses of a defined opaque type with other arguments: the variable and the type.
    defined_more: Vec<(Ty, Ty)>,
    /// Variables a `!` was coerced to: unknown at the end, they are `!`
    /// (2024) or `()` (before), as for rustc's diverging variables.
    diverging: Vec<Ty>,
    /// The call being checked has a `#[rustc_splat]` parameter spread into its arguments.
    splatted: bool,
    /// In a pattern that can fail to match: an array is not inferred for a slice pattern.
    refutable: bool,
    loops: Vec<Loop<'s>>,
    errors: FastMap<ErrorKind, usize>,
    /// Each error, where it was found.
    pub(super) located: Vec<(NodeId, ErrorKind)>,
    /// The types written as generic arguments (`f::<Foo<T>>()`): not values, so their size is judged by the item they are arguments of.
    arg_written: FastSet<NodeId>,
    /// The block written for each aggregate constant argument.
    pub(super) written_consts: crate::hash::FastMap<crate::ty::ConstId, NodeId>,
    /// Nodes already counted as errors.
    reported: FastSet<NodeId>,
    /// Checking the ends of a range pattern.
    in_range_pat: bool,
    /// What the body may assume (`traits.rs`).
    pub(super) env_preds: Vec<Pred>,
    /// While ranking specialising impls: a generic parameter has only the
    /// auto traits and `Freeze` its bounds give it, so that `impl<T:
    /// FreezeMarker>` is more specific than `impl<T>` (`traits.rs`).
    pub(super) params_strict: bool,
    /// Predicates on variables, from generic items used in the body.
    pub(super) obligations: Vec<Pred>,
    /// `S<_>::T` as written (with holes) and as filled.
    hole_map: Vec<(Ty, Ty)>,
    /// Generic functions used, each where, with its arguments: their
    /// bounds must hold once the body's types are known.
    pub(super) wanted: Vec<(NodeId, DefId, Vec<Ty>)>,
    /// Method calls whose inherent impl's bounds were not yet of known
    /// types when the method was found.
    late_bounds: FastSet<NodeId>,
    /// `[e; _]`: the element, and the length to be inferred (`Copy` is asked if it comes to be more than 1).
    repeat_holes: Vec<(NodeId, Ty, Ty)>,
    /// Bounds `for` and `?` need, judged once the body's types are known.
    pub(super) needed: Vec<Required>,
    /// Negative bounds (`T: !Copy`) of what is used: where, type, trait.
    pub(super) neg_needed: Vec<(NodeId, Ty, DefId)>,
    /// Results of async blocks and closures, not known while `?` is met.
    pub(super) async_rets: Vec<Ty>,
    pub(super) late_try: Vec<(NodeId, Ty, DefId, Ty)>,
    /// A type alias's `impl Trait` bounds the hidden type must meet with only the alias's own where clauses: (at, hidden, trait, args, alias, alias args).
    pub(super) alias_needed: Vec<(NodeId, Ty, DefId, Vec<Ty>, DefId, Vec<Ty>)>,
    /// What a type alias's hidden type needs to be well formed, met from the alias's own
    /// where clauses: the hidden type, the alias and its arguments.
    pub(super) alias_wf: Vec<(NodeId, Ty, DefId, Vec<Ty>)>,
    /// The types written in the body, to be judged well formed.
    written: Vec<(NodeId, Ty)>,
    /// Comparisons an impl was chosen for, whose own bounds are still to
    /// be judged: the left side, the operator's trait, the right side.
    pub(super) compared: Vec<(NodeId, Ty, DefId, Ty)>,
    /// Numbers negated, which must not turn out unsigned.
    negated: Vec<(NodeId, Ty, bool)>,
    /// Projections waiting for their types to be known: `<args>::assoc`
    /// is the variable.
    pub(super) pending: Vec<(DefId, crate::ty::List, Ty)>,
    /// The expression being checked: where a projection settled later is blamed.
    pub(super) cur_expr: Option<NodeId>,
    /// Trait functions used by path (`T::func`), for the `const` checks.
    pub(super) const_uses: Vec<(NodeId, DefId, Vec<Ty>)>,
    /// Whether a `const` impl's own `[const]` bounds are asked of what it was given (the check of `const impl`s).
    pub(super) const_deep: bool,
    /// How many `const { }` blocks the expression being checked is in.
    pub(super) in_const_block: u32,
    /// The callee expressions of calls.
    pub(super) called_paths: FastSet<NodeId>,
    pub(super) const_block_nodes: FastSet<NodeId>,
    /// The expressions inside a closure's body (no `const` context of their own).
    pub(super) closure_nodes: FastSet<NodeId>,
    in_closure: u32,
    pub(super) pending_at: FastMap<Ty, NodeId>,
    /// Trait predicates on a known type whose trait arguments are still
    /// variables (`NonNull<u8>: From<Unique<?T>>`): selecting the impl
    /// once only one matches says what the variables are.
    pub(super) pending_traits: Vec<(Ty, DefId, crate::ty::List)>,
    /// Obligations judged only at the end of the body (a repeated element's `Copy`).
    pub(super) late_traits: Vec<(Ty, DefId, crate::ty::List)>,
    pub(super) scope_cache: FastMap<DefId, bool>,
    /// Differential mode (`solve::diff`): the body's environment as the new solver takes it, by how many clauses it had.
    pub(super) diff_env: Option<(usize, crate::solve::EnvInterner, crate::solve::EnvId)>,
}

impl<'a, 's> FnCtxt<'a, 's> {
    /// A context for checking the body of `owner` (in crate `k`, `file`),
    /// or, with an owner that has no predicates, for selecting outside
    /// any body.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        tcx: &'a TyCtxt<'s>,
        r: &'a Resolver<'s>,
        crates: &'a [ParsedCrate<'s>],
        index: &'a Index<'s>,
        owner: DefId,
        k: u32,
        file: u32,
    ) -> Self {
        let ast = &crates[k as usize].files[file as usize].ast;
        let features = crates[k as usize].root_features();
        let mut cx = FnCtxt {
            tcx,
            r,
            env: Env { r, crates },
            infer: Infer::new(tcx),
            index,
            k,
            file,
            ast,
            owner,
            crates,
            types: FastMap::default(),
            methods: Vec::new(),
            consts: Vec::new(),
            adjustments: FastMap::default(),
            pat_derefs: FastMap::default(),
            pat_eats: Vec::new(),
            pat_smart: Vec::new(),
            deref_patterns: features.deref_patterns,
            yeet_expr: features.yeet_expr,
            sized_written: Vec::new(),
            bare_dyn_if: None,
            dyn_arms: false,
            sized_returned: Vec::new(),
            require_opaque_at: None,
            impl_trait_in_bindings: features.impl_trait_in_bindings,
            pin_peeled: None,
            pin_ergonomics: features.pin_ergonomics,
            ref_pat_eat: features.ref_pat_eat,
            ref_pat_structural: features.ref_pat_structural,
            mut_ref: features.mut_ref,
            type_changing_struct_update: features.type_changing_struct_update,
            cap_shared: 0,
            bindings: FastMap::default(),
            param_pats: FastSet::default(),
            adjusted: FastMap::default(),
            opaque_written: Vec::new(),
            implicit: FastMap::default(),
            hidden: Vec::new(),
            closures: Vec::new(),
            held_upvars: None,
            fn_ptr_closures: Vec::new(),
            cast_closures: Vec::new(),
            pointer_casts: Vec::new(),
            array_casts: Vec::new(),
            where_depth: 2,
            revealed: None,
            deferred_auto: Vec::new(),
            foreign_captured: Default::default(),
            select_nesting: 0,
            select_fuel: 0,
            opaque_blurs: Vec::new(),
            select_stack: Vec::new(),
            select_cycle: false,
            projecting: false,
            proj_nest: 0,
            skip_assumed: false,
            reveal_defaults: false,
            ret: tcx.unit(),
            coroutine: None,
            coroutine_attr: false,
            in_auto: false,
            auto_cache: FastMap::default(),
            callee: None,
            diverging: Vec::new(),
            splatted: false,
            refutable: false,
            try_blocks: Vec::new(),
            ret_failed: None,
            defined: FastMap::default(),
            defined_more: Vec::new(),
            loops: Vec::new(),
            errors: FastMap::default(),
            located: Vec::new(),
            arg_written: FastSet::default(),
            written_consts: Default::default(),
            reported: FastSet::default(),
            in_range_pat: false,
            env_preds: Vec::new(),
            params_strict: false,
            obligations: Vec::new(),
            hole_map: Vec::new(),
            wanted: Vec::new(),
            late_bounds: FastSet::default(),
            repeat_holes: Vec::new(),
            needed: Vec::new(),
            neg_needed: Vec::new(),
            async_rets: Vec::new(),
            late_try: Vec::new(),
            alias_needed: Vec::new(),
            alias_wf: Vec::new(),
            written: Vec::new(),
            compared: Vec::new(),
            negated: Vec::new(),
            pending: Vec::new(),
            pending_traits: Vec::new(),
            late_traits: Vec::new(),
            cur_expr: None,
            const_uses: Vec::new(),
            const_deep: false,
            in_const_block: 0,
            called_paths: FastSet::default(),
            const_block_nodes: FastSet::default(),
            closure_nodes: FastSet::default(),
            in_closure: 0,
            pending_at: FastMap::default(),
            scope_cache: FastMap::default(),
            diff_env: None,
        };
        cx.env_predicates();
        cx
    }

    /// What closure `c` (of this body) captures: every local of an
    /// enclosing body it uses, in order of first use. A capture is by value
    /// in a `move` closure, or where the body moves a value that is not
    /// `Copy` out of it (directly, or into a `move` closure inside it);
    /// otherwise by reference. Whole variables are captured, not the
    /// fields used, which behaves the same while nothing is dropped.
    pub(super) fn captures(&mut self, c: crate::ty::ClosureId) -> Vec<super::Capture> {
        let ast = self.ast;
        let (_, _, node) = self.tcx.closure_at(c);
        let is_move = |n: NodeId| ast.children(n).iter().any(|&k| ast.kind(k) == Kind::Keyword && ast.token(k).0 == "move");
        // The closure's nodes in source order, each with its parent and
        // the innermost closure it is in.
        let mut nodes: Vec<(NodeId, NodeId, NodeId)> = Vec::new();
        let mut stack = vec![(node, node, node)];
        while let Some((n, parent, closure)) = stack.pop() {
            nodes.push((n, parent, closure));
            let inner = if ast.kind(n) == Kind::Closure { n } else { closure };
            for &k in ast.children(n).iter().rev() {
                stack.push((k, n, inner));
            }
        }
        let inside: FastSet<NodeId> = nodes.iter().map(|x| x.0).collect();
        let parent_of: FastMap<NodeId, NodeId> = nodes.iter().map(|x| (x.0, x.1)).collect();
        let copy = self.lang("copy");
        let mut out: Vec<super::Capture> = Vec::new();
        for &(n, parent, closure) in &nodes {
            let path = match ast.kind(n) {
                Kind::PathExpr => ast.children(n).first().copied(),
                // `S { a }`: its name is a use of the local `a`, by value.
                Kind::FieldInit => match ast.children(n).iter().copied().filter(|&c| ast.kind(c) != Kind::Attribute).collect::<Vec<_>>()[..] {
                    [name] if ast.kind(name) == Kind::Name => Some(name),
                    _ => None,
                },
                _ => None,
            };
            let Some(path) = path else { continue };
            let Some(Res::Local(p)) = self.res(path) else { continue };
            let p = *p;
            if inside.contains(&p) {
                continue;
            }
            // `move(e)` in a closure evaluates `e` where the closure is made
            // (the enclosing body's use, not a capture); in an inner closure
            // that is a use by value of this one.
            let mut in_move = false;
            let mut w = n;
            while w != closure && w != node {
                w = parent_of.get(&w).copied().unwrap_or(node);
                in_move |= ast.kind(w) == Kind::MoveExpr && w != closure;
            }
            if in_move && closure == node {
                continue;
            }
            // Whether this use takes the value (rather than a place).
            let mut child = n;
            let mut up = parent;
            while ast.kind(up) == Kind::Paren && up != node {
                child = up;
                up = parent_of.get(&up).copied().unwrap_or(node);
            }
            let first = ast.children(up).first() == Some(&child);
            let borrowed = matches!(self.adjustments.get(&child).and_then(|a| a.first()), Some(Adjust::Borrow(_) | Adjust::Deref | Adjust::OverloadedDeref));
            let place_use = borrowed
                || match ast.kind(up) {
                    // (`let P = *v`: a pattern that binds by move takes the value.)
                    Kind::Unary
                        if parent_of.get(&up).is_some_and(|&l| matches!(ast.kind(l), Kind::Let | Kind::LetStmt) && ast.children(l).last() == Some(&up) && self.pat_moves(ast.children(l)[0])) =>
                    {
                        false
                    }
                    // (`let [ref a, ..] = x;`: a pattern that moves nothing
                    // names a place.)
                    Kind::LetStmt if !first && ast.children(up).last() == Some(&child) && !self.pat_moves(ast.children(up)[0]) => true,
                    Kind::Borrow | Kind::Unary => true,
                    // A method's receiver is a place only if it is
                    // borrowed (`borrowed`, from its adjustments): one taken
                    // by value (`hooks.run()`) is moved.
                    Kind::Match => first && !self.match_moves_enum(up, p),
                    Kind::Field | Kind::Index => first,
                    // A function value called: borrowed, unless the call
                    // consumes it (`FnOnce::call_once`).
                    Kind::Call => first && !self.methods.iter().any(|m| m.0 == up && self.r.defs[m.1.0 as usize].name == "call_once"),
                    // (`if let P = x`: a pattern that binds by move takes the value.)
                    Kind::Let => !first && !(ast.children(up).last() == Some(&child) && self.pat_moves(ast.children(up)[0])),
                    // `_ = v` names a place and takes nothing.
                    Kind::Binary if !first && ast.kind(ast.children(up)[0]) == Kind::Underscore && ast.children(up).get(1).is_some_and(|&o| ast.text(o) == "=") => true,
                    // (A comparison borrows both its operands: `x == y` is `PartialEq::eq(&x, &y)`.)
                    Kind::Binary if ast.children(up).get(1).is_some_and(|&o| matches!(ast.text(o).as_str(), "==" | "!=" | "<=" | ">=" | "<" | ">")) => true,
                    Kind::Binary => first && ast.children(up).get(1).is_some_and(|&o| ast.text(o).ends_with('=')),
                    _ => false,
                };
            let value_use = !place_use || closure != node && is_move(closure);
            let by_value = is_move(node)
                || value_use && {
                    let t = self.types.get(&p).copied().map(|t| self.infer.resolve(t));
                    match (t, copy) {
                        (Some(t), Some(cp)) => match self.tcx.kind(t) {
                            TyKind::Ref(Mutbl::Not, _) => false,
                            _ => !self.select(t, cp, &[], 0).holds(),
                        },
                        _ => false,
                    }
                };
            let whole = !(ast.kind(up) == Kind::Field && first) || self.env.crates[self.k as usize].edition < crate::lexer::Edition::E2021;
            match out.iter_mut().find(|x| x.local == p) {
                Some(x) => {
                    x.by_value |= by_value;
                    x.whole |= whole;
                }
                None => out.push(super::Capture { local: p, by_value, whole }),
            }
        }
        out
    }

    /// The locals of the async block (or `async fn`) `c` that its future holds across an
    /// `.await`: declared before one, and used after it or never used before it (still to be
    /// dropped). The arguments of an `async fn` are always held.
    pub(super) fn held_locals(&mut self, c: crate::ty::ClosureId) -> Vec<NodeId> {
        let ast = self.ast;
        let (_, _, node) = self.tcx.closure_at(c);
        if ast.kind(node) == Kind::Closure {
            return Vec::new();
        }
        let is_fn = ast.kind(node) == Kind::Fn;
        let mut awaits: Vec<(u32, u32)> = Vec::new();
        let mut pats: Vec<(NodeId, NodeId, bool)> = Vec::new();
        let mut uses: Vec<(NodeId, u32)> = Vec::new();
        let mut temps: Vec<NodeId> = Vec::new();
        // Places assigned to (`x = v`, `x.0 = v`): the local and where the place starts.
        let mut assigned: Vec<(NodeId, u32)> = Vec::new();
        // (node, innermost scope, in a parameter)
        let mut stack = vec![(node, node, false)];
        while let Some((n, scope, param)) = stack.pop() {
            let k = ast.kind(n);
            if n != node && matches!(k, Kind::Closure | Kind::Fn | Kind::Impl | Kind::Trait | Kind::Mod) {
                continue;
            }
            // (An inner async block holds its own.)
            if n != node && k == Kind::Block && ast.children(n).is_empty() && false {
                continue;
            }
            match k {
                Kind::Await => awaits.push((ast.node(n).first, ast.node(n).end)),
                // A value borrowed or dereferenced where it is made (`*m.lock().unwrap()`) is a temporary, held to the end of the statement.
                Kind::Unary | Kind::Borrow
                    if ast.children(n).last().is_some_and(|&o| matches!(ast.kind(o), Kind::Call | Kind::MethodCall))
                        && (k == Kind::Borrow || ast.children(n).first().is_some_and(|&o| ast.text(o) == "*")) =>
                {
                    temps.push(*ast.children(n).last().unwrap());
                }
                Kind::IdentPat if self.res(n).is_none() => pats.push((n, scope, param)),
                Kind::PathExpr => {
                    if let Some(&p) = ast.children(n).first()
                        && let Some(&Res::Local(l)) = self.res(p)
                    {
                        uses.push((l, ast.node(n).first));
                    }
                }
                Kind::Binary if ast.children(n).get(1).is_some_and(|&o| ast.text(o) == "=") => {
                    let mut lhs = ast.children(n)[0];
                    while ast.kind(lhs) == Kind::Field && let Some(&x) = ast.children(lhs).first() {
                        lhs = x;
                    }
                    if ast.kind(lhs) == Kind::PathExpr
                        && let Some(&p) = ast.children(lhs).first()
                        && let Some(&Res::Local(l)) = self.res(p)
                    {
                        assigned.push((l, ast.node(lhs).first));
                    }
                }
                _ => {}
            }
            let inner_scope = if matches!(k, Kind::Block | Kind::MatchArm) { n } else { scope };
            let in_param = param || k == Kind::Param && is_fn;
            for &c in ast.children(n) {
                stack.push((c, inner_scope, in_param));
            }
        }
        let copy = self.lang("copy");
        let mut out = Vec::new();
        for t in temps {
            let (a, b) = (ast.node(t).first, ast.node(t).end);
            if awaits.iter().any(|&(a0, a1)| a0 <= a && b <= a1 && a < a1) && let Some(&ty) = self.types.get(&t) {
                let ty = self.infer.resolve(ty);
                if !self.tcx.has_infer(ty) && !self.tcx.has_error(ty) && !matches!(self.tcx.kind(ty), TyKind::Ref(..)) {
                    out.push(t);
                }
            }
        }
        for (pat, scope, param) in pats {
            let decl_end = ast.node(pat).end;
            let scope_end = ast.node(scope).end;
            let Some(t) = self.types.get(&pat).copied().map(|t| self.infer.resolve(t)) else { continue };
            if self.tcx.has_infer(t) || self.tcx.has_error(t) {
                continue;
            }
            let held = param
                || awaits.iter().any(|&(a0, a1)| {
                    if decl_end > a0 || a1 > scope_end {
                        return false;
                    }
                    let after = uses.iter().any(|&(l, at)| l == pat && at >= a1);
                    let before = uses.iter().any(|&(l, at)| l == pat && at >= decl_end && at < a0);
                    // (The last use before the `.await` being an assignment: whatever was moved out is put back.)
                    let last = uses.iter().filter(|&&(l, at)| l == pat && at >= decl_end && at < a0).map(|x| x.1).max();
                    let reinit = last.is_some_and(|at| assigned.contains(&(pat, at)));
                    after || (!before || reinit) && copy.is_some_and(|cp| !self.select(t, cp, &[], 0).holds())
                });
            if held {
                out.push(pat);
            }
        }
        out
    }

    /// Whether a pattern binds a non-`Copy` value by move.
    fn pat_moves(&mut self, pat: NodeId) -> bool {
        let ast = self.ast;
        let copy = self.lang("copy");
        let mut stack = vec![pat];
        let mut moves = false;
        while let Some(q) = stack.pop() {
            if ast.kind(q) == Kind::IdentPat && self.res(q).is_none() && !ast.tokens_of(q).iter().any(|t| t.0 == "ref") {
                let ty = self.types.get(&q).copied().map(|t| self.infer.resolve(t));
                moves |= match (ty, copy) {
                    (Some(t), Some(cp)) => !matches!(self.tcx.kind(t), TyKind::Ref(Mutbl::Not, _)) && !self.select(t, cp, &[], 0).holds(),
                    _ => false,
                };
            }
            stack.extend_from_slice(ast.children(q));
        }
        moves
    }

    /// Whether `match x { .. }` (scrutinee the local `p`) moves a non-`Copy`
    /// value out of an enum that is not a single exhaustive variant: the
    /// variant cannot be told apart from the rest, so the whole of `x` is
    /// captured by value (a struct or one-variant enum captures its fields).
    fn match_moves_enum(&mut self, m: NodeId, p: NodeId) -> bool {
        let ast = self.ast;
        let Some(t) = self.types.get(&p).copied().map(|t| self.infer.resolve(t)) else { return false };
        if self.tcx.has_infer(t) {
            return false;
        }
        let TyKind::Adt(d, _) = self.tcx.kind(t) else { return false };
        let Some(adt) = self.tcx.adts.get(&d) else { return false };
        if adt.kind != crate::ty::AdtKind::Enum {
            return false;
        }
        let def = &self.r.defs[d.0 as usize];
        let single = adt.variants.len() == 1 && !crate::session::has_attribute(&self.crates[def.krate as usize].files[def.file as usize].ast, def.node, "non_exhaustive");
        if single {
            return false;
        }
        let Some(cp) = self.lang("copy") else { return false };
        let mut stack: Vec<NodeId> = Vec::new();
        for &arm in ast.children(m) {
            if ast.kind(arm) == Kind::MatchArm
                && let Some(&pat) = ast.children(arm).first()
            {
                stack.push(pat);
            }
        }
        while let Some(x) = stack.pop() {
            if ast.kind(x) == Kind::IdentPat && self.res(x).is_none() && matches!(self.bindings.get(&x), Some(BindingMode::Value)) {
                if let Some(bt) = self.types.get(&x).copied().map(|t| self.infer.resolve(t))
                    && !self.tcx.has_infer(bt)
                    && !matches!(self.tcx.kind(bt), TyKind::Ref(Mutbl::Not, _))
                    && !self.select(bt, cp, &[], 0).holds()
                {
                    return true;
                }
            }
            for &c in ast.children(x) {
                if format!("{:?}", ast.kind(c)).ends_with("Pat") {
                    stack.push(c);
                }
            }
        }
        false
    }

    /// A reference to something unsized, or to a type with unsized arguments (it may coerce).
    fn unsizable_pointee(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        let TyKind::Ref(_, x) = tcx.kind(t) else { return false };
        let unsized_ = |y: Ty| matches!(tcx.kind(y), TyKind::Slice(_) | TyKind::Str | TyKind::Dyn(_) | TyKind::Array(..));
        unsized_(x) || matches!(tcx.kind(x), TyKind::Adt(_, l) if tcx.tys(l).into_iter().any(unsized_))
    }

    /// `where for<T> T: Trait`: holds of every `T` only through a blanket impl
    /// of the trait that asks nothing of `T`.
    fn binder_bounds(&mut self, n: NodeId, d: DefId) {
        if !matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn) {
            return;
        }
        let (k, f, node) = self.env.at_of(d);
        let ast = self.env.ast(k, f);
        let Some(w) = ast.child(node, Kind::WhereClause) else { return };
        for &pred in ast.children(w) {
            if ast.kind(pred) != Kind::WherePredicate {
                continue;
            }
            let Some(g) = ast.child(pred, Kind::ForLifetimes) else { continue };
            let names: Vec<String> = ast
                .children(g)
                .iter()
                .filter(|&&c| ast.kind(c) == Kind::TypeParam)
                .map(|&c| ast.text(c).split([':', '=']).next().unwrap_or("").trim().to_string())
                .collect();
            if names.is_empty() {
                continue;
            }
            let bounded = ast.children(pred).iter().copied().find(|&c| crate::lower::is_type(ast.kind(c)));
            if !bounded.is_some_and(|b| names.iter().any(|x| x.as_str() == ast.text(b).trim())) {
                continue;
            }
            let mut bounds = Vec::new();
            let mut stack: Vec<NodeId> = ast.children(pred).iter().copied().filter(|&c| ast.kind(c) != Kind::ForLifetimes).collect();
            while let Some(c) = stack.pop() {
                if ast.kind(c) == Kind::TraitBound {
                    bounds.push(c);
                } else {
                    stack.extend(ast.children(c).iter().copied());
                }
            }
            for b in bounds {
                let text = ast.text(b).trim().to_string();
                if text.starts_with('?') || text.starts_with("for") {
                    continue;
                }
                let name = text.split(['<', '(']).next().unwrap_or("").rsplit("::").next().unwrap_or("").trim();
                let traits: Vec<DefId> = (0..self.r.defs.len()).map(|i| DefId(i as u32)).filter(|&t| self.r.defs[t.0 as usize].kind == DefKind::Trait && self.r.defs[t.0 as usize].name == name).collect();
                if traits.is_empty() {
                    continue;
                }
                let holds = traits.iter().any(|t| {
                    self.index.trait_impls.get(t).is_some_and(|e| {
                        e.blanket.iter().any(|&i| {
                            let imp = &self.tcx.impls[i];
                            !imp.negative && self.tcx.predicates[imp.def.0 as usize].iter().all(|p| matches!(p, Pred::Trait(_, b) if self.tcx.lang.get("sized") == Some(&b.def)))
                        })
                    })
                });
                if !holds {
                    self.err(n, ErrorKind::TraitNotImplemented);
                }
            }
        }
    }

    /// The bounds written on a fn's own generics: `(bounded name, trait name, higher-ranked)`,
    /// where higher-ranked means a `for<'a>` binder whose lifetime the trait's arguments use.
    fn written_bounds(&self, d: DefId) -> Vec<(String, String, bool)> {
        let (k, f, node) = self.env.at_of(d);
        let ast = self.env.ast(k, f);
        let mut out = Vec::new();
        let mut one = |subject: String, outer: Option<NodeId>, root: NodeId, out: &mut Vec<(String, String, bool)>| {
            let mut stack = vec![root];
            while let Some(c) = stack.pop() {
                if ast.kind(c) == Kind::TraitBound {
                    out.extend(self.trait_bound_of(ast, c, outer).map(|(t, hr)| (subject.clone(), t, hr)));
                } else {
                    stack.extend(ast.children(c).iter().copied());
                }
            }
        };
        if let Some(g) = ast.child(node, Kind::Generics) {
            for &c in ast.children(g) {
                if ast.kind(c) == Kind::TypeParam {
                    let name = ast.text(c).split([':', '=']).next().unwrap_or("").trim().to_string();
                    one(name, None, c, &mut out);
                }
            }
        }
        if let Some(w) = ast.child(node, Kind::WhereClause) {
            for &pred in ast.children(w) {
                if ast.kind(pred) != Kind::WherePredicate {
                    continue;
                }
                let outer = ast.child(pred, Kind::ForLifetimes);
                let Some(b) = ast.children(pred).iter().copied().find(|&c| crate::lower::is_type(ast.kind(c))) else { continue };
                let subject = ast.text(b).trim().to_string();
                for &c in ast.children(pred) {
                    if c != b && ast.kind(c) != Kind::ForLifetimes {
                        one(subject.clone(), outer, c, &mut out);
                    }
                }
            }
        }
        out
    }

    /// A trait bound's trait name, and whether it is `for<'a> Tr<'a>`: higher-ranked with the
    /// bound lifetime in the trait's arguments (not the `Fn(&T)` sugar, which elides it).
    fn trait_bound_of(&self, ast: &Ast, b: NodeId, outer: Option<NodeId>) -> Option<(String, bool)> {
        let path = ast.child(b, Kind::Path)?;
        let text = ast.text(path);
        let name = text.split('<').next().unwrap_or("").rsplit("::").next().unwrap_or("").trim().to_string();
        let mut lts = Vec::new();
        for f in [outer, ast.child(b, Kind::ForLifetimes)].into_iter().flatten() {
            lts.extend(ast.children(f).iter().filter(|&&c| ast.kind(c) == Kind::LifetimeParam).map(|&c| ast.text(c).split(':').next().unwrap_or("").trim().to_string()));
        }
        let args = text.split_once('<').map(|x| x.1).unwrap_or("");
        let hr = !text.contains('(') && lts.iter().any(|l| !l.is_empty() && args.contains(l.as_str()));
        if name.is_empty() { None } else { Some((name, hr)) }
    }

    /// `for<'t> F: Foo<'t>` asked of a caller's type parameter `F`: the caller must have a
    /// higher-ranked bound for it, directly or through a higher-ranked supertrait.
    fn hr_bounds(&mut self, n: NodeId, d: DefId, args: &[Ty]) {
        let tcx = self.tcx;
        if !matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn) || self.r.defs[self.owner.0 as usize].kind != DefKind::Fn {
            return;
        }
        let demands: Vec<_> = self.written_bounds(d).into_iter().filter(|b| b.2).collect();
        if demands.is_empty() {
            return;
        }
        let params = tcx.all_params(d);
        let mine = self.written_bounds(self.owner);
        for (subject, tname, _) in demands {
            let Some(i) = params.iter().position(|&p| tcx.params[p.0 as usize].name == subject) else { continue };
            let TyKind::Param(q) = tcx.kind(self.infer.resolve(args[i])) else { continue };
            let qd = &tcx.params[q.0 as usize];
            if qd.owner != self.owner {
                continue;
            }
            // (Traits of the same file as the item: names alone collide across a session.)
            let (ck, cf, _) = self.env.at_of(self.owner);
            let traits_named = |name: &str| -> Vec<DefId> { (0..self.r.defs.len()).map(|i| DefId(i as u32)).filter(|&t| {
                let def = &self.r.defs[t.0 as usize];
                def.kind == DefKind::Trait && def.name == name && def.krate == ck && def.file == cf
            }).collect() };
            let theirs = traits_named(&tname);
            if theirs.is_empty() || theirs.iter().any(|t| self.index.trait_impls.get(t).is_some_and(|e| !e.blanket.is_empty())) {
                continue;
            }
            // Every higher-ranked bound the caller has for it, with their supertraits.
            let mut seen: FastSet<(String, bool)> = FastSet::default();
            let mut work: Vec<(String, bool)> = mine.iter().filter(|b| b.0 == qd.name).map(|b| (b.1.clone(), b.2)).collect();
            while let Some((t, hr)) = work.pop() {
                if !seen.insert((t.clone(), hr)) {
                    continue;
                }
                for td in traits_named(&t) {
                    let (k, f, node) = self.env.at_of(td);
                    let ast = self.env.ast(k, f);
                    for &c in ast.children(node) {
                        if ast.kind(c) != Kind::Bounds {
                            continue;
                        }
                        for &b in ast.children(c) {
                            if ast.kind(b) == Kind::TraitBound
                                && let Some((s, shr)) = self.trait_bound_of(ast, b, None)
                            {
                                work.push((s, hr || shr));
                            }
                        }
                    }
                }
            }
            if !seen.contains(&(tname.clone(), true)) {
                self.err(n, ErrorKind::TraitNotImplemented);
            }
        }
    }

    /// E0277: the bounds of the generic functions used (and, for a
    /// trait's method, the trait itself of its `Self`) that no impl or
    /// assumption satisfies. Only predicates wholly known are judged.
    fn check_bounds(&mut self, skip: &FastSet<NodeId>) {
        let tcx = self.tcx;
        let mut wanted = self.wanted.clone();
        // (A method called with `.` has its impl's bounds judged as part
        // of finding it.)
        let by_path = wanted.len();
        wanted.extend(self.methods.iter().cloned());
        // (And a trait's constant has its trait asked of its `Self`.)
        let trait_consts: Vec<_> = self.consts.iter().filter(|c| self.trait_of(c.1).is_some()).cloned().collect();
        wanted.extend(trait_consts);
        for (n, d, args) in std::mem::take(&mut self.const_uses) {
            if tcx.all_params(d).len() == args.len() && !skip.contains(&n) && self.called_paths.contains(&n) {
                self.check_const(n, d, &args, true);
                // (`A::from(x)` of a concrete type: `A: From<?T>`, once `x` settled `?T`; not through references, which coerce.)
                let plain = args.iter().all(|&a| {
                    let r = self.infer.resolve(a);
                    !tcx.has_infer(r) && !self.unsizable_pointee(r) && !matches!(tcx.kind(r), TyKind::Ptr(..) | TyKind::Param(_) | TyKind::Projection(..) | TyKind::Opaque(..) | TyKind::Error)
                });
                if plain && self.trait_of(d).is_some() {
                    self.require_item(n, d, &args);
                    if let Some(tr) = self.trait_of(d) {
                        let targs = args[1..tcx.all_params(tr).len()].to_vec();
                        self.oblig().require(n, args[0], tr, targs);
                    }
                }
            }
        }
        for (i, (n, d, args)) in wanted.into_iter().enumerate() {
            let params = tcx.all_params(d);
            if params.len() != args.len() || skip.contains(&n) {
                continue;
            }
            // (A function named but not called asks the `[const]` bounds of its parameters too: it may be a `[const] Fn` argument.)
            let called = true;
            self.check_const(n, d, &args, called);
            self.require_item(n, d, &args);
            self.binder_bounds(n, d);
            self.hr_bounds(n, d, &args);
            // A projection in a parameter's type (`x: T::A`) is a bound of its own.
            if matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn)
                && let Some(Some(sid)) = tcx.fn_sig.get(d.0 as usize)
            {
                let sig = tcx.sig_of(*sid);
                let mut asked = Vec::new();
                for x in tcx.tys(sig.inputs) {
                    super::wf::projections(tcx, &self.env, x, &mut asked);
                }
                for (ty, tr, targs) in asked {
                    let s = |t: Ty| subst(tcx, t, &params, &args);
                    let ty = s(ty);
                    if matches!(tcx.kind(self.infer.resolve(ty)), TyKind::Dyn(_)) {
                        continue;
                    }
                    let targs: Vec<Ty> = targs.into_iter().map(s).collect();
                    self.oblig().register(n, ty, tr, targs, ErrorKind::TraitAlsoNotImplemented(1));
                }
            }
            // What a trait's item asks of the trait, in `d`'s parameters.
            let mut preds: Vec<(Ty, DefId, Vec<Ty>)> = Vec::new();
            if let Some(tr) = self.trait_of(d) {
                let tparams = tcx.all_params(tr);
                if let Some(&first) = params.first()
                    && !tparams.is_empty()
                {
                    let own: Vec<Ty> = tparams.iter().map(|&p| self.mk(TyKind::Param(p))).collect();
                    preds.push((self.mk(TyKind::Param(first)), tr, own[1..].to_vec()));
                    // The trait's `where` clauses on other than `Self`
                    // are not implied by implementing it.
                    for p in &tcx.predicates[tr.0 as usize] {
                        if let Pred::Trait(t, b) = p
                            && *t != own[0]
                        {
                            preds.push((*t, b.def, tcx.tys(b.args).to_vec()));
                        }
                    }
                }
            }
            for (&p, &a) in params.iter().zip(&args) {
                let a = self.infer.resolve(a);
                if super::wf::bad_argument(tcx, &self.env, self.owner, p, a) || super::wf::returns_unsized(tcx, &self.env, self.owner, a) {
                    self.err(n, ErrorKind::TraitNotImplemented);
                }
            }
            // The impl a trait's item is reached through takes its parameters sized: `<str as Tr>::f` of `impl<T> Tr for T`.
            if i < by_path
                && let Some(tr) = self.trait_of(d)
            {
                let np = tcx.all_params(tr).len();
                let targs: Vec<Ty> = args.iter().take(np).map(|&a| self.infer.resolve(a)).collect();
                if targs.len() == np && !targs.iter().any(|&a| tcx.has_infer(a) || tcx.has_error(a)) {
                    let sp = self.probe();
                    let sel = self.select(targs[0], tr, &targs[1..], 0);
                    let sel = match sel {
                        super::traits::Select::Yes(super::traits::Source::Impl(ii, iargs)) => Some((ii, iargs.into_iter().map(|a| self.infer.resolve(a)).collect::<Vec<Ty>>())),
                        _ => None,
                    };
                    self.rollback(sp);
                    if let Some((ii, iargs)) = sel {
                        let imp = tcx.impls[ii].def;
                        let ip = tcx.all_params(imp);
                        if ip.len() == iargs.len() && ip.iter().zip(&iargs).any(|(&p, &a)| !tcx.has_infer(a) && matches!(tcx.kind(a), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_)) && super::wf::bad_argument(tcx, &self.env, imp, p, a)) {
                            self.err(n, ErrorKind::TraitNotImplemented);
                        }
                    }
                }
            }
            for (t, tr, targs) in preds {
                let s = |t: Ty| subst(tcx, t, &params, &args);
                self.oblig().require(n, s(t), tr, targs.into_iter().map(s).collect());
            }
            // A function of an inherent impl, named by path, needs the
            // impl's bounds. With the type's arguments written
            // (`S::<No>::new`), there is no such function (E0599).
            if i < by_path
                && let Some(imp) = self.inherent_impl_of(d)
            {
                let why = if self.writes_type_args(n) { ErrorKind::MethodNotFound } else { ErrorKind::TraitNotImplemented };
                for (t, tr, targs) in bounds_at(tcx, imp, &params, &args) {
                    self.oblig().register(n, t, tr, targs, why.clone());
                }
            }
        }
    }

    /// Whether path expression `n` writes the arguments of the type its
    /// last segment is looked up in.
    fn writes_type_args(&self, n: NodeId) -> bool {
        let ast = self.ast;
        let Some(path) = ast.child(n, Kind::Path) else { return false };
        if ast.child(path, Kind::QSelf).is_some() {
            return true;
        }
        let segs: Vec<NodeId> = ast.children(path).iter().copied().filter(|&s| ast.kind(s) == Kind::Segment).collect();
        segs.len() >= 2 && ast.child(segs[segs.len() - 2], Kind::GenericArgs).is_some()
    }

    /// Whether the impl comparing `a` with `b` asks for a comparison that
    /// nothing makes.
    fn incomparable(&mut self, a: Ty, tr: DefId, b: Ty, depth: u32) -> bool {
        let tcx = self.tcx;
        if depth > 4 || !self.is_judged(a) || !self.is_judged(b) {
            return false;
        }
        let p = self.probe();
        let asked = match self.select(a, tr, &[b], 0) {
            super::traits::Select::No => {
                self.rollback(p);
                return depth > 0 || matches!(tcx.kind(self.infer.shallow(a)), TyKind::Adt(..) | TyKind::Array(..) | TyKind::Tuple(_));
            }
            super::traits::Select::Yes(super::traits::Source::Impl(i, args)) => {
                let def = tcx.impls[i].def;
                let params = tcx.all_params(def);
                                let mut asked = Vec::new();
                for p in &tcx.predicates[def.0 as usize] {
                    if let Pred::Trait(t, r) = p
                        && r.def == tr
                        && params.len() == args.len()
                    {
                        let s = |t: Ty| subst(tcx, t, &params, &args);
                        if let [other] = tcx.tys(r.args)[..] {
                            asked.push((self.infer.resolve(s(*t)), self.infer.resolve(s(other))));
                        }
                    }
                }
                asked
            }
            _ => Vec::new(),
        };
        self.rollback(p);
        asked.into_iter().any(|(a, b)| !tcx.has_infer(a) && !tcx.has_infer(b) && self.incomparable(a, tr, b, depth + 1))
    }

    /// What an operator `lang` with no impl for `lhs` is: arithmetic on a
    /// number is a trait bound not satisfied (E0277), as its other
    /// operands have impls; anything else, E0369.
    fn no_operator(&self, lhs: Ty, lang: &str) -> ErrorKind {
        let number = matches!(self.tcx.kind(lhs), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_))
            || matches!(self.infer.var_kind(lhs), Some(VarKind::Int | VarKind::Float));
        // (A value that diverges is `!` there: `!: Add<A>` is the bound unmet.)
        let diverging = matches!(self.tcx.kind(lhs), TyKind::Never) || self.infer.var_kind(lhs) == Some(VarKind::General) && self.diverging.iter().any(|&d| self.infer.shallow(d) == lhs);
        if (number || diverging) && !matches!(lang, "eq" | "partial_ord") {
            ErrorKind::TraitNotImplemented
        } else {
            ErrorKind::BinaryOpNotImplemented
        }
    }

    /// Whether `e` is something `=` may write to: a place, or a pattern of
    /// them.
    fn assignable(&self, e: NodeId) -> bool {
        match self.ast.kind(e) {
            Kind::Literal | Kind::MethodCall | Kind::Binary | Kind::Borrow | Kind::Cast | Kind::Block | Kind::If | Kind::Match => false,
            Kind::Paren => self.ast.children(e).first().is_none_or(|&c| self.assignable(c)),
            // `S(a, b) = x`: a tuple constructor, of places; any other call is a value.
            Kind::Call => {
                let kids = self.ast.children(e);
                let ctor = kids.first().is_some_and(|&c| {
                    self.ast.kind(c) == Kind::PathExpr
                        && !matches!(self.ast.children(c).first().and_then(|&p| self.res(p)), Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn | DefKind::Const | DefKind::Static))
                });
                ctor && self.ast.child(e, Kind::Args).is_none_or(|a| self.ast.children(a).iter().all(|&x| self.assignable(x)))
            }
            Kind::Tuple => self.ast.children(e).iter().all(|&x| self.assignable(x)),
            Kind::PathExpr => {
                let named = self.ast.children(e).first().and_then(|&p| self.res(p));
                !matches!(named, Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::AssocConst | DefKind::Fn))
            }
            _ => true,
        }
    }

    /// E0277: a `for` over what is no iterator, a `?` whose residual the
    /// function's result cannot be made from.
    fn check_needed(&mut self) {
        // What `-> impl Trait` is must implement it: reported at the type
        // written.
        let (_, _, node) = self.env.at_of(self.owner);
        let written = self.ast.child(node, Kind::RetType).and_then(|r| self.ast.children(r).last().copied());
        if let Some(at) = written {
            let defined: Vec<(Ty, Ty)> = self.defined.values().copied().chain(self.defined_more.iter().copied()).collect();
            for (v, t) in defined {
                let TyKind::Opaque(o, l) = self.tcx.kind(t) else { continue };
                let def = self.tcx.opaque(o);
                let (params, args) = (self.tcx.all_params(def.owner), self.tcx.tys(l));
                let alias = self.r.defs[def.owner.0 as usize].kind == crate::resolve::DefKind::TypeAlias;
                let tail = self.ast.child(node, Kind::Block).and_then(|b| self.ast.children(b).last().copied().filter(|&c| crate::lower::is_expr(self.ast.kind(c))));
                for &n in &def.neg_bounds {
                    self.neg_needed.push((at, v, n));
                }
                if matches!(self.r.defs[def.owner.0 as usize].kind, crate::resolve::DefKind::TypeAlias | crate::resolve::DefKind::AssocType) {
                    self.alias_wf.push((tail.unwrap_or(at), v, def.owner, args.to_vec()));
                }
                for tr in def.bounds.clone() {
                    let tr = super::traits::subst_trait_ref(self.tcx, &tr, &params, &args);
                    if alias && self.tcx.tys(tr.args).len() <= 8 {
                        self.alias_needed.push((if !self.tcx.tys(tr.args).is_empty() { at } else { tail.unwrap_or(at) }, v, tr.def, self.tcx.tys(tr.args).to_vec(), def.owner, args.to_vec()));
                        continue;
                    }
                    let targs = self.tcx.tys(tr.args).to_vec();
                    self.oblig().require(at, v, tr.def, targs);
                }
            }
        }
        // What an impl method returns where its trait's says `impl Trait`.
        if let Some(at) = written
            && self.r.defs[self.owner.0 as usize].kind == crate::resolve::DefKind::AssocFn
            && let Some(parent) = self.tcx.generics[self.owner.0 as usize].parent
            && let Some(imp) = self.tcx.impl_index.get(&parent).map(|&n| &self.tcx.impls[n])
            && let Some(itr) = imp.trait_ref.clone()
            && let Some(sig) = self.tcx.fn_sig[self.owner.0 as usize]
            && let name = self.r.defs[self.owner.0 as usize].name
            && let Some(tf) = self.trait_item(itr.def, name, crate::resolve::Ns::Value)
            && let Some(tsig) = self.tcx.fn_sig[tf.0 as usize]
        {
            let out = self.tcx.sig_of(sig).output;
            let tout = self.tcx.sig_of(tsig).output;
            let simple = |cx: &Self, t: Ty| !cx.tcx.has_infer(t) && !has_opaque(cx.tcx, t) && !has_projection_ty(cx.tcx, t) && !matches!(cx.tcx.kind(t), TyKind::AsyncBlock(..) | TyKind::Error | TyKind::Param(_));
            if let TyKind::Opaque(o, _) = self.tcx.kind(tout)
                && simple(self, out)
            {
                let def = self.tcx.opaque(o);
                let params = self.tcx.all_params(tf);
                let mut args = vec![imp.self_ty];
                args.extend(self.tcx.tys(itr.args));
                if params.len() == args.len() && def.owner == tf {
                    for tr in def.bounds.clone() {
                        let tr = super::traits::subst_trait_ref(self.tcx, &tr, &params, &args);
                        let targs = self.tcx.tys(tr.args).to_vec();
                        if !targs.iter().any(|&a| has_opaque(self.tcx, a) || has_projection_ty(self.tcx, a)) {
                            self.oblig().require(at, out, tr.def, targs);
                        }
                    }
                }
            }
        }
        // What `main` returns must be `Termination`.
        let d = &self.r.defs[self.owner.0 as usize];
        if let Some(at) = written
            && d.kind == crate::resolve::DefKind::Fn
            && d.parent.is_some_and(|m| self.r.modules[m.0 as usize].parent.is_none())
            && self.ast.child(node, Kind::Name).is_some_and(|n| self.ast.text(n) == "main")
            && let Some(tr) = self.lang("termination")
        {
            let defined = self.defined.values().next().map(|&(v, _)| v);
            // (An `impl Trait` written is judged as that, not as what it
            // is.)
            let t = if self.ast.kind(at) == Kind::ImplTraitType { self.written_ty(at) } else { defined.unwrap_or(self.ret) };
            self.oblig().require(at, t, tr, Vec::new());
        }
        // The arguments of a call through an `Fn` trait are a tuple.
        for (n, d, args) in self.methods.clone() {
            let Some(tr) = self.tcx.generics[d.0 as usize].parent else { continue };
            if args.len() >= 2 && ["fn", "fn_mut", "fn_once"].iter().any(|l| self.tcx.lang.get(l) == Some(&tr)) {
                let a = self.infer.resolve(args[1]);
                if matches!(self.tcx.kind(a), TyKind::Ref(..) | TyKind::Bool | TyKind::Int(_) | TyKind::Uint(_)) {
                    self.err(n, ErrorKind::TraitNotImplemented);
                }
            }
        }
        // An inherent method is there only where its impl's bounds hold
        // (E0599). Where their types were settled only after it was found,
        // they are bounds like any other (E0277).
        for (n, d, args) in self.methods.clone() {
            let Some(imp) = self.inherent_impl_of(d) else { continue };
            let params = self.tcx.all_params(d);
            if params.len() != args.len() {
                continue;
            }
            let late = self.late_bounds.contains(&n);
            let why = if late { ErrorKind::TraitNotImplemented } else { ErrorKind::MethodNotFound };
            for (ty, tr, args) in bounds_at(self.tcx, imp, &params, &args) {
                self.needed.push(Required { at: n, ty, tr, args, why: why.clone() });
            }
        }
        // A written type must be well formed: its parts sized where they
        // need be, and the bounds of the types it names met.
        for (n, t) in std::mem::take(&mut self.written) {
            let t = self.infer.resolve(t);
            // (`[str; _]`: the element is no matter what the length is.)
            if (self.tcx.has_infer(t) || self.tcx.has_error(t)) && matches!(self.tcx.kind(t), TyKind::Array(x, _) if !self.tcx.has_infer(x) && !self.tcx.has_error(x)) && super::wf::violations(self.tcx, &self.env, self.owner, t) > 0 {
                // (Said beside the `_`: that hole does not hide the element's size.)
                self.err(n, ErrorKind::TraitAlsoNotImplemented(1));
                continue;
            }
            if self.tcx.has_infer(t) || self.tcx.has_error(t) {
                continue;
            }
            // (A value of a type with no size is reported where it is.)
            if super::wf::violations(self.tcx, &self.env, self.owner, t) > 0
                && (self.arg_written.contains(&n) || !super::wf::is_unsized(self.tcx, &self.env, self.owner, t, 0))
            {
                // (An array's element is said beside a `_` of its length too.)
                let hole = matches!(self.tcx.kind(t), TyKind::Array(..)) && self.ast.children(n).iter().any(|&c| self.ast.kind(c) == Kind::Underscore);
                self.err(n, if hole { ErrorKind::TraitAlsoNotImplemented(1) } else { ErrorKind::TraitNotImplemented });
            }
            let mut asked = Vec::new();
            super::wf::projections(self.tcx, &self.env, t, &mut asked);
            for (ty, tr, args) in asked {
                self.oblig().require(n, ty, tr, args);
            }
            let mut types = Vec::new();
            super::wf::named(self.tcx, t, &mut types);
            for (d, args) in types {
                self.require_item(n, d, &args);
            }
        }
        for (n, t, open) in std::mem::take(&mut self.negated) {
            let t = self.infer.resolve(t);
            if matches!(self.tcx.kind(t), TyKind::Uint(_)) {
                self.err(n, if open { ErrorKind::TraitNotImplemented } else { ErrorKind::UnaryOpNotImplemented });
            }
        }
        // `Vec<A> == Vec<A>` needs `A: PartialEq`.
        for (n, a, tr, b) in std::mem::take(&mut self.compared) {
            let (a, b) = (self.infer.resolve(a), self.infer.resolve(b));
            let known = |t: Ty| !self.tcx.has_infer(t) && !self.tcx.has_error(t);
            if known(a) && known(b) && self.incomparable(a, tr, b, 0) {
                self.err(n, ErrorKind::BinaryOpNotImplemented);
            }
        }
        self.oblig().select_all_or_error();
    }

    /// E0277: a variable bound by value to a type with no size.
    /// E0080: a function used with arguments for which the constant in its
    /// signature or bounds overflows (`[u8; N - 1]` with `N = 0`).
    fn check_const_overflow(&mut self) {
        let tcx = self.tcx;
        fn overflows(tcx: &TyCtxt, c: crate::ty::ConstId) -> bool {
            match tcx.const_of(c) {
                Const::Bin(op, a, b) => {
                    if let (Const::Value(x), Const::Value(y)) = (tcx.const_of(a), tcx.const_of(b)) {
                        return crate::ty::collect::bin_value(op, x, y).is_none();
                    }
                    overflows(tcx, a) || overflows(tcx, b)
                }
                Const::Unev(i, _) => overflows(tcx, i),
                _ => false,
            }
        }
        fn walk(tcx: &TyCtxt, t: Ty, depth: u32) -> bool {
            if depth > 6 {
                return false;
            }
            match tcx.kind(t) {
                TyKind::Array(x, c) => overflows(tcx, c) || walk(tcx, x, depth + 1),
                TyKind::ConstArg(c) => overflows(tcx, c),
                TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) => walk(tcx, x, depth + 1),
                TyKind::Tuple(l) | TyKind::Adt(_, l) => tcx.tys(l).into_iter().any(|x| walk(tcx, x, depth + 1)),
                _ => false,
            }
        }
        let mut uses: Vec<(NodeId, DefId, Vec<Ty>)> = self.wanted.clone();
        uses.extend(self.methods.iter().cloned());
        for (n, d, args) in uses {
            let params = tcx.all_params(d);
            if params.len() != args.len() || params.is_empty() {
                continue;
            }
            let args: Vec<Ty> = args.into_iter().map(|t| self.infer.resolve(t)).collect();
            if args.iter().any(|&a| tcx.has_infer(a)) {
                continue;
            }
            let mut tys = Vec::new();
            if let Some(sig) = tcx.fn_sig.get(d.0 as usize).copied().flatten() {
                let sig = tcx.sig_of(sig);
                tys.push(sig.output);
                tys.extend(tcx.tys(sig.inputs));
            }
            for p in &tcx.predicates[d.0 as usize] {
                if let Pred::Trait(t, _) = p {
                    tys.push(*t);
                }
            }
            if tys.into_iter().any(|t| walk(tcx, subst(tcx, t, &params, &args), 0)) {
                self.located.push((n, ErrorKind::ConstPanic("attempt to compute a constant that would overflow".into())));
            }
        }
    }

    fn check_sized_locals(&mut self) {
        for (at, v) in std::mem::take(&mut self.sized_returned) {
            let t = self.infer.resolve(v);
            if matches!(self.tcx.kind(t), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_)) {
                self.err(at, ErrorKind::TraitNotImplemented);
            }
        }
        for (at, v) in std::mem::take(&mut self.sized_written) {
            let t = self.infer.resolve(v);
            if !self.tcx.has_infer(t) && super::wf::is_unsized(self.tcx, &self.env, self.owner, t, 0) {
                self.err(at, ErrorKind::TraitNotImplemented);
            }
        }
        // A closure holds what it captures by value: that must have a size.
        for c in self.closures.clone() {
            let (_, _, node) = self.tcx.closure_at(c);
            if self.ast.kind(node) != Kind::Closure {
                continue;
            }
            for cap in self.captures(c) {
                if cap.by_value && cap.whole
                    && let Some(&t) = self.types.get(&cap.local)
                {
                    let t = self.infer.resolve(t);
                    if !self.tcx.has_infer(t) && matches!(self.tcx.kind(t), TyKind::Dyn(_) | TyKind::Slice(_) | TyKind::Str) {
                        self.err(node, ErrorKind::TraitNotImplemented);
                    }
                }
            }
        }
        let mut bound: Vec<NodeId> = self.bindings.iter().filter(|(_, m)| matches!(m, BindingMode::Value)).map(|(&n, _)| n).collect();
        bound.sort_by_key(|n| n.0);
        for n in bound {
            if self.param_pats.contains(&n) {
                continue;
            }
            let Some(&t) = self.types.get(&n) else { continue };
            let t = self.infer.resolve(t);
            if super::wf::is_unsized(self.tcx, &self.env, self.owner, t, 0) {
                self.err(n, ErrorKind::TraitNotImplemented);
            }
        }
    }

    /// Whether `inner` is what initialises a `let` that binds `binding`, or
    /// the function it calls.
    /// The pattern that binds a local named by `e`: what is unknown of it is said there.
    fn local_of(&self, e: NodeId) -> Option<NodeId> {
        let e = if self.ast.kind(e) == Kind::Paren { *self.ast.children(e).first()? } else { e };
        if self.ast.kind(e) != Kind::PathExpr {
            return None;
        }
        match self.res(*self.ast.children(e).first()?) {
            Some(&Res::Local(p)) => Some(p),
            _ => None,
        }
    }

    fn same_let(&self, binding: NodeId, inner: NodeId) -> bool {
        let ast = self.ast;
        let holds = |n: NodeId, x: NodeId| {
            let mut stack = vec![n];
            while let Some(c) = stack.pop() {
                if c == x {
                    return true;
                }
                stack.extend(ast.children(c).iter().copied());
            }
            false
        };
        (0..ast.nodes.len() as u32).map(NodeId).any(|n| matches!(ast.kind(n), Kind::LetStmt | Kind::Let)
            && holds(n, binding)
            && ast.children(n).last().is_some_and(|&e| e == inner || ast.kind(e) == Kind::Call && ast.children(e).first() == Some(&inner)
                // A closure or async block that is the initialiser: what is unknown is said inside it.
                || ast.kind(e) == Kind::Block && e != inner && !holds(e, binding) && holds(e, inner)))
    }

    /// A number a bound is wanted of, where just one integer type has an
    /// impl of the trait and no blanket impl could: it is that type.
    fn settle_numbers(&mut self) {
        let tcx = self.tcx;
        for (_, d, args) in self.wanted.clone() {
            let params = tcx.all_params(d);
            if params.len() != args.len() {
                continue;
            }
            for pred in &tcx.predicates[d.0 as usize] {
                let Pred::Trait(pt, tr) = pred else { continue };
                let t = self.infer.shallow(subst(tcx, *pt, &params, &args));
                if self.infer.var_kind(t) != Some(VarKind::Int) {
                    continue;
                }
                let Some(impls) = self.index.trait_impls.get(&tr.def) else { continue };
                if !impls.blanket.is_empty() {
                    continue;
                }
                let ints: Vec<Ty> = impls.all.iter().map(|&i| tcx.impls[i].self_ty).filter(|&s| matches!(tcx.kind(s), TyKind::Int(_) | TyKind::Uint(_))).collect();
                if let [only] = ints[..] {
                    self.infer.unify(t, only);
                }
            }
        }
    }

    /// A cast of an array, or a reference or pointer to one, keeps its
    /// elements' type.
    fn match_elements(&mut self, from: Ty, to: Ty) {
        let tcx = self.tcx;
        let behind = |this: &Self, t: Ty| match tcx.kind(this.infer.shallow(t)) {
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) => this.infer.shallow(x),
            _ => this.infer.shallow(t),
        };
        let (x, y) = (behind(self, from), behind(self, to));
        if let (TyKind::Array(e, _), TyKind::Array(f, _) | TyKind::Slice(f)) = (tcx.kind(x), tcx.kind(y)) {
            let p = self.probe();
            if !self.infer.unify(e, f) {
                self.rollback(p);
            }
        }
    }

    /// Whether `t` is, or has among its parts, a variable that anything may
    /// be (not a number's).
    fn general_var_in(&self, t: Ty, depth: u32) -> bool {
        let t = self.infer.shallow(t);
        match self.tcx.kind(t) {
            TyKind::Infer(_) => self.infer.var_kind(t) == Some(VarKind::General),
            TyKind::Tuple(l) | TyKind::Adt(_, l) if depth < 4 => self.tcx.tys(l).into_iter().any(|x| self.general_var_in(x, depth + 1)),
            TyKind::Ref(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) if depth < 4 => self.general_var_in(x, depth + 1),
            _ => false,
        }
    }

    fn finish(mut self) -> BodyResult {
        self.oblig().select_where_possible();
        // An opaque type this body could define but did not settle: a use
        // of it, not a definition.
        let defined: Vec<(Ty, Ty)> = self.defined.values().copied().collect();
        for (v, t) in defined {
            // (Not one a `!` was coerced to, which falls back to `!`, and has to meet its bounds so.)
            let sv = self.infer.shallow(v);
            if self.infer.var_kind(sv) == Some(VarKind::General) && !self.diverging.iter().any(|&d| self.infer.shallow(d) == sv) {
                // What `-> impl Trait` is, when nothing the body does says (`PhantomData`), is not known.
                let (_, _, node) = self.env.at_of(self.owner);
                if self.located.is_empty()
                    && self.ast.kind(node) == Kind::Fn
                    && self.ast.child(node, Kind::RetType).is_some_and(|r| self.ast.children(r).last().is_some_and(|&t| self.ast.kind(t) == Kind::PathType))
                    && let Some(b) = self.ast.child(node, Kind::Block)
                    && let Some(&tail) = self.ast.children(b).last().filter(|&&c| crate::lower::is_expr(self.ast.kind(c)))
                    && self.infer.var_kind(self.infer.shallow(self.ret)).is_none()
                    && !matches!(self.tcx.kind(self.infer.resolve(self.ret)), TyKind::Opaque(..) | TyKind::Never)
                    && self.tcx.has_infer(self.infer.resolve(self.ret))
                {
                    self.err(tail, ErrorKind::TypeLeftUnknown);
                }
                self.infer.unify(v, t);
            }
        }
        // Uses whose arguments only a diverging value's fallback settles.
        let diverging: Vec<Ty> = self.diverging.iter().map(|&v| self.infer.shallow(v)).collect();
        let diverging: Vec<Ty> = diverging.into_iter().filter(|&v| self.infer.var_kind(v) == Some(VarKind::General)).collect();
        let fallen: FastSet<NodeId> = self
            .wanted
            .iter()
            .map(|w| (w.0, &w.2))
            .chain(self.methods.iter().map(|m| (m.0, &m.2)))
            .filter(|(_, args)| args.iter().any(|&a| diverging.contains(&self.infer.shallow(a))))
            .map(|(n, _)| n)
            .collect();
        for v in std::mem::take(&mut self.diverging) {
            if self.infer.var_kind(self.infer.shallow(v)) == Some(VarKind::General) {
                // (In every edition, as the fallback now is.)
                let t = self.mk(TyKind::Never);
                self.infer.unify(v, t);
            }
        }
        self.oblig().select_where_possible();
        self.oblig().flush_late_traits();
        self.oblig().select_where_possible();
        for (x, y) in std::mem::take(&mut self.pointer_casts) {
            if self.infer.var_kind(self.infer.shallow(x)) == Some(VarKind::General) {
                let p = self.probe();
                if !self.infer.unify(x, y) {
                    self.rollback(p);
                }
            }
        }
        for (s, target) in std::mem::take(&mut self.array_casts) {
            self.match_elements(s, target);
        }
        self.settle_numbers();
        self.settle_by_only_impl();
        self.infer.fallback();
        self.oblig().select_where_possible();
        // With another error in the body, what the fallback leaves unmet
        // is not reported.
        // `[e; _]` whose length came to be more than 1 copies `e`.
        for (n, elem, arr) in std::mem::take(&mut self.repeat_holes) {
            if let TyKind::Array(_, len) = self.tcx.kind(self.infer.resolve(arr))
                && let crate::ty::Const::Value(v) = self.tcx.const_of(self.infer.resolve_const(len))
                && v > 1
                && let Some(copy) = self.lang("copy")
            {
                self.oblig().require(n, elem, copy, Vec::new());
            }
        }
        self.check_bounds(&if self.located.is_empty() { Default::default() } else { fallen });
        self.check_needed();
        self.check_negative();
        self.check_sized_locals();
        // `let a: dyn Trait = <wrong value>`: what is wrong in the value is said, not also the binding's size.
        if self.located.iter().any(|l| l.1 == ErrorKind::MismatchedTypes) {
            let dynamic: Vec<NodeId> = self.located.iter().filter(|l| l.1 == ErrorKind::TraitNotImplemented).map(|l| l.0).filter(|n| self.types.get(n).is_some_and(|&t| matches!(self.tcx.kind(self.infer.resolve(t)), TyKind::Dyn(_)))).collect();
            self.located.retain(|l| !(l.1 == ErrorKind::TraitNotImplemented && dynamic.contains(&l.0)));
        }
        self.check_const_overflow();
        let captures: Vec<(crate::ty::ClosureId, Vec<super::Capture>)> =
            self.closures.clone().into_iter().map(|c| (c, self.captures(c))).collect();
        let mut held: Vec<(crate::ty::ClosureId, Vec<NodeId>)> = self.closures.clone().into_iter().map(|c| (c, self.held_locals(c))).collect();
        {
            let (_, _, node) = self.env.at_of(self.owner);
            if self.ast.kind(node) == Kind::Fn && self.ast.children(node).iter().any(|&c| self.ast.kind(c) == Kind::Keyword && self.ast.token(c).0 == "async") {
                let c = self.tcx.closure_id((self.k, self.file, node));
                let locals = self.held_locals(c);
                held.push((c, locals));
            }
        }
        // A closure that captures cannot be a function pointer.
        for (n, c) in std::mem::take(&mut self.fn_ptr_closures) {
            if captures.iter().any(|(x, v)| *x == c && !v.is_empty()) {
                let at = self.value_node(n);
                self.err(at, ErrorKind::MismatchedTypes);
            }
        }
        // Nor is a cast to one.
        for (n, c) in std::mem::take(&mut self.cast_closures) {
            if captures.iter().any(|(x, v)| *x == c && !v.is_empty()) {
                self.err(n, ErrorKind::NonPrimitiveCast);
            }
        }
        let mut types = Vec::with_capacity(self.types.len());
        let (mut error_nodes, mut unknown_nodes) = (0, 0);
        let mut nodes: Vec<(NodeId, Ty)> = self.types.iter().map(|(&n, &t)| (n, t)).collect();
        nodes.sort_by_key(|x| x.0);
        for (n, t) in nodes {
            let t = self.infer.resolve(t);
            // Projections whose types are now known.
            let t = self.normalize(t, 1);
            let t = self.infer.resolve(t);
            if self.tcx.has_error(t) {
                error_nodes += 1;
            } else if self.tcx.has_infer(t) {
                // With `EPITOME_TYPECK_WHY` set to a reason with
                // "unknown" in it, the first node in each body whose type
                // was left unknown.
                if unknown_nodes == 0 && why_filter().is_some_and(|w| "a type left unknown".contains(w)) {
                    let mut text = self.ast.text(n).replace('\n', " ");
                    text.truncate((0..=80.min(text.len())).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0));
                    eprintln!("a type left unknown: {text} in {}", self.r.def_path(self.owner));
                }
                unknown_nodes += 1;
            }
            types.push((n, t));
        }
        // E0282: a body with nothing else wrong, and a type still unknown:
        // at the first variable bound to one, or else the first node.
        // (Or a method's own trait arguments that nothing settles: `().foo(|| ())` of `Foo<T>`.)
        let unknown_method_trait_args = unknown_nodes == 0
            && self.methods.iter().any(|(_, d, args)| {
                let n = self.tcx.generics[d.0 as usize].own.len();
                args.len() > n + 1
                    && self.trait_of(*d).is_some()
                    && args[1..args.len() - n].iter().any(|&a| self.general_var_in(a, 0))
            });
        if (unknown_nodes > 0 || unknown_method_trait_args) && error_nodes == 0 && self.located.is_empty() {
            let unknown = |&&(_, t): &&(NodeId, Ty)| self.tcx.has_infer(t);
            // The generic item whose arguments are unknown, if any.
            // (Not an inherent function's path, whose written type says
            // what it is of.)
            let paths = self.wanted.iter().filter(|w| self.r.defs[w.1.0 as usize].kind != DefKind::AssocFn);
            let uses: Vec<(NodeId, Vec<Ty>)> = paths.chain(&self.methods).map(|w| (w.0, w.2.clone())).collect();
            let used = uses
                .into_iter()
                .filter(|(_, args)| args.iter().any(|&a| self.tcx.has_infer(self.infer.resolve(a))))
                .map(|w| w.0)
                .min_by_key(|n| n.0);
            let binding = types.iter().filter(unknown).find(|(n, _)| self.bindings.contains_key(n)).map(|x| x.0);
            let at = match binding {
                // The use that initialises it, if it is one.
                Some(b) => Some(used.filter(|&u| self.same_let(b, u)).unwrap_or(b)),
                None => used.or_else(|| types.iter().find(unknown).map(|x| x.0)),
            };
            if let Some(n) = at {
                self.err(n, ErrorKind::TypeLeftUnknown);
            }
        }
        let impl_uses = self.gated_impl_uses();
        let methods = std::mem::take(&mut self.methods);
        let methods = methods
            .into_iter()
            .map(|(n, d, args)| {
                let args: Vec<Ty> = args
                    .into_iter()
                    .map(|t| {
                        let t = self.infer.resolve(t);
                        let t = self.normalize(t, 1);
                        self.infer.resolve(t)
                    })
                    .collect();
                (n, d, self.tcx.list(args))
            })
            .collect();
        let consts = std::mem::take(&mut self.consts);
        let consts = consts
            .into_iter()
            .map(|(n, d, args)| {
                let args: Vec<Ty> = args
                    .into_iter()
                    .map(|t| {
                        let t = self.infer.resolve(t);
                        let t = self.normalize(t, 1);
                        self.infer.resolve(t)
                    })
                    .collect();
                (n, d, self.tcx.list(args))
            })
            .collect();
        let mut adjustments: Vec<(NodeId, Vec<Adjust>)> = std::mem::take(&mut self.adjustments).into_iter().collect();
        adjustments.sort_by_key(|x| x.0);
        let mut pat_derefs: Vec<(NodeId, u32)> = std::mem::take(&mut self.pat_derefs).into_iter().collect();
        pat_derefs.sort_by_key(|x| x.0);
        let pat_eats = std::mem::take(&mut self.pat_eats);
        let pat_smart = std::mem::take(&mut self.pat_smart);
        let mut bindings: Vec<(NodeId, BindingMode)> = std::mem::take(&mut self.bindings).into_iter().collect();
        bindings.sort_by_key(|x| x.0);
        let fin = |cx: &mut Self, t: Ty| {
            let t = cx.infer.resolve(t);
            let t = cx.normalize(t, 1);
            cx.infer.resolve(t)
        };
        let mut adjusted: Vec<(NodeId, Ty)> = std::mem::take(&mut self.adjusted).into_iter().collect();
        adjusted.sort_by_key(|x| x.0);
        for a in &mut adjusted {
            a.1 = fin(&mut self, a.1);
        }
        let opaque_written = std::mem::take(&mut self.opaque_written);
        let mut implicit: Vec<(NodeId, DefId, crate::ty::List)> = Vec::new();
        let mut calls: Vec<_> = std::mem::take(&mut self.implicit).into_iter().collect();
        calls.sort_by_key(|x| x.0);
        for (n, cs) in calls {
            for (d, args) in cs {
                let args: Vec<Ty> = args.into_iter().map(|t| fin(&mut self, t)).collect();
                implicit.push((n, d, self.tcx.list(args)));
            }
        }
        let deferred_vars = std::mem::take(&mut self.deferred_auto);
        let deferred: Vec<(NodeId, Ty, DefId)> = deferred_vars.into_iter().map(|(n, t, tr)| (n, fin(&mut self, t), tr)).collect();
        let hidden_vars = std::mem::take(&mut self.hidden);
        let hidden: Vec<(crate::ty::OpaqueId, Ty)> = hidden_vars.into_iter().map(|(o, v)| (o, fin(&mut self, v))).collect();
        BodyResult {
            owner: self.owner,
            deferred,
            hidden,
            closures: std::mem::take(&mut self.closures).into_iter().map(|c| (c, self.owner)).collect(),
            captures,
            held,
            k: self.k,
            file: self.file,
            types,
            methods,
            consts,
            impl_uses,
            adjustments,
            pat_derefs,
            pat_eats,
            pat_smart,
            bindings,
            adjusted,
            opaque_written,
            implicit,
            errors: self.errors,
            located: self.located,
            error_nodes,
            unknown_nodes,
        }
    }

    /// The features of the impls (of other crates) that the trait methods and
    /// constants of this body use are bound to, by node. Not for the
    /// library's own crates.
    fn gated_impl_uses(&mut self) -> Vec<(NodeId, Vec<String>)> {
        let mut out = Vec::new();
        if matches!(self.crates[self.k as usize].name.as_str(), "core" | "alloc" | "std" | "proc_macro" | "test" | "libc" | "cfg_if" | "hashbrown" | "rustc_demangle" | "adler2" | "memchr" | "miniz_oxide" | "gimli" | "object" | "addr2line" | "std_detect" | "unwind" | "panic_unwind" | "panic_abort") {
            return out;
        }
        let mut uses: Vec<(NodeId, DefId, Vec<Ty>)> = self.methods.iter().chain(self.consts.iter()).chain(self.wanted.iter()).cloned().collect();
        // (`Type::method`: the type of the path.)
        let ast = self.ast;
        let paths: Vec<(NodeId, Ty)> = self.types.iter().filter(|(n, _)| ast.kind(**n) == Kind::PathExpr).map(|(n, t)| (*n, *t)).collect();
        for (n, t) in paths {
            let t = self.infer.resolve(t);
            if let TyKind::FnDef(d, l) = self.tcx.kind(t)
                && !uses.iter().any(|u| u.0 == n)
            {
                uses.push((n, d, self.tcx.tys(l).to_vec()));
            }
        }
        for (n, d, args) in uses {
            let Some(tr) = self.tcx.generics[d.0 as usize].parent else { continue };
            if self.r.defs[tr.0 as usize].kind != crate::resolve::DefKind::Trait {
                continue;
            }
            let args: Vec<Ty> = args.into_iter().map(|t| self.infer.resolve(t)).collect();
            let np = self.tcx.all_params(tr).len();
            if args.len() < np || np == 0 || args[..np].iter().any(|&t| self.tcx.has_infer(t)) {
                continue;
            }
            let mut feats = Vec::new();
            let mut work = vec![(args[0], tr, args[1..np].to_vec(), 0u32)];
            let mut budget = 24;
            while let Some((t, tr, targs, depth)) = work.pop() {
                budget -= 1;
                if budget == 0 {
                    break;
                }
                let sel = self.select(t, tr, &targs, 1);
                let Select::Yes(Source::Impl(i, iargs)) = sel else { continue };
                let imp = self.tcx.impls[i].def;
                feats.extend(super::gates::impl_features(self.crates, self.r, imp, self.k));
                if depth < 3 {
                    let params = self.tcx.all_params(imp);
                    let iargs: Vec<Ty> = iargs.into_iter().map(|t| self.infer.resolve(t)).collect();
                    for (ty, tr2, a2) in super::obligations::bounds_at(self.tcx, imp, &params, &iargs) {
                        let (ty, a2): (Ty, Vec<Ty>) = (self.infer.resolve(ty), a2.into_iter().map(|t| self.infer.resolve(t)).collect());
                        if !self.tcx.has_infer(ty) {
                            work.push((ty, tr2, a2, depth + 1));
                        }
                    }
                }
            }
            if !feats.is_empty() {
                out.push((n, feats));
            }
        }
        out
    }

    /// Counts why a type is an error (once per node), and gives `Error`.
    pub(super) fn err(&mut self, n: NodeId, why: ErrorKind) -> Ty {
        // `a\n == b` that cannot be done is said at the operator.
        let (n, why) = if why == ErrorKind::BinaryOpNotImplemented && self.ast.kind(n) == Kind::Binary && self.ast.children(n).len() == 3 {
            let op = self.ast.children(n)[1];
            let text = self.ast.text(op);
            // (`a += b` of types with no such operator is another error.)
            let assigning = text.ends_with('=') && !matches!(text.as_str(), "==" | "!=" | "<=" | ">=");
            (op, if assigning { ErrorKind::AssignOpNotImplemented } else { why })
        } else {
            (n, why)
        };
        // A method called with the wrong number of arguments is said at its name.
        let n = if why == ErrorKind::WrongArgCount && self.ast.kind(n) == Kind::MethodCall && self.ast.children(n).len() >= 2 { self.ast.children(n)[1] } else { n };
        // A method that is not there (an inherent impl's bounds not met) is said, not the bound.
        if why == ErrorKind::MethodNotFound
            && self.ast.kind(n) == Kind::MethodCall
            && let Some(l) = self.located.iter_mut().find(|l| l.0 == n && l.1 == ErrorKind::TraitNotImplemented)
        {
            l.1 = why;
            return self.tcx.error();
        }
        if self.reported.insert(n) {
            let text = why.to_string();
            self.located.push((n, why.clone()));
            *self.errors.entry(why).or_default() += 1;
            // `EPITOME_TYPECK_WHY=text`: print the errors whose reason
            // has `text` in it, with where they are.
            if let Some(w) = why_filter()
                && text.contains(w)
            {
                let mut node = self.ast.text(n).replace('\n', " ");
                node.truncate((0..=80.min(node.len())).rev().find(|&i| node.is_char_boundary(i)).unwrap_or(0));
                eprintln!("{text}: {} in {}", node, self.r.def_path(self.owner));
                // `EPITOME_TYPECK_BT=1`: and where in the checker it was said.
                if std::env::var_os("EPITOME_TYPECK_BT").is_some() {
                    eprintln!("{}", std::backtrace::Backtrace::force_capture());
                }

            }
        }
        self.tcx.error()
    }

    /// Whether the type `a` is one that unsizes by `CoerceUnsized` through
    /// its first argument (`Rc`, `Arc`, `NonNull`, `Weak`).
    pub(super) fn coerce_unsized_adt(&self, a: DefId) -> bool {
        let tcx = self.tcx;
        let Some(&tr) = tcx.lang.get("coerce_unsized") else { return false };
        let Some(ti) = self.index.trait_impls.get(&tr) else { return false };
        ti.all.iter().any(|&i| matches!(tcx.kind(tcx.impls[i].self_ty), TyKind::Adt(d, _) if d == a))
    }

    /// Whether `a` unsizes the pointer it wraps (`Cell<T>` where `T:
    /// CoerceUnsized<U>`, and `Pin`), rather than what that points to.
    pub(super) fn wraps_pointer(&self, a: DefId) -> bool {
        let tcx = self.tcx;
        if Some(a) == self.lang("pin") {
            return true;
        }
        let Some(&tr) = tcx.lang.get("coerce_unsized") else { return false };
        let Some(ti) = self.index.trait_impls.get(&tr) else { return false };
        ti.all.iter().any(|&i| {
            let imp = &tcx.impls[i];
            matches!(tcx.kind(imp.self_ty), TyKind::Adt(d, _) if d == a)
                && tcx.predicates[imp.def.0 as usize].iter().any(|p| matches!(p, crate::ty::Pred::Trait(_, b) if b.def == tr))
        })
    }

    pub(super) fn mk(&self, k: TyKind) -> Ty {
        self.tcx.mk(k)
    }

    pub(super) fn unit(&self) -> Ty {
        self.tcx.unit()
    }

    fn kids(&self, n: NodeId) -> Vec<NodeId> {
        self.ast.children(n).iter().copied().filter(|&c| !matches!(self.ast.kind(c), Kind::Attribute | Kind::DocComment)).collect()
    }

    fn res(&self, path: NodeId) -> Option<&'a Res> {
        let r: &'a Resolver<'s> = self.r;
        r.res_of(self.k as usize, self.file as usize, path)
    }

    /// A type written in the body (`let x: T`, `as T`, `::<T>`), with `_`
    /// as a fresh variable.
    fn written_ty(&mut self, n: NodeId) -> Ty {
        let mut l = Lower {
            tcx: self.tcx,
            env: &self.env,
            expanding: FastSet::default(),
            impl_self: None,
            holes: true,
            k: self.k,
            file: self.file,
            owner: self.owner,
            failed: false,
        };
        self.tcx.iat_pending.lock().unwrap().clear();
        let t = l.ty(n);
        let pending = std::mem::take(&mut *self.tcx.iat_pending.lock().unwrap());
        let mut whole = None;
        for (t_h, t0, params, all, a, imp) in pending {
            let all2: Vec<Ty> = all.into_iter().map(|x| self.fill_holes(x)).collect();
            let t2 = subst(self.tcx, t0, &params, &all2);
            if t_h == t {
                whole = Some(t2);
            } else if !matches!(self.tcx.kind(t_h), TyKind::Infer(_)) {
                self.hole_map.push((t_h, t2));
            }
            let ip = self.tcx.all_params(imp);
            if ip.len() <= all2.len() {
                for (ty, tr, args) in super::obligations::bounds_at(self.tcx, imp, &ip, &all2[..ip.len()]) {
                    self.oblig().require(n, ty, tr, args);
                }
            }
            let ap = self.tcx.all_params(a);
            if ap.len() == all2.len() {
                for (ty, tr, args) in super::obligations::bounds_at(self.tcx, a, &ap, &all2) {
                    self.oblig().require(n, ty, tr, args);
                }
            }
        }
        // A length that is a field of a constant (`[u8; TUP.1]`) is an expression like any other.
        let mut stack = vec![n];
        while let Some(x) = stack.pop() {
            if self.ast.kind(x) == Kind::ArrayType
                && let Some(&len) = self.ast.children(x).iter().rev().find(|&&c| matches!(self.ast.kind(c), Kind::Field | Kind::Call | Kind::Literal | Kind::Block | Kind::For | Kind::Loop | Kind::While | Kind::If | Kind::Match | Kind::Return | Kind::Tuple | Kind::Array | Kind::Borrow | Kind::Closure) || self.ast.kind(c) == Kind::Binary && self.ast.children(c).iter().any(|&o| matches!(self.ast.kind(o), Kind::For | Kind::Loop | Kind::While | Kind::If | Kind::Match | Kind::Tuple | Kind::Array | Kind::Borrow | Kind::Closure)))
            {
                let usize_ = self.mk(TyKind::Uint(UintTy::Usize));
                let got = self.expr(len, Some(usize_));
                self.coerce(len, got, usize_);
            }
            stack.extend(self.ast.children(x).iter().copied());
        }
        let t = if let Some(w) = whole { w } else { self.fill_holes(t) };
        self.hole_map.clear();
        self.wf_projections(t);
        self.written.push((n, t));
        let mut revealed = self.reveal_defined(t);
        // A projection that works out to an `impl Trait` this body defines (`<Bar as Trait>::Assoc`).
        if revealed == t && matches!(self.tcx.kind(t), TyKind::Projection(..)) && !self.tcx.has_infer(t) {
            let nt = self.normalize(t, 0);
            if nt != t && has_opaque(self.tcx, nt) {
                revealed = self.reveal_defined(nt);
            }
        }
        if revealed != t && matches!(self.tcx.kind(t), TyKind::Opaque(..)) {
            self.opaque_written.push((n, t));
        }
        // (`let x: R::Offset` where `R: Reader<Offset = T>` is a `T`; one
        // with unknowns is left to be worked out later.)
        if self.tcx.has_infer(revealed) || has_opaque(self.tcx, revealed) {
            return revealed;
        }
        // A projection whose trait the type does not implement is an error
        // type (said once, at the written type): nothing is mismatched with it.
        if let TyKind::Projection(a, l) = self.tcx.kind(revealed)
            && let Some(tr) = self.trait_of(a)
        {
            let args = self.tcx.tys(l);
            if args.len() == self.tcx.all_params(tr).len()
                && !args.is_empty()
                && args.iter().all(|&x| !self.tcx.has_infer(self.infer.resolve(x)) && !has_opaque(self.tcx, x))
                && matches!(self.select(args[0], tr, &args[1..], 0), super::traits::Select::No)
            {
                return self.infer.fresh();
            }
        }
        let normalized = self.normalize(revealed, 1);
        if has_opaque(self.tcx, normalized) { revealed } else { normalized }
    }

    /// For each projection in a written type with unknowns in it (`<_ as
    /// Tr<u8>>::Out`), what its trait requires of its arguments: that can
    /// settle them.
    fn wf_projections(&mut self, t: Ty) {
        let tcx = self.tcx;
        let t = self.infer.shallow(t);
        match tcx.kind(t) {
            TyKind::Projection(a, l) => {
                let args = tcx.tys(l);
                if args.iter().any(|&x| tcx.has_infer(self.infer.resolve(x)))
                    && let Some(tr) = self.trait_of(a)
                    && tcx.tys(l).len() == tcx.all_params(tr).len()
                {
                    self.oblige_wf(tr, &args);
                }
                for x in args {
                    self.wf_projections(x);
                }
            }
            TyKind::Adt(_, l) | TyKind::Tuple(l) => {
                for x in tcx.tys(l) {
                    self.wf_projections(x);
                }
            }
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.wf_projections(x),
            _ => {}
        }
    }

    /// `t` with each type-alias `impl Trait` this body defines replaced by
    /// its hidden type's variable.
    fn reveal_defined(&mut self, t: Ty) -> Ty {
        let tcx = self.tcx;
        let map = |cx: &mut Self, l: crate::ty::List| -> crate::ty::List {
            let v: Vec<Ty> = tcx.tys(l).into_iter().map(|x| cx.reveal_defined(x)).collect();
            tcx.list(v)
        };
        match tcx.kind(t) {
            TyKind::Opaque(o, _) if self.defines(o) => {
                // (Its arguments as they work out: `Tait<<T as Mirror>::Assoc>` is `Tait<T>`.)
                let t = if has_projection_ty(tcx, t) || tcx.tys(match tcx.kind(t) { TyKind::Opaque(_, l) => l, _ => unreachable!() }).iter().any(|&x| has_projection_ty(tcx, x)) { self.normalize(t, 0) } else { t };
                self.opaque_vars(t, true)
            }
            TyKind::Ref(m, x) => {
                let x = self.reveal_defined(x);
                self.mk(TyKind::Ref(m, x))
            }
            // `fn(Tait<<T as Mirror<'a>>::Assoc>)`: the parts as they work out, then revealed.
            TyKind::FnPtr(sg) if {
                let sig = tcx.sig_of(sg);
                let one = |x: Ty| has_opaque(tcx, x) || has_projection_ty(tcx, x);
                one(sig.output) || tcx.tys(sig.inputs).into_iter().any(one)
            } =>
            {
                let mut sig = tcx.sig_of(sg);
                let inputs: Vec<Ty> = tcx.tys(sig.inputs).into_iter().map(|x| { let x = self.normalize(x, 0); self.reveal_defined(x) }).collect();
                sig.inputs = tcx.list(inputs);
                let o = self.normalize(sig.output, 0);
                sig.output = self.reveal_defined(o);
                self.mk(TyKind::FnPtr(tcx.sig(sig)))
            }
            TyKind::Ptr(m, x) => {
                let x = self.reveal_defined(x);
                self.mk(TyKind::Ptr(m, x))
            }
            TyKind::Slice(x) => {
                let x = self.reveal_defined(x);
                self.mk(TyKind::Slice(x))
            }
            TyKind::Array(x, c) => {
                let x = self.reveal_defined(x);
                self.mk(TyKind::Array(x, c))
            }
            TyKind::Adt(d, l) if tcx.tys(l).iter().any(|&x| has_opaque(tcx, x)) => {
                let l = map(self, l);
                self.mk(TyKind::Adt(d, l))
            }
            TyKind::Tuple(l) if tcx.tys(l).iter().any(|&x| has_opaque(tcx, x)) => {
                let l = map(self, l);
                self.mk(TyKind::Tuple(l))
            }
            _ => t,
        }
    }

    /// `t` with the `impl Trait`s whose hidden types this body is finding
    /// replaced by their variables (inside a type's arguments too).
    fn reveal_own(&self, t: Ty) -> Ty {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Opaque(o, _) => self.defined.get(&o).map_or(t, |&(v, _)| v),
            TyKind::Ref(m, x) => self.mk(TyKind::Ref(m, self.reveal_own(x))),
            TyKind::Slice(x) => self.mk(TyKind::Slice(self.reveal_own(x))),
            TyKind::Array(x, c) => self.mk(TyKind::Array(self.reveal_own(x), c)),
            TyKind::Dyn(d) if has_opaque(tcx, t) || tcx.dyn_of(d).traits.iter().any(|tr| tcx.tys(tr.args).iter().any(|&x| has_opaque(tcx, x))) => {
                let mut data = tcx.dyn_of(d);
                for tr in &mut data.traits {
                    let v: Vec<Ty> = tcx.tys(tr.args).into_iter().map(|x| self.reveal_own(x)).collect();
                    tr.args = tcx.list(v);
                    for b in &mut tr.bindings {
                        b.1 = self.reveal_own(b.1);
                    }
                }
                self.mk(TyKind::Dyn(tcx.dyn_(data)))
            }
            TyKind::Adt(d, l) if tcx.tys(l).iter().any(|&x| has_opaque(tcx, x)) => {
                let v: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.reveal_own(x)).collect();
                self.mk(TyKind::Adt(d, tcx.list(v)))
            }
            TyKind::Tuple(l) if tcx.tys(l).iter().any(|&x| has_opaque(tcx, x)) => {
                let v: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.reveal_own(x)).collect();
                self.mk(TyKind::Tuple(tcx.list(v)))
            }
            _ => t,
        }
    }

    /// Whether this body defines type-alias `impl Trait` `o`: it lists the
    /// alias in `#[define_opaque(..)]`, or the alias is declared inside it.
    fn defines(&self, o: crate::ty::OpaqueId) -> bool {
        let alias = self.tcx.opaque(o).owner;
        let a = &self.r.defs[alias.0 as usize];
        // An impl's associated type `impl Trait`: its impl's own functions define it.
        if a.kind == DefKind::AssocType {
            let (pa, pm) = (self.tcx.generics[alias.0 as usize].parent, self.tcx.generics[self.owner.0 as usize].parent);
            if !(pa.is_some() && pa == pm && pa.is_some_and(|p| self.r.defs[p.0 as usize].kind == DefKind::Impl)) {
                return false;
            }
            // (Only one that its signature mentions: the text before the body.)
            let me = &self.r.defs[self.owner.0 as usize];
            let ast = self.ast;
            let body = ast.children(me.node).iter().find(|&&c| ast.kind(c) == Kind::Block).map(|&c| ast.text(c).len());
            let text = ast.text(me.node);
            let cut = body.map_or(text.len(), |b| text.len().saturating_sub(b));
            let sig = text.get(..cut).unwrap_or(&text);
            return sig.split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).any(|w| w == a.name);
        }
        if a.kind != DefKind::TypeAlias {
            return false;
        }
        let me = &self.r.defs[self.owner.0 as usize];
        let ast = self.ast;
        let item = ast.node(me.node);
        if a.krate == me.krate && a.file == me.file {
            let n = ast.node(a.node);
            if n.first >= item.first && n.end <= item.end && a.node != me.node {
                return true;
            }
        }
        // `#[define_opaque(Tait, other::Tait2)]`, by the aliases' names.
        ast.children(me.node).iter().any(|&c| {
            ast.kind(c) == Kind::Attribute && {
                let text = ast.text(c);
                text.trim_start_matches("#[").starts_with("define_opaque")
                    && text.split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).any(|w| {
                        w == a.name
                            // (An item that names the alias in its own fields or type: `#[define_opaque(Bar)]` of `struct Bar { foo: Foo }`.)
                            || !w.is_empty()
                                && w != "define_opaque"
                                && self.r.defs.iter().any(|o| {
                                    o.krate == me.krate
                                        && o.file == me.file
                                        && o.name == w
                                        && matches!(o.kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
                                        && ast.text(o.node).split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).any(|x| x == a.name)
                                })
                    })
            }
        })
    }

    /// A written generic argument: a type, or a constant (`4`, `{ N + 1
    /// }`, `{ Ordering::Relaxed }`) as a `ConstArg`.
    fn written_arg(&mut self, n: NodeId) -> Ty {
        if !matches!(self.ast.kind(n), Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock) {
            self.arg_written.insert(n);
            return self.written_ty(n);
        }
        // `{ Foo { field: 1 } }`: a struct built in a const argument is checked as one.
        if self.ast.kind(n) == Kind::Block && self.ast.children(n).len() == 1 && self.ast.kind(self.ast.children(n)[0]) == Kind::StructExpr {
            let inner = self.ast.children(n)[0];
            self.expr(inner, None);
        }
        let mut l = Lower {
            tcx: self.tcx,
            env: &self.env,
            expanding: FastSet::default(),
            impl_self: None,
            holes: true,
            k: self.k,
            file: self.file,
            owner: self.owner,
            failed: false,
        };
        let mut c = l.konst(n);
        // (`{ 0u8 }` is kept as written: its type is to be checked.)
        let text = self.ast.text(n);
        // (A closure is checked against the parameter's type too.)
        let inner = text.trim_start_matches('{').trim_start();
        let closure = ["|", "async |", "async move |", "move |"].iter().any(|p| inner.starts_with(p));
        if self.ast.kind(n) == Kind::Block && (text.contains(|c: char| c.is_ascii_digit()) && text.contains(['u', 'i']) || closure) {
            c = self.tcx.konst(Const::Expr(self.k, self.file, n));
        }
        if matches!(self.tcx.const_of(c), Const::Lit(_)) && self.ast.kind(n) == Kind::Block {
            self.written_consts.insert(c, n);
        }
        self.mk(TyKind::ConstArg(c))
    }

    /// `t` with each hole (`Infer(u32::MAX)`) replaced by a fresh variable.
    fn fill_holes(&mut self, t: Ty) -> Ty {
        let tcx = self.tcx;
        if let Some(&(_, f)) = self.hole_map.iter().find(|(k, _)| *k == t) {
            return f;
        }
        match tcx.kind(t) {
            TyKind::Infer(u32::MAX) => self.infer.fresh(),
            TyKind::Tuple(l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.fill_holes(x)).collect();
                self.mk(TyKind::Tuple(tcx.list(v)))
            }
            TyKind::Adt(d, l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.fill_holes(x)).collect();
                self.mk(TyKind::Adt(d, tcx.list(v)))
            }
            TyKind::Projection(d, l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.fill_holes(x)).collect();
                self.mk(TyKind::Projection(d, tcx.list(v)))
            }
            // `<X<_, _> as Tr>` with `type X<A, B> = impl Tr`.
            TyKind::Opaque(o, l) => {
                let v = tcx.tys(l).into_iter().map(|x| self.fill_holes(x)).collect();
                self.mk(TyKind::Opaque(o, tcx.list(v)))
            }
            // `fn(_) -> _`.
            TyKind::FnPtr(sig) => {
                let mut sig = tcx.sig_of(sig);
                let v = tcx.tys(sig.inputs).into_iter().map(|x| self.fill_holes(x)).collect();
                sig.inputs = tcx.list(v);
                sig.output = self.fill_holes(sig.output);
                self.mk(TyKind::FnPtr(tcx.sig(sig)))
            }
            // `dyn Iterator<Item = _>`.
            TyKind::Dyn(d) => {
                let mut data = tcx.dyn_of(d);
                for tr in &mut data.traits {
                    let v = tcx.tys(tr.args).into_iter().map(|x| self.fill_holes(x)).collect();
                    tr.args = tcx.list(v);
                    for b in &mut tr.bindings {
                        b.1 = self.fill_holes(b.1);
                    }
                }
                self.mk(TyKind::Dyn(tcx.dyn_(data)))
            }
            TyKind::Ref(m, x) => {
                let x = self.fill_holes(x);
                self.mk(TyKind::Ref(m, x))
            }
            TyKind::Ptr(m, x) => {
                let x = self.fill_holes(x);
                self.mk(TyKind::Ptr(m, x))
            }
            TyKind::Slice(x) => {
                let x = self.fill_holes(x);
                self.mk(TyKind::Slice(x))
            }
            TyKind::Array(x, c) => {
                let x = self.fill_holes(x);
                self.mk(TyKind::Array(x, c))
            }
            _ => t,
        }
    }

    fn lang_adt(&mut self, name: &str, args: Vec<Ty>) -> Option<Ty> {
        let d = *self.tcx.lang.get(name)?;
        let l = self.tcx.list(args);
        Some(self.mk(TyKind::Adt(d, l)))
    }

    // ---- coercion ----

    /// Makes `got` (the type of `n`) fit `want`: equal, or coerced (`!` to
    /// anything, `&mut T` to `&T`, `&[T; N]` to `&[T]`, a function item to a
    /// function pointer).
    /// Whether `t`, if a projection, is of a trait its type has.
    fn projection_holds(&mut self, t: Ty) -> bool {
        let TyKind::Projection(a, l) = self.tcx.kind(t) else { return true };
        let Some(tr) = self.trait_of(a) else { return true };
        let args = self.tcx.tys(l);
        let n = self.tcx.all_params(tr).len();
        if n == 0 || args.len() < n {
            return true;
        }
        match self.select(args[0], tr, &args[1..n], 0) {
            super::traits::Select::No => false,
            // One an impl gives, that cannot be worked out (it names itself), is wrong where it is written.
            super::traits::Select::Yes(super::traits::Source::Impl(..)) => !matches!(self.tcx.kind(self.normalize(t, 0)), TyKind::Projection(..)),
            _ => true,
        }
    }

    pub(super) fn coerce(&mut self, n: NodeId, got: Ty, want: Ty) -> bool {
        // A trait method's `impl Trait` result, for a `Self` known by now: what the impl's method returns.
        let got = {
            let r = self.infer.resolve(got);
            if has_opaque(self.tcx, r) { self.normalize(r, 0) } else { got }
        };
        // What is wanted behind a reference may name a projection the body's bounds settle (`&'any BAZ::Param` where `BAZ: Baz<Param = i32>`).
        let want = {
            let r = self.infer.resolve(want);
            if matches!(self.tcx.kind(r), TyKind::Ref(_, x) if matches!(self.tcx.kind(x), TyKind::Projection(..))) && !self.tcx.has_infer(r) { self.normalize(r, 0) } else { want }
        };
        // A function pointer with a type-alias `impl Trait` this body defines, in its parts: by its hidden types.
        let got = {
            let r = self.infer.resolve(got);
            if matches!(self.tcx.kind(r), TyKind::FnPtr(_)) && has_opaque_in_fn(self.tcx, r) { self.reveal_defined(r) } else { got }
        };
        // `&[impl Sized; 0]` unsized to `&[i32]` in the function whose `impl Trait` that is: by its hidden type (found here, as it is used).
        let (got, want) = {
            let (rg, rw) = (self.infer.resolve(got), self.infer.resolve(want));
            if self.own_opaque(rg) || self.own_opaque(rw) {
                (if self.own_opaque(rg) { self.opaque_vars(rg, true) } else { got }, if self.own_opaque(rw) { self.opaque_vars(rw, true) } else { want })
            } else {
                (got, want)
            }
        };
        // What is wanted may be a projection (`Self::Item` of a known type): worked out, so that an array of a length not yet known meets it.
                let want = if matches!(self.tcx.kind(want), TyKind::Projection(..)) && self.tcx.has_infer(self.infer.resolve(got)) { self.norm(want) } else { want };
        // A result that is a projection not yet worked out (`a.bar()` of
        // `Self::T`) is known by now: before it is taken for what is wanted.
        if !self.pending.is_empty()
            && self.infer.var_kind(self.infer.shallow(got)) == Some(VarKind::General)
            // (Not where a closure trait's output is pending: an impl of those is said once, as wrong.)
            && !self.pending.iter().any(|&(a, _, _)| self.trait_of(a).is_some_and(|t| ["fn_once", "fn_mut", "fn"].iter().any(|l| self.tcx.lang.get(l) == Some(&t))))
            && {
                // (Of what is wanted: not one that names a trait it is not met for, whose error is said once, as that.)
                let w = self.infer.resolve(want);
                !self.tcx.has_infer(w) && self.projection_holds(w)
            }
        {
            self.oblig().select_where_possible();
        }
        // A reference to a type waiting on a projection (a method's `&mut
        // Self::Target`) may be known by now, and must be before it is
        // unified with what is wanted, or an unsizing would be missed.
        if !self.pending.is_empty()
            && let (TyKind::Ref(_, x) | TyKind::Ptr(_, x), TyKind::Ref(_, y) | TyKind::Ptr(_, y)) =
                (self.tcx.kind(self.infer.shallow(got)), self.tcx.kind(self.infer.shallow(want)))
            && self.infer.var_kind(self.infer.shallow(x)).is_some()
            && self.may_be_unsized(y)
        {
            self.oblig().select_where_possible();
        }
        // A `&&T` for a `&?Q` with a bound waiting on `Q`: the one impl of
        // it may say `Q` is `T` (`set.contains(&x)` where `x: &T`), and the
        // argument then derefs to it.
        if !self.pending_traits.is_empty()
            && let (TyKind::Ref(_, x), TyKind::Ref(_, y)) = (self.tcx.kind(self.infer.shallow(got)), self.tcx.kind(self.infer.shallow(want)))
            && (matches!(self.tcx.kind(self.infer.shallow(x)), TyKind::Ref(..)) || self.infer.var_kind(self.infer.shallow(x)) == Some(VarKind::General))
            && self.infer.var_kind(self.infer.shallow(y)) == Some(VarKind::General)
        {
            self.oblig().select_where_possible();
        }
        // So may a box's (`Box::new(v.into_iter())` as a `Box<dyn Iterator>`).
        if !self.pending.is_empty()
            && let (TyKind::Adt(a, x), TyKind::Adt(b, y)) =
                (self.tcx.kind(self.infer.shallow(got)), self.tcx.kind(self.infer.shallow(want)))
            && a == b
            && Some(a) == self.lang("owned_box")
            && self.infer.var_kind(self.infer.shallow(self.tcx.tys(x)[0])).is_some()
            && self.may_be_unsized(self.tcx.tys(y)[0])
        {
            self.oblig().select_where_possible();
        }
        // An unknown made a pointer (`ptr::read(x)`, `x` waiting on a
        // projection) may be a reference once it is known.
        if !self.pending.is_empty()
            && self.infer.var_kind(self.infer.shallow(got)) == Some(VarKind::General)
            && matches!(self.tcx.kind(self.infer.shallow(want)), TyKind::Ptr(..))
        {
            self.oblig().select_where_possible();
        }
        let g = self.infer.shallow(got);
        let w = self.infer.shallow(want);
        let tcx = self.tcx;
        match (tcx.kind(g), tcx.kind(w)) {
            (TyKind::Never, TyKind::Never) => return true,
            (TyKind::Never, _) => {
                self.diverges_into(w);
                self.adjust(n, vec![Adjust::NeverToAny], w);
                return true;
            }
            // Reborrowing, unsizing (`&[T; N]` to `&[T]`, `&T` to
            // `&dyn Trait`), and deref coercion (`&String` to `&str`).
            (TyKind::Ref(m, x), TyKind::Ref(m2, y)) if m == m2 || m == Mutbl::Mut => {
                let p = self.probe();
                if self.infer.unify(x, y) {
                    // A `&mut` place where a `&mut` is wanted is reborrowed, not moved.
                    if m == Mutbl::Mut
                        && m2 == Mutbl::Mut
                        && matches!(self.ast.kind(n), Kind::PathExpr | Kind::Field)
                        && !self.adjustments.contains_key(&n)
                    {
                        self.adjust(n, vec![Adjust::Deref, Adjust::Borrow(Mutbl::Mut)], w);
                    }
                    // A `&mut` place where a `&` is wanted is reborrowed shared (`&*x`).
                    if m == Mutbl::Mut
                        && m2 == Mutbl::Not
                        && matches!(self.ast.kind(n), Kind::PathExpr | Kind::Field)
                        && !self.adjustments.contains_key(&n)
                    {
                        self.adjust(n, vec![Adjust::Deref, Adjust::Borrow(Mutbl::Not)], w);
                    }
                    return true;
                }
                self.rollback(p);
                if self.unsizes_to(x, y) {
                    self.adjust(n, vec![Adjust::Unsize], w);
                    return true;
                }
                self.rollback(p);
                if let Some(adj) = self.deref_coerces(x, y, m2) {
                    self.adjust(n, adj, w);
                    return true;
                }
                self.rollback(p);
                if self.unsize_obligation_fails(x, y) {
                    self.err(n, ErrorKind::TraitNotImplemented);
                    return true;
                }
            }
            (TyKind::Ref(m, x), TyKind::Ptr(m2, y)) | (TyKind::Ptr(m, x), TyKind::Ptr(m2, y)) if m == m2 || m == Mutbl::Mut => {
                let p = self.probe();
                if self.infer.unify(x, y) {
                    return true;
                }
                if self.unsizes_to(x, y) {
                    self.adjust(n, vec![Adjust::Unsize], w);
                    return true;
                }
                self.rollback(p);
            }
            // `pattern_type!(*const T is !null)` unsizes as the pointer does.
            (TyKind::Pat(x, a, b), TyKind::Pat(y, c, d)) if a == c && b == d && matches!(tcx.kind(self.infer.shallow(x)), TyKind::Ptr(..)) => {
                let p = self.probe();
                if self.infer.unify(x, y) {
                    return true;
                }
                self.rollback(p);
                if self.pointer_unsizes(x, y) {
                    self.adjust(n, vec![Adjust::Unsize], w);
                    return true;
                }
                self.rollback(p);
            }
            // `Pin<&mut T>` as `Pin<&T>` (`pin_ergonomics`).
            (TyKind::Adt(a, x), TyKind::Adt(b, y))
                if a == b
                    && Some(a) == self.lang("pin")
                    && let (TyKind::Ref(Mutbl::Mut, p), TyKind::Ref(Mutbl::Not, q)) =
                        (tcx.kind(self.infer.shallow(tcx.tys(x)[0])), tcx.kind(self.infer.shallow(tcx.tys(y)[0]))) =>
            {
                let s = self.probe();
                if self.infer.unify(p, q) {
                    return true;
                }
                self.rollback(s);
            }
            (TyKind::Adt(a, x), TyKind::Adt(b, y)) if a == b && (Some(a) == self.lang("owned_box") || self.coerce_unsized_adt(a)) => {
                // The allocators are the same; the pointees the same, or
                // the one unsizing to the other.
                let (xs, ys) = (tcx.tys(x), tcx.tys(y));
                let p = self.probe();
                if xs[1..].iter().zip(&ys[1..]).all(|(&a, &b)| self.infer.unify(a, b)) {
                    let (x, y) = (xs[0], ys[0]);
                    let q = self.probe();
                    if self.infer.unify(x, y) {
                        return true;
                    }
                    self.rollback(q);
                    // `Pin<Box<T>>` as `Pin<Box<dyn Tr>>`: the pointer it wraps unsizes.
                    let ok = if self.wraps_pointer(a) { self.pointer_unsizes(x, y) } else { self.unsizes_to(x, y) };
                    if ok {
                        self.adjust(n, vec![Adjust::Unsize], w);
                        return true;
                    }
                    if !self.wraps_pointer(a) && self.unsize_obligation_fails(x, y) {
                        self.rollback(p);
                        self.err(n, ErrorKind::TraitNotImplemented);
                        return true;
                    }
                }
                self.rollback(p);
            }
            (TyKind::FnDef(d, l), TyKind::FnPtr(s)) => {
                if let Some((inputs, output)) = self.callable_sig(d, l) {
                    let s = tcx.sig_of(s);
                    let want_in = tcx.tys(s.inputs);
                    // (The same calling convention, and not an `unsafe fn` to a
                    // safe pointer.)
                    let own = tcx.fn_sig.get(d.0 as usize).copied().flatten().map(|x| tcx.sig_of(x));
                    let same_abi = own.as_ref().is_none_or(|o| o.abi == s.abi && (!o.unsafety || s.unsafety));
                    // (A splatted parameter makes a different pointer.)
                    let same_splat = own.as_ref().is_none_or(|o| o.splat == s.splat);
                    // (A function with target features no safe pointer is made of, but where they are on too.)
                    let features_ok = s.unsafety || {
                        let feats = |x: DefId| {
                            let def = &self.r.defs[x.0 as usize];
                            let a = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                            super::unsafety::target_features(a, def.node)
                        };
                        let need = feats(d);
                        need.is_empty() || { let have = feats(self.owner); need.iter().all(|f| have.contains(f)) }
                    };
                    let ok = same_abi
                        && features_ok
                        && same_splat
                        && inputs.len() == want_in.len()
                        && inputs.iter().zip(&want_in).all(|(&a, &b)| self.unify_alias(a, b))
                        && self.unify_alias(output, s.output);
                    if ok {
                        // An intrinsic has no address to point at.
                        if self.is_intrinsic(d) {
                            self.err(n, ErrorKind::MismatchedTypes);
                            return true;
                        }
                        self.adjust(n, vec![Adjust::ReifyFnPointer], w);
                        return true;
                    }
                }
            }
            // `fn(T)` to `unsafe fn(T)`: the same pointer.
            (TyKind::FnPtr(a), TyKind::FnPtr(b)) if !tcx.sig_of(a).unsafety && tcx.sig_of(b).unsafety => {
                let s = crate::ty::FnSig { unsafety: true, ..tcx.sig_of(a) };
                let unsafe_ptr = self.mk(TyKind::FnPtr(tcx.sig(s)));
                if self.infer.unify(unsafe_ptr, w) {
                    return true;
                }
            }
            (TyKind::Closure(cid, cs, _), TyKind::FnPtr(s)) => {
                let (c, s) = (tcx.sig_of(cs), tcx.sig_of(s));
                let p = self.probe();
                let ok = self.infer.unify(self.mk(TyKind::FnPtr(tcx.sig(crate::ty::FnSig { unsafety: s.unsafety, abi: s.abi, ..c }))), w);
                if ok {
                    self.adjust(n, vec![Adjust::ClosureFnPointer], w);
                    self.fn_ptr_closures.push((n, cid));
                    return true;
                }
                // (Said as a mismatch, below, like any other.)
                self.rollback(p);
            }
            _ => {}
        }
        // An `impl Trait` this body defines, met as another type (`let x:
        // Vec<i32> = foo(false)` in `foo`, or the hidden type itself, as in
        // `match b { true => baz(false), false => Some(bar()) }`): its
        // hidden type, rather than the opaque type standing for itself.
        let revealed = self.reveal_own(g);
        let wanted = self.reveal_own(w);
        if revealed != g || wanted != w {
            let p = self.probe();
            if self.infer.unify(revealed, wanted) {
                return true;
            }
            self.rollback(p);
        }
        if self.infer.unify(g, w) {
            return true;
        }
        // `#![feature(reborrow)]`: what implements `CoerceShared<W>` is coerced to `W`.
        if let (TyKind::Adt(a, _), TyKind::Adt(b, _)) = (tcx.kind(self.infer.resolve(g)), tcx.kind(self.infer.resolve(w)))
            && a != b
            && let Some(&tr) = tcx.lang.get("coerce_shared")
            && tcx.impls.iter().any(|i| {
                matches!(tcx.kind(i.self_ty), TyKind::Adt(x, _) if x == a)
                    && i.trait_ref.as_ref().is_some_and(|r| r.def == tr && tcx.tys(r.args).first().is_some_and(|&t| matches!(tcx.kind(t), TyKind::Adt(y, _) if y == b)))
            })
        {
            return true;
        }
        // A type made of an error (a closure whose body is one) has been
        // reported already.
        let (g, w) = (self.infer.resolve(g), self.infer.resolve(w));
        if tcx.has_error(g) || tcx.has_error(w) {
            return false;
        }
        let at = self.value_node(n);
        // A projection of a type that was not known when it was wanted (`<?T as Tr>::Out`): the bound it comes from is what fails.
        let was_open = !tcx.has_infer(g)
            && matches!(tcx.kind(w), TyKind::Projection(a, l) if tcx.tys(l).first().is_some_and(|&x| !matches!(tcx.kind(self.infer.resolve(x)), TyKind::Param(_) | TyKind::Projection(..) | TyKind::Opaque(..) | TyKind::Infer(_)))
                // (Of a trait with a lifetime parameter: `trait ATC<'a>`, whose projections only a higher-ranked bound names.)
                && self.trait_of(a).is_some_and(|tr| {
                    let (k, f, node) = self.env.at_of(tr);
                    self.env.ast(k, f).text(node).split('{').next().unwrap_or("").contains("<'")
                }));
        let why = if was_open || self.fails_dyn_bound(g, w) { ErrorKind::TraitNotImplemented } else { ErrorKind::MismatchedTypes };
        self.err(at, why);
        false
    }

    /// Whether `got` fails to become `want` only because what it points
    /// to cannot be the trait object `want` points to: it has no size, or
    /// does not implement the trait.
    fn fails_dyn_bound(&mut self, got: Ty, want: Ty) -> bool {
        let tcx = self.tcx;
        let (x, y) = match (tcx.kind(got), tcx.kind(want)) {
            (TyKind::Ref(m, x), TyKind::Ref(m2, y)) if m == m2 || m == Mutbl::Mut => (x, y),
            (TyKind::Adt(a, x), TyKind::Adt(b, y)) if a == b && Some(a) == self.lang("owned_box") => (tcx.tys(x)[0], tcx.tys(y)[0]),
            _ => return false,
        };
        let (x, y) = (self.infer.shallow(x), self.infer.shallow(y));
        let TyKind::Dyn(d) = tcx.kind(y) else { return false };
        if matches!(tcx.kind(x), TyKind::Dyn(_)) || tcx.has_infer(x) {
            return false;
        }
        if super::wf::is_unsized(tcx, &self.env, self.owner, x, 0) {
            return true;
        }
        let Some(tr) = tcx.dyn_of(d).traits.first().cloned() else { return false };
        if !self.is_judged(x) {
            return false;
        }
        let args = tcx.tys(tr.args);
        let s = self.probe();
        let no = matches!(self.select(x, tr.def, &args, 0), super::traits::Select::No);
        self.rollback(s);
        no
    }

    /// Where a type error in the value of `n` is: in a block with a tail
    /// expression, the tail (as rustc points), through nested blocks.
    fn value_node(&self, mut n: NodeId) -> NodeId {
        let ast = self.ast;
        // (`#[attr] expr` is wrong where the expression starts.)
        while ast.kind(n) == Kind::AttrExpr {
            match ast.children(n).last() {
                Some(&e) if is_expr(ast.kind(e)) => n = e,
                _ => break,
            }
        }
        while ast.kind(n) == Kind::Block {
            let kids = self.kids(n);
            // A block that is `async`, `try`, `gen` or `const` is a value
            // of its own.
            if kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 != "unsafe") {
                break;
            }
            match kids.iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword | Kind::InnerAttribute) && !is_type(ast.kind(c))).last() {
                Some(t) if is_expr(ast.kind(t)) => n = t,
                _ => break,
            }
        }
        n
    }

    /// Whether `t` is, or holds as an argument, a slice, `str` or `dyn`:
    /// something a pointer might be unsized to.
    /// Whether `x` is a sized, known type that does not unsize to the trait
    /// object `y`: the coercion is chosen and its obligations fail (E0277).
    fn unsize_obligation_fails(&mut self, x: Ty, y: Ty) -> bool {
        let tcx = self.tcx;
        let (x, y) = (self.infer.shallow(x), self.infer.shallow(y));
        // A struct whose last argument is the one made a trait object (`Fat<Foo>` to `Fat<dyn Bar>`).
        if let (TyKind::Adt(a, xl), TyKind::Adt(b, yl)) = (tcx.kind(x), tcx.kind(y))
            && a == b
            && tcx.adts.get(&a).is_some_and(|d| d.kind == crate::ty::AdtKind::Struct)
        {
            let (xs, ys) = (tcx.tys(xl), tcx.tys(yl));
            if let (Some(&lx), Some(&ly)) = (xs.last(), ys.last())
                && xs.len() == ys.len()
                && matches!(tcx.kind(self.infer.shallow(ly)), TyKind::Dyn(_))
                && xs[..xs.len() - 1].iter().zip(&ys).all(|(&p, &q)| self.infer.resolve(p) == self.infer.resolve(q))
            {
                return self.unsize_obligation_fails(lx, ly);
            }
            return false;
        }
        matches!(tcx.kind(y), TyKind::Dyn(_))
            && self.infer.var_kind(x).is_none()
            && !tcx.has_infer(self.infer.resolve(x))
            && !tcx.has_error(x)
            && !matches!(tcx.kind(x), TyKind::Dyn(_) | TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Projection(..) | TyKind::Closure(..) | TyKind::FnDef(..) | TyKind::Array(..) | TyKind::Slice(_) | TyKind::Str)
            && !super::wf::is_unsized(tcx, &self.env, self.owner, x, 0)
            || {
                // (An opaque type with `?Sized` is not sized, which a trait object needs of what it is made from: old solver only.)
                let (x, y) = (self.infer.shallow(x), self.infer.shallow(y));
                matches!(tcx.kind(y), TyKind::Dyn(_))
                    && matches!(tcx.kind(x), TyKind::Opaque(..))
                    && !self.env.crates[self.k as usize].next_solver
                    && super::wf::is_unsized(tcx, &self.env, self.owner, x, 0)
            }
    }

    fn may_be_unsized(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        match tcx.kind(self.infer.shallow(t)) {
            TyKind::Slice(_) | TyKind::Str | TyKind::Dyn(_) => true,
            TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| self.may_be_unsized(x)),
            _ => false,
        }
    }

    /// `recv.name::<A, B>(..)`: the written arguments for the method's own
    /// parameters (the last ones of the arguments recorded for `n`).
    fn method_turbofish(&mut self, n: NodeId, item: DefId, seg: NodeId) {
        let ast = self.ast;
        let Some(g) = ast.child(seg, Kind::GenericArgs) else { return };
        let written: Vec<NodeId> = ast.children(g).iter().copied().filter(|&a| is_generic_arg(ast.kind(a))).collect();
        let own = self.tcx.generics[item.0 as usize].own.len();
        // `recv.f::<A, B>()`: as many arguments as the method has parameters
        // that are written (not those an `impl Trait` stands for).
        let declared = self.tcx.generics[item.0 as usize].own.iter().filter(|&&p| self.tcx.params[p.0 as usize].name != "impl").count();
        let types = written.iter().filter(|&&a| ast.kind(a) != Kind::Lifetime).count();
        if types != 0 && types != declared {
            self.err(n, ErrorKind::GenericCount);
        }
        let Some(args) = self.methods.iter().rev().find(|m| m.0 == n).map(|m| m.2.clone()) else { return };
        let start = args.len().saturating_sub(own);
        let mut marks: Vec<(usize, NodeId)> = Vec::new();
        for (i, a) in written.into_iter().enumerate() {
            if let Some(&v) = args.get(start + i) {
                let mut t = self.written_arg(a);
                if matches!(self.tcx.kind(t), TyKind::ConstArg(_)) && self.tcx.generics[item.0 as usize].own.get(i).is_some_and(|&p| !self.tcx.params[p.0 as usize].is_const) {
                    t = self.mk(TyKind::Error);
                }
                self.infer.unify(v, t);
                marks.push((start + i, a));
            }
        }
        let all = self.tcx.all_params(item);
        if all.len() == args.len() {
            self.const_param_types(&all, &args, &marks);
        }
    }

    /// Records adjustments of the expression `n`, after any it has, and
    /// the type they give it.
    /// A function declared `#[rustc_intrinsic]`: it has no address.
    fn is_intrinsic(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        let dast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        dast.children(def.node).iter().any(|&c| dast.kind(c) == Kind::Attribute && dast.text(c).trim_start_matches("#[").trim_end_matches(']').trim() == "rustc_intrinsic")
    }

    fn adjust(&mut self, n: NodeId, adj: Vec<Adjust>, to: Ty) {
        if !adj.is_empty() {
            self.adjustments.entry(n).or_default().extend(adj);
            self.adjusted.insert(n, to);
        }
    }

    /// Records a call that `n` makes without writing it (`for`'s
    /// `IntoIterator::into_iter` and `Iterator::next`, `?`'s
    /// `Try::branch` and `FromResidual::from_residual`).
    pub(super) fn implicit_call(&mut self, n: NodeId, tr: DefId, method: &str, args: Vec<Ty>) {
        if let Some(m) = self.trait_item(tr, method, Ns::Value) {
            let full = {
                let rest = self.full_trait_args(tr, args[0], args[1..].to_vec());
                let mut a = vec![args[0]];
                a.extend(rest);
                a
            };
            self.implicit.entry(n).or_default().push((m, full));
        }
    }

    /// A branch (an `if`'s, a match arm) whose type is a reference that is
    /// not the expected reference type: deref-coerced to it, as each
    /// branch is coerced to what is wanted (`Owned(s) => &s` as a
    /// `&str`).
    /// A branch against a plain type wanted of the whole (`i32` for a `match` that is a
    /// function's tail): coerced to it where it is, so a branch of another type is the one
    /// said to be wrong, whichever comes first.
    fn arm_expect_plain(&self, expect: Option<Ty>) -> bool {
        let Some(e) = expect.map(|e| self.infer.resolve(e)) else { return false };
        let tcx = self.tcx;
        !tcx.has_infer(e) && !tcx.has_error(e) && matches!(tcx.kind(e), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Adt(..)) || self.dyn_arms && matches!(tcx.kind(e), TyKind::Dyn(_))
    }

    fn arm_to_expected(&mut self, n: NodeId, t: Ty, expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let Some(e) = expect.map(|e| self.infer.resolve(e)) else { return t };
        let plain = !tcx.has_infer(e)
            && !tcx.has_error(e)
            && (matches!(tcx.kind(e), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Adt(..)) || self.dyn_arms && matches!(tcx.kind(e), TyKind::Dyn(_)) || matches!(tcx.kind(e), TyKind::Tuple(l) if tcx.tys(l).is_empty()))
            && matches!(tcx.kind(self.infer.shallow(t)), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Tuple(_) | TyKind::Adt(..) | TyKind::Str | TyKind::Ref(..))
            && (!matches!(tcx.kind(e), TyKind::Adt(..) | TyKind::Dyn(_)) || matches!(tcx.kind(self.infer.shallow(t)), TyKind::Adt(..)));
        if plain {
            let ok = self.coerce(n, t, e);
            let _ = ok;
            return e;
        }
        t
    }

    fn branch_to_expected(&mut self, n: NodeId, t: Ty, expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let Some(e) = expect.map(|e| self.infer.shallow(e)) else { return t };
        // A box of something where a `Box<dyn Trait>` is wanted: each arm
        // is unsized to it (`Hook::Default => Box::new(default_hook)`).
        if let (TyKind::Adt(a, x), TyKind::Adt(b, y)) = (tcx.kind(self.infer.shallow(t)), tcx.kind(e))
            && a == b
            && Some(a) == self.lang("owned_box")
            && matches!(tcx.kind(self.infer.shallow(tcx.tys(y)[0])), TyKind::Dyn(_) | TyKind::Slice(_))
            && !matches!(tcx.kind(self.infer.shallow(tcx.tys(x)[0])), TyKind::Dyn(_) | TyKind::Slice(_) | TyKind::Infer(_))
        {
            let p = self.probe();
            if self.coerce(n, t, e) {
                return e;
            }
            self.rollback(p);
            return t;
        }
        let (TyKind::Ref(_, y), TyKind::Ref(_, x)) = (tcx.kind(self.infer.shallow(t)), tcx.kind(e)) else { return t };
        // `&u8` and `&Vec<u8>` where `&dyn Debug` is wanted, or two lengths
        // of array where a slice is: each arm is unsized to it.
        let (have, want) = (self.infer.shallow(y), self.infer.shallow(x));
        let unsizes = match tcx.kind(want) {
            TyKind::Dyn(_) => !matches!(tcx.kind(have), TyKind::Dyn(_) | TyKind::Infer(_)),
            TyKind::Slice(_) => matches!(tcx.kind(have), TyKind::Array(..)),
            _ => false,
        };
        if unsizes {
            let p = self.probe();
            if self.coerce(n, t, e) {
                return e;
            }
            self.rollback(p);
            return t;
        }
        if tcx.has_infer(self.infer.resolve(x)) {
            return t;
        }
        let p = self.probe();
        if self.infer.unify(t, e) {
            return e;
        }
        self.rollback(p);
        if let TyKind::Ref(m, y) = tcx.kind(self.infer.shallow(t))
            && let TyKind::Ref(m2, _) = tcx.kind(e)
            && (m == m2 || m == Mutbl::Mut)
        {
            // `&mut T` as `&T`.
            if m != m2 && self.infer.unify(y, x) {
                return e;
            }
            self.rollback(p);
            if let Some(adj) = self.deref_coerces(y, x, m2) {
                self.adjust(n, adj, e);
                return e;
            }
        }
        self.rollback(p);
        t
    }

    /// The common type of two branches (`if`/`else`, match arms).
    fn join(&mut self, n: NodeId, a: Ty, b: Ty) -> Ty {
        let (sa, sb) = (self.infer.shallow(a), self.infer.shallow(b));
        // A `!` arm: the other's type, which, if nothing else settles it,
        // falls back as a diverging variable does.
        if self.tcx.kind(sa) == TyKind::Never {
            self.diverges_into(b);
            return b;
        }
        if self.tcx.kind(sb) == TyKind::Never {
            self.diverges_into(a);
            return a;
        }
        // `*mut T` and `*const T`: both `*const T`.
        if let (TyKind::Ptr(ma, x), TyKind::Ptr(mb, y)) = (self.tcx.kind(sa), self.tcx.kind(sb))
            && ma != mb
            && self.infer.unify(x, y)
        {
            return self.mk(TyKind::Ptr(Mutbl::Not, x));
        }
        // Two different functions or non-capturing closures (`if c { f }
        // else { g }`): both as a function pointer.
        let fn_like = |k: TyKind| matches!(k, TyKind::FnDef(..) | TyKind::Closure(..) | TyKind::FnPtr(_));
        // A pointer with a reference parameter (its lifetime is the pointer's own, for any) is more general than
        // the one the functions before it make, whose parameter there is not known: the two do not meet.
        if let (TyKind::FnPtr(x), TyKind::FnPtr(y)) = (self.tcx.kind(sa), self.tcx.kind(sb))
            && sa != sb
            && {
                let (xs, ys) = (self.tcx.tys(self.tcx.sig_of(x).inputs), self.tcx.tys(self.tcx.sig_of(y).inputs));
                xs.len() == ys.len()
                    && xs.iter().zip(&ys).any(|(&p, &q)| self.infer.var_kind(self.infer.shallow(p)) == Some(VarKind::General) && matches!(self.tcx.kind(self.infer.shallow(q)), TyKind::Ref(..)))
            }
        {
            return self.err(n, ErrorKind::MismatchedTypes);
        }
        if fn_like(self.tcx.kind(sa)) && fn_like(self.tcx.kind(sb)) && sa != sb {
            let p = self.probe();
            if !self.infer.unify(sa, sb) {
                self.rollback(p);
                // (An unsafe function among them makes the pointer unsafe.)
                let first = self.fn_pointer_of(sa);
                let second = self.fn_pointer_of(sb);
                let unsafe_one = |me: &Self, t: Option<Ty>| t.is_some_and(|t| matches!(me.tcx.kind(t), TyKind::FnPtr(s) if me.tcx.sig_of(s).unsafety));
                let pick = if !unsafe_one(self, first) && unsafe_one(self, second) { second } else { first };
                if let Some(ptr) = pick
                    && self.coerce(n, a, ptr)
                    && self.coerce(n, b, ptr)
                {
                    return ptr;
                }
            }
        }
        // `&mut T` then `&T`: both `&T`.
        if let (TyKind::Ref(Mutbl::Mut, x), TyKind::Ref(Mutbl::Not, y)) = (self.tcx.kind(sa), self.tcx.kind(sb)) {
            let p = self.probe();
            if self.infer.unify(x, y) {
                return sb;
            }
            self.rollback(p);
        }
        if !self.coerce(n, b, a) {
            return self.tcx.error();
        }
        a
    }

    /// `a` and `b` made the same, where `a` may be a variable standing for
    /// a projection not yet worked out (`<?T as Foo>::Assoc`) and `b` that
    /// projection with other arguments (`<T as Foo>::Assoc`): the
    /// arguments are made the same too.
    fn unify_alias(&mut self, a: Ty, b: Ty) -> bool {
        let tcx = self.tcx;
        let va = self.infer.shallow(a);
        if self.infer.var_kind(va).is_some()
            && let TyKind::Projection(item, l) = tcx.kind(self.infer.shallow(b))
            && let Some(&(_, pl, _)) = self.pending.iter().find(|p| p.0 == item && self.infer.shallow(p.2) == va)
        {
            let (xs, ys) = (tcx.tys(pl), tcx.tys(l));
            let p = self.probe();
            if xs.len() == ys.len() && xs.iter().zip(&ys).all(|(&x, &y)| self.infer.unify(x, y)) {
                return self.infer.unify(a, b);
            }
            self.rollback(p);
        }
        self.infer.unify(a, b)
    }

    /// The function pointer type a function item, closure or pointer
    /// coerces to.
    fn fn_pointer_of(&mut self, t: Ty) -> Option<Ty> {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::FnPtr(_) => Some(t),
            TyKind::Closure(_, s, _) => Some(self.mk(TyKind::FnPtr(s))),
            TyKind::FnDef(d, l) => {
                let (inputs, output) = self.callable_sig(d, l)?;
                // A tuple struct's or variant's constructor has no
                // signature of its own: a safe Rust one.
                let (unsafety, abi) = match tcx.fn_sig[d.0 as usize] {
                    Some(s) => (tcx.sig_of(s).unsafety, tcx.sig_of(s).abi),
                    None => (false, crate::ty::Abi::Rust),
                };
                let sig = crate::ty::FnSig { inputs: tcx.list(inputs), output, unsafety, variadic: false, abi, splat: None };
                Some(self.mk(TyKind::FnPtr(tcx.sig(sig))))
            }
            _ => None,
        }
    }

    /// Marks `t`, if a variable not yet known, as one a `!` was coerced to
    /// (see `diverging`).
    fn diverges_into(&mut self, t: Ty) {
        let t = self.infer.shallow(t);
        if self.infer.var_kind(t) == Some(VarKind::General) {
            self.diverging.push(t);
        }
    }

    // ---- items as values ----

    /// The parameter types and result of calling item `d` (a function, or
    /// a tuple struct's or variant's constructor) with arguments `l`.
    pub(super) fn callable_sig(&mut self, d: DefId, l: crate::ty::List) -> Option<(Vec<Ty>, Ty)> {
        let tcx = self.tcx;
        let args = tcx.tys(l);
        let params = tcx.all_params(d);
        match self.r.defs[d.0 as usize].kind {
            DefKind::Fn | DefKind::AssocFn | DefKind::ForeignFn => {
                let sig = tcx.sig_of(tcx.fn_sig[d.0 as usize]?);
                self.oblige_item(d, &args);
                // A trait's method by path (`From::from(x)`): its trait's
                // arguments may be settled by the one impl that fits.
                if let Some(tr) = self.trait_of(d) {
                    let n = tcx.all_params(tr).len().min(args.len());
                    if n >= 1 && (args[1..n].iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) || n == 1 && tcx.has_infer(self.infer.resolve(args[0]))) {
                        self.pending_traits.push((args[0], tr, tcx.list(args[1..n].to_vec())));
                    }
                }
                // `impl Trait` for a parameter: a variable, with the bounds
                // as obligations. For the result, the opaque type itself.
                let inst = |cx: &mut Self, t: Ty, input: bool| -> Ty {
                    // (Only the signature's own: an `impl Trait` that came
                    // in through `Self` is a type like any other.)
                    let input = input && has_opaque(tcx, t);
                    let t = subst(tcx, t, &params, &args);
                    let t = if input { cx.opaque_vars(t, false) } else { t };
                    cx.normalize(t, 0)
                };
                let inputs = tcx.tys(sig.inputs).into_iter().map(|t| inst(self, t, true)).collect();
                let out = inst(self, sig.output, false);
                Some((inputs, out))
            }
            DefKind::Struct => {
                let v = tcx.adts.get(&d)?.variants.first()?.clone();
                let inputs = v.fields.iter().map(|f| subst(tcx, f.ty, &params, &args)).collect::<Vec<_>>();
                let inputs = inputs.into_iter().map(|t| self.normalize(t, 0)).collect();
                Some((inputs, self.mk(TyKind::Adt(d, l))))
            }
            DefKind::Variant => {
                let e = tcx.generics[d.0 as usize].parent?;
                let v = tcx.adts.get(&e)?.variants.iter().find(|v| v.def == Some(d))?.clone();
                let inputs = v.fields.iter().map(|f| subst(tcx, f.ty, &params, &args)).collect::<Vec<_>>();
                let inputs = inputs.into_iter().map(|t| self.normalize(t, 0)).collect();
                Some((inputs, self.mk(TyKind::Adt(e, l))))
            }
            _ => None,
        }
    }

    /// Whether `t` has an `impl Trait` of the function this body is, in it.
    fn own_opaque(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Opaque(o, _) => tcx.opaque(o).owner == self.owner && !tcx.opaque(o).maybe_sized && self.r.defs[self.owner.0 as usize].kind != DefKind::TypeAlias,
            TyKind::Ref(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.own_opaque(x),
            TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| self.own_opaque(x)),
            TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().any(|tr| tcx.tys(tr.args).iter().any(|&x| self.own_opaque(x)) || tr.bindings.iter().any(|b| self.own_opaque(b.1))),
            _ => false,
        }
    }

    /// `t` with each `impl Trait` in it (at the top, behind a reference,
    /// or among a type's arguments) replaced by a variable bound by its
    /// bounds. In the body that defines them, the variables are what they
    /// stand for (their hidden types), which are recorded.
    fn opaque_vars(&mut self, t: Ty, defining: bool) -> Ty {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Opaque(o, l) => {
                // (Another use with other arguments, `X<A, B>` and `X<B, A>`, has a type of its own to meet the bounds.)
                let again = defining && self.defined.get(&o).is_some_and(|&(_, t0)| t0 != t && !self.tcx.has_infer(t0) && !self.tcx.has_infer(t));
                if defining && !again && let Some(&(v, _)) = self.defined.get(&o) {
                    return v;
                }
                // A type alias `impl Trait` this body does not define stays as it is.
                if defining && self.r.defs[self.tcx.opaque(o).owner.0 as usize].kind == DefKind::TypeAlias && !self.defines(o)
                    && !{
                        let me = &self.r.defs[self.owner.0 as usize];
                        self.ast.children(me.node).iter().any(|&c| self.ast.kind(c) == Kind::Attribute && self.ast.text(c).trim_start_matches("#[").starts_with("define_opaque"))
                    }
                {
                    return t;
                }
                let v = self.infer.fresh();
                let def = tcx.opaque(o);
                let (params, args) = (tcx.all_params(def.owner), tcx.tys(l));
                let mut preds = Vec::new();
                for tr in def.bounds.clone() {
                    let mut tr = super::traits::subst_trait_ref(tcx, &tr, &params, &args);
                    // `impl IntoIterator<Item = (u8, impl Into<T>)>`: the
                    // inner one's hidden type too, where it is found.
                    if defining {
                        for b in &mut tr.bindings {
                            b.1 = self.opaque_vars(b.1, true);
                        }
                    }
                    self.elaborate(v, &tr, &mut preds);
                }
                for p in preds {
                    self.oblige(p);
                }
                if let Some(at) = self.require_opaque_at {
                    for tr in &def.bounds {
                        let tr = super::traits::subst_trait_ref(tcx, tr, &params, &args);
                        self.oblig().require(at, v, tr.def, tcx.tys(tr.args).to_vec());
                    }
                    if !def.maybe_sized {
                        self.sized_written.push((at, v));
                    }
                }
                if defining && !again {
                    // The hidden type of a function's `impl Trait` return is `Sized` (said at the written type).
                    if !def.maybe_sized && self.require_opaque_at.is_none() {
                        let node = self.r.defs[self.owner.0 as usize].node;
                        if self.ast.kind(node) == Kind::Fn
                            && let Some(rt) = self.ast.child(node, Kind::RetType)
                            && let Some(&at) = self.ast.children(rt).iter().find(|&&c| self.ast.kind(c) == Kind::ImplTraitType)
                        {
                            self.sized_returned.push((at, v));
                        }
                    }
                    self.hidden.push((o, v));
                    self.defined.insert(o, (v, t));
                } else if defining {
                    self.defined_more.push((v, t));
                }
                v
            }
            TyKind::Ref(m, x) => {
                let x = self.opaque_vars(x, defining);
                self.mk(TyKind::Ref(m, x))
            }
            TyKind::Slice(x) if has_opaque(tcx, x) => {
                let x = self.opaque_vars(x, defining);
                self.mk(TyKind::Slice(x))
            }
            TyKind::Array(x, c) if has_opaque(tcx, x) => {
                let x = self.opaque_vars(x, defining);
                self.mk(TyKind::Array(x, c))
            }
            // Inside other types too (`Option<impl Write>`).
            TyKind::Adt(d, l) if tcx.tys(l).iter().any(|&x| has_opaque(tcx, x)) => {
                let args: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.opaque_vars(x, defining)).collect();
                self.mk(TyKind::Adt(d, tcx.list(args)))
            }
            TyKind::Tuple(l) if tcx.tys(l).iter().any(|&x| has_opaque(tcx, x)) => {
                let args: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.opaque_vars(x, defining)).collect();
                self.mk(TyKind::Tuple(tcx.list(args)))
            }
            // `dyn Future<Output = impl IntoIterator<Item = u32>>`.
            TyKind::Dyn(d) if has_opaque(tcx, t) => {
                let mut data = tcx.dyn_of(d);
                for tr in &mut data.traits {
                    let v: Vec<Ty> = tcx.tys(tr.args).into_iter().map(|x| self.opaque_vars(x, defining)).collect();
                    tr.args = tcx.list(v);
                    for b in &mut tr.bindings {
                        b.1 = self.opaque_vars(b.1, defining);
                    }
                }
                self.mk(TyKind::Dyn(tcx.dyn_(data)))
            }
            _ => t,
        }
    }

    /// Arguments for item `d`'s parameters: fresh variables, with those
    /// written in the path's last segment (`f::<u8>`) for its own.
    fn item_args(&mut self, d: DefId, path: NodeId) -> Vec<Ty> {
        let tcx = self.tcx;
        let ast = self.ast;
        let all = tcx.all_params(d);
        let mut args = self.infer.instantiate(&all);
        let own = tcx.generics[d.0 as usize].own.len();
        let own_start = all.len() - own;
        let variant = self.r.defs[d.0 as usize].kind == DefKind::Variant;
        let in_trait = tcx.generics[d.0 as usize].parent.is_some_and(|p| self.r.defs[p.0 as usize].kind == DefKind::Trait);
        let segs: Vec<NodeId> = ast.children(path).iter().copied().filter(|&s| ast.kind(s) == Kind::Segment).collect();
        let written = |s: Option<&NodeId>| -> Vec<NodeId> {
            s.and_then(|&s| ast.child(s, Kind::GenericArgs))
                .map(|g| ast.children(g).iter().copied().filter(|&a| is_generic_arg(ast.kind(a))).collect())
                .unwrap_or_default()
        };
        // On the last segment: the item's own (a variant's are its
        // enum's: `None::<u8>`). On the one before: its parent's
        // (`Option::<u8>::None`, `Trait::<A>::f` after `Self`).
        let last = written(segs.last());
        let parent = if segs.len() >= 2 { written(segs.get(segs.len() - 2)) } else { Vec::new() };
        let mut marks: Vec<(usize, NodeId)> = Vec::new();
        let mut put = |cx: &mut Self, start: usize, ts: Vec<NodeId>| {
            for (i, a) in ts.into_iter().enumerate() {
                if start + i < args.len() {
                    args[start + i] = cx.written_arg(a);
                    marks.push((start + i, a));
                }
            }
        };
        let mut bad_count = false;
        // `S::<'a, 'b, T>(..)`: as many lifetimes as the struct has (or none), and no more types than it has.
        if self.r.defs[d.0 as usize].kind == DefKind::Struct && !last.is_empty() {
            let def = &self.r.defs[d.0 as usize];
            let dast = self.env.ast(def.krate, def.file);
            let declared = dast.child(def.node, Kind::Generics).map_or(0, |g| dast.children(g).iter().filter(|&&p| dast.kind(p) == Kind::LifetimeParam).count());
            let lifetimes = last.iter().filter(|&&a| ast.kind(a) == Kind::Lifetime).count();
            let types = last.len() - lifetimes;
            if lifetimes != 0 && lifetimes != declared || types > own {
                self.err(path, ErrorKind::GenericCount);
                bad_count = true;
            }
        }
        // `Trait::f::<A, B>(..)`: no more types than the function declares (not counting what `impl Trait` stands for).
        if in_trait && self.r.defs[d.0 as usize].kind == DefKind::AssocFn && !last.is_empty() {
            let declared = tcx.generics[d.0 as usize].own.iter().filter(|&&p| tcx.params[p.0 as usize].name != "impl").count();
            let types = last.iter().filter(|&&a| ast.kind(a) != Kind::Lifetime).count();
            if types > declared {
                self.err(path, ErrorKind::GenericCount);
                bad_count = true;
            }
        }
        // `S::<T>(..)` of `struct S<T, A = Heap>`: those not written take their defaults.
        let written_types = last.iter().filter(|&&a| ast.kind(a) != Kind::Lifetime).count();
        let fill_from = if written_types != 0 && self.r.defs[d.0 as usize].kind == DefKind::Struct && !bad_count { Some(own_start + written_types) } else { None };
        put(self, if variant { 0 } else { own_start }, last);
        put(self, if in_trait { 1 } else { 0 }, parent);
        if let Some(from) = fill_from {
            let defaults = tcx.generics[d.0 as usize].defaults.clone();
            for i in from..args.len() {
                if let Some(Some(t)) = defaults.get(i - own_start) {
                    args[i] = subst(tcx, *t, &all, &args);
                }
            }
        }
        self.const_param_types(&all, &args, &marks);
        // (What is written wrongly is of no type.)
        if bad_count {
            args = args.iter().map(|_| tcx.error()).collect();
        }
        args
    }

    /// A const argument written with a suffix (`foo::<_, 2_i32>`) is of the
    /// type its parameter says (`const N: T`): which settles `T`.
    fn const_param_types(&mut self, all: &[crate::ty::ParamId], args: &[Ty], written: &[(usize, NodeId)]) {
        let tcx = self.tcx;
        for &(i, a) in written {
            // A braced value plainly of another sort than the parameter's type: `{ true }` for a `u32`.
            if self.ast.kind(a) == Kind::Block && tcx.params[all[i].0 as usize].is_const && self.ast.children(a).len() == 1 {
                let ast = self.ast;
                let mut e = ast.children(a)[0];
                while ast.kind(e) == Kind::Paren && ast.children(e).len() == 1 {
                    e = ast.children(e)[0];
                }
                // (0: unit, 1: bool, 2: char, 3: integer, 4: float, 5: string.)
                let got = match ast.kind(e) {
                    Kind::Tuple if ast.children(e).is_empty() => Some(0),
                    Kind::Literal => {
                        let t = ast.token(e).0;
                        Some(if t == "true" || t == "false" {
                            1
                        } else if t.starts_with('\'') {
                            2
                        } else if t.starts_with('"') {
                            5
                        } else if t.contains('.') || t.ends_with("f32") || t.ends_with("f64") {
                            4
                        } else {
                            3
                        })
                    }
                    _ => None,
                };
                let (k, f, node) = tcx.params[all[i].0 as usize].at;
                let past = self.env.ast(k, f);
                if let (Some(got), Some(&ty_node)) = (got, past.children(node).iter().find(|&&c| crate::ty::lower::is_type(past.kind(c)))) {
                    let mut l = Lower { tcx, env: &self.env, expanding: FastSet::default(), impl_self: None, holes: false, k, file: f, owner: tcx.params[all[i].0 as usize].owner, failed: false };
                    let declared = l.ty(ty_node);
                    let want = match tcx.kind(declared) {
                        TyKind::Bool => Some(1),
                        TyKind::Char => Some(2),
                        TyKind::Int(_) | TyKind::Uint(_) => Some(3),
                        _ => None,
                    };
                    // (A suffixed number is judged elsewhere.)
                    let suffixed = got == 3 && ast.kind(e) == Kind::Literal && ast.token(e).0.contains(['u', 'i']);
                    if want.is_some_and(|w| w != got) && !suffixed {
                        self.err(a, ErrorKind::MismatchedTypes);
                    }
                }
                continue;
            }
            if self.ast.kind(a) != Kind::Literal || !tcx.params[all[i].0 as usize].is_const {
                continue;
            }
            // The suffix: `2_i32`, `7usize`.
            let text = self.ast.token(a).0;
            let Some(suffix) = ["i128", "i16", "i32", "i64", "i8", "isize", "u128", "u16", "u32", "u64", "u8", "usize"]
                .into_iter()
                .find(|&sfx| text.ends_with(sfx))
            else {
                continue;
            };
            let Some(kind) = crate::consteval::prim_named(suffix) else { continue };
            let (k, f, node) = tcx.params[all[i].0 as usize].at;
            let ast = self.env.ast(k, f);
            let Some(&ty_node) = ast.children(node).iter().find(|&&c| crate::ty::lower::is_type(ast.kind(c))) else { continue };
            let mut l = Lower {
                tcx,
                env: &self.env,
                expanding: FastSet::default(),
                impl_self: None,
                holes: false,
                k,
                file: f,
                owner: tcx.params[all[i].0 as usize].owner,
                failed: false,
            };
            let declared = l.ty(ty_node);
            let declared = subst(tcx, declared, all, args);
            let want = self.mk(kind);
            let declared_now = self.infer.resolve(declared);
            if !self.infer.unify(declared, want) && !tcx.has_error(declared_now) && !tcx.has_infer(declared_now) {
                self.err(a, ErrorKind::MismatchedTypes);
            }
        }
    }

    /// Whether this body is a constant's or static's value, whose declared
    /// type has had its bounds judged already.
    fn in_item_value(&self) -> bool {
        matches!(self.r.defs[self.owner.0 as usize].kind, DefKind::Const | DefKind::AssocConst | DefKind::Static)
    }

    /// E0277: building a struct or variant of `adt` at `args` needs its
    /// bounds.
    fn construct(&mut self, n: NodeId, adt: DefId, args: &[Ty]) {
        if !self.in_item_value() {
            self.require_item(n, adt, args);
            let params = self.tcx.all_params(adt);
            if params.len() == args.len() && params.iter().zip(args).any(|(&p, &a)| super::wf::bad_argument(self.tcx, &self.env, self.owner, p, a)) {
                self.err(n, ErrorKind::TraitNotImplemented);
            }
        }
    }

    /// E0277 at each value given for a field that is itself a bounded
    /// parameter of `adt`.
    fn construct_from(&mut self, adt: DefId, args: &[Ty], given: &[(Ty, NodeId)]) -> bool {
        let tcx = self.tcx;
        let params = tcx.all_params(adt);
        if params.len() != args.len() || self.in_item_value() {
            return false;
        }
        let mut said = false;
        for p in &tcx.predicates[adt.0 as usize] {
            if let Pred::Trait(t, tr) = p
                && tcx.lang.get("sized") != Some(&tr.def)
                && let Some(&(_, n)) = given.iter().find(|g| g.0 == *t)
            {
                let s = |t: Ty| subst(tcx, t, &params, args);
                self.oblig().require(n, s(*t), tr.def, tcx.tys(tr.args).into_iter().map(s).collect());
                said = true;
            }
        }
        said
    }

    /// The type of a path used as a value.
    fn path_value(&mut self, n: NodeId, path: NodeId) -> Ty {
        let tcx = self.tcx;
        let Some(res) = self.res(path) else { return self.err(n, ErrorKind::UnresolvedPath) };
        match res {
            Res::Local(p) => match self.types.get(p) {
                Some(&t) => t,
                None => self.err(n, ErrorKind::LocalWithoutType),
            },
            Res::Def(d) => {
                let d = *d;
                match self.r.defs[d.0 as usize].kind {
                    DefKind::Fn | DefKind::AssocFn | DefKind::ForeignFn => {
                        let mut args = self.item_args(d, path);
                        // A function a `reuse` defines: all its generics are written or none.
                        if matches!(self.env.ast(self.r.defs[d.0 as usize].krate, self.r.defs[d.0 as usize].file).kind(self.r.defs[d.0 as usize].node), Kind::Delegation | Kind::UseTree)
                            && let Some(&seg) = self.ast.children(path).iter().rev().find(|&&s| self.ast.kind(s) == Kind::Segment)
                            && let Some(g) = self.ast.child(seg, Kind::GenericArgs)
                        {
                            let types = self.ast.children(g).iter().filter(|&&a| is_generic_arg(self.ast.kind(a)) && self.ast.kind(a) != Kind::Lifetime).count();
                            let own = &tcx.generics[d.0 as usize];
                            let required = own.defaults.iter().filter(|x| x.is_none()).count();
                            if types != 0 && (types > own.own.len() || types < required) {
                                self.err(path, ErrorKind::GenericCount);
                                args = args.iter().map(|_| tcx.error()).collect();
                            }
                        }
                        self.wanted.push((n, d, args.clone()));
                        // Not called (`f::<T, fn(_)>;`): its `where` clauses
                        // still say what unknowns in its arguments are.
                        if self.callee != Some(n) && args.iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) {
                            self.oblige_item(d, &args);
                        }
                        self.mk(TyKind::FnDef(d, tcx.list(args)))
                    }
                    DefKind::Struct => {
                        let args = self.item_args(d, path);
                        let kind = tcx.adts.get(&d).and_then(|a| a.variants.first()).map(|v| v.kind);
                        self.construct(n, d, &args);
                        // A tuple struct's constructor takes its fields by
                        // value: they are sized (`struct S([i32])`'s is not
                        // callable).
                        if kind == Some(CtorKind::Tuple)
                            && let Some(v) = tcx.adts.get(&d).and_then(|a| a.variants.first())
                        {
                            let params = tcx.all_params(d);
                            for f in &v.fields {
                                let t = subst(tcx, f.ty, &params, &args);
                                if !tcx.has_infer(self.infer.resolve(t)) && super::wf::is_unsized(tcx, &self.env, self.owner, t, 0) {
                                    self.err(n, ErrorKind::TraitNotImplemented);
                                    break;
                                }
                            }
                        }
                        match kind {
                            Some(CtorKind::Tuple) => self.mk(TyKind::FnDef(d, tcx.list(args))),
                            Some(CtorKind::Unit) => self.mk(TyKind::Adt(d, tcx.list(args))),
                            _ => self.err(n, ErrorKind::StructAsValue),
                        }
                    }
                    DefKind::Variant => {
                        let args = self.item_args(d, path);
                        let e = tcx.generics[d.0 as usize].parent;
                        let kind = e.and_then(|e| tcx.adts.get(&e)).and_then(|a| a.variants.iter().find(|v| v.def == Some(d))).map(|v| v.kind);
                        if let Some(e) = e {
                            self.construct(n, e, &args);
                        }
                        match (kind, e) {
                            (Some(CtorKind::Tuple), _) => self.mk(TyKind::FnDef(d, tcx.list(args))),
                            (Some(CtorKind::Unit), Some(e)) => self.mk(TyKind::Adt(e, tcx.list(args))),
                            _ => self.err(n, ErrorKind::VariantAsValue),
                        }
                    }
                    DefKind::Const | DefKind::Static | DefKind::AssocConst | DefKind::ForeignStatic => {
                        let args = self.item_args(d, path);
                        if matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::AssocConst) {
                            self.consts.push((n, d, args.clone()));
                        }
                        match tcx.type_of(d) {
                            Some(t) => {
                                let t = subst(tcx, t, &tcx.all_params(d), &args);
                                // (A projection, `<F as Tr>::Int`, is the type it names.)
                                self.norm(t)
                            }
                            None => self.err(n, ErrorKind::ConstWithoutType),
                        }
                    }
                    _ => self.err(n, ErrorKind::TypeAsValue),
                }
            }
            Res::Generic(p) => {
                // A const parameter: its declared type.
                let p = *p;
                match self.ast.children(p).iter().copied().find(|&c| is_type(self.ast.kind(c))) {
                    Some(t) => self.written_ty(t),
                    None => self.err(n, ErrorKind::GenericParamAsValue),
                }
            }
            Res::SelfTy(f, s) => {
                // `Self` as a unit struct value or tuple constructor.
                let Some(&st) = tcx.self_ty.get(&(self.k, *f, *s)) else { return self.err(n, ErrorKind::SelfNoType) };
                // (`impl Tr for <T as Id>::Assoc`: what the projection is.)
                let st = self.norm(st);
                match tcx.kind(st) {
                    TyKind::Adt(d, l) => match tcx.adts.get(&d).and_then(|a| a.variants.first()).map(|v| v.kind) {
                        Some(CtorKind::Tuple) => self.mk(TyKind::FnDef(d, l)),
                        Some(CtorKind::Unit) => st,
                        _ => self.err(n, ErrorKind::SelfAsValue),
                    },
                    _ => self.err(n, ErrorKind::SelfAsValue),
                }
            }
            Res::Partial(base, 1) => {
                let name = self.last_segment_name(path);
                let base = (**base).clone();
                let t = if let Some(q) = self.ast.child(path, Kind::QSelf)
                    && let Some(&tr) = self.ast.children(q).get(1)
                {
                    self.qualified_trait_value(n, q, tr, name)
                } else {
                    self.assoc_value(n, path, &base, name)
                };
                // `<T as Tr>::C::<u8>` (a generic const item).
                if let Some((m, item, args)) = self.consts.last().cloned()
                    && m == n
                {
                    self.own_turbofish(path, item, &args);
                }
                self.path_turbofish(path, t)
            }
            Res::Partial(base, 2) => {
                // `T::Assoc::item`: the associated type, then its item.
                let base = (**base).clone();
                let segs: Vec<NodeId> = self.ast.children(path).iter().copied().filter(|&s| self.ast.kind(s) == Kind::Segment).collect();
                let mid = self.ast.token(segs[segs.len() - 2]).0;
                let name = self.last_segment_name(path);
                let Some(bt) = self.base_ty(path, &base) else { return self.err(n, ErrorKind::PathThroughAssocItem) };
                // `<T as Trait>::Assoc::item`: `Assoc` of that trait.
                let at = if let Some(q) = self.ast.child(path, Kind::QSelf)
                    && let Some(&tr) = self.ast.children(q).get(1)
                    && let Some(&tp) = self.ast.children(tr).first()
                {
                    let Some((self_ty, trait_ref)) = self.qualified_trait_ref(q, tp) else {
                        return self.qualified_trait_unfound(n, tp);
                    };
                    let Some(a) = self.trait_item(trait_ref.def, mid, Ns::Type) else {
                        return self.err(n, ErrorKind::AssocTypeNotFound);
                    };
                    let mut args = vec![self_ty];
                    args.extend(self.qualified_args(self_ty, &trait_ref));
                    // `<Foo as Trait<Opaque>>::Assoc::f()`: an impl is looked for without
                    // defining the opaque type (old solver: it is no match); the next solver
                    // defines it, unless two impls compete (type annotations needed).
                    if args[1..].iter().any(|&x| matches!(tcx.kind(self.infer.shallow(x)), TyKind::Opaque(..))) {
                        if !self.env.crates[self.k as usize].next_solver {
                            self.oblig().require(n, self_ty, trait_ref.def, args[1..].to_vec());
                        } else if self.index.trait_impls.get(&trait_ref.def).is_some_and(|e| e.all.len() > 1) {
                            self.err(n, ErrorKind::TypeLeftUnknown);
                        }
                    }
                    self.project_or_var(a, &args)
                } else if let Some((item, mut args)) = self.inherent_item(bt, mid, Ns::Type)
                    && let Some(ty) = tcx.type_of(item)
                {
                    // `Self::Item::default()` with an inherent `type Item`.
                    let params = tcx.all_params(item);
                    let start = args.len();
                    while args.len() < params.len() {
                        args.push(self.infer.fresh());
                    }
                    // `Foo::Bar::<10>::new()`: its own arguments.
                    if let Some(g) = self.ast.child(segs[segs.len() - 2], Kind::GenericArgs) {
                        let ast = self.ast;
                        let written: Vec<NodeId> =
                            ast.children(g).iter().copied().filter(|&a| is_generic_arg(ast.kind(a))).collect();
                        for (i, a) in written.into_iter().enumerate() {
                            if let Some(&v) = args.get(start + i) {
                                let w = self.written_arg(a);
                                self.infer.unify(v, w);
                            }
                        }
                    }
                    subst(tcx, ty, &params, &args)
                } else {
                    let Some(at) = self.assoc_type_of(bt, mid) else {
                        // (A type that is no parameter does not say which trait's it is.)
                        let concrete = matches!(tcx.kind(bt), TyKind::Adt(..) | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Str | TyKind::Tuple(_) | TyKind::Slice(_) | TyKind::Array(..) | TyKind::Dyn(_));
                        return self.err(n, if concrete { ErrorKind::AmbiguousAssoc } else { ErrorKind::AssocTypeNotFound });
                    };
                    at
                };
                let at = self.with_gat_args(at, segs[segs.len() - 2]);
                let at = self.norm(at);
                if let Some((item, impl_args)) = self.inherent_item(at, name, Ns::Value) {
                    let own = tcx.generics[item.0 as usize].own.len();
                    let mut args = impl_args;
                    let fresh = (0..own).map(|_| self.infer.fresh()).collect::<Vec<_>>();
                    args.extend(fresh);
                    if self.r.defs[item.0 as usize].kind == DefKind::AssocConst {
                        // `Self::Scalar::NAN`: a constant, of its type.
                        return match tcx.type_of(item) {
                            Some(t) => {
                                self.consts.push((n, item, args.clone()));
                                let t = subst(tcx, t, &tcx.all_params(item), &args);
                                self.normalize(t, 0)
                            }
                            None => self.err(n, ErrorKind::ConstWithoutType),
                        };
                    }
                    self.wanted.push((n, item, args.clone()));
                    let t = self.mk(TyKind::FnDef(item, tcx.list(args)));
                    return self.path_turbofish(path, t);
                }
                match self.trait_assoc_value(n, at, name) {
                    Some(t) => self.path_turbofish(path, t),
                    None => self.err(n, ErrorKind::AssocItemNotFound),
                }
            }
            Res::Partial(..) => self.err(n, ErrorKind::PathThroughAssocItem),
            Res::PrimTy(_) => self.err(n, ErrorKind::TypeAsValue),
        }
    }

    /// `T::Assoc::<U>` of a generic associated type: its own arguments, from the segment.
    fn with_gat_args(&mut self, at: Ty, seg: NodeId) -> Ty {
        let tcx = self.tcx;
        let TyKind::Projection(a, l) = tcx.kind(at) else { return at };
        let own = tcx.generics[a.0 as usize].own.len();
        let ast = self.ast;
        let Some(g) = ast.child(seg, Kind::GenericArgs) else { return at };
        let mut args = tcx.tys(l).to_vec();
        if own == 0 || args.len() + own != tcx.all_params(a).len() {
            return at;
        }
        let written: Vec<NodeId> = ast.children(g).iter().copied().filter(|&x| is_generic_arg(ast.kind(x)) && ast.kind(x) != Kind::Lifetime).collect();
        if written.len() != own {
            return at;
        }
        for x in written {
            let w = self.written_arg(x);
            args.push(w);
        }
        self.mk(TyKind::Projection(a, tcx.list(args)))
    }

    /// `Type::f::<A, B>` and `T::f::<A, B>`: the arguments written on the
    /// last segment, for the function's own parameters (the last of its
    /// arguments), which the lookup left as variables.
    fn path_turbofish(&mut self, path: NodeId, t: Ty) -> Ty {
        let tcx = self.tcx;
        let TyKind::FnDef(item, l) = tcx.kind(t) else { return t };
        self.own_turbofish(path, item, &tcx.tys(l));
        t
    }

    /// The written arguments of `path`'s last segment made `item`'s own
    /// parameters (the last ones of `args`).
    fn own_turbofish(&mut self, path: NodeId, item: DefId, args: &[Ty]) {
        let ast = self.ast;
        let Some(&seg) = ast.children(path).iter().rev().find(|&&s| ast.kind(s) == Kind::Segment) else { return };
        let Some(g) = ast.child(seg, Kind::GenericArgs) else { return };
        let written: Vec<NodeId> = ast.children(g).iter().copied().filter(|&a| is_generic_arg(ast.kind(a))).collect();
        let own = self.tcx.generics[item.0 as usize].own.len();
        // (As many as the function declares, not counting what `impl Trait` stands for.)
        let declared = self.tcx.generics[item.0 as usize].own.iter().filter(|&&p| self.tcx.params[p.0 as usize].name != "impl").count();
        let types = written.iter().filter(|&&a| ast.kind(a) != Kind::Lifetime).count();
        if types != 0 && types != declared && matches!(self.r.defs[item.0 as usize].kind, DefKind::AssocFn) {
            self.err(path, ErrorKind::GenericCount);
        }
        let start = args.len().saturating_sub(own);
        for (i, a) in written.into_iter().enumerate().take(own) {
            let mut w = self.written_arg(a);
            // A constant where a type is wanted (said once, E0747): no more from it.
            if matches!(self.tcx.kind(w), TyKind::ConstArg(_)) && self.tcx.generics[item.0 as usize].own.get(i).is_some_and(|&p| !self.tcx.params[p.0 as usize].is_const) {
                w = self.mk(TyKind::Error);
            }
            self.infer.unify(args[start + i], w);
        }
    }

    fn last_segment_name(&self, path: NodeId) -> &'s str {
        let ast = self.ast;
        ast.children(path).iter().rev().find(|&&s| ast.kind(s) == Kind::Segment).map_or("", |&s| ast.token(s).0)
    }

    /// `<T as Trait>::name` as a value.
    fn qualified_trait_value(&mut self, n: NodeId, q: NodeId, tr: NodeId, name: &str) -> Ty {
        let tcx = self.tcx;
        let Some(&tp) = self.ast.children(tr).first() else { return self.err(n, ErrorKind::BadQualifiedPath) };
        let Some((self_ty, trait_ref)) = self.qualified_trait_ref(q, tp) else {
            return self.qualified_trait_unfound(n, tp);
        };
        let Some(item) = self.trait_item(trait_ref.def, name, Ns::Value) else {
            return self.err(n, ErrorKind::NoSuchQualifiedItem);
        };
        let params = tcx.all_params(item);
        let mut args = vec![self_ty];
        args.extend(self.qualified_args(self_ty, &trait_ref));
        while args.len() < params.len() {
            args.push(self.infer.fresh());
        }
        args.truncate(params.len());
        match self.r.defs[item.0 as usize].kind {
            DefKind::AssocFn => {
                self.wanted.push((n, item, args.clone()));
                self.mk(TyKind::FnDef(item, tcx.list(args)))
            }
            DefKind::AssocConst => match tcx.type_of(item) {
                Some(t) => {
                    self.consts.push((n, item, args.clone()));
                    let t = subst(tcx, t, &params, &args);
                    self.normalize(t, 0)
                }
                None => self.err(n, ErrorKind::ConstWithoutType),
            },
            _ => self.err(n, ErrorKind::QualifiedPathNotValue),
        }
    }

    /// The self type and trait of a qualified path's `<T as Trait>` (`tp`
    /// the trait's path).
    fn qualified_trait_ref(&mut self, q: NodeId, tp: NodeId) -> Option<(Ty, crate::ty::TraitRef)> {
        let self_ty = self.written_ty(self.ast.children(q)[0]);
        let mut l = Lower {
            tcx: self.tcx,
            env: &self.env,
            expanding: FastSet::default(),
            impl_self: None,
            holes: true,
            k: self.k,
            file: self.file,
            owner: self.owner,
            failed: false,
        };
        Some((self_ty, l.trait_ref(tp)?))
    }

    /// The arguments of the trait in `<T as Trait>`, after `Self`: those
    /// written, then defaults (`<T as PartialEq>` is `PartialEq<T>`).
    fn qualified_args(&mut self, self_ty: Ty, trait_ref: &crate::ty::TraitRef) -> Vec<Ty> {
        let written = self.tcx.tys(trait_ref.args).to_vec();
        let written = written.into_iter().map(|t| self.fill_holes(t)).collect();
        self.full_trait_args(trait_ref.def, self_ty, written)
    }

    /// `<T as Trait>::x` with no such trait. A path that does not resolve
    /// (private, or a type: `<T as str>`) is name resolution's error.
    fn qualified_trait_unfound(&mut self, n: NodeId, tp: NodeId) -> Ty {
        match self.res(tp) {
            Some(Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Trait => self.err(n, ErrorKind::QualifiedTraitNotFound),
            Some(Res::PrimTy(_)) => self.err(tp, ErrorKind::BoundNotTrait),
            _ => self.tcx.error(),
        }
    }

    /// The type a path's base names, for `Type::item`.
    fn base_ty(&mut self, path: NodeId, base: &Res) -> Option<Ty> {
        let tcx = self.tcx;
        if let Res::PrimTy("<qualified>") = base
            && let Some(q) = self.ast.child(path, Kind::QSelf)
        {
            let t = self.ast.children(q)[0];
            return Some(self.written_ty(t));
        }
        Some(match base {
            Res::Def(d) => match self.r.defs[d.0 as usize].kind {
                DefKind::Struct | DefKind::Enum | DefKind::Union => {
                    // Arguments written on the type's segment, if any.
                    let segs: Vec<NodeId> = self.ast.children(path).iter().copied().filter(|&s| self.ast.kind(s) == Kind::Segment).collect();
                    let all = tcx.all_params(*d);
                    let mut args = self.infer.instantiate(&all);
                    if segs.len() >= 2
                        && let Some(g) = self.ast.child(segs[segs.len() - 2], Kind::GenericArgs)
                    {
                        // Types and constants (`F::<3>::t()`), not lifetimes.
                        let written: Vec<NodeId> = self
                            .ast
                            .children(g)
                            .iter()
                            .copied()
                            .filter(|&a| {
                                is_type(self.ast.kind(a))
                                    || matches!(self.ast.kind(a), Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock)
                            })
                            .collect();
                        let count = written.len();
                        for (i, a) in written.into_iter().enumerate() {
                            if i < args.len() {
                                args[i] = self.written_arg(a);
                            }
                        }
                        // Those not written take their defaults:
                        // `RawVec::<T>` is `RawVec<T, Global>`.
                        let defaults = tcx.generics[d.0 as usize].defaults.clone();
                        for i in count..args.len() {
                            if let Some(Some(t)) = defaults.get(i) {
                                args[i] = subst(tcx, *t, &all, &args);
                            }
                        }
                    }
                    self.mk(TyKind::Adt(*d, tcx.list(args)))
                }
                DefKind::TypeAlias => {
                    let t = tcx.type_of(*d)?;
                    let all = tcx.all_params(*d);
                    let mut args = self.infer.instantiate(&all);
                    // `Foo::<i32>::None`: the alias's written arguments.
                    let ast = self.ast;
                    let segs: Vec<NodeId> =
                        ast.children(path).iter().copied().filter(|&s| ast.kind(s) == Kind::Segment).collect();
                    if segs.len() >= 2
                        && let Some(g) = ast.child(segs[segs.len() - 2], Kind::GenericArgs)
                    {
                        let arg = |a: NodeId| {
                            is_type(ast.kind(a)) || matches!(ast.kind(a), Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock)
                        };
                        let written: Vec<NodeId> = ast.children(g).iter().copied().filter(|&a| arg(a)).collect();
                        for (i, a) in written.into_iter().enumerate() {
                            if i < args.len() {
                                args[i] = self.written_arg(a);
                            }
                        }
                    }
                    subst(tcx, t, &all, &args)
                }
                // `extern { type Local; }`: `Local::foo(x)`.
                DefKind::ForeignType => self.mk(TyKind::Foreign(*d)),
                _ => return None,
            },
            Res::PrimTy(p) => crate::ty::lower::prim(tcx, p),
            Res::SelfTy(f, s) => *tcx.self_ty.get(&(self.k, *f, *s))?,
            Res::Generic(p) => self.mk(TyKind::Param(*tcx.param_at.get(&(self.k, self.file, *p))?)),
            _ => return None,
        })
    }

    /// `Type::name` as a value: an associated function or constant of an
    /// inherent impl of the type.
    fn assoc_value(&mut self, n: NodeId, path: NodeId, base: &Res, name: &str) -> Ty {
        let Some(bt) = self.base_ty(path, base) else {
            // A path through a variant, a function or a constant: no module.
            let not_module = matches!(base, Res::Def(d) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Variant | DefKind::Fn | DefKind::Const | DefKind::Static));
            return self.err(n, if not_module { ErrorKind::UnresolvedPrefix } else { ErrorKind::AssocItemOfNonType });
        };
        let bt = self.norm(bt);
        let tcx = self.tcx;
        // `Self::Variant` and `Alias::Variant`.
        if let TyKind::Adt(e, l) = tcx.kind(bt)
            && let Some(adt) = tcx.adts.get(&e)
            && adt.kind == crate::ty::AdtKind::Enum
            && let Some(v) = adt.variants.iter().find(|v| v.name == name)
        {
            return match (v.kind, v.def) {
                (CtorKind::Unit, _) => bt,
                (CtorKind::Tuple, Some(vd)) => self.mk(TyKind::FnDef(vd, l)),
                _ => self.err(n, ErrorKind::StructVariantAsValue),
            };
        }
        match self.inherent_item(bt, name, Ns::Value) {
            Some((item, impl_args)) => {
                let tcx = self.tcx;
                // An impl whose parameter is `Sized` (as it says nothing else) does not apply to
                // an unsized type written as its argument (`Inline::<dyn Debug>::new`): the item
                // is not found, and the type written is itself ill-formed.
                if let Some(imp) = tcx.generics[item.0 as usize].parent.filter(|i| self.r.defs[i.0 as usize].kind == DefKind::Impl) {
                    let own = tcx.generics[imp.0 as usize].own.clone();
                    let bad = own.iter().zip(&impl_args).any(|(&p, &a)| {
                        let a = self.infer.resolve(a);
                        !tcx.has_infer(a) && super::wf::bad_argument(tcx, &self.env, self.owner, p, a)
                    });
                    if bad {
                        self.located.push((path, ErrorKind::SizeUnknown));
                        return self.err(n, ErrorKind::AssocItemNotFound);
                    }
                }
                let own = tcx.generics[item.0 as usize].own.len();
                let mut args = impl_args;
                let fresh = (0..own).map(|_| self.infer.fresh()).collect::<Vec<_>>();
                args.extend(fresh);
                match self.r.defs[item.0 as usize].kind {
                    DefKind::AssocFn => {
                        self.wanted.push((n, item, args.clone()));
                        self.mk(TyKind::FnDef(item, tcx.list(args)))
                    }
                    DefKind::AssocConst => match tcx.type_of(item) {
                        Some(t) => {
                            self.consts.push((n, item, args.clone()));
                            let t = subst(tcx, t, &tcx.all_params(item), &args);
                            self.normalize(t, 0)
                        }
                        None => self.err(n, ErrorKind::ConstWithoutType),
                    },
                    _ => self.err(n, ErrorKind::AssocItemNotValue),
                }
            }
            None => match self.trait_assoc_value(n, bt, name) {
                Some(t) => t,
                None => {
                    // (The type written is ill-formed whether or not the item is there.)
                    if let TyKind::Adt(d, l) = tcx.kind(bt) {
                        let args = tcx.tys(l);
                        let bad = tcx.all_params(d).into_iter().zip(args).any(|(p, a)| {
                            let a = self.infer.resolve(a);
                            !tcx.has_infer(a) && super::wf::bad_argument(tcx, &self.env, self.owner, p, a)
                        });
                        if bad {
                            self.located.push((path, ErrorKind::SizeUnknown));
                        }
                    }
                    self.err(n, ErrorKind::AssocItemNotFound)
                }
            },
        }
    }

    /// An item `name` of an inherent impl whose self type unifies with
    /// `t`: the item, and the impl's arguments.
    fn inherent_item(&mut self, t: Ty, name: &str, ns: Ns) -> Option<(DefId, Vec<Ty>)> {
        let tcx = self.tcx;
        let h = head(tcx, t)?;
        let impls = self.visible_impls(self.index.inherent.get(&h)?.clone());
        for i in impls {
            let imp = &tcx.impls[i];
            let Some(m) = self.r.defs[imp.def.0 as usize].module else { continue };
            let Some(Res::Def(item)) = self.r.modules[m.0 as usize].names.get(&(name, ns)).map(|b| b.res.clone()) else { continue };
            let s = self.infer.snapshot();
            let params = tcx.all_params(imp.def);
            let args = self.infer.instantiate(&params);
            let st = subst(tcx, imp.self_ty, &params, &args);
            let fresh = self.infer.snapshot();
            if self.infer.unify(st, t) {
                return Some((item, args));
            }
            self.infer.rollback(fresh);
            // `Bar<impl Sized>` in the body finding that type: `Bar<?hidden>`
            // (`impl Bar<u32>` settles it).
            let revealed = self.reveal_own(t);
            let st_revealed = if has_opaque(tcx, st) { self.reveal_defined(st) } else { st };
            if revealed != t || st_revealed != st {
                if self.infer.unify(st_revealed, revealed) {
                    return Some((item, args));
                }
                self.infer.rollback(fresh);
            }
            // A self type with a projection among its arguments
            // (`ControlFlow<R, R::Output>`): the other arguments first, which
            // settle the projection's, then the projection, normalised.
            if let (TyKind::Adt(d, l), TyKind::Adt(e, m)) = (tcx.kind(st), tcx.kind(self.infer.shallow(t)))
                && d == e
                && tcx.tys(l).into_iter().any(|x| matches!(tcx.kind(x), TyKind::Projection(..)))
            {
                let (ls, ms) = (tcx.tys(l), tcx.tys(m));
                let plain = ls.iter().zip(&ms).filter(|(a, _)| !matches!(tcx.kind(**a), TyKind::Projection(..))).all(|(&a, &b)| self.infer.unify(a, b));
                let ok = plain
                    && ls.iter().zip(&ms).filter(|(a, _)| matches!(tcx.kind(**a), TyKind::Projection(..))).all(|(&a, &b)| {
                        let n = self.normalize(a, 0);
                        self.infer.unify(n, b)
                    });
                if ok {
                    return Some((item, args));
                }
            }
            self.infer.rollback(s);
        }
        None
    }

    // ---- method calls ----

    /// `recv.name(args)`: for each type autoderef goes through, the
    /// receiver by value, then borrowed, then borrowed mutably; inherent
    /// methods before trait methods at each.
    /// Traits in scope are tried along the whole chain first, then (in
    /// case scope was missed) any trait.
    fn method_call(&mut self, n: NodeId, recv_node: NodeId, recv_ty: Ty, name: &str) -> Option<(DefId, Vec<Ty>, Ty)> {
        let s = self.probe();
        let steps = self.autoderef(recv_ty);
        let mut found = self.method_call_in(n, recv_node, &steps, name, true);
        if found.is_none() {
            found = self.method_call_in(n, recv_node, &steps, name, false);
            // A method of a standard library trait that is not in scope (as
            // `write!` on a `String` without `use std::fmt::Write`).
            if let Some((item, ..)) = &found
                && let Some(tr) = crate::regions::sig::parent_of(self.r, *item)
                && self.r.defs[tr.0 as usize].kind == DefKind::Trait
                // (A call a macro of another crate wrote is judged by where that macro is: not here.)
                && (self.ast.is_original(n) || self.r.defs[tr.0 as usize].krate == self.k || matches!(self.env.crates[self.r.defs[tr.0 as usize].krate as usize].name.as_str(), "core" | "alloc" | "std"))
                && !self.in_scope(tr)
                && !self.in_some_block(tr)
                && !steps.iter().any(|&(t, _)| {
                    let t = self.infer.shallow(t);
                    match self.tcx.kind(t) {
                        TyKind::Dyn(_) => true,
                        // A parameter's `where` bounds are inherent to it; what a rigid
                        // projection's bounds say (an item bound, `impl Deref<Target: Trait>`) is not.
                        TyKind::Param(_) => {
                            let p = self.probe();
                            let args = self.full_trait_args(tr, t, Vec::new());
                            let held = matches!(self.select(t, tr, &args, 0), super::traits::Select::Yes(super::traits::Source::Bound));
                            self.rollback(p);
                            held
                        }
                        _ => false,
                    }
                })
            {
                self.err(n, ErrorKind::MethodNotFound);
            }
        }
        if found.is_some() || steps.len() < 2 && !steps.iter().any(|&(t, _)| self.reveal_own(t) != t) {
            return found;
        }
        // Not found. Working out the deref chain may itself have settled
        // unknowns (`Foo<?T, _>` through `impl Deref for Foo<u32, U>`
        // makes `?T` `u32`), which a method of the receiver itself
        // (`Foo<i32, i32>`) does not want: try that without the chain.
        // (And with the `impl Trait` this body is finding the hidden type
        // of, in the receiver, as its variable.)
        self.rollback(s);
        let first = self.norm(recv_ty);
        let revealed = self.reveal_own(first);
        // (A hidden type not yet found is not for a method to settle.)
        let unsettled = revealed != first && self.tcx.has_infer(self.infer.resolve(revealed));
        for t in [first, revealed] {
            if unsettled && t == revealed {
                break;
            }
            let steps = [(t, None)];
            if let Some(f) = self.method_call_in(n, recv_node, &steps, name, true).or_else(|| self.method_call_in(n, recv_node, &steps, name, false)) {
                return Some(f);
            }
        }
        None
    }

    /// Whether a trait method `name` of `recv` is there by a `use` in a block of the body (not seen as in scope).
    fn block_trait_method(&mut self, recv: Ty, name: &str) -> bool {
        let Some((item, ..)) = self.trait_method(recv, name, false) else { return false };
        let tr = self.r.defs[item.0 as usize].parent.and_then(|m| self.r.modules[m.0 as usize].def);
        tr.is_some_and(|t| self.in_some_block(t))
    }

    /// Whether an inherent method is `#[unstable(feature = ..)]` in another crate, its feature not enabled here:
    /// a trait's method of the name is taken before it.
    fn unstable_here(&self, item: DefId) -> bool {
        let d = &self.r.defs[item.0 as usize];
        if d.krate == self.k {
            return false;
        }
        let ast = &self.env.crates[d.krate as usize].files[d.file as usize].ast;
        let Some(a) = ast.children(d.node).iter().copied().find(|&a| ast.kind(a) == Kind::Attribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text_is(p, "unstable"))) else { return false };
        let text = ast.text(a);
        let Some(feature) = text.split("feature").nth(1).and_then(|r| r.split('"').nth(1)) else { return false };
        let here = &self.env.crates[self.k as usize].files.first().map(|f| &f.ast);
        !here.is_some_and(|h| h.children(h.root).iter().any(|&x| h.kind(x) == Kind::InnerAttribute && h.text(x).contains("feature") && h.text(x).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == feature)))
    }

    /// Whether an inherent method is private to a module this body is not in.
    fn private_here(&self, item: DefId) -> bool {
        let Some(imp) = self.inherent_impl_of(item) else { return false };
        let idef = &self.r.defs[imp.0 as usize];
        let d = &self.r.defs[item.0 as usize];
        let ast = &self.env.crates[d.krate as usize].files[d.file as usize].ast;
        if d.krate != self.k || ast.child(d.node, Kind::Visibility).is_some() {
            return false;
        }
        match (idef.parent, self.r.defs[self.owner.0 as usize].parent) {
            (Some(at), Some(from)) => !self.r.visible(crate::resolve::Vis::Restricted(self.r.modules[at.0 as usize].normal), from),
            _ => false,
        }
    }

    fn method_call_in(&mut self, n: NodeId, recv_node: NodeId, steps: &[(Ty, Option<Adjust>)], name: &str, scoped: bool) -> Option<(DefId, Vec<Ty>, Ty)> {
        let tcx = self.tcx;
        for k in 0..steps.len() {
            let t = steps[k].0;
            if self.infer.var_kind(t) == Some(VarKind::General) {
                return None;
            }
            // `Pin<&mut T>` also as `Pin<&T>` (`pin_ergonomics`).
            let pin_shared = match tcx.kind(t) {
                TyKind::Adt(d, l) if Some(d) == self.lang("pin") && self.ast.tokens.iter().take(400).any(|t| t.0 == "pin_ergonomics") => match tcx.kind(self.infer.shallow(tcx.tys(l)[0])) {
                    TyKind::Ref(Mutbl::Mut, x) => Some(tcx.pin(self.mk_ref(Mutbl::Not, x))),
                    _ => None,
                },
                _ => None,
            };
            for form in 0..4 {
                let (recv, borrow) = match form {
                    0 => (t, None),
                    1 => (self.mk_ref(Mutbl::Not, t), Some(Mutbl::Not)),
                    2 => (self.mk_ref(Mutbl::Mut, t), Some(Mutbl::Mut)),
                    _ => match pin_shared {
                        Some(p) => (p, None),
                        None => continue,
                    },
                };
                // An unsized slice is only reached through a borrow.
                if borrow.is_none() && steps[k].1 == Some(Adjust::Unsize) {
                    continue;
                }
                // Inherent methods first: those of this step's type, or of
                // a type further along whose receiver is this one (`len(&self)`
                // of `IndexRange` takes a `&IndexRange` as it is).
                for j in k..steps.len() {
                    let tj = steps[j].0;
                    if self.infer.var_kind(tj) == Some(VarKind::General) {
                        break;
                    }
                    let s = self.probe();
                    if let Some((item, impl_args)) = self.inherent_item(tj, name, Ns::Value)
                        && self.r.defs[item.0 as usize].kind == DefKind::AssocFn
                        && self.has_self(item)
                        // (A private method is passed over for a trait's, found first.)
                        && !(self.private_here(item) && (scoped || self.block_trait_method(recv, name)))
                        && !(self.unstable_here(item) && self.trait_method(recv, name, true).is_some())
                    {
                        let own = tcx.generics[item.0 as usize].own.len();
                        let mut args = impl_args;
                        let fresh = (0..own).map(|_| self.infer.fresh()).collect::<Vec<_>>();
                        args.extend(fresh);
                        if let Some((inputs, output)) = self.callable_sig(item, tcx.list(args.clone()))
                            && let Some(&sp) = inputs.first()
                            && (self.infer.unify(sp, recv) || {
                                let r = self.reveal_own(recv);
                                let sr = if has_opaque(tcx, sp) { self.reveal_defined(sp) } else { sp };
                                (r != recv || sr != sp) && self.infer.unify(sr, r)
                            })
                        {
                            {
                                let params = tcx.all_params(item);
                                let bounds = if params.len() == args.len() { bounds_at(tcx, item, &params, &args) } else { Vec::new() };
                                let mut none_fits = false;
                                for b in &bounds {
                                    let t = self.infer.shallow(self.infer.resolve(b.0));
                                    let cands: Vec<Ty> = match self.infer.var_kind(t) {
                                        Some(VarKind::Int) => {
                                            use crate::ty::{IntTy::*, UintTy::*};
                                            [I8, I16, I32, I64, I128, Isize].into_iter().map(|x| tcx.mk(TyKind::Int(x))).chain([U8, U16, U32, U64, U128, Usize].into_iter().map(|x| tcx.mk(TyKind::Uint(x)))).collect()
                                        }
                                        Some(VarKind::Float) => [crate::ty::FloatTy::F32, crate::ty::FloatTy::F64].into_iter().map(|x| tcx.mk(TyKind::Float(x))).collect(),
                                        _ => continue,
                                    };
                                    if !tcx.tys(tcx.list(b.2.clone())).iter().any(|&a| tcx.has_infer(self.infer.resolve(a))) && cands.into_iter().all(|c| self.fails(c, b.1, &b.2)) {
                                        none_fits = true;
                                    }
                                }
                                if none_fits {
                                    self.err(n, ErrorKind::MethodNotFound);
                                }
                            }
                            if let Some(imp) = self.inherent_impl_of(item) {
                                let bounds = bounds_at(tcx, imp, &tcx.all_params(item), &args);
                                // (A number not yet of a type, `Some(42).as_deref()`, is of none that fits: no method.)
                                if bounds.iter().any(|b| {
                                    let t = self.infer.resolve(b.0);
                                    tcx.has_infer(t) && !matches!(self.infer.var_kind(self.infer.shallow(t)), Some(VarKind::Int | VarKind::Float))
                                }) {
                                    self.late_bounds.insert(n);
                                }
                            }
                            // The impl's `where` clauses may settle its
                            // parameters (`impl<A, S> B<S> where S: R<E =
                            // A>`).
                            self.oblige_item(item, &args);
                            self.methods.push((n, item, args));
                            let adj = self.receiver_adjustments(steps, k, borrow);
                            self.adjust(recv_node, adj, recv);
                            return Some((item, inputs[1..].to_vec(), output));
                        }
                    }
                    self.rollback(s);
                }
                if let Some((item, args, inputs, output)) = self.trait_method(recv, name, scoped) {
                    self.methods.push((n, item, args));
                    let adj = self.receiver_adjustments(steps, k, borrow);
                    self.adjust(recv_node, adj, recv);
                    return Some((item, inputs, output));
                }
            }
        }
        None
    }

    /// The adjustments of a method's receiver: as `step_adjustments`, and a
    /// `&mut` taken as it is is reborrowed (`&mut *x`), not moved.
    fn receiver_adjustments(&self, steps: &[(Ty, Option<Adjust>)], k: usize, borrow: Option<Mutbl>) -> Vec<Adjust> {
        let adj = Self::step_adjustments(steps, k, borrow);
        if adj.is_empty() && matches!(self.tcx.kind(steps[k].0), TyKind::Ref(Mutbl::Mut, _)) {
            return vec![Adjust::Deref, Adjust::Borrow(Mutbl::Mut)];
        }
        adj
    }

    // ---- expressions ----

    /// The type of expression `n`, checked against `expect` where that
    /// helps inference (the caller still coerces).
    pub(super) fn expr(&mut self, n: NodeId, expect: Option<Ty>) -> Ty {
        if self.in_const_block > 0 {
            self.const_block_nodes.insert(n);
        }
        if self.in_closure > 0 {
            self.closure_nodes.insert(n);
        }
        let saved = self.cur_expr.replace(n);
        let t = self.expr_inner(n, expect);
        self.cur_expr = saved;
        self.types.insert(n, t);
        t
    }

    fn expr_inner(&mut self, n: NodeId, expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let ast = self.ast;
        let kids = self.kids(n);
        match ast.kind(n) {
            Kind::Literal => self.literal(n, expect),
            Kind::PathExpr => self.path_value(n, kids[0]),
            // A macro that makes a statement (`panic!("p")`) where an
            // expression is wanted (an array length): its expression.
            Kind::ExprStmt if let Some(&e) = kids.last() => self.expr(e, expect),
            Kind::Paren | Kind::AttrExpr => {
                let e = *kids.last().unwrap();
                // `#[coroutine] || ...`.
                self.coroutine_attr = ast.kind(n) == Kind::AttrExpr
                    && ast.kind(e) == Kind::Closure
                    && ast.children(n).iter().any(|&a| {
                        ast.kind(a) == Kind::Attribute && ast.text(a).trim_start_matches("#[").starts_with("coroutine")
                    });
                self.expr(e, expect)
            }
            Kind::Tuple => {
                let want: Vec<Option<Ty>> = match expect.map(|e| tcx.kind(self.infer.shallow(e))) {
                    Some(TyKind::Tuple(l)) if tcx.tys(l).len() == kids.len() => tcx.tys(l).into_iter().map(Some).collect(),
                    _ => vec![None; kids.len()],
                };
                let mut tys = Vec::new();
                for (&e, w) in kids.iter().zip(want) {
                    let t = self.expr(e, w);
                    // Each field is coerced to its expected type where a
                    // pointer's can change (an array behind it unsizing,
                    // `*mut` to `*const`: `(self, &[], &[])` as `(&[T],
                    // &[U], &[T])`), or it is `!`.
                    let pointer = |t: Ty| matches!(tcx.kind(self.infer.shallow(t)), TyKind::Ref(..) | TyKind::Ptr(..));
                    // A box of something where a `Box<dyn Trait>` is wanted
                    // is unsized (`vec![("a", Box::new(|| 1))]`).
                    let owned_box = self.lang("owned_box");
                    let boxed_dyn = |s: &Self, t: Ty, w: Ty| {
                        matches!((tcx.kind(s.infer.shallow(t)), tcx.kind(s.infer.shallow(w))),
                            (TyKind::Adt(a, x), TyKind::Adt(b, y))
                                if a == b && Some(a) == owned_box
                                    && matches!(tcx.kind(s.infer.shallow(tcx.tys(y)[0])), TyKind::Dyn(_))
                                    && !matches!(tcx.kind(s.infer.shallow(tcx.tys(x)[0])), TyKind::Dyn(_) | TyKind::Infer(_)))
                    };
                    // A scalar or a reference where a parameter or another scalar is wanted: wrong at the field.
                    let rigid = |k: TyKind| matches!(k, TyKind::Param(_) | TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_));
                    let wrong_field = w.is_some_and(|w| {
                        let (wk, tk) = (tcx.kind(self.infer.shallow(w)), tcx.kind(self.infer.shallow(t)));
                        let tvar = matches!(self.infer.var_kind(self.infer.shallow(t)), Some(VarKind::Int | VarKind::Float));
                        rigid(wk) && (rigid(tk) || tvar || matches!(tk, TyKind::Ref(..))) && !tcx.has_error(self.infer.resolve(t))
                    });
                    if let Some(w) = w
                        && (pointer(t) && pointer(w) || boxed_dyn(self, t, w) || tcx.kind(self.infer.shallow(t)) == TyKind::Never || wrong_field)
                        && (self.coerce(e, t, w) || wrong_field)
                    {
                        tys.push(w);
                    } else if w.is_none() && tcx.kind(self.infer.shallow(t)) == TyKind::Never {
                        // A `!` field is a variable it was coerced to (`let x = (loop {},); let _: ((),) = x;`).
                        let v = self.infer.fresh();
                        self.diverges_into(v);
                        tys.push(v);
                    } else {
                        tys.push(t);
                    }
                }
                self.mk(TyKind::Tuple(tcx.list(tys)))
            }
            Kind::Array => {
                let elem = match expect.map(|e| tcx.kind(self.infer.shallow(e))) {
                    // (Closures in an array of a type not known yet are each a type of their own: they meet as function pointers.)
                    Some(TyKind::Array(t, _) | TyKind::Slice(t)) if !(kids.len() > 1 && self.infer.var_kind(self.infer.shallow(t)) == Some(VarKind::General)) => {
                        for &e in &kids {
                            // (A closure in an array of a type parameter's type is not told its signature by that parameter's bounds.)
                            let open = ast.kind(e) == Kind::Closure && self.infer.var_kind(self.infer.shallow(t)) == Some(VarKind::General);
                            let et = self.expr(e, if open { None } else { Some(t) });
                            self.coerce(e, et, t);
                        }
                        t
                    }
                    // The elements' common type, as match arms have
                    // (`[foo, |a| 2]`: function pointers).
                    _ => {
                        let mut acc: Option<Ty> = None;
                        for (i, &e) in kids.iter().enumerate() {
                            let et = self.expr(e, acc);
                            acc = Some(match acc {
                                None => et,
                                // `[&string, "abc"]`: the first is coerced to the second's type (`&String` to `&str`), as the later to the first cannot be.
                                Some(a) if i == 1
                                    && matches!((tcx.kind(self.infer.shallow(a)), tcx.kind(self.infer.shallow(et))), (TyKind::Ref(_, x), TyKind::Ref(_, y)) if {
                                        let (x, y) = (self.infer.shallow(x), self.infer.shallow(y));
                                        matches!(tcx.kind(y), TyKind::Str | TyKind::Slice(_)) && !matches!(tcx.kind(x), TyKind::Str | TyKind::Slice(_)) && self.infer.var_kind(x).is_none()
                                    })
                                    && {
                                        let p = self.probe();
                                        let before = self.located.len();
                                        let ok = self.coerce(e, et, a) && self.located.len() == before;
                                        self.located.truncate(before);
                                        self.rollback(p);
                                        !ok
                                    }
                                    && {
                                        let p = self.probe();
                                        let before = self.located.len();
                                        let ok = self.coerce(kids[0], a, et) && self.located.len() == before;
                                        if !ok {
                                            self.located.truncate(before);
                                            self.rollback(p);
                                        }
                                        ok
                                    } =>
                                {
                                    et
                                }
                                Some(a) => self.join(e, a, et),
                            });
                        }
                        acc.unwrap_or_else(|| self.infer.fresh())
                    }
                };
                let c = tcx.konst(Const::Value(kids.len() as u128));
                self.mk(TyKind::Array(elem, c))
            }
            Kind::ArrayRepeat => {
                // (Where a slice is wanted, its elements are what each is.)
                let elem = match expect.map(|e| tcx.kind(self.infer.shallow(e))) {
                    Some(TyKind::Slice(t)) if self.r.defs[self.owner.0 as usize].kind == DefKind::Const => t,
                    _ => self.infer.fresh(),
                };
                let t = self.expr(kids[0], Some(elem));
                self.coerce(kids[0], t, elem);
                let usize_ = self.mk(TyKind::Uint(UintTy::Usize));
                let lt = self.expr(kids[1], Some(usize_));
                self.coerce(kids[1], lt, usize_);
                let mut l = Lower { tcx, env: &self.env, expanding: FastSet::default(), impl_self: None, holes: true, k: self.k, file: self.file, owner: self.owner, failed: false };
                // `[e; _]`: the length is whatever the type expected says.
                let hole = (ast.text(kids[1]).trim() == "_").then(|| self.infer.fresh()).and_then(|f| match tcx.kind(f) {
                    TyKind::Infer(v) => Some(tcx.konst(Const::Infer(v))),
                    _ => None,
                });
                let c = hole.unwrap_or_else(|| l.konst(kids[1]));
                let constant = ast.kind(kids[0]) == Kind::PathExpr
                    && (matches!(self.res(kids[0]), Some(Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::AssocConst))
                        || ast.children(kids[0]).first().is_some_and(|&pn| matches!(self.res(pn), Some(Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::AssocConst))));
                // (A length left to be inferred may come to be 0 or 1: not judged.)
                if hole.is_some()
                    && !constant
                    && ast.kind(kids[0]) != Kind::ConstBlock
                {
                    let arr = self.mk(TyKind::Array(elem, c));
                    self.repeat_holes.push((kids[0], elem, arr));
                }
                if !matches!(ast.text(kids[1]).trim(), "0" | "1" | "_")
                    && !constant
                    && ast.kind(kids[0]) != Kind::ConstBlock
                    && let Some(copy) = self.lang("copy")
                {
                    self.oblig().require(kids[0], elem, copy, Vec::new());
                }
                // `[e; n]` copies `e` (unless it is a constant, or `n` is 0
                // or 1): `T: Copy` may settle unknowns in it.
                if !matches!(ast.text(kids[1]).trim(), "0" | "1")
                    && !matches!(ast.kind(kids[0]), Kind::PathExpr | Kind::ConstBlock)
                    && tcx.has_infer(self.infer.resolve(elem))
                    && let Some(copy) = self.lang("copy")
                {
                    self.oblig().register_late(elem, copy, tcx.list(vec![]));
                }
                self.mk(TyKind::Array(elem, c))
            }
            Kind::ConstBlock => {
                self.in_const_block += 1;
                let t = self.block(n, expect);
                self.in_const_block -= 1;
                t
            }
            Kind::Block => self.block(n, expect),
            Kind::Unary => self.unary(n, &kids, expect),
            Kind::Borrow => {
                let raw = kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "raw");
                let mutbl = if kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "mut") { Mutbl::Mut } else { Mutbl::Not };
                let e = *kids.last().unwrap();
                let inner_expect = expect.and_then(|x| match tcx.kind(self.infer.shallow(x)) {
                    TyKind::Ref(_, i) | TyKind::Ptr(_, i) => Some(i),
                    _ => None,
                });
                let t = self.expr(e, inner_expect);
                // `&{ tail }` where a sized `&T` is wanted: the block's tail
                // is coerced to `T` (`&{ Box<i32> }` is not a `&i32`).
                if !raw
                    && ast.kind(e) == Kind::Block
                    && let Some(ie) = inner_expect
                {
                    let ie = self.infer.resolve(ie);
                    if !tcx.has_infer(ie) && !matches!(tcx.kind(ie), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_) | TyKind::Never) {
                        let bt = self.infer.resolve(t);
                        if !tcx.has_infer(bt) && !matches!(tcx.kind(bt), TyKind::Never) {
                            self.coerce(e, bt, ie);
                        }
                    }
                }
                if raw {
                    self.mk(TyKind::Ptr(mutbl, t))
                } else if kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "pin") {
                    // `&pin mut x`: `Pin<&mut T>`.
                    let r = self.mk(TyKind::Ref(mutbl, t));
                    tcx.pin(r)
                } else {
                    self.mk(TyKind::Ref(mutbl, t))
                }
            }
            Kind::Cast => {
                let target = self.written_ty(kids[1]);
                // A cast to `&dyn Fn(A)`: what a closure in it takes.
                // So does `(|x| x) as fn(usize) -> usize`.
                let mut op = kids[0];
                while ast.kind(op) == Kind::Paren {
                    op = *ast.children(op).last().unwrap();
                }
                let fn_ptr = ast.kind(op) == Kind::Closure && matches!(tcx.kind(target), TyKind::FnPtr(_));
                let src_expect = (fn_ptr || has_dyn(tcx, target)).then_some(target);
                // `(a + 1) as usize` with `a` not known: that is said at `a`, as rustc does.
                {
                    let mut inner = kids[0];
                    while ast.kind(inner) == Kind::Paren {
                        inner = *ast.children(inner).last().unwrap_or(&inner);
                    }
                    let parts = ast.children(inner).to_vec();
                    if ast.kind(inner) == Kind::Binary
                        && parts.len() == 3
                        && matches!(ast.text(parts[1]).as_str(), "+" | "-" | "*" | "/" | "%")
                        && ast.kind(parts[0]) == Kind::PathExpr
                    {
                        if !self.pending.is_empty() {
                            self.oblig().select_where_possible();
                        }
                        let lt = self.expr(parts[0], None);
                        // (Not a closure's parameter: what it is comes from where the closure goes.)
                        let param_of_closure = match self.res(parts[0]).or_else(|| ast.children(parts[0]).first().and_then(|&c| self.res(c))) {
                            Some(&Res::Local(pat)) => (0..ast.nodes.len() as u32).map(NodeId).any(|cp| {
                                ast.kind(cp) == Kind::ClosureParams && ast.node(cp).first <= ast.node(pat).first && ast.node(pat).end <= ast.node(cp).end
                            }),
                            _ => true,
                        };
                        if !param_of_closure && self.infer.var_kind(self.infer.shallow(lt)) == Some(VarKind::General) {
                            return self.err(parts[0], ErrorKind::TypeLeftUnknown);
                        }
                    }
                }
                let src = self.expr(kids[0], src_expect);
                // A number written in the cast (`-1 as usize`) is of the
                // type it is cast to, as far as it can be one.
                if let TyKind::Int(_) | TyKind::Uint(_) = tcx.kind(self.infer.shallow(target)) {
                    let mut lit = op;
                    while ast.kind(lit) == Kind::Unary && ast.token(ast.children(lit)[0]).0 == "-" {
                        // (Its type is the cast's, known when it is negated.)
                        for e in self.negated.iter_mut().filter(|e| e.0 == lit) {
                            e.2 = false;
                        }
                        lit = *ast.children(lit).last().unwrap();
                        while ast.kind(lit) == Kind::Paren {
                            lit = *ast.children(lit).last().unwrap();
                        }
                    }
                    let v = self.infer.shallow(src);
                    if ast.kind(lit) == Kind::Literal && self.infer.var_kind(v) == Some(VarKind::Int) {
                        self.infer.unify(src, target);
                    }
                }
                // What is plainly no cast is said so, whatever `_` the target holds.
                if tcx.has_infer(self.infer.resolve(target)) && !tcx.has_error(self.infer.resolve(src)) {
                    let (ks, kt) = (tcx.kind(self.norm(src)), tcx.kind(self.infer.shallow(target)));
                    let prim = matches!(ks, TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char);
                    let double = match (ks, kt) {
                        (TyKind::Ref(_, x), TyKind::Ref(_, y)) => {
                            matches!(tcx.kind(self.infer.shallow(x)), TyKind::Ref(..)) && matches!(tcx.kind(self.infer.shallow(y)), TyKind::Slice(_))
                        }
                        _ => false,
                    };
                    if prim && matches!(kt, TyKind::Adt(..) | TyKind::Tuple(_)) || double {
                        self.err(n, ErrorKind::NonPrimitiveCast);
                        return tcx.error();
                    }
                }
                // A `_` in the target: a pointer cast keeps the pointee
                // (`r as *const _`); otherwise the context says (`n as _`).
                if tcx.has_infer(self.infer.resolve(target)) {
                    let p = self.probe();
                    let by_context = match expect.map(|e| self.infer.shallow(e)) {
                        // (`p as *mut _` where `*const c_void` is wanted:
                        // the pointer then coerces.)
                        Some(e) if self.infer.var_kind(e).is_none() => match (tcx.kind(self.infer.shallow(target)), tcx.kind(e)) {
                            (TyKind::Ptr(Mutbl::Mut, x), TyKind::Ptr(Mutbl::Not, y)) => self.infer.unify(x, y),
                            // (A pointer to take a reference where the one expected has a parameter not known is not the same one: it is more general.)
                            (TyKind::FnPtr(x), TyKind::FnPtr(y))
                                if {
                                    let (xs, ys) = (tcx.tys(tcx.sig_of(x).inputs), tcx.tys(tcx.sig_of(y).inputs));
                                    xs.len() == ys.len()
                                        && xs.iter().zip(&ys).any(|(&p, &q)| self.infer.var_kind(self.infer.shallow(q)) == Some(VarKind::General) && matches!(tcx.kind(self.infer.shallow(p)), TyKind::Ref(..)))
                                } =>
                            {
                                false
                            }
                            _ => self.infer.unify(target, e),
                        },
                        _ => false,
                    };
                    if !by_context {
                        self.rollback(p);
                        let s = self.norm(src);
                        if let (TyKind::Ptr(_, x), TyKind::Ptr(_, y)) = (tcx.kind(s), tcx.kind(self.infer.shallow(target))) {
                            // (Checked after the body, as casts are: what is done with `p as *const _` before then does not know the pointee.)
                            if self.infer.var_kind(self.infer.shallow(y)) == Some(VarKind::General) {
                                self.pointer_casts.push((y, x));
                            } else {
                                let p = self.probe();
                                if !self.infer.unify(y, x) {
                                    self.rollback(p);
                                }
                            }
                        }
                    }
                }
                // `&[T; N] as &[U]`, `Box<[T; N]> as Box<[U]>`: `T` is `U`.
                let s = self.norm(src);
                // An intrinsic has no address to cast to a pointer.
                if let (TyKind::FnDef(d, _), TyKind::FnPtr(_)) = (tcx.kind(s), tcx.kind(self.infer.shallow(target)))
                    && self.is_intrinsic(d)
                {
                    self.err(n, ErrorKind::InvalidCast);
                    return tcx.error();
                }
                if let (TyKind::Closure(cid, ..), TyKind::FnPtr(_)) = (tcx.kind(s), tcx.kind(self.infer.shallow(target))) {
                    self.cast_closures.push((n, cid));
                }
                // What is made a trait object has a size.
                if let (TyKind::Ref(_, x), TyKind::Ref(_, y)) = (tcx.kind(s), tcx.kind(self.infer.shallow(target)))
                    && {
                        let x = self.infer.shallow(x);
                        matches!(tcx.kind(x), TyKind::Str | TyKind::Slice(_)) || matches!(tcx.kind(x), TyKind::Param(_)) && super::wf::is_unsized(tcx, &self.env, self.owner, x, 0)
                    }
                    && matches!(tcx.kind(self.infer.shallow(y)), TyKind::Dyn(_))
                {
                    self.err(n, ErrorKind::TraitNotImplemented);
                }
                // What is made a trait object by a cast implements it (`&() as
                // &dyn Display`).
                let boxed = |cx: &Self, t: Ty| match cx.tcx.kind(cx.infer.shallow(t)) {
                    TyKind::Adt(d, l) if Some(d) == cx.lang("owned_box") => cx.tcx.tys(l).first().copied(),
                    _ => None,
                };
                let pointees = match (tcx.kind(s), tcx.kind(self.infer.shallow(target))) {
                    (TyKind::Ref(_, x) | TyKind::Ptr(_, x), TyKind::Ref(_, y) | TyKind::Ptr(_, y)) => Some((x, y)),
                    _ => boxed(self, s).zip(boxed(self, target)),
                };
                if let Some((x, y)) = pointees
                    && matches!(tcx.kind(self.infer.shallow(y)), TyKind::Dyn(_))
                {
                    let x = self.infer.shallow(x);
                    if self.infer.var_kind(x).is_none()
                        && !tcx.has_infer(self.infer.resolve(x))
                        && !tcx.has_error(x)
                        && !matches!(tcx.kind(x), TyKind::Dyn(_) | TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Projection(..) | TyKind::Closure(..) | TyKind::FnDef(..))
                        && !super::wf::is_unsized(tcx, &self.env, self.owner, x, 0)
                    {
                        let p = self.probe();
                        let ok = self.unsizes_to(x, y);
                        self.rollback(p);
                        if !ok {
                            self.err(n, ErrorKind::TraitNotImplemented);
                        }
                    }
                }
                let pointee = |k: TyKind| match k {
                    TyKind::Ref(_, x) | TyKind::Ptr(_, x) => Some(x),
                    TyKind::Adt(_, l) => tcx.tys(l).first().copied(),
                    _ => None,
                };
                let same_ctor = match (tcx.kind(s), tcx.kind(self.infer.shallow(target))) {
                    (TyKind::Ref(..), TyKind::Ref(..)) | (TyKind::Ptr(..), TyKind::Ptr(..)) => true,
                    (TyKind::Adt(a, _), TyKind::Adt(b, _)) => a == b,
                    _ => false,
                };
                if same_ctor
                    && let (Some(x), Some(y)) = (pointee(tcx.kind(s)), pointee(tcx.kind(self.infer.shallow(target))))
                    && let (TyKind::Array(e, _), TyKind::Slice(f)) =
                        (tcx.kind(self.infer.shallow(x)), tcx.kind(self.infer.shallow(y)))
                {
                    self.infer.unify(e, f);
                }
                // `&T as *const T`: a reference becomes a pointer to what
                // it refers to (unless it is to an array, `&[T; N] as
                // *const T`), which settles either side's unknowns.
                if let (TyKind::Ref(_, x), TyKind::Ptr(_, y)) = (tcx.kind(s), tcx.kind(self.infer.shallow(target))) {
                    let p = self.probe();
                    if !self.infer.unify(y, x) {
                        self.rollback(p);
                    }
                }
                // A pointer to an unknown cast to a pointer points to the
                // same, unless something else says: `p.cast() as *const T`
                // makes it `T`, but `v.as_ptr() as *const i8` waits for `v`.
                if let (TyKind::Ptr(_, x), TyKind::Ptr(_, y)) =
                    (tcx.kind(self.norm(src)), tcx.kind(self.infer.shallow(target)))
                    && self.infer.var_kind(self.infer.shallow(x)) == Some(VarKind::General)
                {
                    self.pointer_casts.push((x, y));
                }
                // A function item cast to a `fn` pointer: the pointer it makes is the target
                // (`A as fn(str) -> A<str>` settles `A`'s parameter).
                let src_norm = self.norm(src);
                if let (TyKind::FnDef(..), TyKind::FnPtr(_)) = (tcx.kind(src_norm), tcx.kind(self.infer.shallow(target)))
                    && let Some(ptr) = self.fn_pointer_of(src_norm)
                {
                    let p = self.probe();
                    if !self.infer.unify(ptr, target) {
                        self.rollback(p);
                    }
                }
                // `&f as &fn()`: a reference to a function item is no reference to a pointer.
                if let (TyKind::Ref(_, x), TyKind::Ref(_, y)) = (tcx.kind(src_norm), tcx.kind(self.infer.shallow(target)))
                    && matches!(tcx.kind(self.infer.shallow(x)), TyKind::FnDef(..))
                    && matches!(tcx.kind(self.infer.shallow(y)), TyKind::FnPtr(_))
                {
                    self.err(n, ErrorKind::NonPrimitiveCast);
                    return tcx.error();
                }
                // A splatted function is no pointer to one that is not.
                if let (TyKind::FnDef(d, _), TyKind::FnPtr(sig)) = (tcx.kind(src_norm), tcx.kind(self.infer.shallow(target)))
                    && tcx.fn_sig.get(d.0 as usize).copied().flatten().is_some_and(|x| tcx.sig_of(x).splat != tcx.sig_of(sig).splat)
                {
                    self.err(n, ErrorKind::NonPrimitiveCast);
                }
                // (A `fn` pointer's parameters are values: they have a size.)
                if let TyKind::FnPtr(sig) = tcx.kind(self.infer.shallow(target)) 
                    // (A function may take them where the crate allows; a constructor may not.)
                    && !(super::wf::unsized_locals_allowed(&self.env, self.k) && matches!(tcx.kind(src_norm), TyKind::FnDef(d, _) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Fn | DefKind::AssocFn)))
                {
                    let inputs = tcx.tys(tcx.sig_of(sig).inputs);
                    if inputs.into_iter().any(|t| {
                        let t = self.infer.resolve(t);
                        !tcx.has_infer(t) && super::wf::is_unsized(tcx, &self.env, self.owner, t, 0)
                    }) {
                        self.err(n, ErrorKind::TraitNotImplemented);
                    }
                }
                // `[] as [String; 0]`: the elements are the same.
                self.match_elements(s, target);
                if tcx.has_infer(self.infer.resolve(src)) {
                    self.array_casts.push((s, target));
                }
                // A cast to a struct or enum is a coercion: `Err(()) as
                // Result<(), _>` settles both sides.
                if let TyKind::Adt(..) = tcx.kind(self.infer.shallow(target)) {
                    let p = self.probe();
                    if !self.infer.unify(src, target) {
                        self.rollback(p);
                    }
                }
                target
            }
            Kind::Binary => self.binary(n, &kids, expect),
            Kind::Range => self.range(n, &kids),
            Kind::Call => self.call(n, &kids, expect),
            Kind::MethodCall => {
                let recv = self.expr(kids[0], None);
                let name = ast.token(kids[1]).0;
                let args = self.kids(kids[2]);
                // A method of a variable a `!` was coerced to (`let x =
                // loop {}; x.m()`) is looked up on `!`, as rustc does.
                // An unknown receiver may be settled by what is pending (`T:
                // Tr` with one impl for `Option<_>`).
                if self.infer.var_kind(self.infer.shallow(recv)) == Some(VarKind::General) {
                    self.oblig().select_where_possible();
                } else if (!self.pending.is_empty() || !self.pending_traits.is_empty()) && {
                    let r = self.infer.resolve(recv);
                    tcx.has_infer(r)
                } {
                    // `RepInterp<?T>` with `?T` the item of an iterator whose
                    // type is known: probing it with `?T` open takes the
                    // by-value candidate whose bounds `?T` would fail.
                    self.oblig().select_where_possible();
                }
                let r = self.infer.shallow(recv);
                // Nothing is said of a method of what is already wrong.
                if tcx.kind(r) == TyKind::Error {
                    for &a in &args {
                        self.expr(a, None);
                    }
                    return tcx.error();
                }
                // (Nor of a type with an error in it: `AddrVec<H, DeviceId>` with no `DeviceId`.)
                let r_has_error = {
                    let mut t = self.infer.resolve(r);
                    while let TyKind::Ref(_, inner) = tcx.kind(t) {
                        t = self.infer.resolve(inner);
                    }
                    matches!(tcx.kind(t), TyKind::Adt(..)) && tcx.has_error(t)
                };
                // A method of a raw pointer to what is not known yet (2018 on).
                if let TyKind::Ptr(_, x) = tcx.kind(r)
                    && self.infer.var_kind(self.infer.shallow(x)).is_some()
                    && self.env.crates[self.k as usize].edition >= crate::lexer::Edition::E2018
                {
                    for &a in &args {
                        self.expr(a, None);
                    }
                    self.err(n, ErrorKind::TypeLeftUnknown);
                    return tcx.error();
                }
                // `(p as &_).m()`: the referent a cast leaves open is not known to look methods up in.
                {
                    let mut inner = kids[0];
                    while ast.kind(inner) == Kind::Paren {
                        inner = *ast.children(inner).last().unwrap_or(&inner);
                    }
                    let open = |cx: &Self, x: Ty| cx.infer.var_kind(cx.infer.shallow(x)) == Some(VarKind::General);
                    let unknown = ast.kind(inner) == Kind::Cast
                        && match tcx.kind(r) {
                            TyKind::Ref(_, x) => open(self, x),
                            TyKind::Adt(d, l) => matches!(self.r.defs[d.0 as usize].name, "Rc" | "Arc" | "Box") && tcx.tys(l).first().is_some_and(|&x| open(self, x)),
                            _ => false,
                        };
                    if unknown {
                        for &a in &args {
                            self.expr(a, None);
                        }
                        self.err(n, ErrorKind::TypeLeftUnknown);
                        return tcx.error();
                    }
                }
                if self.infer.var_kind(r) == Some(VarKind::General)
                    && self.diverging.iter().any(|&v| self.infer.shallow(v) == r)
                {
                    let never = self.mk(TyKind::Never);
                    self.infer.unify(r, never);
                }
                match self.method_call(n, kids[0], recv, name) {
                    Some((item, inputs, output)) => {
                        self.method_turbofish(n, item, kids[1]);
                        let hints = self.argument_hints(&inputs, output, expect);
                        self.check_args_hinted(n, &args, &inputs, hints.as_deref());
                        output
                    }
                    None => {
                        let before = self.located.len();
                        for &a in &args {
                            self.expr(a, None);
                        }
                        // (A closure given to no method has no parameter
                        // types: what it dereferences is not judged.)
                        let after = self.located.split_off(before);
                        for (at, why) in after {
                            if !matches!(why, ErrorKind::DerefNotDeref | ErrorKind::DerefOfUnknown) {
                                self.located.push((at, why));
                            } else {
                                self.reported.remove(&at);
                                if let Some(count) = self.errors.get_mut(&why) {
                                    *count -= 1;
                                }
                            }
                        }
                        if r_has_error {
                            tcx.error()
                        } else if self.autoderef(r).last().is_some_and(|&(t, _)| self.infer.var_kind(self.infer.shallow(t)) == Some(VarKind::General)) {
                            // (A receiver that comes to a type not known is that, not a method that is not there.)
                            self.err(n, ErrorKind::TypeLeftUnknown)
                        } else {
                            // (At the name of the method.)
                            let at = self.ast.children(n).iter().copied().find(|&c| self.ast.kind(c) == Kind::Segment).unwrap_or(n);
                            self.err(at, ErrorKind::MethodNotFound)
                        }
                    }
                }
            }
            Kind::Field => {
                let base = self.expr(kids[0], None);
                let name = ast.token(kids[1]).0;
                self.extern_tail_offset(n, base, name);
                self.field(n, kids[0], base, name)
            }
            Kind::Index => {
                let base = self.expr(kids[0], None);
                let idx = self.expr(kids[1], None);
                self.index(n, kids[0], kids[1], base, idx)
            }
            Kind::StructExpr => self.struct_expr(n, &kids, expect),
            Kind::If => {
                let bool_ = self.mk(TyKind::Bool);
                let ct = self.expr(kids[0], Some(bool_));
                // `if Err(e) = r`: an assignment, wrong whatever the names in it.
                if ast.kind(kids[0]) == Kind::Binary && ast.children(kids[0]).get(1).is_some_and(|&o| ast.text(o) == "=") && self.infer.shallow(ct) == self.unit() {
                    self.err(kids[0], ErrorKind::CondNotBool);
                } else {
                    self.coerce(kids[0], ct, bool_);
                }
                let then = self.expr(kids[1], expect);
                match kids.get(2) {
                    Some(&e) => {
                        // (A tuple written in the `else` does not take its elements' types from the `then`: they are not coerced to it.)
                        let else_tail = if ast.kind(e) == Kind::Block { self.kids(e).last().copied().unwrap_or(e) } else { e };
                        let hint = if expect.is_none() && ast.kind(else_tail) == Kind::Tuple && matches!(tcx.kind(self.infer.shallow(then)), TyKind::Tuple(_)) { None } else { expect.or(Some(then)) };
                        let et = self.expr(e, hint);
                        // Two closures (or functions) where a function
                        // pointer is wanted: each made one.
                        let callable = |t: Ty| matches!(tcx.kind(t), TyKind::Closure(..) | TyKind::FnDef(..));
                        let (st, se) = (self.infer.shallow(then), self.infer.shallow(et));
                        if callable(st) && callable(se) && st != se {
                            // The pointer wanted, or with no expectation two
                            // function items' signature as one.
                            let want = match expect.map(|w| self.infer.shallow(w)) {
                                Some(w) if matches!(tcx.kind(w), TyKind::FnPtr(_)) => Some(w),
                                _ => match tcx.kind(st) {
                                    TyKind::FnDef(d, l) if matches!(tcx.kind(se), TyKind::FnDef(..)) => self.callable_sig(d, l).and_then(|(inputs, output)| {
                                        let base = tcx.sig_of(tcx.fn_sig[d.0 as usize]?);
                                        Some(self.mk(TyKind::FnPtr(tcx.sig(crate::ty::FnSig { inputs: tcx.list(inputs), output, ..base }))))
                                    }),
                                    _ => None,
                                },
                            };
                            if let Some(want) = want {
                                self.coerce(kids[1], then, want);
                                self.coerce(e, et, want);
                                return want;
                            }
                        }
                        let then = self.branch_to_expected(kids[1], then, expect);
                        let et = self.branch_to_expected(e, et, expect);
                        // Each branch of a plain type wanted is the one said to be wrong.
                        let tail_of = |s: &Self, b: NodeId| {
                            if ast.kind(b) == Kind::Block {
                                match s.kids(b).last() {
                                    Some(&t) if ast.kind(t) == Kind::ExprStmt || is_expr(ast.kind(t)) => s.value_node(t),
                                    _ => b,
                                }
                            } else {
                                b
                            }
                        };
                        self.dyn_arms = self.bare_dyn_if == Some(n);
                        let (then, et) = if self.arm_expect_plain(expect) {
                            let ts = tail_of(self, kids[1]);
                            let before = self.located.len();
                            // (A branch with no tail is `()`, wrong where a value of an ADT is wanted.)
                            let empty = |s: &Self, t: Ty| matches!(tcx.kind(s.infer.shallow(t)), TyKind::Tuple(l) if tcx.tys(l).is_empty());
                            let then = if empty(self, then) && let Some(w) = expect && matches!(tcx.kind(self.infer.resolve(w)), TyKind::Adt(..)) {
                                self.coerce(ts, then, w);
                                w
                            } else {
                                self.arm_to_expected(ts, then, expect)
                            };
                            let es = tail_of(self, e);
                            let et = if self.located.len() > before { et } else { self.arm_to_expected(es, et, expect) };
                            (then, et)
                        } else {
                            (then, et)
                        };
                        self.dyn_arms = false;
                        // `if c { &[] } else { a_slice }`: the array
                        // reference first, made a slice.
                        if let (TyKind::Ref(_, x), TyKind::Ref(_, y)) = (tcx.kind(self.infer.shallow(then)), tcx.kind(self.infer.shallow(et)))
                            && matches!(tcx.kind(self.infer.shallow(x)), TyKind::Array(..))
                            && matches!(tcx.kind(self.infer.shallow(y)), TyKind::Slice(_))
                            && self.coerce(kids[1], then, et)
                        {
                            return et;
                        }
                        // (A mismatch is the `else` branch's, where it is written; of one with no tail,
                        // `{ 6u32; }`, its last statement.)
                        let at = if ast.kind(e) == Kind::Block {
                            match self.kids(e).last() {
                                Some(&t) if ast.kind(t) == Kind::ExprStmt => t,
                                _ => e,
                            }
                        } else {
                            e
                        };
                        self.join(at, then, et)
                    }
                    None => {
                        let unit = self.unit();
                        self.coerce(kids[1], then, unit);
                        unit
                    }
                }
            }
            Kind::Let => {
                let t = self.expr(kids[1], None);
                let saved = std::mem::replace(&mut self.refutable, true);
                self.pat(kids[0], t, Mutbl::Not, false);
                self.refutable = saved;
                self.mk(TyKind::Bool)
            }
            Kind::Match => {
                let mut scrut = self.expr(kids[0], None);
                // A scrutinee that is `!` (`match todo!() { S::<0>::V => .. }`) is the variable it was coerced to.
                let binding_only = kids[1..].iter().filter(|&&a| ast.kind(a) == Kind::MatchArm).all(|&a| {
                    let t = ast.children(a).first().map(|&pn| ast.text(pn)).unwrap_or_default();
                    let t = t.trim();
                    t == "_" || t.chars().all(|c| c.is_alphanumeric() || c == '_') && t.chars().next().is_some_and(|c| c.is_lowercase() || c == '_') && t != "true" && t != "false"
                });
                if kids.len() > 1 && !binding_only && tcx.kind(self.infer.shallow(scrut)) == TyKind::Never {
                    let v = self.infer.fresh();
                    self.diverges_into(v);
                    scrut = v;
                }
                let mut result: Option<Ty> = None;
                let mut arm_failed = false;
                // Every arm's pattern first, then guards and bodies, as
                // rustc does: a later arm's `&S` says what the value is.
                for &arm in &kids[1..] {
                    if ast.kind(arm) == Kind::MatchArm {
                        let ak = self.kids(arm);
                        let saved = std::mem::replace(&mut self.refutable, true);
                        self.pat(ak[0], scrut, Mutbl::Not, false);
                        self.refutable = saved;
                    }
                }
                for &arm in &kids[1..] {
                    if ast.kind(arm) != Kind::MatchArm {
                        continue;
                    }
                    let ak = self.kids(arm);
                    let mut i = 1;
                    if let Some(&g) = ak.get(1)
                        && ast.kind(g) == Kind::Guard
                    {
                        let bool_ = self.mk(TyKind::Bool);
                        let ge = self.ast.children(g)[0];
                        let gt = self.expr(ge, Some(bool_));
                        self.coerce(ge, gt, bool_);
                        i = 2;
                    }
                    if let Some(&body) = ak.get(i) {
                        let t = self.expr(body, expect.or(result));
                        // (Of an arm that is a block, what is wrong is its tail, or its last statement.)
                        let site = if ast.kind(body) == Kind::Block {
                            self.kids(body).iter().rev().copied().find(|&c| is_expr(ast.kind(c)) || ast.kind(c) == Kind::ExprStmt).unwrap_or(body)
                        } else {
                            body
                        };
                        let t = self.branch_to_expected(body, t, expect);
                        // (After one arm is wrong, the others are not said to be: it is the first.)
                        let before = self.located.len();
                        let unit_hint = kids.len() > 2 && ast.kind(body) != Kind::Block && expect.is_some_and(|e| matches!(tcx.kind(self.infer.resolve(e)), TyKind::Tuple(l) if tcx.tys(l).is_empty()));
                        let t = if arm_failed { result.unwrap_or(t) } else if unit_hint { t } else { self.arm_to_expected(site, t, expect) };
                        if self.located.len() > before {
                            arm_failed = true;
                        }
                        result = Some(match result {
                            None => t,
                            Some(r) => self.join(site, r, t),
                        });
                    }
                }
                // `match x { ! }`: every arm is a value that cannot be.
                let all_never = kids.len() > 1 && kids[1..].iter().filter(|&&a| ast.kind(a) == Kind::MatchArm).all(|&a| ast.children(a).first().is_some_and(|&pn| ast.kind(pn) == Kind::NeverPat));
                if all_never {
                    return self.mk(TyKind::Never);
                }
                result.unwrap_or_else(|| self.mk(TyKind::Never))
            }
            Kind::Loop => {
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let ty = self.infer.fresh();
                // (What is wanted of it is known to the `break`s inside.)
                if let Some(e) = expect {
                    let e = self.infer.shallow(e);
                    if self.infer.var_kind(e).is_none() && !tcx.has_infer(self.infer.resolve(e)) {
                        self.infer.unify(ty, e);
                    }
                }
                self.loops.push(Loop { label, ty: Some(ty), broke: false });
                let unit = self.unit();
                let body = *kids.last().unwrap();
                let bt = self.expr(body, Some(unit));
                self.coerce(body, bt, unit);
                let l = self.loops.pop().unwrap();
                if l.broke { ty } else { self.mk(TyKind::Never) }
            }
            Kind::While => {
                let rest: Vec<NodeId> = kids.iter().copied().filter(|&c| ast.kind(c) != Kind::Lifetime).collect();
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let bool_ = self.mk(TyKind::Bool);
                let ct = self.expr(rest[0], Some(bool_));
                self.coerce(rest[0], ct, bool_);
                self.loops.push(Loop { label, ty: None, broke: false });
                let unit = self.unit();
                let bt = self.expr(rest[1], Some(unit));
                self.coerce(rest[1], bt, unit);
                self.loops.pop();
                unit
            }
            Kind::For => {
                let rest: Vec<NodeId> = kids.iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword)).collect();
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let it = self.expr(rest[1], None);
                // `for await`: `IntoAsyncIterator::into_async_iter(it)`, its `Item`s polled.
                let awaited = kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "await");
                // `for x in *boxed_dyn_iterator`: a `dyn` is not itself an iterator.
                if !awaited && matches!(tcx.kind(self.infer.shallow(it)), TyKind::Dyn(_)) {
                    self.err(rest[1], ErrorKind::TraitNotImplemented);
                }
                let item = if awaited { self.async_iter_item(n, rest[1], it) } else { self.iter_item(rest[1], it) };
                if !awaited {
                    self.record_for(n, it);
                }
                self.pat(rest[0], item, Mutbl::Not, false);
                self.loops.push(Loop { label, ty: None, broke: false });
                let unit = self.unit();
                let bt = self.expr(rest[2], Some(unit));
                self.coerce(rest[2], bt, unit);
                self.loops.pop();
                unit
            }
            Kind::Break => {
                let label = kids.first().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| ast.token(c).0);
                let value = kids.iter().copied().find(|&c| ast.kind(c) != Kind::Lifetime);
                let target = match label {
                    Some(l) => self.loops.iter().rposition(|x| x.label == Some(l)),
                    None => self.loops.len().checked_sub(1),
                };
                let want = target.and_then(|i| self.loops[i].ty);
                // A `break` whose value diverges is never reached.
                let mut reached = true;
                match (value, want) {
                    (Some(v), Some(w)) => {
                        let t = self.expr(v, Some(w));
                        reached = tcx.kind(self.infer.shallow(t)) != TyKind::Never;
                        self.coerce(v, t, w);
                    }
                    (Some(v), None) => {
                        self.expr(v, None);
                    }
                    (None, Some(w)) => {
                        let unit = self.unit();
                        if !self.infer.unify(w, unit) && !tcx.has_error(self.infer.resolve(w)) {
                            self.err(n, ErrorKind::MismatchedTypes);
                        }
                    }
                    (None, None) => {}
                }
                if let Some(i) = target
                    && reached
                {
                    self.loops[i].broke = true;
                }
                self.mk(TyKind::Never)
            }
            Kind::Continue => self.mk(TyKind::Never),
            Kind::Return => {
                let ret = self.ret;
                match kids.first() {
                    // (A `return` in a constant says E0572, not also this.)
                    Some(&e) if !matches!(self.r.defs[self.owner.0 as usize].kind, DefKind::Fn | DefKind::AssocFn) => {
                        self.expr(e, None);
                    }
                    Some(&e) => {
                        let t = self.expr(e, Some(ret));
                        if self.ret_failed != Some(ret) {
                            let before = self.located.len();
                            self.coerce(e, t, ret);
                            if self.located.len() > before {
                                self.ret_failed = Some(ret);
                            }
                        }
                    }
                    None => {
                        let unit = self.unit();
                        let want = self.infer.shallow(ret);
                        // `return;` where a value is wanted is E0069, not a
                        // mismatch (unless what is wanted is not known yet).
                        let unknown = self.infer.var_kind(want).is_some() || self.tcx.has_error(want);
                        if !unknown && self.infer.unify(unit, want) {
                        } else if !unknown {
                            self.err(n, ErrorKind::ReturnWithoutValue);
                        } else {
                            self.coerce(n, unit, ret);
                        }
                    }
                }
                self.mk(TyKind::Never)
            }
            Kind::Underscore => self.infer.fresh(),
            Kind::Try => {
                let t = self.expr(kids[0], None);
                // In a `try` block of a type not yet known: the same kind
                // as this operand's (homogeneous `try` blocks).
                if let Some(&r) = self.try_blocks.last()
                    && self.infer.var_kind(self.infer.shallow(r)).is_some()
                    && let TyKind::Adt(d, l) = tcx.kind(self.norm(t))
                {
                    let mut args = tcx.tys(l).to_vec();
                    if let Some(first) = args.first_mut() {
                        *first = self.infer.fresh();
                    }
                    let same = self.mk(TyKind::Adt(d, tcx.list(args.to_vec())));
                    self.infer.unify(r, same);
                }
                let o = self.try_output(n, t);
                self.record_try(n, t);
                // `x?` is a match one of whose arms returns.
                self.diverges_into(o);
                o
            }
            Kind::Closure => {
                // (A `const` closure is a constant context.)
                let plain = !ast.text(n).trim_start().starts_with("const");
                self.in_closure += u32::from(plain);
                let t = self.closure(n, &kids, expect);
                self.in_closure -= u32::from(plain);
                t
            }
            Kind::MacroCall => self.builtin_call(n, &kids),
            Kind::Await => {
                let t = self.expr(kids[0], None);
                let s = self.norm(t);
                match self.await_output(s) {
                    Some(o) => {
                        // (Polled by the state machine: `Future::poll` of the awaited type.)
                        if let Some(tr) = self.lang("future_trait") {
                            self.implicit_call(n, tr, "poll", vec![s]);
                        }
                        o
                    }
                    // (Before 2018, `.await` is a field name.)
                    None if self.env.crates[self.k as usize].edition < crate::lexer::Edition::E2018 => self.err(n, ErrorKind::FieldNotFound),
                    None => self.err(n, ErrorKind::AwaitNotFuture),
                }
            }
            Kind::Builtin => self.builtin_expr(n, &kids, expect),
            // `yield e`: `e` is what the coroutine yields, and the value is
            // what it is resumed with.
            Kind::Yield if self.coroutine.is_some() => {
                let (resume, yields) = self.coroutine.unwrap();
                match kids.iter().copied().find(|&c| is_expr(ast.kind(c))) {
                    Some(e) => {
                        let t = self.expr(e, Some(yields));
                        self.coerce(e, t, yields);
                        self.sized_written.push((e, yields));
                    }
                    None => {
                        let u = self.unit();
                        if !self.infer.unify(u, yields) {
                            self.err(n, ErrorKind::MismatchedTypes);
                        }
                    }
                }
                resume
            }
            // `become f(x)`: a tail call, which returns its value.
            Kind::Become if kids.len() == 1 && is_expr(ast.kind(kids[0])) => {
                let ret = self.ret;
                let t = self.expr(kids[0], Some(ret));
                // (Nothing is done after the call to coerce what it
                // returns: the types must be the same.)
                let t = self.norm(t);
                if !self.infer.unify(t, ret) {
                    self.err(kids[0], ErrorKind::MismatchedTypes);
                }
                self.mk(TyKind::Never)
            }
            // `x.use`: a clone (or copy) of `x`.
            Kind::UseExpr if kids.len() == 1 && is_expr(ast.kind(kids[0])) => self.expr(kids[0], expect),
            // `move(x)`: `x`, moved into the closure.
            Kind::MoveExpr => self.expr(kids[0], expect),
            Kind::Yeet if !self.yeet_expr => {
                for &c in &kids {
                    if is_expr(ast.kind(c)) {
                        self.expr(c, None);
                    }
                }
                self.mk(TyKind::Never)
            }
            Kind::Yield | Kind::Become | Kind::Yeet | Kind::UseExpr => {
                for &c in &kids {
                    if is_expr(ast.kind(c)) {
                        self.expr(c, None);
                    }
                }
                self.err(n, ErrorKind::UnsupportedExpression)
            }
            _ => self.err(n, ErrorKind::NotAnExpression),
        }
    }

    fn literal(&mut self, n: NodeId, expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let t = self.ast.token(n).0;
        if t == "true" || t == "false" {
            return self.mk(TyKind::Bool);
        }
        let b = t.as_bytes();
        match b[0] {
            b'\'' => return self.mk(TyKind::Char),
            b'"' | b'r' => {
                let s = self.mk(TyKind::Str);
                return self.mk(TyKind::Ref(Mutbl::Not, s));
            }
            b'b' if b.get(1) == Some(&b'\'') => return self.mk(TyKind::Uint(UintTy::U8)),
            b'b' => {
                let u8_ = self.mk(TyKind::Uint(UintTy::U8));
                // `&[u8; N]`, N its length (an expression if it is bad).
                let c = match crate::lower::parse_str(t) {
                    Some(bytes) => tcx.konst(Const::Value(bytes.len() as u128)),
                    None => tcx.konst(Const::Expr(self.k, self.file, n)),
                };
                let a = self.mk(TyKind::Array(u8_, c));
                return self.mk(TyKind::Ref(Mutbl::Not, a));
            }
            // `c"..."`: `&CStr`.
            b'c' => {
                return match self.lang("CStr") {
                    Some(d) => {
                        let s = self.mk(TyKind::Adt(d, tcx.list(vec![])));
                        self.mk(TyKind::Ref(Mutbl::Not, s))
                    }
                    None => self.infer.fresh(),
                };
            }
            _ => {}
        }
        // A number: its suffix, or a variable of the right kind.
        let hex = t.starts_with("0x") || t.starts_with("0b") || t.starts_with("0o");
        let body_end = if hex {
            ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"]
                .iter()
                .find(|s| t.ends_with(*s))
                .map_or(t.len(), |s| t.len() - s.len())
        } else {
            t.find(|c: char| c.is_ascii_alphabetic() && c != 'e' && c != 'E').unwrap_or(t.len())
        };
        let suffix = &t[body_end..];
        let digits = &t[..body_end];
        let float = !hex && (digits.contains('.') || digits.contains(['e', 'E']));
        // An integer where a pattern type of an integer is wanted (`Thing(2)` of `pattern_type!(u32 is 1..)`): of that type.
        if !float
            && suffix.is_empty()
            && let Some(e) = expect
            && let TyKind::Pat(base, ..) = tcx.kind(self.infer.shallow(e))
            && matches!(tcx.kind(self.infer.shallow(base)), TyKind::Int(_) | TyKind::Uint(_))
        {
            return self.infer.shallow(e);
        }
        let k = match suffix {
            "i8" => TyKind::Int(IntTy::I8),
            "i16" => TyKind::Int(IntTy::I16),
            "i32" => TyKind::Int(IntTy::I32),
            "i64" => TyKind::Int(IntTy::I64),
            "i128" => TyKind::Int(IntTy::I128),
            "isize" => TyKind::Int(IntTy::Isize),
            "u8" => TyKind::Uint(UintTy::U8),
            "u16" => TyKind::Uint(UintTy::U16),
            "u32" => TyKind::Uint(UintTy::U32),
            "u64" => TyKind::Uint(UintTy::U64),
            "u128" => TyKind::Uint(UintTy::U128),
            "usize" => TyKind::Uint(UintTy::Usize),
            "f16" => TyKind::Float(FloatTy::F16),
            "f32" => TyKind::Float(FloatTy::F32),
            "f64" => TyKind::Float(FloatTy::F64),
            "f128" => TyKind::Float(FloatTy::F128),
            _ => {
                let v = self.infer.var(if float { VarKind::Float } else { VarKind::Int });
                // The expected type settles it, if it is a number.
                if let Some(e) = expect
                    && self.infer.is_numeric(e)
                {
                    let s = self.infer.snapshot();
                    if !self.infer.unify(v, e) {
                        self.infer.rollback(s);
                    }
                }
                return v;
            }
        };
        self.mk(k)
    }

    fn unary(&mut self, n: NodeId, kids: &[NodeId], expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let op = self.ast.token(kids[0]).0;
        if self.ast.kind(kids[0]) == Kind::Keyword {
            // `box e`.
            let t = self.expr(kids[1], None);
            return self.lang_adt("owned_box", vec![t]).unwrap_or_else(|| self.err(n, ErrorKind::BoxWithoutBox));
        }
        let t = self.expr(kids[1], if op == "*" { None } else { expect });
        let s = self.norm(t);
        match op {
            "*" => match tcx.kind(s) {
                TyKind::Ptr(_, x) => x,
                _ => match self.deref_once(s) {
                    Some((x, how)) => {
                        if how == Adjust::OverloadedDeref
                            && let Some(tr) = self.lang("deref")
                        {
                            self.record_trait_method(n, tr, "deref", s, &[]);
                        }
                        x
                    }
                    // (A type not known yet is not one that cannot be dereferenced.)
                    None if matches!(tcx.kind(s), TyKind::Error) => s,
                    None if self.infer.var_kind(self.infer.shallow(s)) == Some(VarKind::General) => self.err(n, ErrorKind::DerefOfUnknown),
                    None => self.err(n, ErrorKind::DerefNotDeref),
                },
            },
            "-" if self.infer.is_numeric(s) => {
                // (Of a number whose type is not known yet, the bound fails; of one that is, the operator.)
                let open = self.infer.var_kind(self.infer.shallow(t)).is_some();
                self.negated.push((n, t, open));
                t
            }
            "!" if self.infer.is_integral(s) || tcx.kind(s) == TyKind::Bool => t,
            _ => {
                let (lang, method) = if op == "-" { ("neg", "neg") } else { ("not", "not") };
                match self.op_trait(n, lang, method, s, None) {
                    Some(o) => o,
                    None => self.err(n, ErrorKind::UnaryOpNotImplemented),
                }
            }
        }
    }

    fn binary(&mut self, n: NodeId, kids: &[NodeId], expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let op = self.ast.text(kids[1]);
        let bool_ = self.mk(TyKind::Bool);
        match op.as_str() {
            "&&" | "||" => {
                let a = self.expr(kids[0], Some(bool_));
                self.coerce(kids[0], a, bool_);
                let b = self.expr(kids[2], Some(bool_));
                self.coerce(kids[2], b, bool_);
                return bool_;
            }
            "=" => {
                // `a * b = c` (a missing `;`): the operands are checked, not the operator.
                if self.ast.kind(kids[0]) == Kind::Binary && self.ast.children(kids[0]).len() == 3 && self.ast.kind(self.ast.children(kids[0])[0]) == Kind::Call {
                    let l = self.ast.children(kids[0]).to_vec();
                    let lt = self.expr(l[0], None);
                    if self.infer.shallow(lt) == self.unit() {
                        self.expr(l[2], None);
                        self.expr(kids[2], None);
                        self.err(kids[1], ErrorKind::NotAssignable);
                        return self.unit();
                    }
                }
                let a = self.expr(kids[0], None);
                if !self.assignable(kids[0]) {
                    self.expr(kids[2], None);
                    // (What is wrong in the left side is said, not also that.)
                    // (The assignment is `()` all the same: a `bool` wanted of it is still a mismatch.)
                    if tcx.has_error(self.infer.resolve(a)) {
                        // (A destructuring assignment where a `bool` is wanted is still `()`: `if Err(e) = r`.)
                        if self.ast.kind(kids[0]) == Kind::Call && expect.is_some_and(|e| tcx.kind(self.infer.shallow(e)) == TyKind::Bool) {
                            return self.unit();
                        }
                        return tcx.error();
                    }
                    // (Where a `bool` is wanted, that is what is said: the assignment is `()`.)
                    // (A call on the left is a pattern for a destructuring assignment: that is what is said.)
                    let pattern_like = matches!(self.ast.kind(kids[0]), Kind::Call | Kind::Tuple | Kind::StructExpr | Kind::Array);
                    if !expect.is_some_and(|e| tcx.kind(self.infer.shallow(e)) == TyKind::Bool) || pattern_like {
                        self.err(kids[1], ErrorKind::NotAssignable);
                        if pattern_like {
                            return tcx.error();
                        }
                    }
                    return self.unit();
                }
                // The place assigned to has a size.
                if self.ast.kind(kids[0]) != Kind::Underscore {
                    self.sized_written.push((kids[0], a));
                }
                let b = self.expr(kids[2], Some(a));
                self.coerce(kids[2], b, a);
                return self.unit();
            }
            _ => {}
        }
        let a = self.expr(kids[0], None);
        let shift = matches!(op.as_str(), "<<" | ">>" | "<<=" | ">>=");
        if !self.pending.is_empty() && self.tcx.has_infer(self.infer.resolve(a)) {
            self.oblig().select_where_possible();
        }
        // A comparison with a type that several impls compare says nothing
        // of its right side.
        let free = shift || {
            let lang = match op.as_str() {
                "==" | "!=" => Some("eq"),
                "<" | ">" | "<=" | ">=" => Some("partial_ord"),
                _ => None,
            };
            let sa = self.norm(a);
            let sa = self.infer.resolve(sa);
            matches!(tcx.kind(sa), TyKind::Ref(..) | TyKind::Str) && lang.and_then(|l| self.lang(l)).is_some_and(|tr| self.several_impls(sa, tr))
        };
        let b = self.expr(kids[2], if free { None } else { Some(a) });
        // An operand waiting on a projection (a closure's parameter) may be
        // known by now; it must be before deciding the operator is built in.
        let (sa, sb) = (self.norm(a), self.norm(b));
        let prim = |s: Ty| self.infer.is_numeric(s) || matches!(tcx.kind(s), TyKind::Bool | TyKind::Char);
        let both_prim = prim(sa) && prim(sb) || prim(sa) && self.infer.var_kind(sb).is_some() || self.infer.var_kind(sa).is_some() && prim(sb);
        let assign = op.ends_with('=') && !matches!(op.as_str(), "==" | "!=" | "<=" | ">=");
        let compare = matches!(op.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=");
        if compare {
            if both_prim || self.infer.var_kind(sa).is_some() {
                // `0 == &x`: no number is compared with a reference.
                let number = matches!(self.infer.var_kind(sa), Some(VarKind::Int | VarKind::Float));
                if number && matches!(tcx.kind(sb), TyKind::Ref(..) | TyKind::Adt(..)) {
                    return {
                        self.err(n, ErrorKind::TraitNotImplemented);
                        bool_
                    };
                }
                self.coerce(kids[2], b, a);
                return bool_;
            }
            // Types waiting on projections (a `for` pattern's items) may be known by now.
            let (sa, sb) = if !self.pending.is_empty() && (tcx.has_infer(self.infer.resolve(sa)) || tcx.has_infer(self.infer.resolve(sb))) {
                self.oblig().select_where_possible();
                (self.infer.resolve(sa), self.infer.resolve(sb))
            } else {
                (sa, sb)
            };
            // `PartialEq<B> for A` or `PartialOrd<B> for A`; failing
            // that, the same type.
            let lang = if matches!(op.as_str(), "==" | "!=") { "eq" } else { "partial_ord" };
            let method = match op.as_str() {
                "==" => "eq",
                "!=" => "ne",
                "<" => "lt",
                ">" => "gt",
                "<=" => "le",
                _ => "ge",
            };
            let p = self.probe();
            let dbg = self.lang(lang).map(|tr| (tr, self.select(sa, tr, &[sb], 0)));
            if std::env::var_os("EPITOME_DBG_CMP").is_some() { eprintln!("cmp {} {} -> {:?}", self.tcx.display(self.r, sa), self.tcx.display(self.r, sb), dbg.as_ref().map(|x| format!("{:?}", std::mem::discriminant(&x.1)))); }
            match dbg {
                Some((tr, super::traits::Select::Yes(_))) => {
                    self.record_trait_method(n, tr, method, sa, &[sb]);
                    self.compared.push((n, sa, tr, sb));
                    // Unknowns on the right (`v == []`): the impl's
                    // `where` clauses may settle them.
                    if tcx.has_infer(self.infer.resolve(sb)) {
                        self.pending_traits.push((sa, tr, tcx.list(vec![sb])));
                    }
                }
                // The right side not known yet, and more than one impl
                // for it (`*v == s` with `s` a closure's parameter, later
                // a `String`): settled when it is.
                Some((tr, super::traits::Select::Ambiguous)) if (self.infer.var_kind(sb) == Some(VarKind::General) || matches!(tcx.kind(sa), TyKind::Tuple(_)) && matches!(tcx.kind(self.infer.shallow(sb)), TyKind::Tuple(_)) && tcx.has_infer(self.infer.resolve(sb))) && std::env::var_os("EPITOME_NO_DEFER_EQ").is_none() => {
                    self.record_trait_method(n, tr, method, sa, &[sb]);
                    self.compared.push((n, sa, tr, sb));
                    self.pending_traits.push((sa, tr, tcx.list(vec![sb])));
                }
                // A tuple with a projection not yet worked out in it
                // (a `for` pattern's item of an iterator not yet known): settled when it is.
                Some((tr, super::traits::Select::No))
                    if matches!(tcx.kind(sa), TyKind::Tuple(_))
                        && matches!(tcx.kind(self.infer.shallow(sb)), TyKind::Tuple(_))
                        && [sa, self.infer.shallow(sb)].iter().any(|&x| match tcx.kind(x) { TyKind::Tuple(l) => tcx.tys(l).iter().any(|&t| matches!(tcx.kind(self.infer.shallow(t)), TyKind::Projection(..))), _ => false }) =>
                {
                    self.rollback(p);
                    self.record_trait_method(n, tr, method, sa, &[sb]);
                    self.compared.push((n, sa, tr, sb));
                    self.pending_traits.push((sa, tr, tcx.list(vec![sb])));
                }
                _ => {
                    self.rollback(p);
                    let before = self.located.len();
                    // `f == g` of two functions: two types, too.
                    if let (TyKind::FnDef(x, _), TyKind::FnDef(y, _)) = (tcx.kind(sa), tcx.kind(self.infer.shallow(sb)))
                        && x != y
                    {
                        self.err(kids[2], ErrorKind::MismatchedTypes);
                    }
                    self.compare_without_impl(n, kids[2], lang, sa, a, b);
                    // The sides made one type: it must still compare.
                    if self.located.len() == before
                        && let Some(tr) = self.lang(lang)
                    {
                        self.compared.push((n, sa, tr, sa));
                    }
                }
            }
            return bool_;
        }
        // `true * false`: of `bool` only the bit operators, of `char` none.
        let bits = matches!(op.trim_end_matches('='), "&" | "|" | "^");
        if matches!(tcx.kind(sa), TyKind::Char) || !bits && matches!(tcx.kind(sa), TyKind::Bool) {
            return self.err(n, ErrorKind::BinaryOpNotImplemented);
        }
        // A shift's amount is some integer.
        let amount = matches!(tcx.kind(sb), TyKind::Bool | TyKind::Char | TyKind::Float(_)) || self.infer.var_kind(sb) == Some(VarKind::Float);
        let integer = matches!(tcx.kind(sa), TyKind::Int(_) | TyKind::Uint(_)) || self.infer.var_kind(sa) == Some(VarKind::Int);
        if shift && integer && amount {
            return self.err(n, ErrorKind::TraitNotImplemented);
        }
        if both_prim || self.infer.var_kind(sa).is_some() && self.infer.var_kind(sb).is_some() {
            if !shift {
                let (ra, rb) = (self.infer.resolve(sa), self.infer.resolve(sb));
                let (numeric_a, numeric_b, float_a, float_b, concrete) = {
                    let vk = |t: Ty| self.infer.var_kind(t);
                    let numeric = |t: Ty| matches!(tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_)) || matches!(vk(t), Some(VarKind::Int | VarKind::Float));
                    let float = |t: Ty| matches!(tcx.kind(t), TyKind::Float(_)) || vk(t) == Some(VarKind::Float);
                    (numeric(ra), numeric(rb), float(ra), float(rb), vk(ra).is_none() && vk(rb).is_none())
                };
                // `i32 * f32`, `f64 - 1`: only that no `Mul<f32>` is implemented for
                // `i32` is said, not also that the types differ.
                // (A number and what is no number, `1 + true`: no `Add<bool>`, and no more.)
                let not_a_number = numeric_a && !numeric_b && self.infer.var_kind(rb).is_none();
                if not_a_number {
                    self.err(n, ErrorKind::OperandNotImplemented);
                } else if !(numeric_a && numeric_b && float_a != float_b) {
                    self.coerce(kids[2], b, a);
                }
                // `usize + u16`: besides the right side's type being wrong,
                // no `Add<u16>` is implemented for `usize`.
                if numeric_a && numeric_b && (float_a != float_b || ra != rb && concrete) {
                    self.err(n, ErrorKind::OperandNotImplemented);
                }
            }
            return if assign { self.unit() } else { a };
        }
        // Types waiting on projections (a closure's parameter) may be
        // known by now.
        if !self.pending.is_empty() && (self.tcx.has_infer(self.infer.resolve(a)) || self.tcx.has_infer(self.infer.resolve(b))) {
            self.oblig().select_where_possible();
        }
        let base = op.trim_end_matches('=');
        let lang = match base {
            "+" => "add",
            "-" => "sub",
            "*" => "mul",
            "/" => "div",
            "%" => "rem",
            "&" => "bitand",
            "|" => "bitor",
            "^" => "bitxor",
            "<<" => "shl",
            ">>" => "shr",
            _ => return self.err(n, ErrorKind::UnknownOperator),
        };
        let (sa, sb) = (self.norm(a), self.norm(b));
        if assign {
            let name = format!("{lang}_assign");
            let ok = match self.lang(&name) {
                Some(tr) if self.select(sa, tr, &[sb], 0).holds() => {
                    self.record_trait_method(n, tr, &name, sa, &[sb]);
                    true
                }
                Some(tr) => match self.op_rhs_by_coercion(kids[2], tr, sa, b) {
                    Some(w) => {
                        self.record_trait_method(n, tr, &name, sa, &[w]);
                        true
                    }
                    None => false,
                },
                _ => false,
            };
            if ok {
                return self.unit();
            }
            let why = self.no_operator(sa, lang);
            return self.err(n, why);
        }
        if let Some(o) = self.op_trait(n, lang, lang, sa, Some(sb)) {
            return o;
        }
        if let Some(tr) = self.lang(lang)
            && let Some(w) = self.op_rhs_by_coercion(kids[2], tr, sa, b)
            && let Some(o) = self.op_trait(n, lang, lang, sa, Some(w))
        {
            return o;
        }
        // One impl of the operator for the left side: it says what the right side should be.
        if let Some(tr) = self.lang(lang)
            && !self.tcx.has_infer(self.infer.resolve(sa))
            && !matches!(self.tcx.kind(sa), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_))
        {
            let p = self.probe();
            let v = self.infer.fresh();
            // (A parameter's one bound says as much as an impl: `Self: Add<Self>`.)
            let param = matches!(self.tcx.kind(sa), TyKind::Param(_));
            // (An impl that takes any right side (`impl<R: Scalar> Add<R> for Bob`) says nothing
            // of it: it is its bound that is unmet.)
            let mut bare = false;
            let one = match self.select(sa, tr, &[v], 0) {
                sel @ super::traits::Select::Yes(super::traits::Source::Impl(i, _)) => {
                    bare = self.tcx.impls[i].trait_ref.as_ref().is_some_and(|t| self.tcx.tys(t.args).first().is_some_and(|&x| matches!(self.tcx.kind(x), TyKind::Param(_))));
                    !param && !self.sized_unmet(&sel)
                }
                super::traits::Select::Yes(super::traits::Source::Bound) => param,
                _ => false,
            };
            self.rollback(p);
            if one && !self.several_impls(sa, tr) {
                if bare {
                    // (Both are said: the bound at the left side, so that the mismatch of the right, later on the line, is not taken to explain it.)
                    self.err(kids[0], ErrorKind::TraitNotImplemented);
                    return self.err(kids[2], ErrorKind::MismatchedTypes);
                }
                return self.err(kids[2], ErrorKind::MismatchedTypes);
            }
        }
        // A parameter with one bound of the operator's trait (`Self: Add<Output = Self>`):
        // that says what the right side should be.
        if let Some(tr) = self.lang(lang)
            && matches!(self.tcx.kind(sa), TyKind::Param(_))
        {
            let p = self.probe();
            let v = self.infer.fresh();
            let one = matches!(self.select(sa, tr, &[v], 0), super::traits::Select::Yes(super::traits::Source::Bound));
            let want = self.infer.resolve(v);
            self.rollback(p);
            if one && !self.tcx.has_infer(want) && !self.several_impls(sa, tr) {
                return self.err(kids[2], ErrorKind::MismatchedTypes);
            }
        }
        let why = self.no_operator(sa, lang);
        self.err(n, why)
    }

    /// A comparison no impl takes as written: the right side is coerced
    /// to the left's type. Where that fails, it is E0369 if the left type
    /// has no impl of the operator's trait at all, E0277 if it has several
    /// (none of them for this right side), and the mismatch if it has one,
    /// which says what the right side should be.
    fn compare_without_impl(&mut self, n: NodeId, rhs: NodeId, lang: &str, sa: Ty, a: Ty, b: Ty) {
        let p = self.probe();
        let before = self.located.len();
        // `&x == &&y`: with several impls to choose from, a right side
        // referenced more or less deeply is not dereferenced to fit.
        let depth = |cx: &mut Self, mut t: Ty| {
            let mut d = 0;
            loop {
                t = cx.norm(t);
                let TyKind::Ref(_, x) = cx.tcx.kind(t) else { return d };
                (t, d) = (x, d + 1);
            }
        };
        let (da, db) = (depth(self, a), depth(self, b));
        let uneven = da > 0 && db > 0 && da != db && self.lang(lang).is_some_and(|tr| self.several_impls(sa, tr));
        if !uneven && self.coerce(rhs, b, a) && self.located.len() == before {
            return;
        }
        self.rollback(p);
        // The trial's errors go too.
        for (n, why) in self.located.split_off(before) {
            self.reported.remove(&n);
            if let Some(count) = self.errors.get_mut(&why) {
                *count -= 1;
            }
        }
        let known = |cx: &mut Self, t: Ty| {
            let t = cx.infer.resolve(t);
            let t = cx.normalize(t, 1);
            let t = cx.infer.resolve(t);
            !cx.tcx.has_error(t) && cx.only_number_vars(t)
        };
        if let Some(tr) = self.lang(lang)
            && known(self, sa)
        {
            let known_b = known(self, b);
            let p = self.probe();
            let v = self.infer.fresh();
            let none = matches!(self.select(sa, tr, &[v], 0), super::traits::Select::No);
            self.rollback(p);
            let why = if none {
                Some(ErrorKind::BinaryOpNotImplemented)
            } else if known_b {
                self.several_impls(sa, tr).then_some(ErrorKind::TraitNotImplemented)
            } else {
                None
            };
            if let Some(why) = why {
                self.err(n, why);
                return;
            }
        }
        self.coerce(rhs, b, a);
    }

    /// Whether more than one impl or assumption makes `t: tr<_>`.
    fn several_impls(&mut self, t: Ty, tr: DefId) -> bool {
        let p = self.probe();
        let v = self.infer.fresh();
        let r = self.select(t, tr, &[v], 0);
        self.rollback(p);
        !matches!(r, super::traits::Select::Yes(_) | super::traits::Select::No)
    }

    /// Whether the only unknowns in `t` are which numbers its literals are.
    fn only_number_vars(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        !tcx.has_infer(t)
            || match tcx.kind(t) {
                TyKind::Infer(_) => matches!(self.infer.var_kind(t), Some(VarKind::Int | VarKind::Float)),
                TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => self.only_number_vars(x),
                TyKind::Tuple(l) | TyKind::Adt(_, l) => tcx.tys(l).into_iter().all(|x| self.only_number_vars(x)),
                _ => false,
            }
    }

    /// `s += &string`, `s + &string`: the right operand, a reference,
    /// deref-coerced to the right side of the one impl of `tr` for `a`
    /// (`String: AddAssign<&str>`).
    fn op_rhs_by_coercion(&mut self, rhs: NodeId, tr: DefId, a: Ty, b: Ty) -> Option<Ty> {
        let tcx = self.tcx;
        // (A function item or closure is taken for a pointer: `S[bar]` of `Index<fn()>`.)
        if !matches!(tcx.kind(self.norm(b)), TyKind::Ref(..) | TyKind::FnDef(..) | TyKind::Closure(..)) {
            return None;
        }
        let p = self.probe();
        let v = self.infer.fresh();
        let want = match self.select(a, tr, &[v], 0) {
            super::traits::Select::Yes(super::traits::Source::Impl(..)) => self.infer.resolve(v),
            _ => {
                self.rollback(p);
                return None;
            }
        };
        if !matches!(tcx.kind(want), TyKind::Ref(..) | TyKind::FnPtr(..)) || tcx.has_infer(want) {
            self.rollback(p);
            return None;
        }
        self.coerce(rhs, b, want).then_some(want)
    }

    fn range(&mut self, n: NodeId, kids: &[NodeId]) -> Ty {
        let op_at = kids.iter().position(|&c| self.ast.kind(c) == Kind::Op).unwrap_or(0);
        let inclusive = self.ast.text(kids[op_at]) == "..=";
        let start = kids[..op_at].first().copied();
        let end = kids.get(op_at + 1).copied();
        let elem = self.infer.fresh();
        for e in [start, end].into_iter().flatten() {
            let t = self.expr(e, Some(elem));
            self.coerce(e, t, elem);
        }
        let name = match (start.is_some(), end.is_some(), inclusive) {
            (true, true, false) => "Range",
            (true, false, _) => "RangeFrom",
            (false, true, false) => "RangeTo",
            (false, false, _) => "RangeFull",
            (true, true, true) => "RangeInclusive",
            (false, true, true) => "RangeToInclusive",
        };
        let args = if name == "RangeFull" { vec![] } else { vec![elem] };
        self.lang_adt(name, args).unwrap_or_else(|| self.err(n, ErrorKind::RangeTypeNotFound))
    }

    /// What the expected result of a call says its arguments are
    /// (`Vec<Box<dyn Shape>>` from `vec![...]` makes its array's elements
    /// `Box<dyn Shape>`, a `usize` from `fold(0, ..)` its accumulator a
    /// `usize`): hints only.
    fn argument_hints(&mut self, inputs: &[Ty], output: Ty, expect: Option<Ty>) -> Option<Vec<Ty>> {
        let e = expect?;
        let tcx = self.tcx;
        let p = self.probe();
        let hints = self.infer.unify(output, e).then(|| {
            // (An unsized one is no hint: a parameter is `Sized`, `Box::new(x)` as a `Box<[T]>` makes `x` an array.
            // But a `dyn Fn` still says what a closure there takes.)
            inputs
                .iter()
                .map(|&t| {
                    let r = self.infer.resolve(t);
                    if !matches!(tcx.kind(r), TyKind::Dyn(_)) && super::wf::is_unsized(tcx, &self.env, self.owner, r, 0) || !tcx.has_infer(r) && !tcx.has_error(r) && super::wf::violations(tcx, &self.env, self.owner, r) > 0 { t } else { r }
                })
                .collect::<Vec<Ty>>()
        });
        self.rollback(p);
        hints
    }

    fn check_args(&mut self, n: NodeId, args: &[NodeId], inputs: &[Ty]) {
        self.check_args_hinted(n, args, inputs, None);
    }

    /// `check_args`, each argument checked against `hints` (what the
    /// expected result says it should be) where given, then coerced to its
    /// parameter's type.
    fn check_args_hinted(&mut self, n: NodeId, args: &[NodeId], inputs: &[Ty], hints: Option<&[Ty]>) {
        let inputs: Vec<Ty> = inputs.iter().map(|&t| self.norm(t)).collect();
        let inputs = &inputs[..];
        let before = self.located.len();
        let wrong_count = args.len() != inputs.len();
        if wrong_count {
            // (A closure called, whether it is a local or written there, not a `fn` pointer.)
            let local = self.ast.kind(n) == Kind::Call
                && self.ast.children(n).first().is_some_and(|&c| {
                    let mut c = c;
                    while self.ast.kind(c) == Kind::Paren {
                        c = *self.ast.children(c).last().unwrap();
                    }
                    self.types.get(&c).is_some_and(|&t| matches!(self.tcx.kind(self.infer.shallow(t)), TyKind::Closure(..) | TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Dyn(_) | TyKind::Adt(..)))
                });
            self.err(n, if local || self.splatted { ErrorKind::ClosureArgCount } else { ErrorKind::WrongArgCount });
        }
        self.check_each_arg(args, inputs, hints);
        // What the arguments say settles the bounds waiting on them, as rustc does before the result is coerced to what is expected
        // (`Vec::from([foo])`: `Vec<fn() {foo}>`, not what the `let` says).
        if !self.pending_traits.is_empty() && self.ast.kind(n) == Kind::Call && hints.is_some() {
            self.oblig().select_where_possible();
        }
        self.pass_constructors(n, args, inputs);
        // As rustc reports them: with the wrong number of arguments, only
        // that (E0061); two or more arguments of the wrong type, one error
        // for the call. (Each is still counted; errors inside an argument
        // are kept.)
        let mismatched: Vec<usize> = (before..self.located.len())
            .filter(|&i| self.located[i].1 == ErrorKind::MismatchedTypes && args.contains(&self.located[i].0))
            .collect();
        if wrong_count || mismatched.len() > 1 {
            for &i in mismatched.iter().rev() {
                self.located.remove(i);
            }
            if !wrong_count {
                self.located.push((n, ErrorKind::MismatchedTypes));
            }
        }
    }

    /// A constructor passed to be called (`map(W)`) needs its type's
    /// bounds of the call too, not only where it is named.
    fn pass_constructors(&mut self, call: NodeId, args: &[NodeId], inputs: &[Ty]) {
        let tcx = self.tcx;
        for (&a, &want) in args.iter().zip(inputs) {
            let Some(&t) = self.types.get(&a) else { continue };
            let TyKind::FnDef(d, l) = tcx.kind(self.infer.shallow(t)) else { continue };
            if matches!(tcx.kind(self.infer.shallow(want)), TyKind::FnPtr(_)) {
                continue;
            }
            match self.r.defs[d.0 as usize].kind {
                DefKind::Struct => self.construct(call, d, &tcx.tys(l)),
                DefKind::Variant => {
                    if let Some(e) = tcx.generics[d.0 as usize].parent {
                        self.construct(call, e, &tcx.tys(l));
                    }
                }
                _ => {}
            }
        }
    }

    /// A pointer (`&`, `Box`) to a `dyn`, slice or `str`.
    fn unsized_pointee(&self, t: Ty) -> bool {
        let tcx = self.tcx;
        let inner = match tcx.kind(self.infer.shallow(t)) {
            TyKind::Ref(_, i) => i,
            TyKind::Adt(_, a) => match tcx.tys(a).first() {
                Some(&i) => i,
                None => return false,
            },
            _ => return false,
        };
        matches!(tcx.kind(self.infer.shallow(inner)), TyKind::Dyn(_) | TyKind::Slice(_) | TyKind::Str)
    }

    fn check_each_arg(&mut self, args: &[NodeId], inputs: &[Ty], hints: Option<&[Ty]>) {
        // Closures last, so that the other arguments settle what they take.
        let mut order: Vec<usize> = (0..args.len()).filter(|&i| self.ast.kind(args[i]) != Kind::Closure).collect();
        order.extend((0..args.len()).filter(|&i| self.ast.kind(args[i]) == Kind::Closure));
        for (nth, i) in order.into_iter().enumerate() {
            let a = args[i];
            // What the bounds on earlier arguments settle (`T: Convert<?U>` with one impl)
            // is known to the later ones.
            if nth > 0 && !self.pending_traits.is_empty() && inputs.get(i).is_some_and(|&w| self.tcx.has_infer(self.infer.resolve(w))) {
                self.oblig().select_where_possible();
            }
            match inputs.get(i) {
                Some(&want) => {
                    // A hint that is only a variable (an `impl Trait` of
                    // the expected result, in the body that defines it)
                    // says less than the parameter's own type: a closure
                    // takes its signature from the `Fn` bound on that.
                    let hint = hints
                        .and_then(|h| h.get(i))
                        .copied()
                        .filter(|&h| self.infer.var_kind(self.infer.shallow(h)) != Some(VarKind::General))
                        // (A `dyn` is for a closure's signature only.)
                        .filter(|&h| self.ast.kind(a) == Kind::Closure || !matches!(self.tcx.kind(self.infer.shallow(h)), TyKind::Dyn(_)))
                        .unwrap_or(want);
                    // (A projection is worked out first: `[T; ?N]` of the
                    // argument then meets the array it is.)
                    let hint = if hint == want { self.norm(hint) } else { hint };
                    let t = self.expr(a, Some(hint));
                    // A reference parameter with a variable in it
                    // (`replace(&mut self.borrow_mut(), t)`, `&mut ?U` where
                    // the result says `?U` is `T`): the argument is coerced
                    // to the reference the hint says, if it can be.
                    if hint != want
                        && matches!(self.tcx.kind(self.infer.shallow(want)), TyKind::Ref(..))
                        && matches!(self.tcx.kind(self.infer.shallow(hint)), TyKind::Ref(..))
                        && self.tcx.has_infer(self.infer.resolve(want))
                        && !self.tcx.has_infer(self.infer.resolve(hint))
                    {
                        let p = self.probe();
                        let before = self.located.len();
                        if self.coerce(a, t, hint) && self.located.len() == before && self.infer.unify(want, hint) {
                            continue;
                        }
                        // `&(1,)` where `&(dyn Send,)` is said: a tuple is no unsizing, and the expectation is held to.
                        let tuple_dyn = matches!(self.tcx.kind(self.infer.shallow(hint)), TyKind::Ref(_, x) if matches!(self.tcx.kind(self.infer.shallow(x)), TyKind::Tuple(l) if self.tcx.tys(l).last().is_some_and(|&y| matches!(self.tcx.kind(self.infer.shallow(y)), TyKind::Dyn(_)))));
                        if tuple_dyn && self.located.len() > before {
                            self.rollback(p);
                            self.coerce(a, t, want);
                            continue;
                        }
                        self.located.truncate(before);
                        self.rollback(p);
                    }
                    // A parameter that is still a variable (`Some(run)`'s)
                    // takes the hint's type, coerced to (a function item
                    // made the pointer wanted), as rustc does.
                    // (Not an unsized one, `dyn Future` of `Box::new(async {
                    // .. })` as a `Box<dyn Future>`: no argument is that.)
                    if hint != want
                        && self.infer.var_kind(self.infer.shallow(want)).is_some()
                        // (Known, or a raw pointer to something not yet: `Some(&mut y)`
                        // as `Option<*mut ?T>`, which makes `?T` what `y` is.)
                        && (!self.tcx.has_infer(self.infer.resolve(hint))
                            || matches!(self.tcx.kind(self.infer.shallow(hint)), TyKind::Ptr(..)))
                        && !matches!(
                            self.tcx.kind(self.infer.shallow(hint)),
                            TyKind::Dyn(_) | TyKind::Slice(_) | TyKind::Str
                        )
                    {
                        let p = self.probe();
                        let before = self.located.len();
                        if self.coerce(a, t, hint) && self.infer.unify(want, hint) {
                            continue;
                        }
                        // Not coerced to a type wholly known: the argument
                        // is wrong, and the parameter is still that type,
                        // so that the call's result is not wrong too.
                        if self.located.len() > before && !self.tcx.has_infer(self.infer.resolve(hint)) {
                            self.infer.unify(want, hint);
                            continue;
                        }
                        self.rollback(p);
                    }
                    // The result's expectation reaches the argument as the type
                    // it is first coerced to (`Box<dyn Send>` into `id(Box::new(1))`
                    // makes the argument a `Box<dyn Send>`, and the parameter's
                    // `T` the `dyn Send`, which is not `Sized`).
                    if let Some(h) = hints.and_then(|h| h.get(i)).copied()
                        && h != want
                        && self.tcx.has_infer(self.infer.resolve(want))
                        && self.unsized_pointee(h)
                    {
                        let p = self.probe();
                        let before = self.located.len();
                        if self.coerce(a, t, h) && self.located.len() == before && self.infer.unify(want, h) {
                            continue;
                        }
                        self.located.truncate(before);
                        self.rollback(p);
                    }
                    // (An argument that is already an error leaves a parameter still a
                    // variable alone: the call's result is not an error too.)
                    if self.tcx.kind(self.infer.shallow(t)) == TyKind::Error && self.infer.var_kind(self.infer.shallow(want)).is_some() {
                        continue;
                    }
                    self.coerce(a, t, want);
                }
                None => {
                    self.expr(a, None);
                }
            }
        }
    }

    /// The call a `reuse` stands for: `target(expr, params..)`, the first
    /// argument being the block of the `reuse` if it has one (a method
    /// call on it, with the receiver adjusted, where the path names a
    /// method unqualified).
    fn delegation(&mut self, owner: DefId, item: NodeId) {
        let mark = self.located.len();
        let tcx = self.tcx;
        let ast = self.ast;
        let deleg = if ast.kind(item) == Kind::Delegation {
            item
        } else {
            let holds = |n: NodeId| {
                ast.children(n).iter().any(|&g| ast.kind(g) == Kind::UseGroup && ast.children(g).contains(&item))
            };
            match (0..ast.nodes.len() as u32).map(NodeId).find(|&n| ast.kind(n) == Kind::Delegation && holds(n)) {
                Some(n) => n,
                None => return,
            }
        };
        let Some(path) = ast.child(item, Kind::Path) else { return };
        // (A function of a glob: its target is named by the trait, not by a path.)
        if ast.child(item, Kind::UseGlob).is_some() {
            return;
        }
        let block = ast.child(deleg, Kind::Block);
        let qself_of = |p: NodeId| ast.child(p, Kind::QSelf);
        let qself = qself_of(path).or_else(|| ast.child(deleg, Kind::Path).and_then(qself_of));
        // A trait impl's function is the trait's own, of that name.
        let in_impl = self.r.defs[owner.0 as usize].kind == DefKind::Impl;
        let trait_fn: Option<(&'a Ast<'s>, NodeId)> = if in_impl {
            let name = ast
                .child(item, Kind::Rename)
                .or_else(|| ast.child(deleg, Kind::Rename))
                .and_then(|r| ast.child(r, Kind::Name))
                .or_else(|| {
                    let p = ast.child(item, Kind::Path)?;
                    let seg = ast.children(p).iter().rev().find(|&&c| ast.kind(c) == Kind::Segment)?;
                    ast.child(*seg, Kind::Name)
                })
                .map(|n| ast.token(n).ident_name());
            tcx.impl_index.get(&owner).map(|&n| &tcx.impls[n]).and_then(|i| i.trait_ref.as_ref()).zip(name).and_then(|(t, name)| {
                let td = &self.r.defs[t.def.0 as usize];
                let o: &'a Ast<'s> = self.env.ast(td.krate, td.file);
                let f = o.children(td.node).iter().copied().find(|&m| {
                    o.kind(m) == Kind::Fn && o.child(m, Kind::Name).is_some_and(|x| o.token(x).ident_name() == name)
                })?;
                Some((o, f))
            })
        } else {
            None
        };
        // `self` in the block: the impl's type, or the trait's `Self`.
        // (Not the generics' parent: a `reuse` has the target's.)
        let parent = if self.r.defs[owner.0 as usize].kind == DefKind::Impl {
            Some(owner)
        } else {
            self.r.defs[owner.0 as usize].parent.and_then(|m| self.r.modules[m.0 as usize].def)
        };
        let self_ty = parent.and_then(|p| match self.r.defs[p.0 as usize].kind {
            DefKind::Impl => {
                let def = &self.r.defs[p.0 as usize];
                tcx.self_ty.get(&(def.krate, def.file, def.node)).copied()
            }
            DefKind::Trait => tcx.all_params(p).first().map(|&s| tcx.mk(TyKind::Param(s))),
            _ => None,
        });
        // (`&self`, `&mut self` or `self`, as the trait's function has it.)
        let receiver = |this: &mut Self, st: Ty| -> Ty {
            match trait_fn.and_then(|(o, f)| o.child(f, Kind::Params).and_then(|p| o.child(p, Kind::SelfParam)).map(|s| (o, s))) {
                Some((o, s)) if o.children(s).iter().any(|&c| o.kind(c) == Kind::Op && o.token(c).0 == "&") => {
                    let m = if o.children(s).iter().any(|&c| o.kind(c) == Kind::Keyword && o.token(c).0 == "mut") { Mutbl::Mut } else { Mutbl::Not };
                    this.mk(TyKind::Ref(m, st))
                }
                _ => st,
            }
        };
        let self_ty = self_ty.map(|t| if in_impl { receiver(self, t) } else { t });
        // (No `self` to name, in a free function: the resolver has said so.)
        if self_ty.is_some() || block.is_some() {
            self.types.insert(deleg, self_ty.unwrap_or_else(|| tcx.error()));
        }
        // (A block that names what is not found: the call is not judged.)
        if let Some(b) = block
            && self.names_lost(b)
        {
            self.delegated_block(b, None, mark);
            return;
        }
        // (A path that did not resolve is said so by the resolver, or by
        // the check of a type's associated function.)
        if !matches!(self.res(path), Some(Res::Def(_))) && ast.child(path, Kind::QSelf).is_none() {
            // (A function of no parameters: the trait's `&self` is missing.)
            if let Some((o, f)) = trait_fn
                && o.child(f, Kind::Params).is_some_and(|p| o.child(p, Kind::SelfParam).is_some())
            {
                self.err(item, ErrorKind::SelfOnlyInTrait);
            }
            // (The block is still the body of the function, of `fn()`.)
            if let Some(b) = block {
                // (Of a target not found, the block's `self` is not known.)
                self.types.insert(deleg, tcx.error());
                self.delegated_block(b, None, mark);
            }
            return;
        }
        let callee = self.path_value(item, path);
        let TyKind::FnDef(d, l) = tcx.kind(callee) else {
            // A target not found gives a function of no parameters: the trait's `&self` is missing.
            if tcx.kind(callee) == TyKind::Error
                && let Some((o, f)) = trait_fn
                && o.child(f, Kind::Params).is_some_and(|p| o.child(p, Kind::SelfParam).is_some())
            {
                self.err(item, ErrorKind::SelfOnlyInTrait);
            }
            return;
        };
        let args = tcx.tys(l);
        // The parameters of the function a `reuse` defines are the target's.
        if let Some(m) = tcx.reuse_args.get(&owner)
            && m.len() == args.len()
        {
            // (With a block, `Self` of the target is what the block is, not the impl's type.)
            let skip = usize::from(block.is_some() && self.r.defs[owner.0 as usize].parent.is_some_and(|mo| self.r.modules[mo.0 as usize].def.is_some_and(|p| self.r.defs[p.0 as usize].kind == DefKind::Impl)));
            for (&a, &b) in args.iter().zip(m.iter()).skip(skip) {
                self.infer.unify(a, b);
            }
            // What the trait's `where` clauses on `Self` ask of the arguments.
            if let Some(trd) = tcx.generics[d.0 as usize].parent
                && let Some(def) = tcx.traits.get(&trd)
            {
                let tparams = tcx.all_params(trd);
                let n = tparams.len().min(args.len());
                let self_param = tparams.first().map(|&p| tcx.mk(TyKind::Param(p)));
                let from_where: Vec<crate::ty::TraitRef> = tcx.predicates[trd.0 as usize]
                    .iter()
                    .filter_map(|p| match p {
                        Pred::Trait(t, r) if Some(*t) == self_param && r.def != trd => Some(r.clone()),
                        _ => None,
                    })
                    .collect();
                // (Only where the type has the trait: else that is what is said.)
                let has_trait = {
                    let st = self.infer.shallow(args[0]);
                    match tcx.kind(st) {
                        TyKind::Adt(a, _) => tcx.impls.iter().any(|i| i.trait_ref.as_ref().is_some_and(|t| t.def == trd) && matches!(tcx.kind(i.self_ty), TyKind::Adt(b, _) if b == a)),
                        _ => true,
                    }
                };
                for sup in def.supertraits.iter().cloned().chain(from_where).filter(|_| has_trait) {
                    let targs: Vec<Ty> = tcx.tys(sup.args).into_iter().map(|x| subst(tcx, x, &tparams[..n], &args[..n])).collect();
                    self.oblig().require(path, args[0], sup.def, targs);
                }
            }
        }
        let in_trait = tcx.generics[d.0 as usize].parent.is_some_and(|p| self.r.defs[p.0 as usize].kind == DefKind::Trait);
        if let Some(q) = qself
            && in_trait
            && let Some(&st) = ast.children(q).first()
            && ast.child(path, Kind::QSelf).is_none()
        {
            let st = self.written_ty(st);
            if let Some(&a) = args.first() {
                self.infer.unify(a, st);
            }
            // (`<T as Tr>::{..}`: the bound of the trait on `T`.)
            if let Some(trd) = tcx.generics[d.0 as usize].parent
                && tcx.all_params(trd).len() == 1
                && !tcx.has_error(st)
            {
                self.oblig().require(item, st, trd, Vec::new());
            }
        }
        let Some((inputs, _)) = self.callable_sig(d, l) else { return };
        // A trait impl's function takes its trait's parameters, which the
        // target gets as they are: `Self` is the impl's type.
        // (With a different number of parameters, that is all there is to say.)
        if let Some((o, f)) = trait_fn
            && let Some(p) = o.child(f, Kind::Params)
            && o.children(p).iter().filter(|&&c| matches!(o.kind(c), Kind::Param | Kind::SelfParam)).count() != inputs.len()
        {
            return;
        }
        if block.is_none()
            && in_impl
            && let (Some(st), Some(&first)) = (self_ty, inputs.first())
        {
            let def = &self.r.defs[d.0 as usize];
            let target = self.env.ast(def.krate, def.file);
            if def.kind == DefKind::AssocFn && target.child(def.node, Kind::Params).is_some_and(|p| target.child(p, Kind::SelfParam).is_some()) {
                let first = self.norm(first);
                self.coerce(path, st, first);
            }
        }
        let (Some(b), Some(&first)) = (block, inputs.first()) else { return };
        let want = self.norm(first);
        let def = &self.r.defs[d.0 as usize];
        let target = self.env.ast(def.krate, def.file);
        let method = def.kind == DefKind::AssocFn
            && target.child(def.node, Kind::Params).is_some_and(|p| target.child(p, Kind::SelfParam).is_some());
        // (Of a target without a `self`, the block's `self` is the first parameter, as it is.)
        // (In a trait's impl, it is the receiver the trait's function has.)
        if !method && !trait_fn.is_some_and(|(o, f)| o.child(f, Kind::Params).is_some_and(|p| o.child(p, Kind::SelfParam).is_some())) {
            self.types.insert(deleg, want);
        }
        let Some(got) = self.delegated_block(b, Some(want), mark) else { return };
        // A block that is not the trait's `Self` but derefs to one (`Box<F>`
        // for `F: Trait`) is taken through the derefs.
        let got = if method
            && qself.is_none()
            && let Some(trd) = tcx.generics[d.0 as usize].parent.filter(|p| self.r.defs[p.0 as usize].kind == DefKind::Trait)
            && !matches!(tcx.kind(self.infer.shallow(got)), TyKind::Ref(..) | TyKind::Infer(_) | TyKind::Error)
            && let target_self = match tcx.kind(self.infer.shallow(want)) {
                TyKind::Ref(_, x) => self.infer.shallow(x),
                _ => self.infer.shallow(want),
            }
            && self.infer.var_kind(target_self).is_some()
        {
            let n = tcx.all_params(trd).len().min(args.len());
            let targs: Vec<Ty> = args[1..n].to_vec();
            let steps = self.autoderef(got);
            let mut found = got;
            for (t, _) in steps {
                if matches!(self.select(t, trd, &targs, 0), Select::Yes(_)) {
                    found = t;
                    break;
                }
            }
            found
        } else {
            got
        };
        let g = self.infer.shallow(got);
        if method
            && let TyKind::Ref(_, inner) = tcx.kind(self.infer.shallow(want))
            && !matches!(tcx.kind(g), TyKind::Ref(..))
        {
            if qself.is_none() {
                self.infer.unify(inner, got);
            } else {
                self.coerce(b, got, inner);
            }
            return;
        }
        self.coerce(b, got, want);
    }

    /// Of `reuse impl Tr for W`: each function of `Tr` that returns a type
    /// with `Self` inside (not `Self` itself) has `R<W>: From<W>` asked.
    fn reuse_impl_outputs(&mut self, owner: DefId, item: NodeId) {
        let tcx = self.tcx;
        let Some(imp) = tcx.impl_index.get(&owner).map(|&n| &tcx.impls[n]) else { return };
        let Some(tr) = imp.trait_ref.as_ref().map(|t| t.def) else { return };
        let me = imp.self_ty;
        if tcx.has_error(me) || tcx.has_infer(me) {
            return;
        }
        let Some(from) = tcx.lang.get("from").and_then(|f| tcx.generics[f.0 as usize].parent) else { return };
        let params = tcx.all_params(tr);
        let [self_param] = params[..] else { return };
        let fns: Vec<DefId> = (0..self.r.defs.len() as u32)
            .map(DefId)
            .filter(|&d| self.r.defs[d.0 as usize].kind == DefKind::AssocFn && tcx.generics[d.0 as usize].parent == Some(tr))
            .collect();
        for f in fns {
            let Some(sig) = tcx.fn_sig[f.0 as usize] else { continue };
            if !tcx.generics[f.0 as usize].own.is_empty() {
                continue;
            }
            let out = tcx.sig_of(sig).output;
            if matches!(tcx.kind(out), TyKind::Param(p) if p == self_param) {
                continue;
            }
            let mapped = subst(tcx, out, &[self_param], &[me]);
            if mapped == out {
                continue;
            }
            self.oblig().require(item, mapped, from, vec![me]);
        }
    }

    /// The block of a `reuse`, checked; `None` where it names what was not
    /// found (an outer item's generic or local), which is an error type: what
    /// it is said to be mismatched with, or to lack, is not said.
    fn delegated_block(&mut self, b: NodeId, want: Option<Ty>, mark: usize) -> Option<Ty> {
        let got = self.expr(b, want);
        let lost = self.names_lost(b);
        if lost {
            for (n, why) in self.located.drain(mark..).collect::<Vec<_>>() {
                self.reported.remove(&n);
                if let Some(c) = self.errors.get_mut(&why) {
                    *c = c.saturating_sub(1);
                }
            }
            return None;
        }
        Some(got)
    }

    /// Whether a path in `b` did not resolve (the resolver has said so).
    fn names_lost(&self, b: NodeId) -> bool {
        let ast = self.ast;
        let mut stack = vec![b];
        while let Some(n) = stack.pop() {
            if ast.kind(n) == Kind::PathExpr && ast.child(n, Kind::Path).is_some_and(|p| self.res(p).is_none()) {
                return true;
            }
            stack.extend_from_slice(ast.children(n));
        }
        false
    }

    fn call(&mut self, n: NodeId, kids: &[NodeId], expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let mut c = kids[0];
        while self.ast.kind(c) == Kind::Paren {
            c = *self.ast.children(c).last().unwrap();
        }
        self.callee = Some(c);
        self.called_paths.insert(c);
        let callee = self.expr(kids[0], None);
        self.callee = None;
        let args = self.kids(kids[1]);
        let s = self.norm(callee);
        let sig = match tcx.kind(s) {
            TyKind::FnDef(d, l) => self.callable_sig(d, l),
            TyKind::FnPtr(sig) | TyKind::Closure(_, sig, _) => {
                let sig = tcx.sig_of(sig);
                Some((tcx.tys(sig.inputs).to_vec(), sig.output))
            }
            TyKind::Ref(_, x) => match tcx.kind(self.infer.shallow(x)) {
                TyKind::FnPtr(sig) | TyKind::Closure(_, sig, _) => {
                    let sig = tcx.sig_of(sig);
                    Some((tcx.tys(sig.inputs).to_vec(), sig.output))
                }
                _ => None,
            },
            _ => None,
        };
        let sig = match sig {
            Some(x) => Some(x),
            None if self.infer.var_kind(s).is_none() => self.call_fn_traits(n, s, args.len()).or_else(|| {
                // Through `Deref` (`Box<dyn Fn()>`, `impl Deref<Target =
                // fn()>`): the first type on the way that can be called.
                let steps = self.autoderef(s);
                steps.into_iter().skip(1).find_map(|(t, _)| {
                    let t = self.norm(t);
                    match tcx.kind(t) {
                        TyKind::FnDef(d, l) => self.callable_sig(d, l),
                        TyKind::FnPtr(sig) | TyKind::Closure(_, sig, _) => {
                            let sig = tcx.sig_of(sig);
                            Some((tcx.tys(sig.inputs).to_vec(), sig.output))
                        }
                        _ if self.infer.var_kind(t).is_none() => self.call_fn_traits(n, t, args.len()),
                        _ => None,
                    }
                })
            }),
            None => None,
        };
        if let TyKind::FnDef(d, l) = tcx.kind(s) {
            let adt = match self.r.defs[d.0 as usize].kind {
                DefKind::Struct => Some(d),
                DefKind::Variant => tcx.generics[d.0 as usize].parent,
                _ => None,
            };
            if let Some(adt) = adt {
                let fields = tcx.adts.get(&adt).and_then(|a| a.variants.iter().find(|v| adt == d || v.def == Some(d)));
                let given: Vec<(Ty, NodeId)> = fields.into_iter().flat_map(|v| v.fields.iter().map(|f| f.ty).zip(args.iter().copied())).collect();
                self.construct_from(adt, &tcx.tys(l), &given);
            }
        }
        match sig {
            Some((inputs, output)) => {
                let variadic = matches!(tcx.kind(s), TyKind::FnDef(d, _) if tcx.fn_sig[d.0 as usize].is_some_and(|x| tcx.sig_of(x).variadic));
                if variadic && args.len() >= inputs.len() {
                    for (i, &a) in args.iter().enumerate() {
                        let t = self.expr(a, inputs.get(i).copied());
                        if let Some(&w) = inputs.get(i) {
                            self.coerce(a, t, w);
                        }
                    }
                } else {
                    // `#[rustc_splat]`: the tuple parameter is spread into arguments.
                    let mut inputs = inputs;
                    let splat = match tcx.kind(s) {
                        TyKind::FnDef(d, _) => tcx.fn_sig[d.0 as usize].and_then(|x| tcx.sig_of(x).splat),
                        _ => None,
                    };
                    // (A tuple not yet known is as long as the call is.)
                    if let Some(i) = splat
                        && let Some(&t) = inputs.get(i as usize)
                        && self.infer.var_kind(self.infer.shallow(t)) == Some(VarKind::General)
                    {
                        let fresh: Vec<Ty> = (0..args.len().saturating_sub(inputs.len() - 1)).map(|_| self.infer.fresh()).collect();
                        let tup = self.mk(TyKind::Tuple(tcx.list(fresh)));
                        self.infer.unify(t, tup);
                    }
                    // A generic function's `T` made a type that is no tuple: said where it is declared.
                    if let Some(i) = splat
                        && let Some(&t) = inputs.get(i as usize)
                        && matches!(tcx.kind(self.infer.shallow(t)), TyKind::Adt(..) | TyKind::Bool | TyKind::Char | TyKind::Str | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Ref(..) | TyKind::Array(..) | TyKind::Slice(_))
                        && let TyKind::FnDef(d, _) = tcx.kind(s)
                    {
                        let def = &self.r.defs[d.0 as usize];
                        let a = self.env.ast(def.krate, def.file);
                        if let Some(p) = a.child(def.node, Kind::Params).and_then(|ps| a.children(ps).iter().copied().filter(|&c| matches!(a.kind(c), Kind::Param | Kind::SelfParam)).nth(i as usize)) {
                            let already = tcx.unfound.lock().unwrap().iter().any(|u| u.0 == def.krate && u.1 == def.file && u.2 == p);
                            if !already {
                                tcx.unfound.lock().unwrap().push((def.krate, def.file, p, ErrorKind::TraitNotImplemented));
                            }
                        }
                    }
                    if let Some(i) = splat
                        && let Some(&t) = inputs.get(i as usize)
                        && let TyKind::Tuple(l) = tcx.kind(self.infer.shallow(t))
                    {
                        let elems = tcx.tys(l);
                        inputs.splice(i as usize..=i as usize, elems);
                        self.splatted = true;
                    }
                    let hints = self.argument_hints(&inputs, output, expect);
                    self.check_args_hinted(n, &args, &inputs, hints.as_deref());
                    self.splatted = false;
                }
                output
            }
            None => {
                for &a in &args {
                    self.expr(a, None);
                }
                // A callee that is already an error has been reported.
                if matches!(tcx.kind(s), TyKind::Error) {
                    return tcx.error();
                }
                // A call of what never returns: its type is not known to be a function.
                if matches!(tcx.kind(s), TyKind::Never) && self.ast.kind(kids[0]) == Kind::Block {
                    return self.err(n, ErrorKind::TypeLeftUnknown);
                }
                self.err(n, ErrorKind::CallNotFunction)
            }
        }
    }

    /// `base.name`, through references, `Box` and `Deref`; the
    /// dereferences are adjustments of `base_node`.
    fn field(&mut self, n: NodeId, base_node: NodeId, base: Ty, name: &str) -> Ty {
        let tcx = self.tcx;
        // A trait written where a value is wanted was said (E0423): no more of it.
        {
            let mut b = base_node;
            while self.ast.kind(b) == Kind::Paren {
                b = *self.ast.children(b).last().unwrap();
            }
            if self.ast.kind(b) == Kind::PathExpr
                && let Some(&p) = self.ast.children(b).first()
                && matches!(self.res(p), Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Trait)
            {
                return tcx.error();
            }
        }
        let steps = self.autoderef(base);
        // A field this body cannot see (`Box`'s own, outside `alloc`) is
        // passed over for one further along, if there is one.
        let mut hidden = None;
        for k in 0..steps.len() {
            let t = steps[k].0;
            match tcx.kind(t) {
                TyKind::Adt(d, l) => {
                    if let Some(adt) = tcx.adts.get(&d)
                        && adt.kind != crate::ty::AdtKind::Enum
                        && let Some(i) = adt.variants[0].fields.iter().position(|f| f.name == name)
                    {
                        if k + 1 < steps.len() && self.field_hidden(d, i) {
                            hidden.get_or_insert(k);
                            continue;
                        }
                        let ft = subst(tcx, adt.variants[0].fields[i].ty, &tcx.all_params(d), &tcx.tys(l));
                        self.adjust(base_node, Self::step_adjustments(&steps, k, None), steps[k].0);
                        return self.normalize(ft, 0);
                    }
                }
                TyKind::Tuple(l) => {
                    if let Some(x) = name.parse::<usize>().ok().filter(|_| name == "0" || !name.starts_with('0')).and_then(|i| tcx.tys(l).get(i).copied()) {
                        self.adjust(base_node, Self::step_adjustments(&steps, k, None), steps[k].0);
                        return x;
                    }
                }
                // (A number, whichever it comes to, has no fields.)
                TyKind::Infer(_) if matches!(self.infer.var_kind(steps[k].0), Some(VarKind::Int | VarKind::Float)) => return self.err(n, ErrorKind::FieldOfPrimitive),
                TyKind::Infer(_) => {
                    let at = self.local_of(base_node).unwrap_or(n);
                    return self.err(at, ErrorKind::FieldOfUnknown);
                }
                _ => {}
            }
        }
        if let Some(k) = hidden
            && let TyKind::Adt(d, l) = tcx.kind(steps[k].0)
            && let Some(f) = tcx.adts.get(&d).and_then(|a| a.variants[0].fields.iter().find(|f| f.name == name))
        {
            let ft = subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
            self.adjust(base_node, Self::step_adjustments(&steps, k, None), steps[k].0);
            return self.normalize(ft, 0);
        }
        let last = steps.last().map(|s| s.0);
        if let Some(t) = last {
            let method = head(tcx, t).and_then(|h| self.index.inherent.get(&h)).into_iter().flatten().any(|&i| {
                let def = &self.r.defs[tcx.impls[i].def.0 as usize];
                let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                // (A method, not an associated function; and one that is seen here.)
                let here = self.r.defs[self.owner.0 as usize].parent;
                ast.children(def.node).iter().any(|&m| {
                    ast.kind(m) == Kind::Fn
                        && ast.child(m, Kind::Name).is_some_and(|x| ast.token(x).ident_name() == name)
                        && ast.child(m, Kind::Params).is_some_and(|p| ast.child(p, Kind::SelfParam).is_some())
                        && (ast.child(m, Kind::Visibility).is_some()
                            || match (def.parent, here) {
                                (Some(at), Some(from)) => self.r.visible(crate::resolve::Vis::Restricted(self.r.modules[at.0 as usize].normal), from),
                                _ => true,
                            })
                })
            });
            // A method of a trait the type (or the trait object) has.
            let via_trait = !method && {
                let mut found = false;
                for (tr, item) in self.trait_candidates(name) {
                    if self.r.defs[item.0 as usize].kind != DefKind::AssocFn || !self.has_self(item) {
                        continue;
                    }
                    let p = self.probe();
                    let params = tcx.all_params(item);
                    let mut args = self.infer.instantiate(&params);
                    args[0] = t;
                    let own = tcx.generics[item.0 as usize].own.len();
                    let targs = args[1..params.len() - own].to_vec();
                    let holds = self.select(t, tr, &targs, 0).holds();
                    self.rollback(p);
                    // (`x.f::<T>` can only be a method, of whatever type.)
                    if holds && (self.ast.child(n, Kind::Segment).is_some() || matches!(tcx.kind(t), TyKind::Dyn(_) | TyKind::Param(_)) || self.in_scope(tr)) {
                        found = true;
                        break;
                    }
                }
                found
            };
            if method || via_trait {
                return self.err(n, ErrorKind::MethodAsField);
            }
            if matches!(tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char) {
                return self.err(n, ErrorKind::FieldOfPrimitive);
            }
        }
        // (Of a type with an error in it, nothing is said.)
        if steps.iter().any(|s| tcx.has_error(self.infer.resolve(s.0))) {
            return tcx.error();
        }
        self.err(n, ErrorKind::FieldNotFound)
    }

    /// Whether field `i` of struct `d` is private to a module this body is
    /// not in (or `pub(...)` within another crate).
    fn field_hidden(&self, d: DefId, i: usize) -> bool {
        let r = self.r;
        let def = &r.defs[d.0 as usize];
        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
        let Some(list) = ast.children(def.node).iter().copied().find(|&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields)) else {
            return false;
        };
        let fields: Vec<NodeId> = ast.children(list).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::FieldDef | Kind::TupleField)).collect();
        let Some(&f) = fields.get(i) else { return false };
        let here = r.defs[self.owner.0 as usize].krate;
        match ast.child(f, Kind::Visibility) {
            Some(v) if ast.child(v, Kind::Path).is_none() => false,
            Some(_) => def.krate != here,
            None => {
                let (Some(m), Some(from)) = (def.parent, r.defs[self.owner.0 as usize].parent) else { return false };
                let m = r.modules[m.0 as usize].normal;
                !r.visible(crate::resolve::Vis::Restricted(m), from)
            }
        }
    }

    /// `base[idx]`: built in for arrays, slices and `str`, else `Index`,
    /// through autoderef.
    /// The dereferences (and an array's unsizing, for `Index` on a slice)
    /// are adjustments of `base_node`; an overloaded index records
    /// `Index::index` on `n`.
    fn index(&mut self, n: NodeId, base_node: NodeId, idx_node: NodeId, base: Ty, idx: Ty) -> Ty {
        let tcx = self.tcx;
        let steps = self.autoderef(base);
        let i = self.norm(idx);
        for k in 0..steps.len() {
            let t = steps[k].0;
            match tcx.kind(t) {
                TyKind::Array(e, _) | TyKind::Slice(e) if self.infer.is_integral(i) && {
                    let usize_ = self.mk(TyKind::Uint(UintTy::Usize));
                    self.infer.unify(i, usize_)
                } => {
                    // An array's own elements, not its slice's.
                    let k = if steps[k].1 == Some(Adjust::Unsize) { k - 1 } else { k };
                    self.adjust(base_node, Self::step_adjustments(&steps, k, None), steps[k].0);
                    return e;
                }
                TyKind::Infer(_) => {
                    let at = self.local_of(base_node).unwrap_or(n);
                    return self.err(at, ErrorKind::IndexOfUnknown);
                }
                _ => {}
            }
            if let Some(tr) = self.lang("index")
                && self.select(t, tr, &[i], 0).holds()
                && let Some(out) = self.trait_item(tr, "Output", Ns::Type)
            {
                self.adjust(base_node, Self::step_adjustments(&steps, k, None), steps[k].0);
                self.record_trait_method(n, tr, "index", t, &[i]);
                return self.project_or_var(out, &[t, i]);
            }
        }
        // `v[&string]` with `Index<&str>`: the index deref-coerced.
        if let Some(tr) = self.lang("index")
            && let Some(out) = self.trait_item(tr, "Output", Ns::Type)
        {
            for k in 0..steps.len() {
                let t = steps[k].0;
                if let Some(w) = self.op_rhs_by_coercion(idx_node, tr, t, idx) {
                    self.adjust(base_node, Self::step_adjustments(&steps, k, None), steps[k].0);
                    self.record_trait_method(n, tr, "index", t, &[w]);
                    return self.project_or_var(out, &[t, w]);
                }
            }
        }
        // Something that is indexed, by another type: the bound
        // `Index<Idx>` is what is not satisfied.
        if let Some(tr) = self.lang("index") {
            for k in 0..steps.len() {
                let s = self.probe();
                let any = self.infer.fresh();
                let sel = self.select(steps[k].0, tr, &[any], 0);
                let indexed = !matches!(sel, super::traits::Select::No);
                // (One impl, of a plain index type: that is what the index is to be.)
                let only = matches!(sel, super::traits::Select::Yes(_)) && !self.tcx.has_infer(self.infer.resolve(any));
                self.rollback(s);
                if indexed && only {
                    return self.err(idx_node, ErrorKind::MismatchedTypes);
                }
                if indexed {
                    return self.err(n, ErrorKind::TraitNotImplemented);
                }
            }
        }
        // An `Index` impl for the type, whose where clauses do not hold of what was given:
        // those bounds are what is not met, and the index is not the type wanted.
        if let Some(tr) = self.lang("index") {
            for k in 0..steps.len() {
                let t = self.infer.resolve(steps[k].0);
                let TyKind::Adt(d, _) = tcx.kind(t) else { continue };
                let has_impl = tcx.impls.iter().any(|x| x.trait_ref.as_ref().is_some_and(|r| r.def == tr) && matches!(tcx.kind(x.self_ty), TyKind::Adt(e, _) if e == d));
                if has_impl {
                    self.err(n, ErrorKind::TraitNotImplemented);
                    return self.err(idx_node, ErrorKind::MismatchedTypes);
                }
            }
        }
        self.err(n, ErrorKind::IndexNotIndex)
    }

    fn struct_expr(&mut self, n: NodeId, kids: &[NodeId], expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let path = kids[0];
        // `<Foo as A>::Assoc { br: 2 }`: the struct the type is (failing
        // that, as below: `<T as Tr>::Variant { .. }`).
        // (`Self::Output { }` is one too: the associated type of `Self`.)
        // A variant of the enum `Self` is comes first: trying the path as a
        // type would report it as an associated type not found.
        let own_variant = match self.res(path) {
            Some(Res::Partial(base, 1)) if matches!(**base, Res::SelfTy(..)) && self.ast.child(path, Kind::QSelf).is_none() => {
                let name = self.last_segment_name(path);
                let base = (**base).clone();
                self.base_ty(path, &base).map(|t| self.infer.shallow(t)).is_some_and(|t| {
                    let TyKind::Adt(e, _) = tcx.kind(t) else { return false };
                    tcx.adts.get(&e).is_some_and(|a| a.kind == crate::ty::AdtKind::Enum && a.variants.iter().any(|v| v.name == name))
                })
            }
            _ => false,
        };
        let qualified = if !own_variant && matches!(self.res(path), Some(Res::Partial(base, _)) if matches!(**base, Res::SelfTy(..)) || self.ast.child(path, Kind::QSelf).is_some()) {
            let mut l = Lower {
                tcx,
                env: &self.env,
                expanding: FastSet::default(),
                impl_self: None,
                holes: true,
                k: self.k,
                file: self.file,
                owner: self.owner,
                failed: false,
            };
            let pt = l.path_ty(path);
            let pt = self.fill_holes(pt);
            let pt = self.norm(pt);
            match tcx.kind(pt) {
                TyKind::Adt(a, _) => tcx.adts.get(&a).and_then(|x| x.variants.first().cloned()).map(|v| (pt, Some(v))),
                _ => None,
            }
        } else {
            None
        };
        let (adt_ty, variant) = if let Some(q) = qualified {
            q
        } else {
            match self.res(path) {
                Some(Res::Def(d)) => {
                    let d = *d;
                    match self.r.defs[d.0 as usize].kind {
                        DefKind::Struct | DefKind::Union => {
                            let args = self.item_args(d, path);
                            (
                                self.mk(TyKind::Adt(d, tcx.list(args))),
                                tcx.adts.get(&d).and_then(|a| a.variants.first().cloned()),
                            )
                        }
                        DefKind::Variant => {
                            let args = self.item_args(d, path);
                            let e = tcx.generics[d.0 as usize].parent;
                            let v = e
                                .and_then(|e| tcx.adts.get(&e))
                                .and_then(|a| a.variants.iter().find(|v| v.def == Some(d)).cloned());
                            match e {
                                Some(e) => (self.mk(TyKind::Adt(e, tcx.list(args))), v),
                                None => (self.tcx.error(), None),
                            }
                        }
                        DefKind::TypeAlias => match tcx.type_of(d) {
                            Some(t) => {
                                let all = tcx.all_params(d);
                                // (Those written, `Mapped::<()>`, or to be found.)
                                let written = has_projection_ty(tcx, t).then(|| self.item_args(d, path));
                                let args = written.filter(|a| a.len() == all.len()).unwrap_or_else(|| self.infer.instantiate(&all));
                                let t = subst(tcx, t, &all, &args);
                                // (`type Mapped<T> = <T as Tr>::Out;`)
                                let t = if has_projection_ty(tcx, t) { self.normalize(t, 0) } else { t };
                                let v = match tcx.kind(t) {
                                    TyKind::Adt(a, _) => tcx.adts.get(&a).and_then(|x| x.variants.first().cloned()),
                                    _ => None,
                                };
                                (t, v)
                            }
                            None => (self.tcx.error(), None),
                        },
                        _ => (self.tcx.error(), None),
                    }
                }
                Some(Res::SelfTy(f, s)) => match tcx.self_ty.get(&(self.k, *f, *s)) {
                    Some(&t) => {
                        let v = match tcx.kind(t) {
                            TyKind::Adt(a, _) => tcx.adts.get(&a).and_then(|x| x.variants.first().cloned()),
                            _ => None,
                        };
                        (t, v)
                    }
                    None => (self.tcx.error(), None),
                },
                Some(Res::Partial(base, 1)) => {
                    // `Self::Variant { .. }` and `Alias::Variant { .. }`.
                    let name = self.last_segment_name(path);
                    let base = (**base).clone();
                    match self.base_ty(path, &base).map(|t| self.infer.shallow(t)).map(|t| (t, tcx.kind(t))) {
                        Some((t, TyKind::Adt(e, _))) => {
                            let v = tcx.adts.get(&e).and_then(|a| a.variants.iter().find(|v| v.name == name).cloned());
                            (t, v)
                        }
                        _ => (self.tcx.error(), None),
                    }
                }
                _ => (self.tcx.error(), None),
            }
        };
        let (d, args) = match tcx.kind(adt_ty) {
            TyKind::Adt(d, l) => (Some(d), tcx.tys(l).to_vec()),
            _ => (None, Vec::new()),
        };
        // What the type expected says of the arguments: a hint for the fields (`Struct { field: &[1] }` as `Struct<&[u8]>`).
        let hint_args: Option<Vec<Ty>> = match (d, expect) {
            (Some(d), Some(e)) if matches!(tcx.kind(self.infer.shallow(e)), TyKind::Adt(d2, _) if d2 == d) => {
                let p = self.probe();
                let got = self.infer.unify(adt_ty, e).then(|| args.iter().map(|&a| self.infer.resolve(a)).collect::<Vec<Ty>>());
                self.rollback(p);
                got.filter(|v| v.iter().all(|&a| !tcx.has_infer(a) && !tcx.has_error(a)))
            }
            _ => None,
        };
        if let Some(d) = d {
            let given: Vec<(Ty, NodeId)> = kids[1..]
                .iter()
                .filter(|&&f| self.ast.kind(f) == Kind::FieldInit)
                .filter_map(|&f| {
                    let fk = self.kids(f);
                    let name = self.ast.token(fk[0]).0;
                    let field = variant.as_ref()?.fields.iter().find(|x| x.name == name)?;
                    Some((field.ty, *fk.last()?))
                })
                .collect();
            if !self.construct_from(d, &args, &given) {
                self.construct(path, d, &args);
            }
        }
        for &f in &kids[1..] {
            let fk = self.kids(f);
            match self.ast.kind(f) {
                Kind::FieldInit => {
                    let name = self.ast.token(fk[0]).0;
                    let want = variant.as_ref().and_then(|v| v.fields.iter().find(|x| x.name == name)).map(|x| {
                        let params = d.map(|d| tcx.all_params(d)).unwrap_or_default();
                        subst(tcx, x.ty, &params, &args)
                    });
                    // (A field declared through a projection: what it is.)
                    let want = want.map(|w| if has_projection_ty(tcx, w) { self.normalize(w, 0) } else { w });
                    // (A type alias `impl Trait` this body defines is its hidden type's variable.)
                    let want = want.map(|w| if has_opaque(tcx, w) { self.reveal_defined(w) } else { w });
                    let value = fk.get(1).copied();
                    match (value, want) {
                        (Some(v), Some(w)) => {
                            let hint = hint_args.as_ref().and_then(|ha| {
                                let x = variant.as_ref()?.fields.iter().find(|x| x.name == name)?;
                                let params = d.map(|d| tcx.all_params(d)).unwrap_or_default();
                                let h = subst(tcx, x.ty, &params, ha);
                                (h != w && tcx.has_infer(self.infer.resolve(w)) && !super::wf::is_unsized(tcx, &self.env, self.owner, h, 0)).then_some(h)
                            });
                            if let Some(h) = hint {
                                let p = self.probe();
                                let before = self.located.len();
                                let t = self.expr(v, Some(h));
                                if self.coerce(v, t, h) && self.located.len() == before && self.infer.unify(w, h) {
                                    continue;
                                }
                                self.located.truncate(before);
                                self.rollback(p);
                            }
                            let t = self.expr(v, Some(w));
                            self.coerce(v, t, w);
                        }
                        (Some(v), None) => {
                            self.expr(v, None);
                        }
                        // `S { a }`: the local `a`.
                        (None, Some(w)) => {
                            if let Some(res) = self.r.res_of(self.k as usize, self.file as usize, fk[0])
                                && let Res::Local(p) = res
                                && let Some(&t) = self.types.get(p)
                            {
                                self.coerce(fk[0], t, w);
                            } else if !matches!(self.r.res_of(self.k as usize, self.file as usize, fk[0]), Some(Res::Local(_))) {
                                // A function or constant by that name.
                                let t = self.path_value(fk[0], fk[0]);
                                self.types.insert(fk[0], t);
                                self.coerce(fk[0], t, w);
                            }
                        }
                        (None, None) => {}
                    }
                }
                Kind::StructBase => {
                    if let Some(&b) = fk.first() {
                        let t = self.expr(b, Some(adt_ty));
                        // `..base` of the same struct with other arguments: the fields not
                        // written must be of the same type in both.
                        let st = self.infer.shallow(t);
                        let changing = match (tcx.kind(st), d, variant.as_ref()) {
                            (TyKind::Adt(d2, l2), Some(d), Some(v)) if d2 == d && tcx.adts.get(&d).is_some_and(|a| a.variants.len() == 1) => {
                                let args2 = tcx.tys(l2).to_vec();
                                let params = tcx.all_params(d);
                                let written: Vec<&str> = kids[1..].iter().filter(|&&x| self.ast.kind(x) == Kind::FieldInit).map(|&x| self.ast.token(self.kids(x)[0]).0).collect();
                                let mut ok = true;
                                if args2.len() == params.len() && args2.len() == args.len() {
                                    // Other arguments than the struct's own are gated.
                                    let (r1, r2): (Vec<Ty>, Vec<Ty>) = (args.iter().map(|&t| self.infer.resolve(t)).collect(), args2.iter().map(|&t| self.infer.resolve(t)).collect());
                                    if !self.type_changing_struct_update && r1 != r2 && !r1.iter().chain(r2.iter()).any(|&t| tcx.has_infer(t)) {
                                        self.err(kids[0], ErrorKind::Unstable);
                                        ok = false;
                                    }
                                    for fld in v.fields.iter().filter(|x| !written.contains(&x.name)) {
                                        let (a1, a2) = (subst(tcx, fld.ty, &params, &args), subst(tcx, fld.ty, &params, &args2));
                                        let (a1, a2) = (self.norm(a1), self.norm(a2));
                                        if !self.infer.unify(a1, a2) {
                                            ok = false;
                                        }
                                    }
                                    Some(ok)
                                } else {
                                    None
                                }
                            }
                            _ => None,
                        };
                        match changing {
                            Some(true) => {}
                            Some(false) => {
                                self.err(b, ErrorKind::MismatchedTypes);
                            }
                            None => {
                                self.coerce(b, t, adt_ty);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if variant.is_none() {
            // `Enum::Missing { .. }`: no such variant.
            let of = match self.res(kids[0]) {
                Some(Res::Partial(base, 1)) => match **base {
                    Res::Def(d) => Some(self.r.defs[d.0 as usize].kind),
                    _ => None,
                },
                _ => None,
            };
            // (A `Self` whose type was not found is said so where it is written.)
            if let Some(&Res::SelfTy(f, sn)) = self.res(kids[0])
                && tcx.self_ty.get(&(self.k, f, sn)).is_some_and(|&t| tcx.has_error(t))
            {
                return tcx.error();
            }
            // (`Struct::Missing { }`: no associated type of a struct.)
            return self.err(
                n,
                match of {
                    Some(DefKind::Enum) => ErrorKind::AssocItemNotFound,
                    Some(DefKind::Struct) => ErrorKind::AmbiguousAssoc,
                    _ => ErrorKind::StructLiteralOfNonStruct,
                },
            );
        }
        adt_ty
    }

    /// What `for` gets from iterating a value: `IntoIterator::Item`.
    /// What `for await` over `t` gives: the `Item` of its `IntoAsyncIterator`
    /// (recording the `into_async_iter` call it makes).
    fn async_iter_item(&mut self, n: NodeId, src: NodeId, t: Ty) -> Ty {
        let s = self.norm(t);
        if self.tcx.kind(s) == TyKind::Error {
            return self.tcx.error();
        }
        let Some(tr) = self.lang("into_async_iter_into_iter").and_then(|m| self.trait_of(m)) else { return self.err(src, ErrorKind::NotIntoIterator) };
        self.oblig().require(src, s, tr, Vec::new());
        self.implicit.remove(&n);
        self.implicit_call(n, tr, "into_async_iter", vec![s]);
        match self.trait_item(tr, "Item", Ns::Type) {
            Some(item) => self.project_or_var(item, &[s]),
            None => self.err(src, ErrorKind::NotIntoIterator),
        }
    }

    fn iter_item(&mut self, n: NodeId, t: Ty) -> Ty {
        let tcx = self.tcx;
        // (What is iterated may wait on a projection: `a.zip(b)` of a
        // generic `b` is `Zip<A, B::IntoIter>`.)
        if !self.pending.is_empty() && tcx.has_infer(self.infer.resolve(t)) {
            self.oblig().select_where_possible();
        }
        let s = self.norm(t);
        // What is already wrong is iterated to no known item.
        if tcx.kind(s) == TyKind::Error {
            return tcx.error();
        }
        if let Some(tr) = self.lang("into_iter").and_then(|m| self.trait_of(m)) {
            self.oblig().require(n, s, tr, Vec::new());
        }
        if let Some(item) = self.iterated_item(s) {
            return item;
        }
        match tcx.kind(s) {
            TyKind::Adt(d, l) if ["Range", "RangeFrom", "RangeInclusive"].iter().any(|r| tcx.lang.get(r) == Some(&d)) => tcx.tys(l)[0],
            TyKind::Ref(m, x) => match tcx.kind(self.infer.shallow(x)) {
                TyKind::Array(e, _) | TyKind::Slice(e) => self.mk(TyKind::Ref(m, e)),
                _ => self.err(n, ErrorKind::NotIntoIterator),
            },
            _ => self.err(n, ErrorKind::NotIntoIterator),
        }
    }

    /// `e?` on `Option<T>` or `Result<T, E>`: `T`.
    fn try_output(&mut self, n: NodeId, t: Ty) -> Ty {
        let tcx = self.tcx;
        let s = self.norm(t);
        // (`?` of what is already an error is one.)
        if tcx.kind(self.infer.shallow(s)) == TyKind::Error {
            return s;
        }
        if let Some(o) = self.try_output_trait(s) {
            return o;
        }
        match tcx.kind(s) {
            TyKind::Adt(d, l) if tcx.lang.get("Option") == Some(&d) || self.r.defs[d.0 as usize].name == "Result" => {
                tcx.tys(l)[0]
            }
            _ => {
                let t = self.err(n, ErrorKind::TryNotTry);
                // (In a function that returns nothing, rustc says that of the `?` too.)
                let ret = self.infer.resolve(self.ret);
                if self.coroutine.is_none() && tcx.kind(ret) == TyKind::Tuple(tcx.list(Vec::new())) && tcx.kind(self.infer.resolve(s)) != TyKind::Error {
                    self.reported.remove(&n);
                    self.err(n, ErrorKind::TraitAlsoNotImplemented(1));
                }
                t
            }
        }
    }

    fn closure(&mut self, n: NodeId, kids: &[NodeId], expect: Option<Ty>) -> Ty {
        let tcx = self.tcx;
        let ast = self.ast;
        if std::mem::take(&mut self.coroutine_attr) {
            return self.coroutine_closure(n, kids);
        }
        // Parameter types written, or taken from an expected closure or
        // function pointer type.
        let mut expected_ret = None;
        let expected_inputs: Option<Vec<Ty>> = match expect.map(|e| (e, tcx.kind(self.infer.shallow(e)))) {
            Some((_, TyKind::FnPtr(s) | TyKind::Closure(_, s, _))) => {
                let s = tcx.sig_of(s);
                expected_ret = Some(s.output);
                Some(tcx.tys(s.inputs).to_vec())
            }
            // A variable or parameter with `Fn` bounds on it.
            // `dyn Fn(A) -> B` (a closure cast to `&dyn Fn(A)`); a `dyn` of
            // another trait through its bounds, as for a variable.
            Some((e, TyKind::Dyn(d))) => {
                let fns: Vec<DefId> = ["fn", "fn_mut", "fn_once"].iter().filter_map(|l| self.lang(l)).collect();
                let direct = tcx.dyn_of(d).traits.iter().find_map(|tr| {
                    let a = *tcx.tys(tr.args).first().filter(|_| fns.contains(&tr.def))?;
                    let TyKind::Tuple(l) = tcx.kind(a) else { return None };
                    Some((tcx.tys(l).to_vec(), tr.bindings.first().map(|b| b.1)))
                });
                match direct.or_else(|| self.closure_expectation(e)) {
                    Some((i, r)) => {
                        expected_ret = r;
                        Some(i.to_vec())
                    }
                    None => None,
                }
            }
            Some((e, _)) => self.closure_expectation(e).map(|(i, r)| {
                expected_ret = r;
                i
            }),
            None => None,
        };
        // What the closure takes may wait on a projection (`<I as
        // Iterator>::Item`): known by now if its `I` is.
        if !self.pending.is_empty()
            && expected_inputs.as_ref().is_some_and(|v| v.iter().any(|&t| self.infer.var_kind(self.infer.shallow(t)).is_some()))
        {
            self.oblig().select_where_possible();
        }
        let params = kids.iter().copied().find(|&c| ast.kind(c) == Kind::ClosureParams).map(|p| self.kids(p)).unwrap_or_default();
        // The next solver does not take a closure's signature from a blanket impl's `Fn(&T)`
        // bound on what the trait is asked of: the closure's argument is one lifetime, not any.
        if self.env.crates[self.k as usize].next_solver
            && expected_inputs.is_none()
            && let Some(e) = expect.map(|e| self.infer.shallow(e))
            && self.infer.var_kind(e).is_some()
            && params.iter().any(|&p| self.kids(p).len() < 2)
        {
            let fns: Vec<DefId> = ["fn", "fn_mut", "fn_once"].iter().filter_map(|l| self.lang(l)).collect();
            let wanted: Vec<DefId> = self
                .obligations
                .iter()
                .filter_map(|p| match p {
                    Pred::Trait(pt, tr) if self.infer.shallow(*pt) == e && !fns.contains(&tr.def) => Some(tr.def),
                    _ => None,
                })
                .collect();
            let higher = wanted.iter().any(|&tr| {
                tcx.impls.iter().any(|i| {
                    i.trait_ref.as_ref().is_some_and(|t| t.def == tr)
                        && matches!(tcx.kind(i.self_ty), TyKind::Param(_))
                        && tcx.predicates[i.def.0 as usize].iter().any(|q| {
                            matches!(q, Pred::Trait(x, qtr) if *x == i.self_ty && fns.contains(&qtr.def)
                                && tcx.tys(qtr.args).first().is_some_and(|&a| matches!(tcx.kind(a), TyKind::Tuple(l) if tcx.tys(l).iter().any(|&y| matches!(tcx.kind(y), TyKind::Ref(..))))))
                        })
                })
            });
            if higher {
                self.require_failed(n);
            }
        }
        let mut inputs = Vec::new();
        for (i, &p) in params.iter().enumerate() {
            let pk = self.kids(p);
            let t = match pk.get(1) {
                Some(&ty) => {
                    let w = self.written_ty(ty);
                    // The next solver says a closure that takes what the bound does not is not
                    // the `Fn` the bound asks for (the old one, of the arguments, with no code).
                    if self.env.crates[self.k as usize].next_solver
                        && let Some(&e) = expected_inputs.as_ref().and_then(|v| v.get(i))
                        && !tcx.has_error(self.infer.resolve(w))
                        && !tcx.has_error(self.infer.resolve(e))
                    {
                        let s = self.probe();
                        let fits = self.infer.unify(w, e);
                        self.rollback(s);
                        if !fits {
                            self.require_failed(n);
                        }
                    }
                    w
                }
                None => expected_inputs.as_ref().and_then(|v| v.get(i).copied()).unwrap_or_else(|| self.infer.fresh()),
            };
            self.pat(pk[0], t, Mutbl::Not, false);
            // A closure's argument has a size (`unsized_fn_params` is for functions).
            self.sized_written.push((pk[0], t));
            inputs.push(t);
        }
        // `async |x| body`: a call gives a future of the body's value.
        // What it takes and that value may come from `AsyncFn` bounds;
        // `Fn() -> Fut` ones say the future.
        let is_async = kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "async");
        let mut expected_fut = None;
        if is_async {
            expected_fut = expected_ret.take();
            if let Some(e) = expect
                && let Some((i, r)) = self.closure_expectation_of(e, true)
            {
                for (&t, &w) in inputs.iter().zip(&i) {
                    self.infer.unify(t, w);
                }
                expected_ret = r;
            }
        }
        let ret = match kids.iter().copied().find(|&c| ast.kind(c) == Kind::RetType) {
            Some(r) => {
                let w = self.written_ty(self.ast.children(r)[0]);
                // (`-> _` is what the expected signature says.)
                if let Some(e) = expected_ret
                    && !is_async
                    && tcx.has_infer(self.infer.resolve(w))
                {
                    self.infer.unify(w, e);
                }
                w
            }
            None => expected_ret.unwrap_or_else(|| self.infer.fresh()),
        };
        let body = *kids.last().unwrap();
        if is_async {
            self.async_rets.push(ret);
        }
        let saved_ret = std::mem::replace(&mut self.ret, ret);
        let saved_co = self.coroutine.take();
        let saved_try = std::mem::take(&mut self.try_blocks);
        let saved_loops = std::mem::take(&mut self.loops);
        let bt = self.expr(body, Some(ret));
        self.coerce(body, bt, ret);
        self.ret = saved_ret;
        self.coroutine = saved_co;
        self.try_blocks = saved_try;
        self.loops = saved_loops;
        let id = tcx.closure_id((self.k, self.file, n));
        self.closures.push(id);
        let ret = if is_async {
            let body_id = tcx.closure_id((self.k, self.file, body));
            let fut = self.mk(TyKind::AsyncBlock(body_id, ret, tcx.identity_args(self.owner)));
            if let Some(e) = expected_fut {
                self.infer.unify(fut, e);
            }
            fut
        } else {
            ret
        };
        let sig = tcx.sig(crate::ty::FnSig { inputs: tcx.list(inputs), output: ret, unsafety: false, variadic: false, abi: crate::ty::Abi::Rust, splat: None });
        self.mk(TyKind::Closure(id, sig, tcx.identity_args(self.owner)))
    }

    /// A bound that fails, said at `n`.
    fn require_failed(&mut self, n: NodeId) {
        self.err(n, ErrorKind::TraitNotImplemented);
    }

    /// Whether a slice pattern's element is `..` (or `rest @ ..`).
    fn has_rest(&self, k: NodeId) -> bool {
        let ast = self.ast;
        ast.kind(k) == Kind::RestPat || ast.kind(k) == Kind::IdentPat && self.kids(k).iter().any(|&c| ast.kind(c) == Kind::RestPat)
    }

    /// The names a checked pattern binds, with their types.
    fn binding_types(&self, pat: NodeId) -> Vec<(&'s str, Ty)> {
        let mut out = Vec::new();
        let mut stack = vec![pat];
        while let Some(p) = stack.pop() {
            if self.ast.kind(p) == Kind::IdentPat
                && self.bindings.contains_key(&p)
                && let (Some(n), Some(&t)) = (self.ast.child(p, Kind::Name), self.types.get(&p))
            {
                out.push((self.ast.token(n).ident_name(), t));
            }
            stack.extend(self.ast.children(p).iter().copied());
        }
        out
    }

    /// `#[coroutine] |arg| body`: a coroutine resumed with `arg` (`()` if
    /// it takes none), yielding what its `yield`s give, and returning the
    /// body's value.
    fn coroutine_closure(&mut self, n: NodeId, kids: &[NodeId]) -> Ty {
        let tcx = self.tcx;
        let ast = self.ast;
        let params = kids.iter().copied().find(|&c| ast.kind(c) == Kind::ClosureParams).map(|p| self.kids(p)).unwrap_or_default();
        let resume = match params.first() {
            Some(&p) => {
                let pk = self.kids(p);
                let t = match pk.get(1) {
                    Some(&ty) => self.written_ty(ty),
                    None => self.infer.fresh(),
                };
                self.pat(pk[0], t, Mutbl::Not, false);
                t
            }
            None => self.unit(),
        };
        let ret = match kids.iter().copied().find(|&c| ast.kind(c) == Kind::RetType) {
            Some(r) => self.written_ty(self.ast.children(r)[0]),
            None => self.infer.fresh(),
        };
        let yields = self.infer.fresh();
        let body = *kids.last().unwrap();
        let saved_ret = std::mem::replace(&mut self.ret, ret);
        let saved_co = self.coroutine.replace((resume, yields));
        let saved_try = std::mem::take(&mut self.try_blocks);
        let saved_loops = std::mem::take(&mut self.loops);
        let bt = self.expr(body, Some(ret));
        self.coerce(body, bt, ret);
        self.ret = saved_ret;
        self.coroutine = saved_co;
        self.try_blocks = saved_try;
        self.loops = saved_loops;
        let id = tcx.closure_id((self.k, self.file, n));
        self.closures.push(id);
        let parts = self.mk(TyKind::Tuple(tcx.list(vec![resume, yields, ret])));
        self.mk(TyKind::Coroutine(id, parts, tcx.identity_args(self.owner)))
    }

    /// `builtin # name(..)`: `offset_of` is a `usize` (its container's
    /// type recorded at the type node, for lowering); `type_ascribe(e, T)`
    /// is `e` as a `T`; and the unsafe binder ones are their operand, as
    /// an unsafe binder's type is the type it binds.
    fn builtin_expr(&mut self, n: NodeId, kids: &[NodeId], expect: Option<Ty>) -> Ty {
        let ast = self.ast;
        match ast.token(kids[0]).0 {
            "offset_of" => {
                let t = self.written_ty(kids[1]);
                self.types.insert(kids[1], t);
                let mut path = crate::ty::lower::field_path(&ast.text(kids[2]));
                let mut cur = self.norm(t);
                while !path.is_empty() {
                    let Some((_, _, ft, used)) = self.tcx.field_step(cur, &path) else {
                        return self.err(n, ErrorKind::OffsetOfNotFound);
                    };
                    path.drain(..used);
                    cur = self.norm(ft);
                    // A field with no size needs `offset_of_slice`.
                    if !self.crates[self.k as usize].root_features().offset_of_slice && !self.tcx.has_infer(cur) && super::wf::is_unsized(self.tcx, &self.env, self.owner, cur, 0) {
                        self.err(n, ErrorKind::TraitNotImplemented);
                    }
                }
                if super::wf::is_unsized(self.tcx, &self.env, self.owner, cur, 0) {
                    self.err(n, ErrorKind::TraitNotImplemented);
                }
                self.mk(TyKind::Uint(UintTy::Usize))
            }
            "type_ascribe" if kids.len() == 3 => {
                let t = self.written_ty(kids[2]);
                let e = self.expr(kids[1], Some(t));
                // (An ascription is a subtyping, not a coercion.)
                if !self.infer.unify(e, t) && !tcx_err(self, e) && !tcx_err(self, t) {
                    self.err(kids[1], ErrorKind::MismatchedTypes);
                }
                t
            }
            "wrap_binder" | "unwrap_binder" if kids.len() >= 2 => {
                let e = self.expr(kids[1], expect);
                if let Some(&w) = kids.get(2) {
                    let t = self.written_ty(w);
                    self.infer.unify(e, t);
                }
                e
            }
            _ => self.err(n, ErrorKind::UnsupportedExpression),
        }
    }

    /// Built-in macros left as calls.
    fn builtin_call(&mut self, n: NodeId, kids: &[NodeId]) -> Ty {
        let Some(&path) = kids.first() else { return self.err(n, ErrorKind::UnexpandedMacro) };
        let name = self.last_segment_name(path);
        match name {
            "format_args" | "const_format_args" | "format_args_nl" => {
                self.lang_adt("format_arguments", Vec::new()).unwrap_or_else(|| self.err(n, ErrorKind::ArgumentsNotFound))
            }
            "include_str" => {
                let s = self.mk(TyKind::Str);
                self.mk(TyKind::Ref(Mutbl::Not, s))
            }
            "offset_of" => self.mk(TyKind::Uint(UintTy::Usize)),
            "asm" => {
                // Its templates and operands' expressions, which expansion
                // added after its tokens.
                for &c in &kids[2.min(kids.len())..] {
                    self.expr(c, None);
                }
                let noreturn = kids.get(1).is_some_and(|&tt| {
                    self.ast.tokens_of(tt).windows(3).any(|w| w[0].0 == "options" && w[1].0 == "(") && self.ast.tokens_of(tt).iter().any(|t| t.0 == "noreturn")
                });
                if noreturn { self.mk(TyKind::Never) } else { self.unit() }
            }
            "assert" | "global_asm" | "naked_asm" | "trace_macros" | "log_syntax" => self.unit(),
            "core_panic" | "std_panic" | "unreachable_2015" | "unreachable_2021" | "unreachable" | "panic" => {
                self.mk(TyKind::Never)
            }
            _ => self.infer.fresh(),
        }
    }

    // ---- statements ----

    fn block(&mut self, n: NodeId, expect: Option<Ty>) -> Ty {
        let ast = self.ast;
        let kids = self.kids(n);
        let stmts: Vec<NodeId> = kids
            .iter()
            .copied()
            .filter(|&c| {
                !matches!(ast.kind(c), Kind::Lifetime | Kind::Keyword | Kind::InnerAttribute) && !is_type(ast.kind(c))
            })
            .collect();
        if ast.kind(n) == Kind::ConstBlock {
            return self.expr(kids[0], expect);
        }
        let keyword = |k: &str| kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == k);
        // `try { e }`: some `R: Try<Output = typeof e>`, which the
        // context says.
        if keyword("try") {
            // `try bikeshed T { .. }`: of type `T`; otherwise what the
            // context says, or the first `?` in it (`Option<_>` for an
            // `Option`'s).
            let written = kids.iter().copied().find(|&c| is_type(ast.kind(c)));
            let r = match (written, expect) {
                (Some(w), _) => self.written_ty(w),
                (None, Some(e)) => e,
                (None, None) => self.infer.fresh(),
            };
            self.try_blocks.push(r);
            let out = self.stmts(&stmts, None);
            self.try_blocks.pop();
            if let Some(tr) = self.lang("Try")
                && let Some(o) = self.trait_item(tr, "Output", Ns::Type)
            {
                let rs = self.norm(r);
                if self.infer.var_kind(rs).is_some() {
                    let tcx = self.tcx;
                    self.obligations.push(Pred::Projection(rs, o, tcx.list(vec![rs]), out));
                    // Worked out once something says what `R` is
                    // (`if let Err(()) = try {}`).
                    self.pending.push((o, tcx.list(vec![rs]), out));
                    if let Some(c) = self.cur_expr { self.pending_at.insert(out, c); }
                } else {
                    let ro = self.project_or_var(o, &[rs]);
                    self.infer.unify(ro, out);
                }
            }
            return r;
        }
        // `async` blocks: a future of their own, whose output is the
        // block's value (or what a `return` in it gives).
        if keyword("async") && !keyword("gen") {
            let tcx = self.tcx;
            let out = self.infer.fresh();
            self.async_rets.push(out);
            let saved_ret = std::mem::replace(&mut self.ret, out);
            let saved_co = self.coroutine.take();
            let saved_try = std::mem::take(&mut self.try_blocks);
            let saved_loops = std::mem::take(&mut self.loops);
            let bt = self.stmts(&stmts, Some(out));
            self.ret = saved_ret;
            self.coroutine = saved_co;
            self.try_blocks = saved_try;
            self.loops = saved_loops;
            if tcx.kind(self.infer.shallow(bt)) == TyKind::Never {
                // (`async { unimplemented!() }`: falls back as `!` does.)
                self.diverges_into(out);
            } else if !self.infer.unify(bt, out) {
                // (At the block's tail, as for any block.)
                let tail = stmts.last().copied().filter(|&t| is_expr(ast.kind(t)));
                let at = tail.map_or(n, |t| self.value_node(t));
                self.err(at, ErrorKind::MismatchedTypes);
            }
            let id = tcx.closure_id((self.k, self.file, n));
            // (What it uses of the enclosing body is captured, as a closure's.)
            self.closures.push(id);
            return self.mk(TyKind::AsyncBlock(id, out, tcx.identity_args(self.owner)));
        }
        // `gen` blocks (and `async gen`): an iterator of their own, of
        // what their `yield`s give.
        if keyword("gen") {
            let tcx = self.tcx;
            let yields = self.infer.fresh();
            let unit = self.unit();
            let saved_ret = std::mem::replace(&mut self.ret, unit);
            let saved_co = self.coroutine.replace((unit, yields));
            let saved_try = std::mem::take(&mut self.try_blocks);
            let saved_loops = std::mem::take(&mut self.loops);
            let bt = self.stmts(&stmts, Some(unit));
            // (What a `gen` block ends with is its return value, `()`.)
            if let Some(&tail) = stmts.last().filter(|&&t| is_expr(ast.kind(t))) {
                let at = self.value_node(tail);
                self.coerce(at, bt, unit);
            }
            self.ret = saved_ret;
            self.coroutine = saved_co;
            self.try_blocks = saved_try;
            self.loops = saved_loops;
            let id = tcx.closure_id((self.k, self.file, n));
            self.closures.push(id);
            return self.mk(TyKind::GenBlock(id, yields, tcx.identity_args(self.owner), keyword("async")));
        }
        self.stmts(&stmts, expect)
    }

    /// A block's statements: the tail's type, `!` if one diverges, or `()`.
    fn stmts(&mut self, stmts: &[NodeId], expect: Option<Ty>) -> Ty {
        let ast = self.ast;
        let mut diverges = false;
        let last = stmts.len().checked_sub(1);
        for (i, &s) in stmts.iter().enumerate() {
            match ast.kind(s) {
                Kind::LetStmt => {
                    let sk: Vec<NodeId> = self.kids(s).into_iter().filter(|&c| ast.kind(c) != Kind::Keyword).collect();
                    let pat = sk[0];
                    let mut rest = &sk[1..];
                    let ty = match rest.first() {
                        Some(&t) if is_type(ast.kind(t)) => {
                            rest = &rest[1..];
                            // `let x: impl Trait`: not allowed (E0562, said
                            // elsewhere); what the value is stands.
                            let mut stack = vec![t];
                            let mut opaque = false;
                            while let Some(c) = stack.pop() {
                                opaque |= ast.kind(c) == Kind::ImplTraitType;
                                stack.extend_from_slice(ast.children(c));
                            }
                            if opaque && self.impl_trait_in_bindings {
                                // `let x: impl Trait`: a variable the bounds hold of.
                                let w = self.written_ty(t);
                                self.require_opaque_at = Some(t);
                                let w = self.opaque_vars(w, false);
                                self.require_opaque_at = None;
                                Some(w)
                            } else if opaque {
                                Some(self.infer.fresh())
                            } else {
                                let w = self.written_ty(t);
                                Some(self.norm(w))
                            }
                        }
                        _ => None,
                    };
                    // `let ! = value;`: what is never is not made.
                    if ast.kind(pat) == Kind::NeverPat {
                        diverges = true;
                    }
                    let t = match rest.first() {
                        Some(&init) => {
                            self.bare_dyn_if = ty.filter(|&w| ast.kind(init) == Kind::If && matches!(self.tcx.kind(self.infer.shallow(w)), TyKind::Dyn(_))).map(|_| init);
                            let got = self.expr(init, ty);
                            if self.tcx.kind(self.infer.shallow(got)) == TyKind::Never {
                                diverges = true;
                            }
                            match ty {
                                Some(w) => {
                                    self.coerce(init, got, w);
                                    w
                                }
                                None => got,
                            }
                        }
                        None => ty.unwrap_or_else(|| self.infer.fresh()),
                    };
                    if let Some(&els) = rest.get(1) {
                        let never = self.mk(TyKind::Never);
                        let et = self.expr(els, Some(never));
                        // An `else` that does not diverge is the whole
                        // block's error, not its tail's.
                        let before = self.located.len();
                        let tail = self.value_node(els);
                        self.coerce(els, et, never);
                        for e in &mut self.located[before..] {
                            if e.0 == tail && e.1 == ErrorKind::MismatchedTypes {
                                e.0 = els;
                            }
                        }
                    }
                    let saved = std::mem::replace(&mut self.refutable, rest.get(1).is_some());
                    self.pat(pat, t, Mutbl::Not, false);
                    self.refutable = saved;
                }
                Kind::ExprStmt => {
                    let Some(&e) = self.kids(s).last() else { continue };
                    // `#[coroutine] || { .. };` as a statement.
                    let ast = self.ast;
                    self.coroutine_attr = ast.kind(e) == Kind::Closure
                        && ast.children(s).iter().any(|&a| {
                            ast.kind(a) == Kind::Attribute
                                && ast.text(a).trim_start_matches("#[").starts_with("coroutine")
                        });
                    let t = self.expr(e, None);
                    if self.tcx.kind(self.infer.shallow(t)) == TyKind::Never {
                        diverges = true;
                    }
                }
                Kind::EmptyStmt => {}
                k if is_expr(k) => {
                    let is_tail = Some(i) == last;
                    let unit_hint = if !is_tail && matches!(k, Kind::If | Kind::Match) { Some(self.unit()) } else { None };
                    let t = self.expr(s, if is_tail { expect } else { unit_hint });
                    if is_tail {
                        // After a statement that diverges, a block with
                        // nothing expected of it is `!` whatever its tail.
                        let free = expect.is_none_or(|e| self.infer.var_kind(self.infer.shallow(e)) == Some(VarKind::General) || self.tcx.kind(self.infer.shallow(e)) == TyKind::Never);
                        // (A tail that is a type of its own, a struct, stands: `panic!(); MyStruct` is that.)
                        let plain = matches!(self.tcx.kind(self.infer.shallow(t)), TyKind::Adt(..));
                        if diverges && free && !plain {
                            return self.mk(TyKind::Never);
                        }
                        return t;
                    }
                    if self.tcx.kind(self.infer.shallow(t)) == TyKind::Never {
                        diverges = true;
                    } else if !is_tail && matches!(k, Kind::Block | Kind::ConstBlock | Kind::If | Kind::Match | Kind::Loop | Kind::While | Kind::For) {
                        // A block-like statement without `;` is `()`.
                        let unit = self.unit();
                        self.coerce(s, t, unit);
                    }
                }
                _ => {}
            }
        }
        if diverges { self.mk(TyKind::Never) } else { self.unit() }
    }

    // ---- patterns ----

    /// Checks pattern `p` against `t`, binding its names. `by_ref` and
    /// `bm` are the default binding mode (`ref` or `ref mut` after the
    /// pattern passed through a reference).
    fn pat(&mut self, p: NodeId, t: Ty, bm: Mutbl, by_ref: bool) {
        // A trait method's `impl Trait` matched by a pattern (`let &() = Foreign.bar()`): what the impl returns.
        let t = {
            let r = self.infer.resolve(t);
            if has_opaque(self.tcx, r) && !matches!(self.ast.kind(p), Kind::IdentPat | Kind::WildPat) { self.normalize(r, 0) } else { t }
        };
        self.types.insert(p, t);
        let tcx = self.tcx;
        let ast = self.ast;
        let kind = ast.kind(p);
        // A pattern that is not a binding or a reference pattern matches
        // through references, binding by reference.
        let peels = !matches!(
            kind,
            Kind::IdentPat
                | Kind::WildPat
                | Kind::RefPat
                | Kind::RestPat
                | Kind::OrPat
                | Kind::ParenPat
                | Kind::GuardPat
        ) || kind == Kind::IdentPat && self.r.res_of(self.k as usize, self.file as usize, p).is_some();
        // A constant is not looked through: its type is the one matched.
        let is_const = |d: DefId, cx: &Self| cx.r.defs[d.0 as usize].kind == DefKind::Const;
        let const_pat = match kind {
            Kind::IdentPat => matches!(self.r.res_of(self.k as usize, self.file as usize, p), Some(&Res::Def(d)) if is_const(d, self)),
            Kind::PathPat => matches!(ast.children(p).first().and_then(|&c| self.res(c)), Some(&Res::Def(d)) if is_const(d, self)),
            _ => false,
        };
        let peels = peels && !const_pat;
        let t = if peels || kind == Kind::RefPat { self.norm(t) } else { t };
        if peels && let TyKind::Ref(m, inner) = tcx.kind(self.infer.shallow(t)) {
            let bm = if (by_ref && bm == Mutbl::Not) || self.cap_shared > 0 { Mutbl::Not } else { m };
            *self.pat_derefs.entry(p).or_default() += 1;
            return self.pat(p, inner, bm, true);
        }
        // `pin_ergonomics`: a constructor pattern of a `#[pin_v2]` type
        // matches through a `Pin<&mut T>` to the `T`, its bindings `Pin`s.
        if self.pin_ergonomics
            && matches!(kind, Kind::TupleStructPat | Kind::StructPat | Kind::TuplePat | Kind::SlicePat)
            && let TyKind::Adt(a, l) = tcx.kind(self.infer.shallow(t))
            && Some(a) == self.lang("pin")
            && let TyKind::Ref(m, inner) = tcx.kind(self.infer.shallow(tcx.tys(l)[0]))
        {
            let pk = self.kids(p);
            let head = match pk.first().and_then(|&c| self.res(c)) {
                Some(&Res::Def(d)) => match self.r.defs[d.0 as usize].kind {
                    DefKind::Variant => tcx.generics[d.0 as usize].parent,
                    DefKind::Struct => Some(d),
                    _ => None,
                },
                _ => None,
            };
            if matches!(kind, Kind::TuplePat | Kind::SlicePat) || head.is_some_and(|h| h != a) {
                let was = self.pin_peeled.replace(m);
                self.pat(p, inner, m, true);
                self.pin_peeled = was;
                return;
            }
        }
        // `deref_patterns`: a slice or constructor pattern matches through a
        // smart pointer to the value it describes.
        if self.deref_patterns
            && matches!(kind, Kind::SlicePat | Kind::TupleStructPat | Kind::StructPat | Kind::TuplePat | Kind::PathPat | Kind::IdentPat | Kind::LitPat | Kind::RangePat)
            && let TyKind::Adt(a, _) = tcx.kind(self.infer.shallow(t))
            && (Some(a) != self.lang("pin") || !self.pin_ergonomics)
        {
            let head = if matches!(kind, Kind::IdentPat) {
                match self.r.res_of(self.k as usize, self.file as usize, p) {
                    Some(&Res::Def(d)) => match self.r.defs[d.0 as usize].kind {
                        DefKind::Variant => tcx.generics[d.0 as usize].parent,
                        DefKind::Struct => Some(d),
                        _ => None,
                    },
                    _ => None,
                }
            } else if kind != Kind::SlicePat && kind != Kind::TuplePat && kind != Kind::LitPat && kind != Kind::RangePat {
                let pk = self.kids(p);
                match pk.first().and_then(|&c| self.res(c)) {
                    Some(&Res::Def(d)) => match self.r.defs[d.0 as usize].kind {
                        DefKind::Variant => tcx.generics[d.0 as usize].parent,
                        DefKind::Struct => Some(d),
                        _ => None,
                    },
                    _ => None,
                }
            } else {
                None
            };
            if matches!(kind, Kind::SlicePat | Kind::TuplePat | Kind::LitPat | Kind::RangePat) || head.is_some_and(|h| h != a) {
                let s = self.norm(t);
                if let Some((x, how)) = self.deref_once(s) {
                    if how == Adjust::OverloadedDeref
                        && let Some(tr) = self.lang("deref")
                    {
                        self.record_trait_method(p, tr, "deref", s, &[]);
                        // A pattern sees through only what is `DerefPure`, and `DerefMut` where it binds by `&mut`.
                        if let Some(pure) = self.lang("deref_pure") {
                            self.oblig().require(p, s, pure, Vec::new());
                        }
                        if by_ref && bm == Mutbl::Mut && let Some(dm) = self.lang("deref_mut") {
                            self.oblig().require(p, s, dm, Vec::new());
                        }
                    }
                    self.pat_smart.push(p);
                    return self.pat(p, x, bm, by_ref);
                }
            }
        }
        let kids = self.kids(p);
        match kind {
            Kind::IdentPat => {
                // (A const parameter's name is no pattern: E0530, and a binding it is.)
                if let Some(res) = self.r.res_of(self.k as usize, self.file as usize, p).filter(|r| !matches!(r, Res::Generic(_))) {
                    // A constant or unit struct or variant.
                    let res = res.clone();
                    let vt = match res {
                        Res::Def(d) => match self.r.defs[d.0 as usize].kind {
                            DefKind::Variant | DefKind::Struct => {
                                let args = self.infer.instantiate(&tcx.all_params(d));
                                let owner = if self.r.defs[d.0 as usize].kind == DefKind::Variant { tcx.generics[d.0 as usize].parent.unwrap_or(d) } else { d };
                                self.mk(TyKind::Adt(owner, tcx.list(args)))
                            }
                            _ => tcx.type_of(d).unwrap_or_else(|| tcx.error()),
                        },
                        _ => tcx.error(),
                    };
                    let vt = if const_pat && has_projection_ty(tcx, vt) { self.norm(vt) } else { vt };
                    // (`None` against a `Result`; a unit struct where a field is.)
                    // (Of a constant, whose type is its own, it is judged where it is used.)
                    let unit = matches!(res, Res::Def(d) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Variant | DefKind::Struct));
                    if !self.infer.unify(vt, t) && (unit || const_pat) && !tcx.has_error(vt) && !tcx.has_error(self.infer.resolve(t)) {
                        self.err(p, ErrorKind::MismatchedTypes);
                    }
                    // A constant that is not a scalar is matched with
                    // `PartialEq::eq` (as structural matching is).
                    if const_pat && let Some(eq) = self.lang("eq") {
                        self.implicit_call(p, eq, "eq", vec![t, t]);
                    }
                    return;
                }
                let words: Vec<&str> =
                    kids.iter().filter(|&&c| ast.kind(c) == Kind::Keyword).map(|&c| ast.token(c).0).collect();
                let has_ref = words.contains(&"ref");
                // `ref mut x`, not `mut ref x` (a mutable binding).
                let is_mut = words.windows(2).any(|w| w == ["ref", "mut"]) || !has_ref && words.contains(&"mut");
                let mode = if has_ref {
                    BindingMode::Ref(if is_mut { Mutbl::Mut } else { Mutbl::Not })
                } else if by_ref
                    // (Before 2024, `mut x` binds by value however the
                    // pattern was reached.)
                    && !(is_mut && matches!(self.env.crates[self.k as usize].edition, crate::lexer::Edition::E2015 | crate::lexer::Edition::E2018 | crate::lexer::Edition::E2021))
                {
                    BindingMode::Ref(bm)
                } else {
                    BindingMode::Value
                };
                // (Edition 2024's `mut x` under an inherited reference is gated.)
                if !has_ref
                    && by_ref
                    && is_mut
                    && !self.mut_ref
                    && (self.ref_pat_eat || self.ref_pat_structural)
                    && self.env.crates[self.k as usize].edition >= crate::lexer::Edition::E2024
                {
                    self.err(p, ErrorKind::Unstable);
                }
                let bt = match mode {
                    BindingMode::Ref(m) if self.pin_peeled == Some(m) && !has_ref => {
                        let r = self.mk(TyKind::Ref(m, t));
                        tcx.pin(r)
                    }
                    BindingMode::Ref(m) => self.mk(TyKind::Ref(m, t)),
                    BindingMode::Value => t,
                };
                self.bindings.insert(p, mode);
                self.types.insert(p, bt);
                if let Some(&sub) = kids.iter().find(|&&c| !matches!(ast.kind(c), Kind::Keyword | Kind::Name)) {
                    self.pat(sub, t, bm, by_ref);
                }
            }
            Kind::WildPat | Kind::RestPat | Kind::NeverPat | Kind::PatMacro => {}
            Kind::ParenPat => self.pat(kids[0], t, bm, by_ref),
            // `p if e`: `e` is a `bool`, checked once `p` binds its names.
            Kind::GuardPat => {
                self.pat(kids[0], t, bm, by_ref);
                let b = self.mk(TyKind::Bool);
                let g = self.expr(kids[1], Some(b));
                if !self.infer.unify(g, b) {
                    self.err(kids[1], ErrorKind::MismatchedTypes);
                }
            }
            Kind::OrPat => {
                for &k in &kids {
                    self.pat(k, t, bm, by_ref);
                }
                // A name bound in each alternative has one type
                // (`Ok(a) | Err(a)`).
                let first = self.binding_types(kids[0]);
                for &k in &kids[1..] {
                    for (name, bt) in self.binding_types(k) {
                        if let Some(&(_, ft)) = first.iter().find(|f| f.0 == name) {
                            let probe = self.probe();
                            if !self.infer.unify(ft, bt) {
                                self.rollback(probe);
                                self.err(k, ErrorKind::MismatchedTypes);
                            }
                        }
                    }
                }
            }
            Kind::RefPat => {
                let inner = *kids.last().unwrap();
                let keyword = |k: &str| kids.iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == k);
                let m = if keyword("mut") { Mutbl::Mut } else { Mutbl::Not };
                // `ref_pat_eat_one_layer_2024`: in edition 2024, under an
                // inherited reference, `&` matches it (not the value's own
                // type), and the bindings inside bind by value again.
                if self.ref_pat_eat
                    && by_ref
                    && !keyword("pin")
                    && (self.env.crates[self.k as usize].edition >= crate::lexer::Edition::E2024
                        || !matches!(tcx.kind(self.infer.shallow(t)), TyKind::Ref(..)))
                {
                    if m == Mutbl::Mut && bm == Mutbl::Not {
                        self.err(p, ErrorKind::RefPatternNotRef);
                    }
                    self.pat_eats.push(p);
                    self.pat(inner, t, Mutbl::Not, false);
                    return;
                }
                if self.ref_pat_structural && !keyword("pin") {
                    let nt = self.norm(t);
                    let st = self.infer.shallow(nt);
                    match tcx.kind(st) {
                        TyKind::Ref(tm, x) if m == Mutbl::Not || tm == Mutbl::Mut => {
                            let keep = by_ref && self.env.crates[self.k as usize].edition >= crate::lexer::Edition::E2024;
                            self.cap_shared += 1;
                            self.pat(inner, x, Mutbl::Not, keep);
                            self.cap_shared -= 1;
                            return;
                        }
                        TyKind::Ref(..) | TyKind::Infer(..) => {}
                        _ if by_ref => {
                            if m == Mutbl::Mut && bm == Mutbl::Not {
                                self.err(p, ErrorKind::RefPatternNotRef);
                            }
                            self.pat_eats.push(p);
                            self.cap_shared += 1;
                            self.pat(inner, t, Mutbl::Not, false);
                            self.cap_shared -= 1;
                            return;
                        }
                        _ => {}
                    }
                }
                // (Under a `Pin<&mut _>` peeled, `&mut p` for a `&mut` field keeps the pin: its bindings are `Pin`s.)
                if self.pin_peeled == Some(m)
                    && by_ref
                    && !keyword("pin")
                    && let TyKind::Ref(tm, x) = tcx.kind(self.infer.shallow(t))
                    && tm == m
                {
                    self.pat(inner, x, m, true);
                    return;
                }
                let it = self.infer.fresh();
                let rt = self.mk(TyKind::Ref(m, it));
                // `&` may match a `&mut` too.
                if self.ref_pat_eat
                    && m == Mutbl::Not
                    && let TyKind::Ref(Mutbl::Mut, x) = tcx.kind(self.infer.shallow(t))
                {
                    self.pat(inner, x, Mutbl::Not, false);
                    return;
                }
                // A type-alias `impl Trait` this body defines is its hidden
                // type, which the pattern says is a reference.
                let t = if matches!(tcx.kind(self.infer.shallow(t)), TyKind::Opaque(..)) { self.reveal_defined(self.infer.shallow(t)) } else { t };
                // `&pin mut p`: through a `Pin<&mut T>`.
                let rt = if keyword("pin") { tcx.pin(rt) } else { rt };
                if !self.infer.unify(rt, t) {
                    self.err(p, ErrorKind::RefPatternNotRef);
                }
                self.pat(inner, it, Mutbl::Not, false);
            }
            Kind::TuplePat => {
                let rest = kids.iter().position(|&c| ast.kind(c) == Kind::RestPat);
                let st = self.infer.shallow(t);
                let elems: Vec<Ty> = match tcx.kind(st) {
                    TyKind::Tuple(l) => tcx.tys(l).to_vec(),
                    // (What an error is matched against binds errors.)
                    TyKind::Error if rest.is_none() => vec![tcx.error(); kids.len()],
                    _ if rest.is_none() => {
                        let v: Vec<Ty> = kids.iter().map(|_| self.infer.fresh()).collect();
                        let tt = self.mk(TyKind::Tuple(tcx.list(v.clone())));
                        // (A parameter, an opaque type, a future: not a tuple.)
                        if !self.infer.unify(tt, t) && !matches!(tcx.kind(st), TyKind::Never | TyKind::Error) && !tcx.has_error(st) {
                            self.err(p, ErrorKind::MismatchedTypes);
                        }
                        v
                    }
                    _ => {
                        if self.infer.var_kind(st).is_none() && !matches!(tcx.kind(st), TyKind::Never | TyKind::Error | TyKind::Param(_) | TyKind::Opaque(..) | TyKind::Projection(..)) && !tcx.has_error(st) {
                            self.err(p, ErrorKind::MismatchedTypes);
                        } else {
                            self.err(p, ErrorKind::TupleRestOfUnknown);
                        }
                        return;
                    }
                };
                // Without `..`, one pattern for each element.
                if rest.is_none() && kids.len() != elems.len() || rest.is_some() && kids.len() - 1 > elems.len() {
                    self.err(p, ErrorKind::MismatchedTypes);
                }
                self.positional(&kids, &elems, rest, bm, by_ref);
            }
            Kind::TupleStructPat => {
                let mut fields = self.ctor_fields(p, kids[0], t);
                let pats = &kids[1..];
                let rest = pats.iter().position(|&c| ast.kind(c) == Kind::RestPat);
                // A constructor with a field private here is none to match
                // with (E0532): what it would bind is in error.
                // (A path that names nothing: what it would bind is in error.)
                if self.res(kids[0]).is_none() && fields.is_empty() {
                    fields = vec![self.tcx.error(); pats.len()];
                }
                if let Some(&Res::Def(d)) = self.res(kids[0])
                    && self.r.defs[d.0 as usize].kind == DefKind::Struct
                    && (0..pats.len().max(fields.len())).any(|i| self.field_hidden(d, i))
                {
                    fields = vec![self.tcx.error(); pats.len().max(fields.len())];
                }
                // As many patterns as there are fields, or with `..` no more.
                let constructor = matches!(self.res(kids[0]), Some(Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Variant));
                let wrong = if rest.is_some() { pats.len() > fields.len() + 1 } else { pats.len() != fields.len() };
                // (Only of a tuple struct or variant: others are no
                // constructors, E0532.)
                let tuple = constructor
                    && matches!(self.res(kids[0]), Some(&Res::Def(d)) if {
                        let def = &self.r.defs[d.0 as usize];
                        let ast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                        ast.child(def.node, Kind::TupleFields).is_some()
                    });
                // (A constant or a function is none either: `let C(a) = s`.)
                let not_ctor = matches!(self.res(kids[0]), Some(Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::Static | DefKind::Fn));
                if not_ctor {
                    self.err(p, ErrorKind::NotAPatternCtor);
                } else if constructor && !tuple {
                    self.err(p, ErrorKind::NotAPatternCtor);
                } else if constructor && wrong {
                    // (Besides the mismatch already said of the pattern, `P()` for a `U`.)
                    let at = if self.reported.contains(&p) { kids[0] } else { p };
                    self.err(at, ErrorKind::PatternFieldCount);
                }
                self.positional(pats, &fields, rest, bm, by_ref);
            }
            Kind::StructPat => {
                // `S::B {}` where the enum `S` has no variant `B`.
                if let Some(Res::Partial(base, 1)) = self.res(kids[0])
                    && matches!(**base, Res::Def(d) if self.r.defs[d.0 as usize].kind == DefKind::Enum)
                {
                    self.err(p, ErrorKind::AssocItemNotFound);
                }
                // `Enum { x }`, `T { x }` with `T` a parameter: no struct.
                let non_struct = match self.res(kids[0]) {
                    Some(Res::Def(d)) => matches!(self.r.defs[d.0 as usize].kind, DefKind::Enum | DefKind::Trait | DefKind::Mod),
                    Some(Res::Generic(_) | Res::PrimTy(_)) => true,
                    _ => false,
                };
                if non_struct {
                    self.err(p, ErrorKind::StructLiteralOfNonStruct);
                }
                let (adt, fields) = self.named_fields(kids[0], t);
                // A pattern of one struct against a value of another.
                if !tcx.has_error(adt) && !tcx.has_error(self.infer.resolve(t)) {
                    let probe = self.probe();
                    if !self.infer.unify(adt, t) {
                        self.rollback(probe);
                        self.err(p, ErrorKind::MismatchedTypes);
                    }
                }
                for &f in &kids[1..] {
                    if ast.kind(f) != Kind::FieldPat {
                        continue;
                    }
                    let fk = self.kids(f);
                    // `r#move` names the field `move`.
                    let (name, sub) = if fk.len() == 2 {
                        (ast.token(fk[0]).ident_name(), fk[1])
                    } else {
                        let sub = fk[0];
                        (ast.child(sub, Kind::Name).map_or("", |n| ast.token(n).ident_name()), sub)
                    };
                    let ft = fields.iter().find(|x| x.0 == name).map(|x| x.1).unwrap_or_else(|| if non_struct { tcx.error() } else { self.err(f, ErrorKind::NoSuchPatternField) });
                    self.pat(sub, ft, bm, by_ref);
                }
            }
            Kind::PathPat => {
                let consts_before = self.consts.len();
                let vt = self.path_value(p, kids[0]);
                // An associated constant (`Ipv4Addr::LOCALHOST`) of a type that is not a scalar: matched with `PartialEq::eq` too.
                if self.consts.len() > consts_before
                    && !matches!(self.res(kids[0]), Some(Res::Def(_)))
                    && let Some(eq) = self.lang("eq")
                {
                    self.implicit_call(p, eq, "eq", vec![t, t]);
                }
                // A function is no constant to match against.
                if matches!(tcx.kind(self.infer.shallow(vt)), TyKind::FnDef(..)) {
                    self.err(p, ErrorKind::NotAPatternCtor);
                    return;
                }
                // A static is no constant to match against.
                if matches!(self.res(kids[0]), Some(Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Static) {
                    self.err(p, ErrorKind::NotAPatternCtor);
                }
                // A tuple struct or variant named without its fields is a function.
                let tuple_ctor = matches!(self.res(kids[0]), Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Variant) && {
                    let def = &self.r.defs[d.0 as usize];
                    let dast = &self.env.crates[def.krate as usize].files[def.file as usize].ast;
                    dast.child(def.node, Kind::TupleFields).is_some()
                });
                if tuple_ctor {
                    self.err(p, ErrorKind::NotAPatternCtor);
                    return;
                }
                // (A unit struct's, its arguments written or not.)
                let unit = matches!(self.res(kids[0]), Some(Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Variant));
                if !self.infer.unify(vt, t) && (unit || const_pat) && !tcx.has_error(vt) && !tcx.has_error(self.infer.resolve(t)) {
                    self.err(p, ErrorKind::MismatchedTypes);
                }
                // A constant of a type that is not a scalar is matched
                // with `PartialEq::eq` (as structural matching is).
                if !unit
                    && matches!(self.res(kids[0]), Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Const | DefKind::AssocConst))
                    && let Some(eq) = self.lang("eq")
                {
                    self.implicit_call(p, eq, "eq", vec![t, t]);
                }
            }
            Kind::LitPat | Kind::RangePat => {
                // A range of constants on a type nothing has fixed: it is not known to be ordered.
                if kind == Kind::RangePat
                    && kids.iter().filter(|&&k| ast.kind(k) == Kind::PathPat).count() == 2
                    && matches!(tcx.kind(self.infer.shallow(t)), TyKind::Infer(_))
                    && self.infer.var_kind(self.infer.shallow(t)) == Some(VarKind::General)
                {
                    self.err(p, ErrorKind::TypeLeftUnknown);
                    return;
                }
                for &k in &kids {
                    match ast.kind(k) {
                        // A range of what is not ordered: said as that, not as a mismatch.
                        Kind::Literal if kind == Kind::RangePat && {
                            let st = self.infer.shallow(t);
                            matches!(tcx.kind(st), TyKind::Ref(..) | TyKind::Str | TyKind::Bool | TyKind::Tuple(_) | TyKind::Adt(..))
                        } =>
                        {
                            self.literal(k, None);
                        }
                        Kind::Literal => {
                            let lt = self.literal(k, Some(t));
                            let shallow = self.infer.shallow(t);
                            // A string literal is a reference: it is matched
                            // against the one reference that was looked
                            // through, not more (`&&str`) or fewer (`String`).
                            let derefs = self.pat_derefs.get(&p).copied().unwrap_or(0);
                            // (A reference looked through to a type not yet known: the literal meets what is behind it.)
                            let unknown = matches!(tcx.kind(shallow), TyKind::Infer(_));
                            if let TyKind::Ref(_, inner) = tcx.kind(lt)
                                && (!unknown || derefs >= 1 && !self.deref_patterns)
                            {
                                let bytes = ast.text(k).starts_with('b');
                                // (A byte string is a shared reference: it does not meet the `&mut` a pattern looked through.)
                                let through_mut = (bytes || unknown) && by_ref && bm == Mutbl::Mut;
                                let fits = if through_mut && unknown {
                                    false
                                } else if let (true, TyKind::Slice(se), TyKind::Array(ae, _)) = (bytes, tcx.kind(shallow), tcx.kind(self.infer.shallow(inner))) {
                                    self.infer.unify(se, ae)
                                } else {
                                    self.infer.unify(inner, t)
                                } && !through_mut;
                                // (`deref_patterns`: a string literal meets the `String` behind the references as well.)
                                let string = self.deref_patterns && (matches!(tcx.kind(self.infer.resolve(t)), TyKind::Adt(d, _) if self.r.defs[d.0 as usize].name == "String") || tcx.kind(self.infer.resolve(t)) == TyKind::Str);
                                if kind == Kind::LitPat && !self.in_range_pat && (!fits || derefs != 1) && !string && !tcx.has_error(self.infer.resolve(t)) {
                                    self.err(k, ErrorKind::MismatchedTypes);
                                }
                            } else if !self.infer.unify(lt, t) && kind == Kind::LitPat && !tcx.has_error(self.infer.resolve(t)) {
                                // (`let true = 22;`: a literal of another type.)
                                self.err(k, ErrorKind::MismatchedTypes);
                            }
                        }
                        Kind::Unary => {
                            let e = self.ast.children(k)[1];
                            let lt = self.literal(e, Some(t));
                            self.infer.unify(lt, t);
                            // No unsigned type has `-`.
                            if matches!(tcx.kind(self.infer.shallow(t)), TyKind::Uint(_)) {
                                self.err(k, ErrorKind::TraitNotImplemented);
                            }
                        }
                        Kind::LitPat | Kind::PathPat => {
                            let before = std::mem::replace(&mut self.in_range_pat, kind == Kind::RangePat);
                            self.pat(k, t, bm, by_ref);
                            self.in_range_pat = before;
                        }
                        _ => {}
                    }
                }
            }
            Kind::SlicePat => {
                let st = self.infer.shallow(t);
                // (Of an array of a known length, `rest @ ..` is an array of what is left.)
                let rest_len: Option<u128> = match tcx.kind(st) {
                    TyKind::Array(_, n) => match tcx.const_of(self.infer.resolve_const(n)) {
                        crate::ty::Const::Value(have) => Some(have.saturating_sub(kids.len() as u128 - 1)),
                        _ => None,
                    },
                    _ => None,
                };
                let elem = match tcx.kind(st) {
                    // `[_, _]` with no `..`: an array of that many.
                    TyKind::Array(e, n) => {
                        let rest = kids.iter().any(|&k| self.has_rest(k));
                        if !rest {
                            let len = self.mk(TyKind::Array(e, tcx.konst(crate::ty::Const::Value(kids.len() as u128))));
                            let probe = self.probe();
                            // (A parameter is not a number of elements.)
                            if matches!(tcx.const_of(self.infer.resolve_const(n)), crate::ty::Const::Param(_)) {
                                let _ = self.err(p, ErrorKind::MismatchedTypes);
                            } else if !self.infer.unify(st, len) {
                                self.rollback(probe);
                                match tcx.const_of(self.infer.resolve_const(n)) {
                                    crate::ty::Const::Value(_) => drop(self.err(p, ErrorKind::ArrayPatternLen)),
                                    crate::ty::Const::Param(_) => drop(self.err(p, ErrorKind::MismatchedTypes)),
                                    _ => {}
                                }
                            }
                        } else if let crate::ty::Const::Value(have) = tcx.const_of(self.infer.resolve_const(n))
                            && (kids.len() as u128 - 1) > have
                        {
                            let _ = self.err(p, ErrorKind::ArrayPatternMin);
                        }
                        e
                    }
                    TyKind::Slice(e) => e,
                    // Not known yet: with no `..`, an array of that many
                    // (`let [_, _] = a.into();`), as rustc infers it.
                    _ if self.refutable && self.infer.var_kind(st) == Some(VarKind::General) => {
                        self.err(p, ErrorKind::TypeLeftUnknown);
                        return;
                    }
                    _ => {
                        let e = self.infer.fresh();
                        let sl = if kids.iter().any(|&k| self.has_rest(k)) {
                            self.mk(TyKind::Slice(e))
                        } else {
                            self.mk(TyKind::Array(e, tcx.konst(crate::ty::Const::Value(kids.len() as u128))))
                        };
                        self.infer.unify(sl, t);
                        e
                    }
                };
                for &k in &kids {
                    if ast.kind(k) == Kind::RestPat {
                        continue;
                    }
                    // `rest @ ..` binds the rest as a slice.
                    if ast.kind(k) == Kind::IdentPat && self.kids(k).iter().any(|&c| ast.kind(c) == Kind::RestPat) {
                        let sl = match rest_len {
                            Some(n) => self.mk(TyKind::Array(elem, tcx.konst(crate::ty::Const::Value(n)))),
                            None => self.mk(TyKind::Slice(elem)),
                        };
                        self.pat(k, sl, bm, by_ref);
                        continue;
                    }
                    self.pat(k, elem, bm, by_ref);
                }
            }
            // `deref!(p)`: `p` matches what the value dereferences to.
            Kind::BuiltinPat if self.ast.token(kids[0]).0 == "deref" => {
                let s = self.norm(t);
                match self.deref_once(s) {
                    Some((x, how)) => {
                        if how == Adjust::OverloadedDeref
                            && let Some(tr) = self.lang("deref")
                        {
                            self.record_trait_method(p, tr, "deref", s, &[]);
                        }
                        self.pat(kids[1], x, bm, by_ref);
                    }
                    None => {
                        self.err(p, ErrorKind::DerefPatternNotDeref);
                    }
                }
            }
            Kind::BoxPat => {
                let inner = self.infer.fresh();
                if let Some(b) = self.lang_adt("owned_box", vec![inner]) {
                    self.infer.unify(b, t);
                }
                self.pat(kids[0], inner, bm, by_ref);
            }
            Kind::ConstBlock => {
                let ct = self.expr(kids[0], Some(t));
                self.infer.unify(ct, t);
            }
            _ => {
                self.err(p, ErrorKind::UnsupportedPattern);
            }
        }
    }

    /// Patterns against positional fields, with `..` at `rest`.
    fn positional(&mut self, pats: &[NodeId], fields: &[Ty], rest: Option<usize>, bm: Mutbl, by_ref: bool) {
        for (i, &sp) in pats.iter().enumerate() {
            if Some(i) == rest {
                continue;
            }
            let fi = match rest {
                Some(r) if i > r => fields.len().saturating_sub(pats.len() - i),
                _ => i,
            };
            let ft = fields.get(fi).copied().unwrap_or_else(|| self.tcx.error());
            self.pat(sp, ft, bm, by_ref);
        }
    }

    /// The field types of a tuple struct or variant named by `path`, made
    /// to match `t`.
    fn ctor_fields(&mut self, p: NodeId, path: NodeId, t: Ty) -> Vec<Ty> {
        let ct = self.path_value(p, path);
        match self.tcx.kind(self.infer.shallow(ct)) {
            TyKind::FnDef(d, l) => match self.callable_sig(d, l) {
                Some((inputs, output)) => {
                    if !self.infer.unify(output, t) {
                        self.err(p, ErrorKind::PatternOfOtherType);
                        return vec![self.tcx.error(); inputs.len()];
                    }
                    inputs
                }
                None => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// The named fields of the struct or variant `path` names, made to
    /// match `t`.
    fn named_fields(&mut self, path: NodeId, t: Ty) -> (Ty, Vec<(&'s str, Ty)>) {
        let tcx = self.tcx;
        // Through a type alias (`Variant { span, .. }`) or an associated
        // type (`<Foo as A>::Assoc { br }`): the struct it names, with its
        // arguments.
        let aliased = match self.res(path) {
            Some(Res::Def(d)) => self.r.defs[d.0 as usize].kind == DefKind::TypeAlias,
            Some(Res::Partial(..)) => self.ast.child(path, Kind::QSelf).is_some(),
            _ => false,
        };
        if aliased {
            let mut l = Lower {
                tcx,
                env: &self.env,
                expanding: FastSet::default(),
                impl_self: None,
                holes: true,
                k: self.k,
                file: self.file,
                owner: self.owner,
                failed: false,
            };
            let pt = l.path_ty(path);
            let pt = self.fill_holes(pt);
            let pt = self.norm(pt);
            if let TyKind::Adt(d, l) = tcx.kind(pt)
                && let Some(v) = tcx.adts.get(&d).and_then(|a| a.variants.first().cloned())
            {
                self.infer.unify(pt, t);
                let (params, args) = (tcx.all_params(d), tcx.tys(l));
                let fields = v.fields.iter().map(|f| (f.name, self.field_ty(subst(tcx, f.ty, &params, &args)))).collect();
                return (pt, fields);
            }
        }
        let (owner, variant) = match self.res(path) {
            Some(Res::Def(d)) => match self.r.defs[d.0 as usize].kind {
                DefKind::Struct | DefKind::Union => (Some(*d), tcx.adts.get(d).and_then(|a| a.variants.first().cloned())),
                DefKind::Variant => {
                    let e = tcx.generics[d.0 as usize].parent;
                    (e, e.and_then(|e| tcx.adts.get(&e)).and_then(|a| a.variants.iter().find(|v| v.def == Some(*d)).cloned()))
                }
                _ => (None, None),
            },
            Some(Res::SelfTy(f, s)) => match tcx.self_ty.get(&(self.k, *f, *s)).map(|&t| tcx.kind(self.norm(t))) {
                Some(TyKind::Adt(a, _)) => (Some(a), tcx.adts.get(&a).and_then(|x| x.variants.first().cloned())),
                _ => (None, None),
            },
            Some(Res::Partial(base, 1)) => {
                let name = self.last_segment_name(path);
                let base = (**base).clone();
                match self.base_ty(path, &base).map(|b| tcx.kind(self.infer.shallow(b))) {
                    Some(TyKind::Adt(e, _)) => (Some(e), tcx.adts.get(&e).and_then(|a| a.variants.iter().find(|v| v.name == name).cloned())),
                    _ => (None, None),
                }
            }
            _ => (None, None),
        };
        let Some(owner) = owner else { return (tcx.error(), Vec::new()) };
        let params = tcx.all_params(owner);
        let args = self.infer.instantiate(&params);
        let at = self.mk(TyKind::Adt(owner, tcx.list(args.clone())));
        self.infer.unify(at, t);
        let fields = variant.map(|v| v.fields.iter().map(|f| (f.name, self.field_ty(subst(tcx, f.ty, &params, &args)))).collect()).unwrap_or_default();
        (at, fields)
    }

    /// A field's type in this body: `Str<R, R::Offset>` is `Str<R, O>` where
    /// `R: Reader<Offset = O>`. One with unknowns is left for later.
    fn field_ty(&mut self, t: Ty) -> Ty {
        let t = self.infer.resolve(t);
        if !has_projection_ty(self.tcx, t) || self.tcx.has_infer(t) || has_opaque(self.tcx, t) {
            return t;
        }
        let normalized = self.normalize(t, 1);
        if has_opaque(self.tcx, normalized) { t } else { normalized }
    }
}

/// Whether a node in generic arguments is an argument: a type, or a
/// constant written as a literal, a negated one or a block.
fn is_generic_arg(k: Kind) -> bool {
    is_type(k) || matches!(k, Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock)
}

/// Whether `t` has an `impl Trait` in it (at the top, behind references,
/// or among type arguments).
pub(super) fn has_projection_ty(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Projection(..) => true,
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => has_projection_ty(tcx, x),
        TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| has_projection_ty(tcx, x)),
        _ => false,
    }
}

pub(super) fn has_opaque(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Opaque(..) => true,
        TyKind::Ref(_, x) => has_opaque(tcx, x),
        TyKind::Slice(x) | TyKind::Array(x, _) => has_opaque(tcx, x),
        TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| has_opaque(tcx, x)),
        TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().any(|tr| tcx.tys(tr.args).iter().any(|&x| has_opaque(tcx, x)) || tr.bindings.iter().any(|b| has_opaque(tcx, b.1))),
        _ => false,
    }
}

/// Whether a type has an async block in it (an `async fn`'s future).
pub(super) fn has_async_block(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::AsyncBlock(..) => true,
        TyKind::Ref(_, x) => has_async_block(tcx, x),
        TyKind::Adt(_, l) | TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| has_async_block(tcx, x)),
        _ => false,
    }
}

/// `EPITOME_TYPECK_WHY`: print the errors whose reason has this in it.
fn why_filter() -> Option<&'static str> {
    static WHY: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    WHY.get_or_init(|| std::env::var("EPITOME_TYPECK_WHY").ok()).as_deref()
}

/// Whether a type has a `dyn` in it.
fn has_dyn(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Dyn(_) => true,
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) => has_dyn(tcx, x),
        TyKind::Adt(_, l) => tcx.tys(l).into_iter().any(|x| has_dyn(tcx, x)),
        _ => false,
    }
}

fn tcx_err(c: &FnCtxt<'_, '_>, t: Ty) -> bool {
    c.tcx.has_error(c.infer.resolve(t))
}

/// Whether a function pointer's signature has an `impl Trait` in it.
fn has_opaque_in_fn(tcx: &crate::ty::TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::FnPtr(sg) => {
            let sig = tcx.sig_of(sg);
            has_opaque(tcx, sig.output) || tcx.tys(sig.inputs).into_iter().any(|x| has_opaque(tcx, x))
        }
        _ => false,
    }
}
