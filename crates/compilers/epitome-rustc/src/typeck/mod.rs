//! Type checking function bodies (and the values of constants and
//! statics), in parallel: each body is a job of its own.
//!
//! A body is checked with fresh inference variables (`infer.rs`):
//! expressions are checked with the type expected of them where it is
//! known, patterns against the type they match, and the types of every
//! expression and pattern go in a side table indexed by node. At the end,
//! integer and float variables left free become `i32` and `f64`.
//!
//! Besides types, the tables keep what lowering needs to know of what
//! checking decided: the function each method call and overloaded
//! operator calls, with its generic arguments; the adjustments made to an
//! expression (autoderef, autoref, coercions); and, for patterns, how many
//! references each matched through and how each binding binds.

mod check;
mod obligations;
mod transmute;
pub mod infer;
mod traits;
pub mod solver_bridge;
mod constness;
mod coherence;
mod exhaustive;
mod forms;
mod gates;
mod items;
mod hr;
mod privacy;
mod unsafety;

/// The nodes with type errors, by crate and file.
fn wrong_nodes(res: &TypeckResults) -> crate::hash::FastMap<(u32, u32), crate::hash::FastSet<crate::ast::NodeId>> {
    let mut out: crate::hash::FastMap<(u32, u32), crate::hash::FastSet<crate::ast::NodeId>> = Default::default();
    for &(k, f, n, ref why) in &res.errors {
        if why.code().is_some() {
            out.entry((k, f)).or_default().insert(n);
        }
    }
    out
}
pub(crate) mod wf;

use crate::error::{Code, ErrorKind};
use crate::ast::{Kind, NodeId};
use crate::hash::{FastMap, FastSet};
use crate::pool;
use crate::resolve::{DefId, DefKind, Resolver};
use crate::session::{ParsedCrate, Session};
use crate::ty::{List, Mutbl, Pred, Ty, TyCtxt, TyKind};
use std::sync::Mutex;

/// What type checking found.
pub struct TypeckResults {
    /// The type of every expression and pattern: per crate, per file, by
    /// node.
    pub types: Vec<Vec<Vec<Option<Ty>>>>,
    /// Everything else, per crate, per file.
    pub tables: Vec<Vec<Tables>>,
    /// The bodies checked, by owner.
    pub bodies: Vec<DefId>,
    /// What each `impl Trait` is, in terms of its owner's generic
    /// parameters (from checking the owner's body).
    pub hidden: FastMap<crate::ty::OpaqueId, Ty>,
    /// The item each closure is written in.
    pub closure_owners: FastMap<crate::ty::ClosureId, DefId>,
    /// What each closure captures, in order.
    pub captures: FastMap<crate::ty::ClosureId, Vec<Capture>>,
    /// The locals an async block holds across an `.await`.
    pub held: FastMap<crate::ty::ClosureId, Vec<NodeId>>,
    pub stats: TypeckStats,
    /// The same counts for each crate's bodies.
    pub crate_stats: Vec<TypeckStats>,
    /// The bodies checked (or found to have none), for checking more on
    /// demand (`Session::typeck_owners`).
    pub checked: FastSet<DefId>,
    /// Every error found in a body: crate, file, node, and what.
    pub errors: Vec<(u32, u32, NodeId, ErrorKind)>,
    /// Auto-trait bounds of `impl Trait` types met before what they hide was known.
    pub deferred_auto: Vec<(u32, u32, NodeId, Ty, DefId)>,
    /// The counts behind `stats.reasons` and each crate's.
    reasons: FastMap<ErrorKind, usize>,
    crate_reasons: Vec<FastMap<ErrorKind, usize>>,
}

#[derive(Default, Debug)]
pub struct TypeckStats {
    pub bodies: usize,
    /// Bodies with no error type and no type left unknown.
    pub clean_bodies: usize,
    /// Expressions and patterns typed.
    pub nodes: usize,
    /// ... whose type has an error in it.
    pub error_nodes: usize,
    /// ... whose type was left unknown.
    pub unknown_nodes: usize,
    /// Why, most common first.
    pub reasons: Vec<(ErrorKind, usize)>,
}

/// A step that turns an expression's value into what its use wants, in
/// order. A method receiver `v` of `v.len()` (`v: &Vec<u8>`) is adjusted
/// by `[Deref, OverloadedDeref, Borrow(Not)]`: `&*Deref::deref(&*v)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Adjust {
    /// `*` of a reference, raw pointer or `Box`.
    Deref,
    /// `*` through `Deref::deref` (or `DerefMut::deref_mut` for a mutable
    /// use).
    OverloadedDeref,
    /// `&` or `&mut` (autoref, or the end of a deref coercion).
    Borrow(Mutbl),
    /// A pointer to something sized made a pointer to something unsized:
    /// `&[T; N]` to `&[T]`, `&T` or `Box<T>` to `dyn Trait`.
    Unsize,
    /// `!` to any type (the value never exists).
    NeverToAny,
    /// A function item made a function pointer.
    ReifyFnPointer,
    /// A closure that captures nothing made a function pointer.
    ClosureFnPointer,
}

impl std::fmt::Display for Adjust {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Adjust::Deref => "*",
            Adjust::OverloadedDeref => "*Deref",
            Adjust::Borrow(Mutbl::Not) => "&",
            Adjust::Borrow(Mutbl::Mut) => "&mut",
            Adjust::Unsize => "unsize",
            Adjust::NeverToAny => "never",
            Adjust::ReifyFnPointer => "fn-pointer",
            Adjust::ClosureFnPointer => "closure-fn-pointer",
        })
    }
}

/// A local a closure captures: the pattern that binds it, and whether the
/// closure holds its value (else a reference to it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Capture {
    pub local: NodeId,
    pub by_value: bool,
    /// Some use is of the variable itself, not only of a field of it.
    pub whole: bool,
}

/// How a binding binds the value it matches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindingMode {
    Value,
    Ref(Mutbl),
}

/// One file's tables, by node.
#[derive(Default)]
pub struct Tables {
    /// The function a method call, overloaded operator (`+`, `==`, unary
    /// `*`, `[]`) or call through the `Fn` traits calls, and its generic
    /// arguments (a trait method's start with `Self`).
    pub methods: FastMap<NodeId, (DefId, List)>,
    /// The adjustments made to an expression's value.
    pub adjustments: FastMap<NodeId, Vec<Adjust>>,
    /// How many references a pattern matched through before matching
    /// (default binding modes).
    pub pat_derefs: FastMap<NodeId, u32>,
    /// The `&` patterns that ate an inherited reference (`ref_pat_eat_one_layer_2024`).
    pub pat_eats: FastSet<NodeId>,
    /// The patterns that matched through a smart pointer (`deref_patterns`).
    pub pat_smart: FastSet<NodeId>,
    /// How each binding pattern binds.
    pub bindings: FastMap<NodeId, BindingMode>,
    /// The type of an adjusted expression after its adjustments (an
    /// unsizing's target, say).
    pub adjusted: FastMap<NodeId, Ty>,
    /// A written type that is an `impl Trait` the body defines, as written (the
    /// types of the body have it as its hidden type).
    pub opaque_written: FastMap<NodeId, Ty>,
    /// Calls a node makes without writing them, in order: a `for`'s
    /// `IntoIterator::into_iter` and `Iterator::next`, a `?`'s
    /// `Try::branch` and `FromResidual::from_residual`.
    pub implicit: FastMap<NodeId, Vec<(DefId, List)>>,
    /// The constant (or associated constant) a path used as a value
    /// names, and its generic arguments (an associated constant of a
    /// trait has `Self` first; monomorphisation picks the impl's).
    pub consts: FastMap<NodeId, (DefId, List)>,
    /// The features the impls a node's trait calls select are bound to
    /// (`#[unstable_feature_bound]`), as their crates wrote them.
    pub impl_uses: FastMap<NodeId, Vec<String>>,
}

/// One body to check.
#[derive(Clone, Copy)]
struct Body {
    owner: DefId,
    k: u32,
    file: u32,
    /// The function, constant or static.
    item: NodeId,
}

/// What one body's check gives.
struct BodyResult {
    owner: DefId,
    deferred: Vec<(NodeId, Ty, DefId)>,
    k: u32,
    file: u32,
    types: Vec<(NodeId, Ty)>,
    methods: Vec<(NodeId, DefId, List)>,
    consts: Vec<(NodeId, DefId, List)>,
    impl_uses: Vec<(NodeId, Vec<String>)>,
    adjustments: Vec<(NodeId, Vec<Adjust>)>,
    pat_derefs: Vec<(NodeId, u32)>,
    pat_eats: Vec<NodeId>,
    pat_smart: Vec<NodeId>,
    bindings: Vec<(NodeId, BindingMode)>,
    adjusted: Vec<(NodeId, Ty)>,
    opaque_written: Vec<(NodeId, Ty)>,
    implicit: Vec<(NodeId, DefId, List)>,
    hidden: Vec<(crate::ty::OpaqueId, Ty)>,
    closures: Vec<(crate::ty::ClosureId, DefId)>,
    captures: Vec<(crate::ty::ClosureId, Vec<Capture>)>,
    held: Vec<(crate::ty::ClosureId, Vec<NodeId>)>,
    errors: FastMap<ErrorKind, usize>,
    /// Each error, where it was found.
    located: Vec<(NodeId, ErrorKind)>,
    error_nodes: usize,
    unknown_nodes: usize,
}

pub use check::Index;

/// Trait selection and normalisation outside any body, for types whose
/// generic parameters have all been replaced (monomorphisation, layout).
/// Cheap to make: one per job.
pub struct Solver<'a, 's> {
    cx: check::FnCtxt<'a, 's>,
}

