//! Types, and the signatures of items.
//!
//! A type is a `Ty`: an index into an interned table of `TyKind`s, so equal
//! types have equal ids and a type is compared, copied and hashed as one
//! `u32`. Everything inside a `TyKind` is an id too (a `List` of generic
//! arguments, a `ConstId`, a `SigId`, a `DynId`, a `ParamId`, a `DefId`),
//! so `TyKind` is `Copy`.
//!
//! `collect.rs` gives every item its signature, keyed by its `DefId`:
//! generic parameters, the predicates of its bounds and `where` clause,
//! fields and variants, function signatures, impl headers, trait items,
//! and the types of aliases, constants and statics. `lower.rs` turns a type
//! written in the source into a `Ty`, using what name resolution found.
//!
//! There are no lifetimes in types: they matter for borrow checking, which
//! this compiler does not do, not for code generation.

pub(crate) mod collect;
pub(crate) mod lower;
mod print;

use crate::error::ErrorKind;
use crate::ast::NodeId;
use crate::hash::FastMap;
use crate::intern::Interner;
use crate::resolve::{DefId, Resolver};
use crate::session::{ParsedCrate, Session};

/// The types of an interned list, lent by the table. Taking them one at a
/// time gives each by value; `to_vec` copies them, for a caller that keeps
/// or changes the list.
#[derive(Clone, Copy, Debug)]
pub struct Tys<'a>(&'a [Ty]);

impl<'a> Tys<'a> {
    pub fn as_slice(self) -> &'a [Ty] {
        self.0
    }
}

impl std::ops::Deref for Tys<'_> {
    type Target = [Ty];
    fn deref(&self) -> &[Ty] {
        self.0
    }
}

impl<'a> IntoIterator for Tys<'a> {
    type Item = Ty;
    type IntoIter = std::iter::Copied<std::slice::Iter<'a, Ty>>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().copied()
    }
}

impl<'b> IntoIterator for &'b Tys<'_> {
    type Item = &'b Ty;
    type IntoIter = std::slice::Iter<'b, Ty>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

macro_rules! id {
    ($name:ident) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
        pub struct $name(pub u32);
    };
}