/// What makes a concrete type implement a trait.
#[derive(Clone, Debug)]
pub enum ImplSource {
    /// An impl (its index in `TyCtxt::impls`) with its arguments.
    Impl(usize, Vec<Ty>),
    /// Built in: closures and functions for the `Fn` traits, `Sized`,
    /// auto traits, ...
    Builtin,
}

impl<'a, 's> Solver<'a, 's> {
    pub fn new(tcx: &'a TyCtxt<'s>, r: &'a Resolver<'s>, crates: &'a [ParsedCrate<'s>], index: &'a Index<'s>) -> Self {
        // The first crate's root: no predicates to assume.
        let root = r.defs.iter().position(|d| d.parent.is_none()).map_or(DefId(0), |i| DefId(i as u32));
        let def = &r.defs[root.0 as usize];
        let mut cx = check::FnCtxt::new(tcx, r, crates, index, root, def.krate, def.file);
        cx.where_depth = 4;
        Solver { cx }
    }

    /// Makes opaque result types of functions the types they hide, when selecting `Fn` impls.
    pub fn set_hidden(&mut self, h: &'a FastMap<crate::ty::OpaqueId, Ty>) {
        self.cx.revealed = Some(h);
    }

    /// Tells the solver what closures hold by value, so that one is `Copy` only
    /// when those are (where it is checked in the body that holds it).
    pub fn set_held_upvars(&mut self, h: std::rc::Rc<FastMap<crate::ty::ClosureId, (DefId, Vec<Ty>)>>) {
        self.cx.held_upvars = Some(h);
    }

    /// A solver for the body of `owner`: what it may assume (its `where`
    /// clauses and its parents') is known.
    pub fn for_owner(tcx: &'a TyCtxt<'s>, r: &'a Resolver<'s>, crates: &'a [ParsedCrate<'s>], index: &'a Index<'s>, owner: DefId) -> Self {
        let def = &r.defs[owner.0 as usize];
        let mut cx = check::FnCtxt::new(tcx, r, crates, index, owner, def.krate, def.file);
        cx.where_depth = 4;
        cx.env_predicates();
        Solver { cx }
    }

    /// Whether values of `t` may be copied: unless it is known that they
    /// cannot be. (For deciding what is a move, where a wrong "move" is an
    /// error that is not there, and a wrong "copy" an error missed.)
    pub(super) fn overlaps(&mut self, i: usize, j: usize, k: u32, negative: bool) -> bool {
        self.cx.overlaps(i, j, k, negative)
    }

    pub(super) fn specializes(&mut self, a: usize, b: usize) -> bool {
        self.cx.specializes(a, b)
    }

    pub(super) fn self_types_overlap(&mut self, i: usize, j: usize) -> bool {
        self.cx.self_types_overlap(i, j)
    }

    pub fn may_be_copy(&mut self, t: Ty) -> bool {
        let tcx = self.cx.tcx;
        let Some(&copy) = tcx.lang.get("copy") else { return true };
        if tcx.has_error(t) || tcx.has_infer(t) || matches!(tcx.kind(t), TyKind::Never) {
            return true;
        }
        let s = self.cx.probe();
        self.cx.select_cycle = false;
        let sel = self.cx.select(t, copy, &[], 0);
        // (A `Copy` that needs itself overflows: rustc takes that as not `Copy`.)
        let cycle = std::mem::take(&mut self.cx.select_cycle);
        self.cx.rollback(s);
        !matches!(sel, traits::Select::No) && !cycle
    }

    /// Whether `t` may implement the lang-item trait `lang` at `targs`: unless
    /// it is known not to.
    pub fn may_implement(&mut self, t: Ty, lang: &str, targs: &[Ty]) -> bool {
        let tcx = self.cx.tcx;
        let Some(&tr) = tcx.lang.get(lang) else { return true };
        if tcx.has_error(t) || tcx.has_infer(t) || targs.iter().any(|&a| tcx.has_infer(a)) {
            return true;
        }
        let s = self.cx.probe();
        let sel = self.cx.select(t, tr, targs, 0);
        self.cx.rollback(s);
        !matches!(sel, traits::Select::No)
    }

    /// Whether `t` fails the auto trait `lang` (an `Unpin` of a type that
    /// holds a `PhantomPinned`).
    pub fn auto_trait_fails(&mut self, t: Ty, lang: &str) -> bool {
        let tcx = self.cx.tcx;
        let Some(&tr) = tcx.lang.get(lang) else { return false };
        if tcx.has_error(t) || tcx.has_infer(t) {
            return false;
        }
        let s = self.cx.probe();
        let r = self.cx.auto_fails(t, tr, &mut Vec::new());
        self.cx.rollback(s);
        r
    }

    /// Whether `t` implements the lang-item trait `lang` (taking no arguments).
    pub fn implements_lang(&mut self, t: Ty, lang: &str) -> bool {
        let tcx = self.cx.tcx;
        let Some(&tr) = tcx.lang.get(lang) else { return false };
        if tcx.has_error(t) || tcx.has_infer(t) {
            return false;
        }
        let s = self.cx.probe();
        let sel = self.cx.select(t, tr, &[], 0);
        self.cx.rollback(s);
        matches!(sel, traits::Select::Yes(_))
    }

    /// Whether the where clause `p`, which names no parameters, is known
    /// not to hold (a trivially false bound: rustc replaces the body of
    /// what has one by `unreachable`).
    pub fn pred_fails(&mut self, p: &Pred) -> bool {
        let tcx = self.cx.tcx;
        let plain = |t: Ty| !crate::mono::has_param_or_infer(tcx, t) && !tcx.has_error(t);
        match p {
            Pred::Trait(t, tr) => {
                let args = tcx.tys(tr.args);
                if !plain(*t) || !args.iter().all(|&a| plain(a)) {
                    return false;
                }
                // (The solver takes `Sized` as holding for all, for type checking.)
                if tcx.lang.get("sized") == Some(&tr.def) && matches!(tcx.kind(*t), TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_)) {
                    return true;
                }
                let s = self.cx.probe();
                let sel = self.cx.select(*t, tr.def, &args, 0);
                self.cx.rollback(s);
                matches!(sel, traits::Select::No)
            }
            Pred::Projection(t, assoc, l, ty) => {
                let mut args = vec![*t];
                args.extend(tcx.tys(*l));
                if !args.iter().all(|&a| plain(a)) || !plain(*ty) {
                    return false;
                }
                let s = self.cx.probe();
                let got = self.cx.project(*assoc, &args, 0);
                let got = got.map(|g| {
                    let g = self.cx.normalize(g, 1);
                    self.cx.infer.resolve(g)
                });
                self.cx.rollback(s);
                got.is_some_and(|g| plain(g) && g != *ty)
            }
        }
    }

    /// Whether `t` has an impl of `Drop` of its own.
    pub fn has_drop_impl(&mut self, t: Ty) -> bool {
        let tcx = self.cx.tcx;
        let Some(&drop) = tcx.lang.get("drop") else { return false };
        if tcx.has_error(t) || tcx.has_infer(t) {
            return false;
        }
        let s = self.cx.probe();
        let sel = self.cx.select(t, drop, &[], 0);
        self.cx.rollback(s);
        matches!(sel, traits::Select::Yes(traits::Source::Impl(..)))
    }

    /// `t` with its projections worked out.
    pub fn normalize(&mut self, t: Ty) -> Ty {
        let mut t = t;
        for _ in 0..4 {
            let n = self.cx.normalize(t, 1);
            let n = self.cx.infer.resolve(n);
            if n == t {
                break;
            }
            t = n;
        }
        t
    }

    /// How `t: tr<targs>` holds, if it does unambiguously.
    pub fn select(&mut self, t: Ty, tr: DefId, targs: &[Ty]) -> Option<ImplSource> {
        self.select_skipping(t, tr, targs, &[])
    }

    /// `select`, the impls in `skip` left out: where the impl taken does
    /// not define an item, the impl it specialises that does.
    fn select_skipping(&mut self, t: Ty, tr: DefId, targs: &[Ty], skip: &[usize]) -> Option<ImplSource> {
        let s = self.cx.probe();
        let sel = if skip.is_empty() { self.cx.select(t, tr, targs, 0) } else { traits::Select::Ambiguous };
        let got = match sel {
            traits::Select::Yes(traits::Source::Impl(i, args)) => {
                let args = args.into_iter().map(|a| self.cx.infer.resolve(a)).collect();
                Some(ImplSource::Impl(i, args))
            }
            traits::Select::Yes(_) => Some(ImplSource::Builtin),
            traits::Select::Ambiguous => self.cx.select_specific(t, tr, targs, skip).map(|(i, args)| {
                let args = args.into_iter().map(|a| self.cx.infer.resolve(a)).collect();
                ImplSource::Impl(i, args)
            }),
            traits::Select::No => None,
        };
        self.cx.rollback(s);
        got
    }

    /// The function a call of trait method `item` at `args` (`Self`, the
    /// trait's other arguments, then the method's own) runs: the impl's
    /// method with its arguments, or the trait's default method. `None`
    /// for a built-in impl (a closure's `call`, say) or no impl.
    pub fn resolve_method(&mut self, item: DefId, args: &[Ty]) -> Option<(DefId, Vec<Ty>)> {
        let tcx = self.cx.tcx;
        let Some(tr) = self.cx.trait_of(item) else { return Some((item, args.to_vec())) };
        let ntrait = tcx.all_params(tr).len();
        let (self_ty, targs) = (args[0], &args[1..ntrait.min(args.len())]);
        let name = self.cx.r.defs[item.0 as usize].name;
        // Where the impl taken does not define the item (a specialising
        // impl leaves out what it does not change, as `ZipImpl`'s for
        // `TrustedRandomAccess` does `fold`), the impl it specialises that
        // does, and failing those the trait's own body.
        let mut skip = Vec::new();
        loop {
            let sel = match self.select_skipping(self_ty, tr, targs, &skip) {
                Some(s) => s,
                None if skip.is_empty() => return None,
                None => return Some((item, args.to_vec())),
            };
            match sel {
                ImplSource::Impl(i, iargs) => {
                    let m = self.cx.r.defs[tcx.impls[i].def.0 as usize].module?;
                    if let Some(crate::resolve::Res::Def(f)) =
                        self.cx.r.modules[m.0 as usize].names.get(&(name, crate::resolve::Ns::Value)).map(|b| &b.res)
                    {
                        let mut a = iargs;
                        a.extend_from_slice(&args[ntrait.min(args.len())..]);
                        return Some((*f, a));
                    }
                    skip.push(i);
                }
                // A `gen` block has `next` of its own; the rest of `Iterator` is the trait's.
                ImplSource::Builtin
                    if name != "next"
                        && matches!(tcx.kind(self_ty), crate::ty::TyKind::GenBlock(_, _, _, false))
                        && tcx.lang.get("iterator") == Some(&tr) =>
                {
                    return Some((item, args.to_vec()));
                }
                ImplSource::Builtin => return None,
            }
        }
    }
}