id!(Ty);
id!(List);
id!(ConstId);
id!(SigId);
id!(DynId);
id!(ParamId);
id!(OpaqueId);
id!(ClosureId);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IntTy {
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UintTy {
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FloatTy {
    F16,
    F32,
    F64,
    F128,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mutbl {
    Not,
    Mut,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TyKind {
    Bool,
    Char,
    Str,
    Int(IntTy),
    Uint(UintTy),
    Float(FloatTy),
    Never,
    /// `(A, B)`; `()` is the empty tuple.
    Tuple(List),
    Ref(Mutbl, Ty),
    Ptr(Mutbl, Ty),
    Array(Ty, ConstId),
    Slice(Ty),
    /// A struct, enum or union and its generic arguments.
    Adt(DefId, List),
    /// A function item (each has a type of its own) and its arguments.
    FnDef(DefId, List),
    FnPtr(SigId),
    Dyn(DynId),
    Param(ParamId),
    /// `<Args[0] as Trait<Args[1..]>>::Assoc`: the associated type's
    /// `DefId`, and the trait's arguments with the self type first.
    Projection(DefId, List),
    /// `impl Trait`, with the arguments of its owner's generic parameters
    /// (`TyCtxt::all_params` of the owner).
    Opaque(OpaqueId, List),
    /// A closure (by where it is written), its signature, and the arguments
    /// of the generic parameters of the item it is written in.
    Closure(ClosureId, SigId, List),
    /// An `async` block (by where it is written, as for a closure), the
    /// type of its value (its `Future::Output`), and the arguments of the
    /// generic parameters of the item it is written in.
    AsyncBlock(ClosureId, Ty, List),
    /// A coroutine (a closure marked `#[coroutine]`, by where it is
    /// written): the tuple of its resume, yield and return types, and the
    /// arguments of the generic parameters of the item it is written in.
    Coroutine(ClosureId, Ty, List),
    /// A `gen` block or `gen fn`'s result (`async gen` if the flag is
    /// set): an iterator (or async iterator) of the type its `yield`s
    /// give, with the arguments of the item it is written in.
    GenBlock(ClosureId, Ty, List, bool),
    /// A type from an `extern` block.
    Foreign(DefId),
    /// A pattern type, `pattern_type!(u32 is 1..)`: the type, holding only
    /// `start..=end` (two's complement, wrapping if `start > end`).
    Pat(Ty, ConstId, ConstId),
    /// An inference variable (only while checking a body).
    Infer(u32),
    /// A constant as a generic argument (`N`, `3`, `{ N + 1 }`), only in
    /// argument lists.
    ConstArg(ConstId),
    /// What a type that could not be worked out is; errors were reported.
    Error,
}

/// A constant in a type: an array length or a const generic argument.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Const {
    Value(u128),
    Param(ParamId),
    /// An expression not yet evaluated: crate, file and node.
    Expr(u32, u32, NodeId),
    /// `size_of::<T>()` (`[u8; size_of::<Self>()]`): kept apart from
    /// `Expr`, so that substitution reaches `T`.
    SizeOf(Ty),
    /// While checking a body: the inference variable a const parameter's
    /// argument is (bound, when known, to a `ConstArg`).
    Infer(u32),
    /// An array, tuple or struct of literals: a hash of its text, so that
    /// two of them differ when their texts do.
    Lit(u64),
    /// Arithmetic (`b'+'`, `b'-'`, `b'*'`) on constants one of which is a
    /// parameter (`N + 1`): compared by structure.
    Bin(u8, ConstId, ConstId),
    /// An anonymous constant (`6 + 1`) with the arguments of the item it is
    /// in (`generic_const_exprs`): the same as its value once they are all
    /// known, not before (a variable among them cannot be what holds it).
    Unev(ConstId, List),
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Abi {
    Rust,
    C,
    /// `"C-unwind"` (and `"system-unwind"`): C's convention, and a panic may
    /// unwind through it, which `C` does not allow.
    CUnwind,
    /// `"system"`: C's on these targets, but its own type.
    System,
    /// `"system-unwind"`.
    SystemUnwind,
    Other,
}

impl Abi {
    /// The ABI an `extern "..."` names: those that are C's on the targets
    /// supported (`"system"` is `"C"` but on 32-bit Windows).
    pub fn named(s: &str) -> Abi {
        match s {
            "Rust" => Abi::Rust,
            "C" => Abi::C,
            "system" => Abi::System,
            "C-unwind" => Abi::CUnwind,
            "system-unwind" => Abi::SystemUnwind,
            _ => Abi::Other,
        }
    }
}

/// A function's signature: parameter types (the receiver first for a
/// method) and result.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FnSig {
    pub inputs: List,
    pub output: Ty,
    pub unsafety: bool,
    pub variadic: bool,
    pub abi: Abi,
    /// `#[rustc_splat]`: the index of the parameter whose tuple a call spreads into arguments.
    pub splat: Option<u16>,
}

/// A trait, its arguments (without the self type), and associated type
/// bindings (`Item = u8`).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct TraitRef {
    pub def: DefId,
    pub args: List,
    pub bindings: Vec<(DefId, Ty)>,
    /// Bounds on associated types: `Iterator<Item: Copy>`.
    pub assoc_bounds: Vec<(DefId, TraitRef)>,
}

/// `dyn A + B`: its traits (the first is the principal, the rest auto
/// traits, in any order).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct DynData {
    pub traits: Vec<TraitRef>,
}

/// A predicate an item requires.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Pred {
    /// `self_ty: Trait<args>`.
    Trait(Ty, TraitRef),
    /// `<self_ty as Trait<args>>::Assoc == ty`, from `Assoc = ty` bounds.
    Projection(Ty, DefId, List, Ty),
}