/// The error codes of type checking that this checker gives, from its
/// bodies (not yet from signatures, nor those of name resolution such as
/// E0425). A UI test is of it when all the errors it expects have one of
/// these.
pub const CODES: &[Code] = &[
    Code::E0004,
    Code::E0005,
    Code::E0133,
    Code::E0364,
    Code::E0365,

    Code::E0023,
    Code::E0027,
    Code::E0029,
    Code::E0030,
    Code::E0049,
    Code::E0050,
    Code::E0057,
    Code::E0063,
    Code::E0069,
    Code::E0070,
    Code::E0128,
    Code::E0191,
    Code::E0223,
    Code::E0224,
    Code::E0225,
    Code::E0229,
    Code::E0252,
    Code::E0254,
    Code::E0255,
    Code::E0364,
    Code::E0368,
    Code::E0379,
    Code::E0392,
    Code::E0401,
    Code::E0408,
    Code::E0422,
    Code::E0424,
    Code::E0426,
    Code::E0434,
    Code::E0435,
    Code::E0449,
    Code::E0530,
    Code::E0532,
    Code::E0559,
    Code::E0560,
    Code::E0562,
    Code::E0572,
    Code::E0573,
    Code::E0574,
    Code::E0592,
    Code::E0601,
    Code::E0605,
    Code::E0606,
    Code::E0610,
    Code::E0615,
    Code::E0637,
    Code::E0747,
    Code::E0782,

    Code::E0038,
    Code::E0053,
    Code::E0106,
    Code::E0117,
    Code::E0119,
    Code::E0184,
    Code::E0185,
    Code::E0186,
    Code::E0195,
    Code::E0199,
    Code::E0200,
    Code::E0207,
    Code::E0210,
    Code::E0120,
    Code::E0204,
    Code::E0205,
    Code::E0404,
    Code::E0405,
    Code::E0412,
    Code::E0658,
    Code::E0046,
    Code::E0072,
    Code::E0107,
    Code::E0121,
    Code::E0124,
    Code::E0201,
    Code::E0261,
    Code::E0263,
    Code::E0323,
    Code::E0324,
    Code::E0325,
    Code::E0403,
    Code::E0407,
    Code::E0415,
    Code::E0416,
    Code::E0428,
    Code::E0437,
    Code::E0438,
    Code::E0603,
    Code::E0616,
    Code::E0624,
    Code::E0451,
    Code::E0423,
    Code::E0425,
    Code::E0432,
    Code::E0433,
    Code::E0026,
    Code::E0061,
    Code::E0080,
    Code::E0220,
    Code::E0277,
    Code::E0282,
    Code::E0308,
    Code::E0369,
    Code::E0599,
    Code::E0600,
    Code::E0608,
    Code::E0609,
    Code::E0614,
    Code::E0618,
];

impl Session {
    /// The errors type checking found in the bodies of crates `only` that
    /// have a rustc code, each where it is. (Those with none are where
    /// Epitome cannot check yet: `TypeckStats::reasons` counts them.)
    pub fn typeck_diagnostics(&self, crates: &[ParsedCrate<'_>], res: &TypeckResults, only: &[u32]) -> Vec<crate::borrowck::Diagnostic> {
        // A closure or array with an error inside it has no type of its
        // own to be mismatched.
        let located: FastSet<(u32, u32, crate::ast::NodeId)> =
            res.errors.iter().filter(|(k, _, _, why)| only.contains(k) && why.code().is_some()).map(|&(k, f, n, _)| (k, f, n)).collect();
        let spoilt = |k: u32, f: u32, n: crate::ast::NodeId| {
            let ast = &crates[k as usize].files[f as usize].ast;
            if !matches!(ast.kind(n), Kind::Closure | Kind::Array | Kind::ArrayRepeat | Kind::Match) {
                return false;
            }
            let mut stack = ast.children(n).to_vec();
            while let Some(c) = stack.pop() {
                if located.contains(&(k, f, c)) {
                    return true;
                }
                stack.extend_from_slice(ast.children(c));
            }
            false
        };
        let mut found: Vec<(crate::borrowck::Diagnostic, (u32, u32, crate::ast::NodeId))> = res
            .errors
            .iter()
            .filter(|(k, _, _, why)| only.contains(k) && why.code().is_some())
            .filter(|&&(k, f, n, ref why)| why.code() != Some(Code::E0308) || !spoilt(k, f as u32, n))
            // (A `#[custom_mir]` body is no Rust: its statements are not type checked.)
            .filter(|&&(k, f, n, _)| {
                let ast = &crates[k as usize].files[f as usize].ast;
                let at = ast.node(n);
                !ast.children(ast.root).iter().any(|&i| {
                    ast.kind(i) == Kind::Fn && { let o = ast.origin_of(at.first as usize); ast.node(i).first <= o && o < ast.node(i).end } && crate::session::has_attribute(ast, i, "custom_mir")
                })
            })
            .map(|(k, f, n, why)| {
                let ast = &crates[*k as usize].files[*f as usize].ast;
                let mut why = why.clone();
                // The same fault by another name: `a += b` of types with no
                // such operator, and a closure given the wrong arguments.
                if why == ErrorKind::BinaryOpNotImplemented
                    && ast.kind(*n) == Kind::Binary
                    && ast.children(*n).get(1).is_some_and(|&op| {
                        let op = ast.text(op);
                        op.ends_with('=') && !matches!(op.as_str(), "==" | "!=" | "<=" | ">=")
                    })
                {
                    why = ErrorKind::AssignOpNotImplemented;
                }
                (self.diagnostic_at(ast, *n, *k, why), (*k, *f as u32, if ast.is_original(*n) { crate::ast::NodeId(0) } else { *n }))
            })
            .collect();
        // (The same fault at two nodes a macro made is two errors, as where
        // it is called twice and both are shown at the call.)
        found.sort_by(|(a, an), (b, bn)| (a.krate, &a.file, a.line, a.col, a.code, an).cmp(&(b.krate, &b.file, b.line, b.col, b.code, bn)));
        found.dedup();
        // (An operator a derive wrote is refused with the bound of the field it is for: both are said.)
        let refused: FastSet<(u32, String, usize, usize)> = res
            .errors
            .iter()
            .filter(|(k, f, n, why)| only.contains(k) && *why == ErrorKind::BinaryOpNotImplemented && crates[*k as usize].files[*f as usize].ast.kind(*n) == Kind::Binary)
            .map(|(k, f, n, why)| {
                let d = self.diagnostic_at(&crates[*k as usize].files[*f as usize].ast, *n, *k, why.clone());
                (d.krate, d.file.clone(), d.line, d.col as usize)
            })
            .collect();
        let mut out: Vec<crate::borrowck::Diagnostic> = found.into_iter().map(|x| x.0).collect();
        // A bound judged where a type is already wrong says nothing new.
        // (Where the bound is judged before it, as a binding's type is
        // before its value's, it is a fault of its own.)
        let mut wrong: crate::hash::FastMap<(u32, String, usize), usize> = Default::default();
        for d in out.iter().filter(|d| d.kind == ErrorKind::MismatchedTypes) {
            let e = wrong.entry((d.krate, d.file.clone(), d.line)).or_insert(usize::MAX);
            *e = (*e).min(d.col as usize);
        }
        out.retain(|d| {
            !matches!(d.kind, ErrorKind::TraitNotImplemented | ErrorKind::TraitAlsoNotImplemented(_))
                || wrong.get(&(d.krate, d.file.clone(), d.line)).is_none_or(|&c| (d.col as usize) < c)
        });
        // Nor does one at an operator already refused.
        out.retain(|d| d.code != Code::E0277 || !refused.contains(&(d.krate, d.file.clone(), d.line, d.col as usize)));
        out
    }

    /// Type checks every body of `crates`.
    pub fn typeck<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>) -> TypeckResults {
        let index = check::Index::new(tcx, r);
        self.typeck_with(crates, r, tcx, &index)
    }