#[derive(Clone, Debug)]
pub struct ParamDef<'s> {
    pub owner: DefId,
    /// Position in the owner's full parameter list (its parent's first).
    pub index: u32,
    pub name: &'s str,
    pub is_const: bool,
    /// Where it is declared (crate, file, node); `Self` of a trait has the
    /// trait's node.
    pub at: (u32, u32, NodeId),
}

/// An item's generic parameters (types and constants; lifetimes are not
/// kept).
#[derive(Clone, Debug, Default)]
pub struct Generics {
    pub parent: Option<DefId>,
    pub parent_count: u32,
    pub own: Vec<ParamId>,
    /// Defaults of the own parameters, where given.
    pub defaults: Vec<Option<Ty>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CtorKind {
    Named,
    Tuple,
    Unit,
}

#[derive(Clone, Debug)]
pub struct FieldDef<'s> {
    /// The name, or the position for a tuple field.
    pub name: &'s str,
    pub ty: Ty,
}

#[derive(Clone, Debug)]
pub struct VariantDef<'s> {
    /// The variant's own definition (none for a struct or union).
    pub def: Option<DefId>,
    pub name: &'s str,
    pub kind: CtorKind,
    pub fields: Vec<FieldDef<'s>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdtKind {
    Struct,
    Enum,
    Union,
}

#[derive(Clone, Debug)]
pub struct AdtDef<'s> {
    pub kind: AdtKind,
    pub variants: Vec<VariantDef<'s>>,
}