    /// `typeck`, with an index of impls already made (to share with
    /// later stages).
    pub fn typeck_with<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, index: &Index<'s>) -> TypeckResults {
        let owners: Vec<DefId> = (0..r.defs.len() as u32).map(DefId).filter(|&d| body_of(r, d).is_some()).collect();
        let mut res = TypeckResults::empty(crates);
        self.typeck_owners(crates, r, tcx, index, &owners, &mut res);
        self.judge_leaks(crates, r, tcx, index, &mut res);
        res.errors.extend(wf::check_items(tcx, &crate::ty::lower::Env { r, crates }, index));
        check::check_item_consts(tcx, r, crates, index, &mut res.errors);
        // The blocks of enum discriminants have types too (their patterns are judged).
        for i in 0..r.defs.len() {
            let def = &r.defs[i];
            if def.kind != DefKind::Enum || def.parent.is_none() {
                continue;
            }
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            for &v in ast.children(def.node) {
                if ast.kind(v) != Kind::Variant {
                    continue;
                }
                if let Some(&e) = ast.children(v).iter().find(|&&c| ast.kind(c) == Kind::Block) {
                    let t = tcx.mk(crate::ty::TyKind::Int(crate::ty::IntTy::Isize));
                    let b = check::check_const_expr(tcx, r, crates, index, DefId(i as u32), def.krate, def.file, e, t);
                    if b.located.is_empty() && b.errors.is_empty() {
                        res.add(b);
                    }
                }
            }
        }
        constness::check_const_impls(tcx, r, crates, index, &mut res.errors);
        res.errors.extend(tcx.unfound.lock().unwrap().iter().cloned());
        res.errors.extend(hr::check(self, crates, r, tcx));
        wf::check_derives(tcx, &crate::ty::lower::Env { r, crates }, index, &mut res.errors);
        res
    }

    /// Judges again the auto-trait bounds of `impl Trait` types, now that the bodies that define
    /// them have said what they hide (an auto trait leaks through `impl Trait`).
    fn judge_leaks<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, index: &Index<'s>, res: &mut TypeckResults) {
        if res.deferred_auto.is_empty() {
            return;
        }
        // What each closure holds, of the types of its body.
        let mut held: FastMap<crate::ty::ClosureId, Vec<Ty>> = FastMap::default();
        for (&c, caps) in &res.captures {
            let (k, f, _) = tcx.closure_at(c);
            let types = &res.types[k as usize][f as usize];
            let mut v = Vec::new();
            for x in caps.iter().filter(|x| x.whole) {
                let Some(Some(t)) = types.get(x.local.0 as usize) else { continue };
                if has_param(tcx, *t) {
                    continue;
                }
                v.push(if x.by_value { *t } else { tcx.mk(crate::ty::TyKind::Ref(Mutbl::Not, *t)) });
            }
            for &l in res.held.get(&c).map(|v| v.as_slice()).unwrap_or(&[]) {
                if let Some(Some(t)) = types.get(l.0 as usize)
                    && !has_param(tcx, *t)
                {
                    v.push(*t);
                }
            }
            held.insert(c, v);
        }
        for (&c, locals) in &res.held {
            if res.captures.contains_key(&c) {
                continue;
            }
            let (k, f, _) = tcx.closure_at(c);
            let types = &res.types[k as usize][f as usize];
            let v: Vec<Ty> = locals.iter().filter_map(|l| types.get(l.0 as usize).copied().flatten()).filter(|t| !has_param(tcx, *t)).collect();
            held.insert(c, v);
        }
        let mut solver = Solver::new(tcx, r, crates, index);
        solver.cx.foreign_captured = held;
        let todo = std::mem::take(&mut res.deferred_auto);
        for (k, f, at, t, tr) in todo {
            let shown = crate::mono::reveal(tcx, &res.hidden, t);
            if shown == t && !check::has_async_block(tcx, t) || has_param(tcx, shown) {
                continue;
            }
            if solver.cx.auto_fails(shown, tr, &mut Vec::new()) && !res.errors.iter().any(|e| (e.0, e.1, e.2) == (k, f, at)) {
                res.errors.push((k, f, at, ErrorKind::TraitNotImplemented));
            }
        }
    }

    /// Types the constant expressions `exprs` (crate, file, node and
    /// expected type) that no body checked has.
    pub fn typeck_exprs<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        exprs: &[(u32, u32, NodeId, Ty)],
        res: &mut TypeckResults,
    ) {
        for &(k, f, e, t) in exprs {
            if res.types[k as usize][f as usize][e.0 as usize].is_some() {
                continue;
            }
            // The innermost item it is written in.
            let ast = &crates[k as usize].files[f as usize].ast;
            let within = |d: DefId| {
                let mut nodes = Vec::new();
                collect_nodes(ast, r.defs[d.0 as usize].node, &mut nodes);
                nodes.contains(&e)
            };
            let owner = (0..r.defs.len() as u32).rev().map(DefId).find(|&d| {
                let def = &r.defs[d.0 as usize];
                def.krate == k && def.file == f && def.parent.is_some() && matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Impl | DefKind::Trait | DefKind::Static | DefKind::Const | DefKind::AssocConst) && within(d)
            });
            if let Some(owner) = owner {
                // (Only for evaluating: what is wrong with it is for
                // `check_item_consts` to say, and it is then not run.)
                let b = check::check_const_expr(tcx, r, crates, index, owner, k, f, e, t);
                if b.located.is_empty() && b.errors.is_empty() {
                    res.add(b);
                }
            }
        }
    }

    /// Type checks the bodies of `owners` not checked yet, in parallel,
    /// adding what is found to `res`: for checking only the bodies a
    /// program reaches, as monomorphisation finds them
    /// (`collect_mono_items_lazily`).
    pub fn typeck_owners<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        owners: &[DefId],
        res: &mut TypeckResults,
    ) {
        let mut bodies = Vec::new();
        for &d in owners {
            if res.checked.insert(d)
                && let Some(b) = body_of(r, d)
            {
                bodies.push(b);
            }
        }
        let out: Mutex<Vec<BodyResult>> = Mutex::new(Vec::new());
        pool::run(self.threads(), bodies, |b, _| {
            if let Some(res) = check::check_body(tcx, r, crates, index, b.owner, b.k, b.file, b.item) {
                out.lock().unwrap().push(res);
            }
        });
        let mut out = out.into_inner().unwrap();
        // The `impl Trait`s a body with errors defines have an error type
        // for hidden type, as rustc has it: the bodies that found errors
        // are checked again with that known (what they make of it is silent).
        let mut fresh = out.iter().any(|b| !b.located.is_empty()) && self.taint_dyn(crates, r, tcx, index);
        // (A name that does not resolve is an error for certain; other errors found may yet be dropped.)
        for b in out.iter().filter(|b| b.located.iter().any(|l| l.1 == ErrorKind::UnresolvedPath)) {
            for &(o, _) in &b.hidden {
                fresh |= tcx.taint_opaque(o);
            }
        }
        if fresh {
            let again: Vec<Body> = out.iter().filter(|b| !b.located.is_empty() && !b.located.iter().any(|l| l.1 == ErrorKind::UnresolvedPath && !b.hidden.is_empty())).filter_map(|b| body_of(r, b.owner)).collect();
            let owners: FastSet<DefId> = again.iter().map(|b| b.owner).collect();
            out.retain(|b| !owners.contains(&b.owner));
            let redo: Mutex<Vec<BodyResult>> = Mutex::new(Vec::new());
            tcx.dyn_taint_active.store(true, std::sync::atomic::Ordering::Relaxed);
            pool::run(self.threads(), again, |b, _| {
                if let Some(res) = check::check_body(tcx, r, crates, index, b.owner, b.k, b.file, b.item) {
                    redo.lock().unwrap().push(res);
                }
            });
            tcx.dyn_taint_active.store(false, std::sync::atomic::Ordering::Relaxed);
            out.extend(redo.into_inner().unwrap());
        }
        // The same order whatever the threads did.
        out.sort_by_key(|b| b.owner);
        for b in out {
            res.add(b);
        }
        res.stats.reasons = crate::error::most_common(res.reasons.clone());
        for (s, r) in res.crate_stats.iter_mut().zip(&res.crate_reasons) {
            s.reasons = crate::error::most_common(r.clone());
        }
        res.bodies.sort();
    }
}

/// The body to check of item `d`, if it has one: a function's, a
/// constant's or a static's.
fn body_of(r: &Resolver, d: DefId) -> Option<Body> {
    let def = &r.defs[d.0 as usize];
    let has = def.parent.is_some() && matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::Const | DefKind::Static | DefKind::AssocConst | DefKind::Impl);
    has.then_some(Body { owner: d, k: def.krate, file: def.file, item: def.node })
}

impl TypeckResults {
    /// Results with no bodies checked yet, with room for every file of
    /// `crates`.
    pub fn empty(crates: &[ParsedCrate]) -> TypeckResults {
        TypeckResults {
            types: crates.iter().map(|c| c.files.iter().map(|f| vec![None; f.ast.nodes.len()]).collect()).collect(),
            tables: crates.iter().map(|c| c.files.iter().map(|_| Tables::default()).collect()).collect(),
            bodies: Vec::new(),
            hidden: FastMap::default(),
            closure_owners: FastMap::default(),
            captures: FastMap::default(),
            held: FastMap::default(),
            stats: TypeckStats::default(),
            crate_stats: crates.iter().map(|_| TypeckStats::default()).collect(),
            checked: FastSet::default(),
            reasons: FastMap::default(),
            crate_reasons: crates.iter().map(|_| FastMap::default()).collect(),
            errors: Vec::new(),
            deferred_auto: Vec::new(),
        }
    }