#[derive(Clone, Debug)]
pub struct ImplDef {
    pub def: DefId,
    pub self_ty: Ty,
    pub trait_ref: Option<TraitRef>,
    pub negative: bool,
    /// `default impl`: gives items to the impls that specialize it, and is no impl of the trait itself.
    pub partial: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TraitDef {
    /// Its supertraits, as predicates on `Self`.
    pub supertraits: Vec<TraitRef>,
    pub is_auto: bool,
}

/// An `impl Trait` type: who it belongs to, and its bounds.
#[derive(Clone, Debug)]
pub struct OpaqueDef {
    pub owner: DefId,
    pub bounds: Vec<TraitRef>,
    /// `impl !Trait`: the traits the hidden type must not have.
    pub neg_bounds: Vec<DefId>,
    /// `impl Trait + ?Sized`.
    pub maybe_sized: bool,
    /// The bounds written `const Trait` (true) or `[const] Trait` (false).
    pub const_bounds: Vec<(DefId, bool)>,
}

/// The types and signatures of a session's crates.
pub struct TyCtxt<'s> {
    types: Interner<TyKind>,
    lists: Interner<Vec<Ty>>,
    consts: Interner<Const>,
    sigs: Interner<FnSig>,
    dyns: Interner<DynData>,
    closures: Interner<(u32, u32, NodeId)>,
    pub params: Vec<ParamDef<'s>>,
    /// Per `DefId`: generics, predicates, and (where it has one) its type.
    pub generics: Vec<Generics>,
    pub predicates: Vec<Vec<Pred>>,
    /// A function a `reuse` defines out of a trait's: the arguments of the
    /// target (the trait's parameters, then its own) in terms of its own.
    pub reuse_args: FastMap<DefId, Vec<Ty>>,
    /// Negative bounds (`T: !Copy`): per item, the type and trait.
    pub neg_predicates: FastMap<DefId, Vec<(Ty, DefId)>>,
    /// Aliases (their target), constants, statics, and an impl's
    /// associated types; set once, when first worked out.
    type_of: Vec<std::sync::OnceLock<Ty>>,
    pub fn_sig: Vec<Option<SigId>>,
    pub adts: FastMap<DefId, AdtDef<'s>>,
    pub traits: FastMap<DefId, TraitDef>,
    pub impls: Vec<ImplDef>,
    /// Items by where they are (crate, file, node).
    pub(crate) def_at: FastMap<lower::At, DefId>,
    /// Generic parameters by where they are declared.
    pub(crate) param_at: FastMap<lower::At, ParamId>,
    /// The declared type of each const parameter (`const M: [u8; N]`).
    pub const_param_ty: FastMap<ParamId, Ty>,
    /// `Self` of each impl, trait and type definition, by its node.
    pub(crate) self_ty: FastMap<lower::At, Ty>,
    /// Lang items: `#[lang = "name"]` on an item.
    pub lang: FastMap<&'s str, DefId>,
    pub impl_index: FastMap<DefId, usize>,
    opaques: std::sync::Mutex<Vec<OpaqueDef>>,
    /// The `impl Trait` an alias is worked out to be, while its bounds are lowered (they may name the alias): its id and the node.
    pending_opaque: std::sync::Mutex<std::collections::HashMap<DefId, (OpaqueId, NodeId)>>,
    /// `impl Trait`s whose defining body has errors: their hidden type is an error type.
    tainted_opaques: std::sync::Mutex<crate::hash::FastSet<u32>>,
    /// Traits that are not dyn compatible: `dyn` of one is an error type (E0038 is said where it is written).
    tainted_traits: std::sync::Mutex<Option<crate::hash::FastSet<u32>>>,
    /// Whether `dyn` of those is an error type now (while bodies are checked again).
    pub dyn_taint_active: std::sync::atomic::AtomicBool,
    /// Why types came out as errors, with counts.
    errors: std::sync::Mutex<FastMap<ErrorKind, usize>>,
    /// Associated types named that no trait has, where they are written.
    pub(crate) unfound: std::sync::Mutex<Vec<(u32, u32, crate::ast::NodeId, ErrorKind)>>,
    /// The const arguments written in paths (`S<{}>`), each with the parameter it is for.
    pub(crate) const_sites: std::sync::Mutex<FastMap<(u32, u32, crate::ast::NodeId), ParamId>>,
    /// The values of constant expressions evaluated by running them
    /// (`lower/eval.rs`), by crate, file and node.
    pub(crate) evaluated: std::sync::Mutex<crate::hash::FastMap<(u32, u32, NodeId), u128>>,
    /// The values of constants at their arguments, likewise.
    pub(crate) const_images: std::sync::Mutex<crate::hash::FastMap<(crate::resolve::DefId, List), std::sync::Arc<crate::lower::Image>>>,
    /// The bytes of frame each future type (an `async` or `gen` body's closure
    /// at its arguments) is laid out with: what lowering its body needed.
    pub(crate) frame_sizes: std::sync::Mutex<crate::hash::FastMap<(ClosureId, List), u64>>,
    /// Inherent associated types named in paths (by the path's node): the
    /// item they are written in, the type, its impl and the impl's and
    /// the type's own arguments, where those are all known.
    /// `S<_>::T` written in a body: (the type with holes, its alias value, all parameters, arguments with holes, alias, impl).
    pub(crate) iat_pending: std::sync::Mutex<Vec<(Ty, Ty, Vec<ParamId>, Vec<Ty>, DefId, DefId)>>,
    pub(crate) iat_uses: std::sync::Mutex<FastMap<(u32, u32, NodeId), (DefId, DefId, DefId, Vec<Ty>)>>,
    /// Type aliases with where clauses named in paths (by the path's node): the item they are written in, the alias and its arguments.
    pub(crate) alias_uses: std::sync::Mutex<FastMap<(u32, u32, NodeId), (DefId, DefId, Vec<Ty>)>>,
    /// `unsafe<> T` written (by its node): the item it is in and the type it binds, which must be `Copy`.
    pub(crate) binder_uses: std::sync::Mutex<FastMap<(u32, u32, NodeId), (DefId, Ty)>>,
    /// `field_of!(T, a.b)` written: the type and the path, to judge privacy of.
    pub(crate) field_of_uses: std::sync::Mutex<FastMap<(u32, u32, NodeId), (Ty, Vec<String>)>>,
    /// How many items have a signature, and how many contain an error.
    pub sig_count: usize,
    pub sig_errors: usize,
}

impl<'s> TyCtxt<'s> {
    fn new(defs: usize) -> Self {
        TyCtxt {
            types: Interner::default(),
            lists: Interner::default(),
            consts: Interner::default(),
            sigs: Interner::default(),
            dyns: Interner::default(),
            closures: Interner::default(),
            params: Vec::new(),
            generics: vec![Generics::default(); defs],
            predicates: vec![Vec::new(); defs],
            reuse_args: FastMap::default(),
            neg_predicates: FastMap::default(),
            type_of: (0..defs).map(|_| std::sync::OnceLock::new()).collect(),
            fn_sig: vec![None; defs],
            adts: FastMap::default(),
            traits: FastMap::default(),
            impls: Vec::new(),
            def_at: FastMap::default(),
            param_at: FastMap::default(),
            const_param_ty: FastMap::default(),
            self_ty: FastMap::default(),
            lang: FastMap::default(),
            impl_index: FastMap::default(),
            opaques: std::sync::Mutex::new(Vec::new()),
            pending_opaque: std::sync::Mutex::new(std::collections::HashMap::new()),
            errors: std::sync::Mutex::new(FastMap::default()),
            unfound: Default::default(),
            const_sites: Default::default(),
            evaluated: Default::default(),
            iat_pending: Default::default(),
            iat_uses: Default::default(),
            alias_uses: Default::default(),
            binder_uses: Default::default(),
            field_of_uses: Default::default(),
            const_images: Default::default(),
            frame_sizes: Default::default(),
            sig_count: 0,
            sig_errors: 0,
            tainted_opaques: Default::default(),
            tainted_traits: Default::default(),
            dyn_taint_active: Default::default(),
        }
    }

    /// The type of an alias, constant or static, once worked out.
    pub fn type_of(&self, d: DefId) -> Option<Ty> {
        self.type_of[d.0 as usize].get().copied()
    }

    pub(crate) fn set_type_of(&self, d: DefId, t: Ty) -> Ty {
        *self.type_of[d.0 as usize].get_or_init(|| t)
    }

    pub fn opaque(&self, o: OpaqueId) -> OpaqueDef {
        self.opaques.lock().unwrap()[o.0 as usize].clone()
    }

    /// An id for the `impl Trait` at `node`, the whole of alias `owner`, before its bounds are known.
    pub(crate) fn reserve_opaque(&self, owner: DefId, node: NodeId) -> OpaqueId {
        let id = self.new_opaque(OpaqueDef { owner, bounds: Vec::new(), neg_bounds: Vec::new(), maybe_sized: false, const_bounds: Vec::new() });
        self.pending_opaque.lock().unwrap().insert(owner, (id, node));
        id
    }

    pub(crate) fn pending_opaque(&self, owner: DefId) -> Option<(OpaqueId, NodeId)> {
        self.pending_opaque.lock().unwrap().get(&owner).copied()
    }

    pub(crate) fn finish_opaque(&self, owner: DefId) {
        self.pending_opaque.lock().unwrap().remove(&owner);
    }

    pub(crate) fn fill_opaque(&self, id: OpaqueId, o: OpaqueDef) {
        self.opaques.lock().unwrap()[id.0 as usize] = o;
    }

    /// Says the hidden type of `o` is an error type (its defining body has errors); true if that is new.
    pub fn taint_opaque(&self, o: OpaqueId) -> bool {
        self.tainted_opaques.lock().unwrap().insert(o.0)
    }