    /// Adds what checking one body found.
    fn add(&mut self, res: BodyResult) {
        self.bodies.push(res.owner);
        self.hidden.extend(res.hidden);
        self.deferred_auto.extend(res.deferred.into_iter().map(|(n, t, tr)| (res.k, res.file, n, t, tr)));
        self.closure_owners.extend(res.closures);
        self.captures.extend(res.captures);
        self.held.extend(res.held);
        for s in [&mut self.stats, &mut self.crate_stats[res.k as usize]] {
            s.bodies += 1;
            if res.error_nodes == 0 && res.unknown_nodes == 0 {
                s.clean_bodies += 1;
            }
            s.nodes += res.types.len();
            s.error_nodes += res.error_nodes;
            s.unknown_nodes += res.unknown_nodes;
        }
        let file = &mut self.types[res.k as usize][res.file as usize];
        for (n, t) in res.types {
            if let Some(slot) = file.get_mut(n.0 as usize) {
                *slot = Some(t);
            }
        }
        let t = &mut self.tables[res.k as usize][res.file as usize];
        t.methods.extend(res.methods.into_iter().map(|(n, d, l)| (n, (d, l))));
        t.consts.extend(res.consts.into_iter().map(|(n, d, l)| (n, (d, l))));
        t.impl_uses.extend(res.impl_uses);
        t.adjustments.extend(res.adjustments);
        t.pat_derefs.extend(res.pat_derefs);
        t.pat_eats.extend(res.pat_eats);
        t.pat_smart.extend(res.pat_smart);
        t.bindings.extend(res.bindings);
        t.adjusted.extend(res.adjusted);
        t.opaque_written.extend(res.opaque_written);
        for (n, d, l) in res.implicit {
            t.implicit.entry(n).or_default().push((d, l));
        }
        self.errors.extend(res.located.into_iter().map(|(n, why)| (res.k, res.file, n, why)));
        for (why, n) in res.errors {
            *self.crate_reasons[res.k as usize].entry(why.clone()).or_default() += n;
            *self.reasons.entry(why).or_default() += n;
        }
    }
}


impl TypeckResults {
    /// Each checked body's expressions and patterns with their types, in
    /// source order: `line:col text : type`.
    pub fn dump(&self, crates: &[ParsedCrate], r: &Resolver, tcx: &TyCtxt, sources: &crate::source::SourceMap) -> String {
        self.dump_crate(crates, r, tcx, sources, None)
    }

    /// `dump`, of crate `only` alone if given.
    pub fn dump_crate(
        &self,
        crates: &[ParsedCrate],
        r: &Resolver,
        tcx: &TyCtxt,
        sources: &crate::source::SourceMap,
        only: Option<u32>,
    ) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        for &d in &self.bodies {
            let def = &r.defs[d.0 as usize];
            if only.is_some_and(|k| k != def.krate) {
                continue;
            }
            let (k, f) = (def.krate as usize, def.file as usize);
            let ast = &crates[k].files[f].ast;
            let _ = writeln!(out, "{} {}", if matches!(def.kind, DefKind::Fn | DefKind::AssocFn) { "fn" } else { "const" }, r.def_path(d));
            let mut nodes = Vec::new();
            collect_nodes(ast, def.node, &mut nodes);
            let types = &self.types[k][f];
            for n in nodes {
                let Some(Some(t)) = types.get(n.0 as usize) else { continue };
                let tok = ast.token(n).0;
                let at = sources.find(tok).map(|s| {
                    let l = s.locate(tok);
                    format!("{}:{}", l.line, l.col)
                });
                let mut text = ast.text(n).replace('\n', " ");
                if text.len() > 48 {
                    let cut = (0..=45).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0);
                    text.truncate(cut);
                    text.push_str("...");
                }
                let tables = &self.tables[k][f];
                let method = tables.methods.get(&n).map(|m| format!("  [{}]", r.def_path(m.0))).unwrap_or_default();
                let mut extra = String::new();
                if let Some(a) = tables.adjustments.get(&n) {
                    let a: Vec<String> = a.iter().map(|x| x.to_string()).collect();
                    let _ = write!(extra, "  {{{}}}", a.join(", "));
                }
                if let Some(&d) = tables.pat_derefs.get(&n) {
                    let _ = write!(extra, "  {{through {d} &}}");
                }
                if let Some(BindingMode::Ref(m)) = tables.bindings.get(&n) {
                    let _ = write!(extra, "  {{by {}}}", if *m == Mutbl::Mut { "ref mut" } else { "ref" });
                }
                let _ = writeln!(out, "  {:8} {text} : {}{method}{extra}", at.unwrap_or_default(), tcx.display(r, *t));
            }
        }
        out
    }
}

/// The nodes under `n`, in source order, not entering nested items.
pub(crate) fn collect_nodes(ast: &crate::ast::Ast, n: NodeId, out: &mut Vec<NodeId>) {
    for &c in ast.children(n) {
        let k = ast.kind(c);
        if matches!(k, crate::ast::Kind::Fn | crate::ast::Kind::Impl | crate::ast::Kind::Mod | crate::ast::Kind::Struct | crate::ast::Kind::Enum | crate::ast::Kind::Trait) {
            continue;
        }
        out.push(c);
        collect_nodes(ast, c, out);
    }
}

/// Whether a type names a generic parameter.
pub(super) fn has_param(tcx: &TyCtxt, t: Ty) -> bool {
    use crate::ty::TyKind;
    match tcx.kind(t) {
        TyKind::Param(_) | TyKind::Projection(..) => true,
        TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) | TyKind::Opaque(_, l) | TyKind::Closure(_, _, l) | TyKind::AsyncBlock(_, _, l) => tcx.tys(l).into_iter().any(|x| has_param(tcx, x)),
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) => has_param(tcx, x),
        TyKind::Dyn(_) => true,
        _ => false,
    }
}