    /// Whether the dyn-incompatible traits are known yet; says they are, true if they were not.
    pub fn begin_dyn_taint(&self, found: impl FnOnce() -> Vec<DefId>) -> bool {
        let mut g = self.tainted_traits.lock().unwrap();
        if g.is_some() {
            return false;
        }
        *g = Some(found().into_iter().map(|d| d.0).collect());
        true
    }

    pub fn trait_tainted(&self, d: DefId) -> bool {
        self.dyn_taint_active.load(std::sync::atomic::Ordering::Relaxed) && self.tainted_traits.lock().unwrap().as_ref().is_some_and(|s| s.contains(&d.0))
    }

    pub fn opaque_tainted(&self, o: OpaqueId) -> bool {
        let t = self.tainted_opaques.lock().unwrap();
        !t.is_empty() && t.contains(&o.0)
    }

    pub(crate) fn new_opaque(&self, o: OpaqueDef) -> OpaqueId {
        let mut v = self.opaques.lock().unwrap();
        v.push(o);
        OpaqueId(v.len() as u32 - 1)
    }

    /// Counts a type that came out as an error, by reason.
    pub(crate) fn note_error(&self, why: ErrorKind) {
        *self.errors.lock().unwrap().entry(why).or_default() += 1;
    }

    pub fn mk(&self, k: TyKind) -> Ty {
        Ty(self.types.intern(k))
    }

    pub fn kind(&self, t: Ty) -> TyKind {
        *self.types.get(t.0)
    }

    pub fn list(&self, tys: Vec<Ty>) -> List {
        List(self.lists.intern(tys))
    }