impl TyCtxt<'_> {
    /// Whether a type has an unbound inference variable in it.
    pub fn has_infer(&self, t: Ty) -> bool {
        match self.kind(t) {
            TyKind::Infer(_) => true,
            TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) | TyKind::Projection(_, l) | TyKind::Opaque(_, l) => {
                self.tys(l).into_iter().any(|x| self.has_infer(x))
            }
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Pat(x, ..) => self.has_infer(x),
            TyKind::Array(x, c) => self.has_infer(x) || matches!(self.const_of(c), crate::ty::Const::Infer(_)),
            TyKind::ConstArg(c) => matches!(self.const_of(c), crate::ty::Const::Infer(_)),
            TyKind::FnPtr(s) => {
                let s = self.sig_of(s);
                self.has_infer(s.output) || self.tys(s.inputs).into_iter().any(|x| self.has_infer(x))
            }
            TyKind::Closure(_, s, l) => {
                let s = self.sig_of(s);
                self.has_infer(s.output)
                    || self.tys(s.inputs).into_iter().any(|x| self.has_infer(x))
                    || self.tys(l).into_iter().any(|x| self.has_infer(x))
            }
            TyKind::AsyncBlock(_, o, l) | TyKind::Coroutine(_, o, l) | TyKind::GenBlock(_, o, l, _) => {
                self.has_infer(o) || self.tys(l).into_iter().any(|x| self.has_infer(x))
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::session::{CrateRoot, Options, Session};

    /// `--dump-types` of a test file (with `core`, if `with` names it),
    /// without positions.
    fn dump_with(path: &str, name: &str, with: Option<std::path::PathBuf>) -> String {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        let session = Session::new(Options { threads: 4, cfg: Some(crate::cfg::CfgSet::host()), ..Default::default() });
        let mut roots = Vec::new();
        if let Some(core) = with {
            roots.push(CrateRoot::new("core", core));
        }
        roots.push(CrateRoot::new(name, &file));
        let mut crates = session.parse_crates(roots);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let res = session.typeck(&crates, &r, &tcx);
        let k = crates.len() as u32 - 1;
        res.dump_crate(&crates, &r, &tcx, &session.sources, Some(k))
            .lines()
            .map(|l| match l.strip_prefix("  ") {
                Some(rest) => rest.split_once(' ').map_or(rest, |x| x.1).trim_start().to_string(),
                None => l.to_string(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn dump(path: &str) -> String {
        plain(&dump_with(path, "basic", None))
    }

    /// The dump without its `  {..}` notes (adjustments, binding modes).
    fn plain(s: &str) -> String {
        s.lines()
            .map(|l| match l.find("  {") {
                Some(i) => &l[..i],
                None => l,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `core` from the toolchain's rust-src, if it is installed.
    fn core_src() -> Option<std::path::PathBuf> {
        let out = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
        let root = std::path::PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
        let core = root.join("lib/rustlib/src/rust/library/core/src/lib.rs");
        core.exists().then_some(core)
    }

    #[test]
    fn const_argument_suffix_settles_the_parameters_type() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/const_param_type.rs", "const_param_type", Some(core)));
        let want = "foo::<_, 2_i32> : fn item const_param_type::foo<i32, 2>";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn associated_const_binding_settles_a_const_argument() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/const_binding.rs", "const_binding", Some(core)));
        let want = "bar::<_, ()> : fn item const_binding::bar<10, ()>";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn written_projection_requirements_guide_inference() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/wf_projection.rs", "wf_projection", Some(core)));
        let want = "_ : ()";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn argument_coerces_to_a_pointer_hint_with_unknowns() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/ptr_hint.rs", "ptr_hint", Some(core)));
        let want = "Some : fn item core::option::Option::Some<*mut u8>";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn closure_input_from_the_bound_not_naming_it() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/closure_own_bound.rs", "closure_own_bound", Some(core)));
        let calls: Vec<&str> = s.lines().filter(|l| l.starts_with("x.into()")).collect();
        let want = "x.into() : u32  [core::convert::Into::into]";
        assert!(calls.len() == 2 && calls.iter().all(|&l| l == want), "want two `{want}` in:\n{s}");
    }

    #[test]
    fn projection_chains_are_followed_far() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/deep_projection.rs", "deep_projection", Some(core)));
        let want = "b.anyone_can_call() : ()  [deep_projection::Trait::anyone_can_call]";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn reuse_impl_is_an_impl() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/reuse_impl.rs", "reuse_impl", Some(core)));
        for want in ["f.foo() : u8  [reuse_impl::Tr::foo]", "f.bar(1) : ()  [reuse_impl::Tr::bar]"] {
            assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
        }
    }

    #[test]
    fn method_found_before_deref_chain_settles_unknowns() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/deref_chain_unknowns.rs", "deref_chain_unknowns", Some(core)));
        let calls: Vec<&str> = s.lines().filter(|l| l.starts_with("x.method()")).collect();
        let want = "x.method() : ()  [deref_chain_unknowns::{impl}::method]";
        assert!(calls.len() == 2 && calls.iter().all(|&l| l == want), "want two `{want}` in:\n{s}");
    }

    #[test]
    fn assumed_bounds_do_not_pick_for_unknowns() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/assumed_ambiguity.rs", "assumed_ambiguity", Some(core)));
        // `G` is `D2` from `impl Fe<D2> for S`, not `D1` from the first bound.
        let want = "S.go() : u16  [assumed_ambiguity::Fe::go]";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn coinductive_cycle_settles_unknowns() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/coinductive.rs", "coinductive", Some(core)));
        let want = "impls_trait::<_, _> : fn item coinductive::impls_trait<u32, u32>";
        assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
    }

    #[test]
    fn impl_where_clauses_in_any_order() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let s = plain(&dump_with("tests/typeck/impl_where_order.rs", "impl_where_order", Some(core)));
        // `R` is `usize` from the closure's future, however the impl's
        // `where` clauses are ordered.
        for want in ["before(|| ready(1usize)) : Option<usize>", "after(|| ready(1usize)) : Option<usize>"] {
            assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
        }
    }

    #[test]
    fn traits_methods_and_closures() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let full = dump_with("tests/typeck/traits.rs", "traits", Some(core));
        // What lowering is told: adjustments, binding modes and the
        // methods operators and calls through `Fn` call.
        for want in [
            // `str::parse(&self)` takes the `&str` as it is: inherent
            // methods of types further along the autoderef chain count at
            // the first step their receiver fits.
            "a : &str",
            "Shape::Circle(r) : Shape  {through 1 &}",
            "r : &u32  {by ref}",
            "3 * r : u32  [core::ops::arith::Mul::mul]",
            "seen(x) : ()  [core::ops::function::FnMut::call_mut]",
        ] {
            assert!(full.lines().any(|l| l == want), "no `{want}` in:\n{full}");
        }
        let s = plain(&full);
        // Only this crate's bodies, which should have no error types.
        let ours: Vec<&str> =
            s.lines().skip_while(|l| !l.starts_with("fn traits::")).collect();
        assert!(!ours.is_empty(), "no bodies of `traits`");
        for l in &ours {
            assert!(!l.contains("{error}"), "error type in `traits`:\n{}", ours.join("\n"));
        }
        for want in [
            // A trait method through autoref, with its closure's parameter
            // from the `FnMut(Self::Item)` bound.
            "|s| match s { Shape::Circle(r) => 3 * r * r, ... : {closure}(&Shape) -> u32",
            "r : &u32",
            "3 * r * r : u32  [core::ops::arith::Mul::mul]",
            // `impl Trait` parameters and `&mut impl FnMut`.
            "seen(x) : ()  [core::ops::function::FnMut::call_mut]",
            "x : u32",
            // `?` through `Try`, and `parse` from the type wanted.
            "a.parse() : Result<u8, ParseIntError>  [core::str::{impl}::parse]",
            "a.parse().ok()? : u8",
            // `Default::default()` and `+` from bounds on an associated type.
            "Default::default() : <I as Iterator>::Item",
            "a + b : <I as Iterator>::Item  [core::ops::arith::Add::add]",
            // A `dyn Trait` method.
            "w.write_str(s) : Result<(), Error>  [core::fmt::Write::write_str]",
            // Patterns through references and iterator adapters.
            "(x, y) : (&u8, &u16)",
            "u16::from : fn item core::convert::From::from<u16, u8>",
            // `async` blocks and `.await`.
            "async { 1u8 } : {async block} -> u8",
            "async { 1u8 }.await : u8",
            "b : {async block} -> u16",
            "b.await : u16",
            "async {}.await : ()",
            // `async fn` calls: functions, methods, trait methods.
            "halve(4) : {async block} -> u16",
            "halve(4).await : u16",
            "c.tick() : {async block} -> u32  [traits::{impl}::tick]",
            "c.tick().await : u32",
            "s.read().await : u8",
            "read_any(&c).await : u8",
            "c.read().await : u8",
            // A closure's parameter from the `FnOnce` bound, not from the
            // `impl Trait` of the expected result.
            "mut c : Counter",
            "c.bump() : ()  [traits::{impl}::bump]",
        ] {
            assert!(ours.contains(&want), "no `{want}` in:\n{}", ours.join("\n"));
        }
        let awaits: Vec<&str> = ours.iter().copied().skip_while(|l| *l != "fn traits::awaits").collect();
        assert!(awaits.len() > 1 && !awaits.iter().any(|l| l.contains(" : ?")), "a type left unknown:\n{}", awaits.join("\n"));
        let async_fns: Vec<&str> = ours.iter().copied().skip_while(|l| *l != "fn traits::halve").collect();
        assert!(async_fns.len() > 1 && !async_fns.iter().any(|l| l.contains(" : ?")), "a type left unknown:\n{}", async_fns.join("\n"));
    }

    #[test]
    fn bodies_and_their_types() {
        let s = dump("tests/typeck/basic.rs");
        for want in [
            "Point { x, y } : Point",
            "self.x - o.x : i32",
            "dx * dx + dy * dy : i32",
            // Patterns bind by reference through `&Shape`.
            "r : &u32",
            "a : &Point",
            "((b.x - a.x) * (b.y - a.y)) as u32 : u32",
            // `0` becomes `u64` from what is added to it later.
            "0 : u64",
            "x : &u64",
            "p.dist2(&q) : i32  [basic::{impl}::dist2]",
            // The array's integers are `u64` from `sum(&arr)`, after.
            "arr : [u64; 3]",
            "1.5 : f64",
            "pair : (i32, f64)",
            "loop { break 7u8; } : u8",
            "|a: i32| a + 1 : {closure}(i32) -> i32",
            "c(d) : i32",
        ] {
            assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
        }
    }
}

/// Whether `c` is an error of a name that does not resolve.
pub fn is_name_error(c: crate::error::Code) -> bool {
    use crate::error::Code::*;
    matches!(c, E0403 | E0404 | E0405 | E0407 | E0408 | E0411 | E0412 | E0415 | E0416 | E0422 | E0423 | E0424 | E0425 | E0426 | E0428 | E0429 | E0430 | E0431 | E0432 | E0433 | E0434 | E0435 | E0531 | E0532 | E0574 | E0575 | E0576 | E0603)
}

/// "Type annotations needed" is not said once something else is wrong: a name
/// that does not resolve (found before any body is checked), or an error
/// earlier in the file (or at the same place).
pub fn quiet_ambiguity(session: &Session, crates: &[ParsedCrate<'_>], only: &[u32], diags: &mut Vec<crate::borrowck::Diagnostic>) {
    // (A field of unknown size is a bound unmet until the filters below are done.)
    let mut field_sized: FastSet<(u32, String, usize, usize)> = FastSet::default();
    for d in diags.iter_mut().filter(|d| d.kind == ErrorKind::FieldSizeUnknown) {
        field_sized.insert((d.krate, d.file.clone(), d.line, d.col as usize));
        d.kind = ErrorKind::TraitNotImplemented;
    }
    let spans = session.fn_spans(crates, only);
    let impls = session.impl_lines(crates, only);
    use crate::error::Code::*;
    let by_name = is_name_error;
    let _unused = |c: crate::error::Code| {
        matches!(c, E0403 | E0404 | E0405 | E0407 | E0408 | E0411 | E0412 | E0415 | E0416 | E0422 | E0423 | E0424 | E0425 | E0426 | E0428 | E0429 | E0430 | E0431 | E0432 | E0433 | E0434 | E0435 | E0531 | E0532 | E0574 | E0575 | E0576 | E0603)
    };
    let named: FastSet<u32> = diags.iter().filter(|d| by_name(d.code)).map(|d| d.krate).collect();
    let others: Vec<(u32, String, usize, usize)> = diags.iter().filter(|d| !matches!(d.code, E0282 | E0658 | E0061 | E0530 | E0392)).map(|d| (d.krate, d.file.clone(), d.line, d.col as usize)).collect();
    let diags_before = diags.clone();
    diags.retain(|d| {
        if d.code != E0282 {
            return true;
        }
        // A type found unknown where it must be known (a field, an index, a
        // pattern, a dereference of it) is said when it is met, whatever
        // else is wrong in the body; the ambiguity left at its end is not.
        if matches!(d.kind, ErrorKind::FieldOfUnknown | ErrorKind::IndexOfUnknown | ErrorKind::TupleRestOfUnknown | ErrorKind::DerefOfUnknown) {
            return !named.contains(&d.krate);
        }
        let inner = spans.get(&(d.krate, d.file.clone())).and_then(|v| v.iter().filter(|s| s.0 <= d.line && d.line <= s.1).min_by_key(|s| s.1 - s.0));
        match inner {
            Some(&(a, b)) => {
                // (A name that is not found in an item's signature, before the body, leaves an error type in it.)
                let in_item = |o: &crate::borrowck::Diagnostic| by_name(o.code) && o.krate == d.krate && o.file == d.file && o.line <= d.line && !spans.get(&(o.krate, o.file.clone())).is_some_and(|v| v.iter().any(|s| s.0 <= o.line && o.line <= s.1))
                    // (Not one in an impl's header: the bodies in it are still checked, with `Self` an error.)
                    && !impls.get(&(o.krate, o.file.clone())).is_some_and(|v| v.contains(&o.line));
                !diags_before.iter().any(in_item)
                && !others.iter().any(|o| o.0 == d.krate && o.1 == d.file && a <= o.2 && o.2 <= b)
                    && !diags_before.iter().any(|o| o.krate == d.krate && o.file == d.file && o.line <= d.line && !(a <= o.line && o.line <= b)
                        // (What is wrong in another function is not this one's.)
                        && !(o.code == E0277 && spans.get(&(o.krate, o.file.clone())).is_some_and(|v| v.iter().any(|s| s.0 <= o.line && o.line <= s.1 && !(s.0 <= d.line && d.line <= s.1))))
                        && !(by_name(o.code) || o.code == E0308 || o.code == E0282 || o.code == E0658 || o.code == E0029 || o.code == E0392))
            }
            None => !named.contains(&d.krate) && !others.iter().any(|o| o.0 == d.krate && o.1 == d.file && o.2 <= d.line),
        }
    });
    // (A private field of a struct literal is found by a later pass, which a name that is not there stops.)
    diags.retain(|d| d.kind != ErrorKind::PrivateFieldNamed || !named.contains(&d.krate));
    // (And a type that is wrong stops it as well.)
    let typed: FastSet<u32> = diags.iter().filter(|d| matches!(d.code, E0308 | E0599 | E0609 | E0610 | E0614 | E0615 | E0618 | E0061 | E0369 | E0277)).map(|d| d.krate).collect();
    diags.retain(|d| d.kind != ErrorKind::PrivateFieldNamed || !typed.contains(&d.krate));
    // A trait object of a trait that cannot be one (E0038), and a `Copy`
    // impl that cannot be (E0204), are said once: what else it makes
    // unsized or unbound is not.
    // (The bare trait of an `Item = Trait` binding leaves the `impl Iterator` itself to be judged: its own line keeps its errors.)
    let bare_lines: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0782 && std::fs::read_to_string(&d.file).is_ok_and(|t| t.lines().nth(d.line.saturating_sub(1)).is_some_and(|l| l.contains("Item =")))).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    let bad_dyn: FastSet<(u32, String)> = diags.iter().filter(|d| matches!(d.code, E0191 | E0117 | E0106)).map(|d| (d.krate, d.file.clone())).collect();
    // A bare trait (E0782) is an error type where it is written: in the item it is, not the others.
    let bare_spans: Vec<(u32, String, usize, usize)> = diags
        .iter()
        .filter(|d| d.code == E0782)
        .map(|d| {
            let text = std::fs::read_to_string(&d.file).unwrap_or_default();
            let lines: Vec<&str> = text.lines().collect();
            let end = (d.line..lines.len()).find(|&i| lines[i].starts_with('}')).map_or(lines.len(), |i| i + 1);
            (d.krate, d.file.clone(), d.line, end)
        })
        .collect();
    // What is made of a type that is not one (a `dyn` of a trait that is not
    // dyn compatible, a lifetime or a field that is not there) where it is
    // written is said once.
    let not_dyn: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0616 | E0435)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| !matches!(d.kind, ErrorKind::TraitNotImplemented | ErrorKind::MismatchedTypes) || !not_dyn.contains(&(d.krate, d.file.clone(), d.line)));
    // An impl whose trait is named with arguments it cannot have (E0107, E0229) is no impl to
    // compare with others (E0119), and a trait of the wrong count of arguments has no items to leave out.
    let wrong_header: Vec<(u32, String, usize, bool)> = diags.iter().filter(|d| matches!(d.code, E0107 | E0229)).map(|d| (d.krate, d.file.clone(), d.line, d.code == E0107)).collect();
    diags.retain(|d| {
        !(d.code == E0119 && wrong_header.iter().any(|b| b.0 == d.krate && b.1 == d.file && b.2 == d.line)
            || d.code == E0046 && wrong_header.iter().any(|b| b.3 && b.0 == d.krate && b.1 == d.file && b.2 == d.line))
    });
    // Impls that overlap or are not allowed are found before what they leave out is.
    // (Per trait: those of the trait of an impl that overlaps; for the others, crate-wide as before.)
    let incoherent: FastSet<u32> = diags.iter().filter(|d| matches!(d.code, E0117 | E0210) || d.code == E0119 && d.subject.is_none()).map(|d| d.krate).collect();
    let overlapped: FastSet<(u32, u32)> = diags.iter().filter(|d| d.code == E0119).filter_map(|d| d.subject.map(|s| (d.krate, s))).collect();
    diags.retain(|d| d.code != E0046 || !incoherent.contains(&d.krate) && !d.subject.is_some_and(|s| overlapped.contains(&(d.krate, s))));
    // (An impl that overlaps is not compared with its trait.)
    let overlapping: FastSet<u32> = diags.iter().filter(|d| d.code == E0119).map(|d| d.krate).collect();
    diags.retain(|d| d.code != E0053 || !overlapping.contains(&d.krate));
    // (Nor is the type of a constant argument in the header of one of the impls that overlap:
    // `[(); N]` of `N: u8` is no length, but the impls that conflict are what is said.)
    let overlap_lines: Vec<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0119).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !overlap_lines.iter().any(|b| b.0 == d.krate && b.1 == d.file && b.2.abs_diff(d.line) <= 1));
    // A `_` written in a signature has no size to say is not known.
    let holes: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0121).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::TraitNotImplemented || !holes.contains(&(d.krate, d.file.clone(), d.line)));
    // A signature with a lifetime missing has no type to be mismatched.
    let no_lifetime: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0106).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !no_lifetime.contains(&(d.krate, d.file.clone(), d.line)));
    let shadows: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0530).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !shadows.contains(&(d.krate, d.file.clone(), d.line)));
    // The `Clone` a `Copy` needs is not said of one that cannot be `Copy` for a `Drop`.
    let copy_drop: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0184).flat_map(|d| [(d.krate, d.file.clone(), d.line), (d.krate, d.file.clone(), d.line.saturating_sub(1))]).collect();
    diags.retain(|d| d.kind != ErrorKind::TraitNotImplemented || !copy_drop.contains(&(d.krate, d.file.clone(), d.line)));
    // What is made of `Self` of an outer item is not typed.
    let outer: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.kind == ErrorKind::OuterGeneric).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !outer.contains(&(d.krate, d.file.clone(), d.line)));
    // A trait object with two traits has no bounds to speak of on that line.
    let many: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.kind, ErrorKind::ManyTraits | ErrorKind::DynWithoutTrait)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::TraitNotImplemented || !many.contains(&(d.krate, d.file.clone(), d.line)));
    // The functions a glob `reuse` defines are not listed: none is missed in its file.
    // A method of a trait that was not one (`impl Alias for S`) is not missed.
    let not_trait: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0404).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.kind != ErrorKind::MethodNotFound || !not_trait.contains(&(d.krate, d.file.clone())));
    // A method called on a name that is no value (`Struct.new()`) is not missed.
    let not_value_here: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0423).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::MethodNotFound || !not_value_here.contains(&(d.krate, d.file.clone(), d.line)));
    // A constant where a type is wanted (or the reverse), said once: the count of arguments and an
    // ambiguous associated type at that place follow from it; so do mismatches where a name is not found.
    let wrong_sort: FastSet<(u32, String, usize, usize)> = diags.iter().filter(|d| d.kind == ErrorKind::ArgumentOrder).map(|d| (d.krate, d.file.clone(), d.line, d.col as usize)).collect();
    diags.retain(|d| !matches!(d.code, E0107 | E0223) || !wrong_sort.contains(&(d.krate, d.file.clone(), d.line, d.col as usize)));
    // The argument of the wrong sort is an error type: what it is mismatched with, or needs, on that line is not said.
    let wrong_line: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.kind == ErrorKind::ArgumentOrder).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| !matches!(d.kind, ErrorKind::MismatchedTypes | ErrorKind::TraitNotImplemented) || !wrong_line.contains(&(d.krate, d.file.clone(), d.line)));
    let bad_copy: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.kind, ErrorKind::NotCopy | ErrorKind::NotConstParamTy | ErrorKind::NotConstParamTyField)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    // The supertraits of a `ConstParamTy_` that cannot be implemented are not said, where the derive is.
    let bad_cpt: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.kind, ErrorKind::NotConstParamTy | ErrorKind::NotConstParamTyField)).flat_map(|d| [(d.krate, d.file.clone(), d.line), (d.krate, d.file.clone(), d.line.saturating_sub(1))]).collect();
    diags.retain(|d| !matches!(d.kind, ErrorKind::TraitNotImplemented | ErrorKind::TraitAlsoNotImplemented(_)) || !bad_cpt.contains(&(d.krate, d.file.clone(), d.line)) || field_sized.contains(&(d.krate, d.file.clone(), d.line, d.col as usize)));
    // An `impl Trait` where it is not allowed (E0562) has no type to be
    // mismatched with.
    // (A lifetime in the block of a `reuse` is in a body: the types there are not errors.)
    let in_reuse_block = |d: &crate::borrowck::Diagnostic| {
        d.code == E0261
            && std::fs::read_to_string(&d.file).is_ok_and(|t| {
                t.lines().nth(d.line.saturating_sub(1)).is_some_and(|l| l.trim_start().starts_with("reuse ") && l.find('{').is_some_and(|b| b + 1 < d.col as usize))
            })
    };
    let bad_impl: FastSet<(u32, String)> = diags.iter().filter(|d| matches!(d.code, E0562 | E0261 | E0405 | E0404 | E0201) && d.kind != ErrorKind::ReuseTwice && !in_reuse_block(d)).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !bad_impl.contains(&(d.krate, d.file.clone())));
    // An impl that is not allowed (E0210) or overlaps (E0119) says nothing of the bounds its header names.
    let bad_header: Vec<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0210 | E0119)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::TraitNotImplemented || !bad_header.iter().any(|b| b.0 == d.krate && b.1 == d.file && b.2 == d.line));
    // A bound whose trait is not found (`where X: Debug`) is not one the body
    // right under it fails.
    let lost_bound: Vec<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0405 | E0404)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| {
        d.kind != ErrorKind::TraitNotImplemented || !lost_bound.iter().any(|b| b.0 == d.krate && b.1 == d.file && d.line > b.2 && d.line - b.2 <= 3)
    });
    diags.retain(|d| {
        d.kind != ErrorKind::TraitNotImplemented
            || !bad_dyn.contains(&(d.krate, d.file.clone()))
                && (!bare_spans.iter().any(|b| b.0 == d.krate && b.1 == d.file && d.line >= b.2 && d.line <= b.3) || bare_lines.contains(&(d.krate, d.file.clone(), d.line)))
                && !bad_copy.contains(&(d.krate, d.file.clone(), d.line))
    });
    // A type written with the wrong generics or an undeclared lifetime is an
    // error type: it is not dyn incompatible, and has no bounds to fail.
    let bad_args: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0261 | E0107 | E0229)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    // (Of a signature: in a body, the trait object of what is not a type is still checked.)
    diags.retain(|d| {
        d.kind != ErrorKind::NotDynCompatible
            || !bad_args.contains(&(d.krate, d.file.clone(), d.line))
            || std::fs::read_to_string(&d.file).is_ok_and(|t| t.lines().nth(d.line.saturating_sub(1)).is_some_and(|l| l.trim_start().starts_with("let ") || l.trim_start().starts_with("as ")))
    });
    let undeclared: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0261 && !in_reuse_block(d)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::TraitNotImplemented || !undeclared.contains(&(d.krate, d.file.clone(), d.line)));
    // A count of arguments that is wrong is said instead of their sorts, and a bare trait object is
    // said instead of its bounds.
    let counted: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0107).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0747 || !counted.contains(&(d.krate, d.file.clone(), d.line)));
    // (An opaque type or a bound of the wrong count of arguments has nothing to be implemented for: `-> impl Trait<(), i32>`.)
    // (Of an item's header only: a call's own arguments are still judged.)
    diags.retain(|d| {
        d.kind != ErrorKind::TraitNotImplemented
            || !counted.contains(&(d.krate, d.file.clone(), d.line))
            || !std::fs::read_to_string(&d.file).is_ok_and(|t| {
                t.lines().nth(d.line.saturating_sub(1)).is_some_and(|l| {
                    let l = l.trim_start().trim_start_matches("pub ").trim_start_matches("const ").trim_start_matches("unsafe ");
                    l.starts_with("fn ") || l.starts_with("impl") || l.starts_with("struct ") || l.starts_with("trait ")
                })
            })
    });
    // (A path with the wrong number of arguments is an error type: what is passed to it is not mismatched.)
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !counted.contains(&(d.krate, d.file.clone(), d.line)));
    // (A parameter said twice is not unconstrained, and a bare trait is no function.)
    let twice: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0403).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.code != E0207 || !twice.contains(&(d.krate, d.file.clone())));
    let bare_file: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0782).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.code != E0618 || !bare_file.contains(&(d.krate, d.file.clone())));
    // A parameter bounded by what is not found, or a struct with a lifetime missing, is not unused or unconstrained.
    let lost_trait: Vec<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0404 | E0405 | E0106 | E0637)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0392 || !lost_trait.iter().any(|b| b.0 == d.krate && b.1 == d.file && b.2.abs_diff(d.line) <= 2));
    let lost_args: FastSet<(u32, String)> = diags.iter().filter(|d| matches!(d.code, E0107 | E0401 | E0412 | E0405 | E0404)).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.code != E0207 || !lost_args.contains(&(d.krate, d.file.clone())));
    // Fields said twice make a literal of that struct an error type.
    let doubled: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0124).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !doubled.contains(&(d.krate, d.file.clone())));
    let unnamed: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0425 | E0423 | E0433 | E0412)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0618 || !unnamed.contains(&(d.krate, d.file.clone(), d.line)));
    diags.retain(|d| d.code != E0191 || !counted.contains(&(d.krate, d.file.clone(), d.line)));
    let no_trait_line: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0405 | E0404)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    let barred_line: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0229).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| !matches!(d.code, E0107 | E0229) || !(no_trait_line.contains(&(d.krate, d.file.clone(), d.line)) && barred_line.contains(&(d.krate, d.file.clone(), d.line))));
    // (`S<impl Oops>`: the argument is not allowed, so its count is not said.)
    let no_impl_here: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0562).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.code != E0107 || !(no_trait_line.contains(&(d.krate, d.file.clone(), d.line)) && no_impl_here.contains(&(d.krate, d.file.clone()))));
    let missing_fields: Vec<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0063).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !missing_fields.iter().any(|b| b.0 == d.krate && b.1 == d.file && b.2.abs_diff(d.line) <= 3));
    // A method or an impl with something else wrong is not compared with its trait.
    let off_trait: FastSet<(u32, String)> = diags.iter().filter(|d| matches!(d.code, E0425 | E0412 | E0405)).map(|d| (d.krate, d.file.clone())).collect();
    let short_impl: Vec<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0046).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0053 || !off_trait.contains(&(d.krate, d.file.clone())) && !short_impl.iter().any(|b| b.0 == d.krate && b.1 == d.file && b.2.abs_diff(d.line) <= 3));
    let unconstrained: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0207 && d.kind != ErrorKind::UnconstrainedConst).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.code != E0046 || !unconstrained.contains(&(d.krate, d.file.clone())));
    // A constraint that is not allowed is not looked up.
    let barred: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0229).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0220 || !barred.contains(&(d.krate, d.file.clone(), d.line)));
    let bare: FastSet<(u32, String, usize)> = diags.iter().filter(|d| d.code == E0782).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0225 || !bare.contains(&(d.krate, d.file.clone(), d.line)));
    // A `dyn` of a trait that is not dyn compatible (E0038) is an error type
    // for the rest of the item it is written in: the bounds and mismatches
    // of what is made of it are not said.
    let mut tainted: Vec<(u32, String, usize, usize)> = Vec::new();
    let mut tainted_lets: Vec<(u32, String, usize, usize)> = Vec::new();
    for d in diags.iter().filter(|d| d.code == E0038) {
        let Ok(text) = std::fs::read_to_string(&d.file) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        // (An `impl dyn Trait` is the one that is checked: what is said in it stays.)
        if diags.iter().any(|o| o.code == E0038 && o.file == d.file && lines.get(o.line.saturating_sub(1)).is_some_and(|l| l.trim_start().starts_with("impl"))) {
            continue;
        }
        let end = (d.line..lines.len()).find(|&i| lines[i].starts_with('}')).map_or(lines.len(), |i| i + 1);
        tainted.push((d.krate, d.file.clone(), d.line, end));
        // A binding `let x: &dyn Bad = ..;` is an error type: what it is passed to is not mismatched.
        if lines.get(d.line.saturating_sub(1)).is_some_and(|l| l.trim_start().starts_with("let ")) {
            tainted_lets.push((d.krate, d.file.clone(), d.line, end));
        }
    }
    diags.retain(|d| d.kind != ErrorKind::MismatchedTypes || !tainted_lets.iter().any(|t| t.0 == d.krate && t.1 == d.file && d.line > t.2 && d.line <= t.3));
    // (A `let` or `static` that writes the `dyn` itself: what is unsized to it has no bounds to meet.)
    let same_line_dyn = |_k: u32, file: &String, line: usize| {
        std::fs::read_to_string(file).is_ok_and(|t| t.lines().nth(line.saturating_sub(1)).is_some_and(|l| {
            let l = l.trim_start();
            (l.starts_with("let ") || l.starts_with("static ")) && l.contains("dyn ")
        }))
    };
    diags.retain(|d| {
        // (On the line of the `dyn` itself too: the unsizing to it, which has no bounds to meet.)
        d.kind != ErrorKind::TraitNotImplemented || !tainted.iter().any(|t| t.0 == d.krate && t.1 == d.file && (d.line > t.2 || d.line == t.2 && same_line_dyn(t.0, &t.1, d.line)) && d.line <= t.3)
    });
    // An import that is not found is no path whose feature gate is checked.
    let lost_import: FastSet<(u32, String, usize)> = diags.iter().filter(|d| matches!(d.code, E0432 | E0433)).map(|d| (d.krate, d.file.clone(), d.line)).collect();
    diags.retain(|d| d.code != E0658 || !lost_import.contains(&(d.krate, d.file.clone(), d.line)));
    // A type with an undeclared lifetime is an error type wherever it is used.
    let lost_lifetime: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0261 && !in_reuse_block(d)).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.kind != ErrorKind::TraitNotImplemented || !lost_lifetime.contains(&(d.krate, d.file.clone())));
    // Overlapping impls (E0119) leave their methods uncompared with the trait.
    let overlap2: FastSet<(u32, String)> = diags.iter().filter(|d| d.code == E0119).map(|d| (d.krate, d.file.clone())).collect();
    diags.retain(|d| d.code != E0195 || !overlap2.contains(&(d.krate, d.file.clone())));
}