    pub fn tys(&self, l: List) -> Tys<'_> {
        Tys(self.lists.get(l.0))
    }

    pub(crate) fn evaluated_const(&self, d: crate::resolve::DefId, args: List) -> Option<std::sync::Arc<crate::lower::Image>> {
        self.const_images.lock().unwrap().get(&(d, args)).cloned()
    }

    /// Every constant written as an expression, so far.
    pub(crate) fn const_exprs(&self) -> Vec<ConstId> {
        self.consts.ids().into_iter().map(ConstId).filter(|&c| matches!(self.const_of(c), Const::Expr(..))).collect()
    }

    pub fn konst(&self, c: Const) -> ConstId {
        ConstId(self.consts.intern(c))
    }

    pub fn const_of(&self, c: ConstId) -> Const {
        self.consts.get(c.0).clone()
    }

    pub fn sig(&self, s: FnSig) -> SigId {
        SigId(self.sigs.intern(s))
    }

    pub fn sig_of(&self, s: SigId) -> FnSig {
        self.sigs.get(s.0).clone()
    }

    pub fn dyn_(&self, d: DynData) -> DynId {
        DynId(self.dyns.intern(d))
    }

    pub fn dyn_of(&self, d: DynId) -> DynData {
        self.dyns.get(d.0).clone()
    }

    /// The id of the closure written at node `at` (crate, file, node).
    pub fn closure_id(&self, at: (u32, u32, NodeId)) -> ClosureId {
        ClosureId(self.closures.intern(at))
    }

    pub fn closure_at(&self, c: ClosureId) -> (u32, u32, NodeId) {
        *self.closures.get(c.0)
    }

    pub fn unit(&self) -> Ty {
        let empty = self.list(Vec::new());
        self.mk(TyKind::Tuple(empty))
    }

    /// `Pin<t>`, for `&pin mut T` and `&pin const T` (`t` itself if there
    /// is no `Pin`).
    pub fn pin(&self, t: Ty) -> Ty {
        match self.lang.get("pin") {
            Some(&d) => self.mk(TyKind::Adt(d, self.list(vec![t]))),
            None => t,
        }
    }

    pub fn error(&self) -> Ty {
        self.mk(TyKind::Error)
    }

    /// How many distinct types there are.
    pub fn type_count(&self) -> usize {
        self.types.len()
    }

    /// Whether `t` has an error type anywhere in it.
    pub fn has_error(&self, t: Ty) -> bool {
        match self.kind(t) {
            TyKind::Error => true,
            TyKind::Opaque(o, l) => self.opaque_tainted(o) || self.tys(l).into_iter().any(|x| self.has_error(x)),
            TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) | TyKind::Projection(_, l) => {
                self.tys(l).into_iter().any(|x| self.has_error(x))
            }
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Pat(x, ..) => self.has_error(x),
            TyKind::Array(x, c) => self.has_error(x) || self.const_of(c) == Const::Error,
            TyKind::FnPtr(s) => {
                let s = self.sig_of(s);
                self.has_error(s.output) || self.tys(s.inputs).into_iter().any(|x| self.has_error(x))
            }
            TyKind::Closure(_, s, l) => {
                let s = self.sig_of(s);
                self.has_error(s.output)
                    || self.tys(s.inputs).into_iter().any(|x| self.has_error(x))
                    || self.tys(l).into_iter().any(|x| self.has_error(x))
            }
            TyKind::AsyncBlock(_, o, l) | TyKind::Coroutine(_, o, l) | TyKind::GenBlock(_, o, l, _) => {
                self.has_error(o) || self.tys(l).into_iter().any(|x| self.has_error(x))
            }
            TyKind::Dyn(d) => self.dyn_of(d).traits.iter().any(|t| self.trait_ref_has_error(t)),
            _ => false,
        }
    }

    pub fn trait_ref_has_error(&self, t: &TraitRef) -> bool {
        self.tys(t.args).into_iter().any(|x| self.has_error(x)) || t.bindings.iter().any(|b| self.has_error(b.1))
    }

    /// All of an item's parameters, its parent's first.
    pub fn all_params(&self, def: DefId) -> Vec<ParamId> {
        let g = &self.generics[def.0 as usize];
        let mut out = g.parent.map(|p| self.all_params(p)).unwrap_or_default();
        out.extend(&g.own);
        out
    }

    /// The arguments that name an item's own parameters: `T, U, N`.
    pub fn identity_args(&self, def: DefId) -> List {
        let tys = self.all_params(def).into_iter().map(|p| self.param_arg(p)).collect();
        self.list(tys)
    }

    /// The argument that names parameter `p` itself: a type, or for a
    /// const parameter the constant, as it is written in `Simd<N>`.
    pub fn param_arg(&self, p: ParamId) -> Ty {
        if self.params[p.0 as usize].is_const {
            self.mk(TyKind::ConstArg(self.konst(Const::Param(p))))
        } else {
            self.mk(TyKind::Param(p))
        }
    }
}

/// Type statistics, for progress reports.
#[derive(Debug, Default)]
pub struct TypeStats {
    pub signatures: usize,
    pub with_errors: usize,
    pub distinct_types: usize,
    pub impls: usize,
    /// Why types came out as errors, most common first.
    pub reasons: Vec<(ErrorKind, usize)>,
}

impl Session {
    /// The signatures of every item of `crates`.
    pub fn collect_types<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>) -> TyCtxt<'s> {
        collect::collect(crates, r)
    }
}

impl TyCtxt<'_> {
    /// The first step of a field path (`a`, `0`, or an enum's `Variant.f`)
    /// in `t`: the variant, the field's index in it, its type (at `t`'s
    /// arguments), and how many names the step took.
    pub fn field_step(&self, t: Ty, path: &[String]) -> Option<(u32, usize, Ty, usize)> {
        let first = path.first()?;
        match self.kind(t) {
            TyKind::Tuple(l) => {
                let i: usize = first.parse().ok()?;
                Some((0, i, *self.tys(l).get(i)?, 1))
            }
            TyKind::Adt(d, l) => {
                let adt = self.adts.get(&d)?;
                let (v, name, used) = if adt.kind == AdtKind::Enum {
                    let v = adt.variants.iter().position(|v| v.name == first.as_str())?;
                    (v, path.get(1)?, 2)
                } else {
                    (0, first, 1)
                };
                let i = adt.variants[v].fields.iter().position(|f| f.name == name.as_str())?;
                let ft = collect::subst(self, adt.variants[v].fields[i].ty, &self.all_params(d), &self.tys(l));
                Some((v as u32, i, ft, used))
            }
            _ => None,
        }
    }

    /// The variant and field a one-field path names in `t`, for
    /// `field_of`.
    pub fn field_index(&self, t: Ty, path: &[String]) -> Option<(u32, usize)> {
        let (v, i, _, used) = self.field_step(t, path)?;
        (used == path.len()).then_some((v, i))
    }

    pub fn stats(&self) -> TypeStats {
        let reasons = crate::error::most_common(self.errors.lock().unwrap().clone());
        TypeStats {
            signatures: self.sig_count,
            with_errors: self.sig_errors,
            distinct_types: self.type_count(),
            impls: self.impls.len(),
            reasons,
        }
    }
}

pub use print::dump_signatures;

#[cfg(test)]
mod tests {
    use crate::session::{CrateRoot, Options, Session};

    /// The signatures of `src` as a crate `t` (one file).
    fn sigs(src: &str) -> String {
        let dir = std::env::temp_dir().join(format!("epitome-rustc-ty-{}-{}", std::process::id(), src.len()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lib.rs");
        std::fs::write(&file, src).unwrap();
        let session = Session::new(Options { threads: 2, ..Default::default() });
        let mut crates = session.parse_crates(vec![CrateRoot::new("t", &file)]);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let _ = std::fs::remove_dir_all(dir);
        super::dump_signatures(&tcx, &r)
    }

    #[test]
    fn items_and_their_signatures() {
        let s = sigs(
            "pub trait FnOnce<A> { type Output; }\n\
             pub trait Fn<A>: FnOnce<A> {}\n\
             pub trait Copy {}\n\
             pub trait Tr { type Out; fn get(&self) -> Self::Out; }\n\
             pub struct P<T, const N: usize = 4> { xs: [T; N], n: usize }\n\
             pub enum E<T> { A, B(T, u8), C { x: Box<E<T>> } }\n\
             pub struct Box<T>(*const T);\n\
             type Pair<T> = (T, T);\n\
             impl<T: Tr> Tr for P<T> { type Out = Pair<T::Out>; fn get(&self) -> Self::Out { loop {} } }\n\
             pub fn f<F: Fn(u8) -> bool>(f: &F, p: P<u16, 2>) -> Option<&'static str> where F: Copy { None }\n\
             pub enum Option<T> { None, Some(T) }\n\
             const K: [u8; 3] = [1, 2, 3];",
        );
        for want in [
            "trait t::Tr",
            "type t::Tr::Out = <Self as Tr>::Out",
            "fn t::Tr::get(&Self) -> <Self as Tr>::Out",
            "struct t::P<T, const N> { xs: [T; N], n: usize }",
            "enum t::E<T> { A, B(T, u8), C { x: Box<E<T>> } }",
            "type t::Pair<T> = (T, T)",
            "impl<T> Tr for P<T, 4> where T: Tr",
            "type t::{impl}::Out = (<T as Tr>::Out, <T as Tr>::Out)",
            "fn t::{impl}::get(&P<T, 4>) -> (<T as Tr>::Out, <T as Tr>::Out)",
            "fn t::f<F>(&F, P<u16, 2>) -> Option<&str> where <F as FnOnce<(u8,)>>::Output == bool, F: Fn<(u8,), Output = bool>, F: Copy",
            "const t::K: [u8; 3]",
        ] {
            assert!(s.lines().any(|l| l == want), "no `{want}` in:\n{s}");
        }
        assert!(!s.contains("{error}"), "{s}");
    }
}
