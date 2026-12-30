//! Lowering C to Epitome IR.
//!
//! The syntax tree goes straight to IR through `FunctionBuilder`: there is no
//! typed tree in between. Types are worked out as expressions are lowered
//! (`expr`), against scopes kept here. A local variable is an `alloca` in the
//! entry block, loaded and stored at each use; the optimiser's `mem2reg` makes
//! them registers.
//!
//! A struct or union is an array of whole words of the right size and
//! alignment in the IR, and its members are reached by byte offsets, so C's
//! layout (`ctype`) does not depend on how the IR lays out structs.

mod abi;
mod ctype;
mod expr;
mod init;
mod stmt;

pub use ctype::{CTy, CTypes, TyKind};

use crate::ast::{Ast, Kind, NodeId};
use crate::pp::{FxMap, Std, Sym};
use crate::source::Loc;
use ctype::{CFunc, Member};
use epitome_ir::module::{Function, GlobalId, Linkage, Module, Value};
use epitome_ir::types::{TypeId, Types};

#[derive(Clone, Debug)]
pub struct LowerError {
    pub loc: Loc,
    pub msg: String,
}

pub(crate) type Res<T = ()> = Result<T, LowerError>;

/// What a name stands for.
#[derive(Clone)]
pub(crate) enum Ent {
    /// A variable: the address of its storage.
    Var { ptr: Value, ty: CTy },
    /// A function, with its IR declaration once something needs it.
    Func { ty: CTy, gid: Option<GlobalId>, linkage: Linkage },
    Typedef(CTy),
    /// An enumeration constant.
    Const(i64, CTy),
    /// A global variable declared and not yet needed by the IR (`extern int x;`).
    ExternVar { ty: CTy, thread: bool },
}

#[derive(Default)]
struct Scope {
    names: FxMap<Sym, Ent>,
    tags: FxMap<Sym, CTy>,
}

/// Storage class and function specifiers of a declaration.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Storage {
    pub typedef: bool,
    pub extern_: bool,
    pub static_: bool,
    pub inline: bool,
    pub thread: bool,
    /// C23 `constexpr`: a `const` object whose initializer is a constant expression.
    pub constexpr_: bool,
    /// `register`.
    pub register: bool,
    /// The strictest `alignas` in the specifiers, in bytes; 0 for none.
    pub align: u64,
    /// `__auto_type`, or C23's `auto` with no type: the type comes from the initializer.
    pub auto_type: bool,
}

pub struct Lowerer<'a> {
    pub(crate) ast: &'a Ast,
    pub(crate) types: CTypes,
    scopes: Vec<Scope>,
    irty: FxMap<CTy, TypeId>,
    nstr: u32,
    nstatic: u32,
    pub(crate) std: Std,
    /// `static` and `inline` functions defined and not yet needed, by name.
    deferred: FxMap<Sym, NodeId>,
    /// Deferred functions something referred to: to lower.
    queue: Vec<NodeId>,
    /// The types of `typeof(expression)`, worked out by the function lowering them.
    pub(crate) typeof_cache: FxMap<NodeId, CTy>,
    /// The types of struct, union and enum specifiers already lowered (a specifier can be reached twice).
    spec_done: FxMap<NodeId, CTy>,
    /// Lowering an inline function with external linkage (it may not define a modifiable static object).
    pub(crate) inline_external: bool,
    /// The file-scope objects defined with an initializer (a second one is an error).
    pub(crate) initialized: FxMap<Sym, ()>,
    /// Where a variable length array is allowed (a block, `sizeof`), `derive` makes one of a size that is
    /// not constant, and lists the size expressions for the function to evaluate.
    pub(crate) vla_ok: bool,
    pub(crate) vla_pending: Vec<(u32, NodeId)>,
    nvla: u32,
}

/// The x86-64 Linux data layout, as the code generator's own target says.
const DATA_LAYOUT: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128";

pub fn lower(ast: &Ast, std: Std) -> Result<Module, LowerError> {
    let mut m = Module::default();
    m.data_layout = Some(DATA_LAYOUT.as_bytes().to_vec());
    m.triple = Some(b"x86_64-unknown-linux-gnu".to_vec());
    let mut l = Lowerer::new(ast, std);
    for &d in ast.children(ast.root) {
        match ast.kind(d) {
            Kind::Declaration => l.top_declaration(&mut m, d)?,
            Kind::FunctionDef => l.function_def(&mut m, d)?,
            Kind::StaticAssert => l.static_assert(d)?,
            Kind::Attribute => l.check_attribute(d)?,
            _ => {}
        }
    }
    // The functions that were deferred and then used, and those they use in turn.
    while let Some(f) = l.queue.pop() {
        l.emit_function(&mut m, f)?;
    }
    Ok(m)
}

impl<'a> Lowerer<'a> {
    fn new(ast: &'a Ast, std: Std) -> Lowerer<'a> {
        Lowerer { ast, types: CTypes::new(), scopes: vec![Scope::default()], irty: FxMap::default(), nstr: 0, nstatic: 0, std, deferred: FxMap::default(), queue: Vec::new(), typeof_cache: FxMap::default(), spec_done: FxMap::default(), inline_external: false, initialized: FxMap::default(), vla_ok: false, vla_pending: Vec::new(), nvla: 0 }
    }

    pub(crate) fn err<T>(&self, n: NodeId, msg: impl Into<String>) -> Res<T> {
        Err(LowerError { loc: self.ast.loc(n), msg: msg.into() })
    }

    // ---- scopes ----

    pub(crate) fn push_scope(&mut self) {
        self.scopes.push(Scope::default());
    }

    pub(crate) fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub(crate) fn declare(&mut self, name: Sym, e: Ent) {
        self.scopes.last_mut().unwrap().names.insert(name, e);
    }

    /// Declare at file scope (a block-scope `extern` or function declaration).
    pub(crate) fn declare_global_name(&mut self, name: Sym, e: Ent) {
        self.scopes[0].names.insert(name, e);
    }

    /// What `name` is declared as in the innermost scope, if it is.
    pub(crate) fn declared_here(&self, name: Sym) -> Option<&Ent> {
        self.scopes.last().unwrap().names.get(&name)
    }

    pub(crate) fn lookup(&self, name: Sym) -> Option<&Ent> {
        self.scopes.iter().rev().find_map(|s| s.names.get(&name))
    }

    pub(crate) fn lookup_mut(&mut self, name: Sym) -> Option<&mut Ent> {
        self.scopes.iter_mut().rev().find_map(|s| s.names.get_mut(&name))
    }

    fn lookup_tag(&self, name: Sym) -> Option<CTy> {
        self.scopes.iter().rev().find_map(|s| s.tags.get(&name).copied())
    }

    // ---- the IR type of a C type ----

    pub(crate) fn ir_ty(&mut self, types: &mut Types, t: CTy) -> TypeId {
        if let Some(&x) = self.irty.get(&t) {
            return x;
        }
        let r = match self.types.kind(t).clone() {
            TyKind::Void => types.void(),
            TyKind::Bool => types.int(8),
            TyKind::Int { bits, .. } => types.int(bits as u32),
            TyKind::Float { bits: 16 } => types.intern(epitome_ir::types::Type::Half),
            TyKind::Float { bits: 32 } => types.float(),
            TyKind::Float { bits: 80 } => types.intern(epitome_ir::types::Type::X86Fp80),
            TyKind::Float { bits: 128 } => types.intern(epitome_ir::types::Type::Fp128),
            TyKind::Float { .. } => types.double(),
            TyKind::Ptr(_) => types.ptr(0),
            TyKind::BFloat => types.intern(epitome_ir::types::Type::BFloat),
            TyKind::Atomic(t) => self.ir_ty(types, t),
            TyKind::Vector(e, n) => {
                let et = self.ir_ty(types, e);
                types.vector(n as u32, et)
            }
            // (A variable length array is only reached by address.)
            TyKind::Array(_, Some(n)) if n >= ctype::VLA_BASE => types.int(8),
            TyKind::Array(e, n) => {
                let et = self.ir_ty(types, e);
                types.array(n.unwrap_or(0), et)
            }
            TyKind::Func(f) => {
                let abi = self.abi_of(types, &f);
                let (ret, params) = self.ir_signature(types, &f, &abi);
                let ps: Vec<TypeId> = params.iter().map(|p| p.0).collect();
                types.function(ret, &ps, f.variadic)
            }
            TyKind::Record(id) => {
                let r = &self.types.records[id as usize];
                let (size, align) = (r.size, r.align.max(1));
                let word = types.int((align * 8) as u32);
                types.array(size / align, word)
            }
        };
        self.irty.insert(t, r);
        r
    }

    // ---- declaration specifiers ----

    pub(crate) fn specs(&mut self, n: NodeId) -> Res<(CTy, Storage)> {
        let ast = self.ast;
        let mut st = Storage::default();
        let (mut signed, mut unsigned, mut short, mut long, mut ch, mut int_, mut float, mut double, mut void, mut boolean, mut int128, mut complex) = (false, false, false, 0, false, false, false, false, false, false, false, false);
        let mut named: Option<CTy> = None;
        let mut atomic = false;
        let mut saw_auto = false;
        let mut quals = 0u8;
        for &c in ast.children(n) {
            match ast.kind(c) {
                Kind::Keyword => match ast.tokens_of(c)[0].text() {
                    "typedef" => st.typedef = true,
                    "extern" => st.extern_ = true,
                    "static" => st.static_ = true,
                    "inline" | "__inline" | "__inline__" => st.inline = true,
                    "_Thread_local" | "__thread" | "thread_local" => st.thread = true,
                    "constexpr" => {
                        st.constexpr_ = true;
                        quals |= ctype::CONST;
                    }
                    "signed" | "__signed__" | "__signed" => signed = true,
                    "unsigned" => unsigned = true,
                    "short" => short = true,
                    "long" => long += 1,
                    "char" => ch = true,
                    "int" => int_ = true,
                    "float" => float = true,
                    "double" => double = true,
                    "void" => void = true,
                    "_Bool" | "bool" => boolean = true,
                    "__int128" | "__int128_t" => int128 = true,
                    "__uint128_t" => {
                        int128 = true;
                        unsigned = true;
                    }
                    "_Complex" | "__complex__" => complex = true,
                    "__builtin_va_list" => {
                        // `struct { unsigned gp, fp; void *overflow, *reg_save; }[1]`, as the ABI has it.
                        let w = self.types.int(32, false);
                        let p = self.types.ptr(CTy(0));
                        let _ = (w, p);
                        let rec = self.types.new_record(None, false);
                        let vp = self.types.void();
                        let vp = self.types.ptr(vp);
                        let u = self.types.int(32, false);
                        let mem = |name: &str, ty: CTy, off: u64| Member { name: Some(Sym::new(name)), ty, offset: off, bits: None };
                        self.types.complete_record(rec, vec![mem("gp_offset", u, 0), mem("fp_offset", u, 4), mem("overflow_arg_area", vp, 8), mem("reg_save_area", vp, 16)], false);
                        named = Some(self.types.array(rec, Some(1)));
                    }
                    "_Atomic" => atomic = true,
                    "__auto_type" => st.auto_type = true,
                    "auto" => saw_auto = true,
                    "const" | "__const" | "__const__" => quals |= ctype::CONST,
                    "volatile" | "__volatile" | "__volatile__" => quals |= ctype::VOLATILE,
                    "restrict" | "__restrict" | "__restrict__" => quals |= ctype::RESTRICT,
                    "register" => st.register = true,
                    "_Noreturn" => {}
                    "_Float16" | "__fp16" => named = Some(self.types.float(16)),
                    "__bf16" => named = Some(self.types.intern(TyKind::BFloat)),
                    "_Float32" => named = Some(self.types.float(32)),
                    "_Float64" | "_Float32x" => named = Some(self.types.float(64)),
                    "_Float128" | "__float128" => named = Some(self.types.float(128)),
                    "_Float64x" => named = Some(self.types.float(80)),
                    other => return self.err(c, format!("type specifier `{}` is not supported yet", other)),
                },
                Kind::Name => {
                    let s = ast.tokens_of(c)[0].sym();
                    match self.lookup(s) {
                        Some(Ent::Typedef(t)) => named = Some(*t),
                        _ => return self.err(c, format!("`{}` is not a type", s.as_str())),
                    }
                }
                Kind::StructSpec => named = Some(self.struct_spec(c)?),
                Kind::EnumSpec => named = Some(self.enum_spec(c)?),
                Kind::TypeofSpec if matches!(ast.tokens_of(c)[0].text(), "_BitInt" | "__BitInt") => {
                    // (The parser reads `_BitInt(N)` as a typeof node.)
                    return self.err(c, "`_BitInt` is not supported yet");
                }
                Kind::TypeofSpec => {
                    let k = ast.children(c);
                    let e = *k.last().unwrap();
                    let t = if ast.kind(e) == Kind::TypeName {
                        self.type_name(e)?
                    } else if let Some(t) = self.typeof_cache.get(&c) {
                        *t
                    } else if let Some(t) = self.static_type(e) {
                        t
                    } else {
                        return self.err(e, "typeof of an expression is not supported here");
                    };
                    // `typeof_unqual` drops the qualifiers.
                    named = Some(if ast.tokens_of(c)[0].text().contains("unqual") { self.types.unqual(t) } else { t });
                }
                Kind::AtomicSpec => {
                    let t = self.type_name(ast.children(c)[0])?;
                    if self.types.is_array(t) || self.types.is_func(t) || self.types.quals(t) != 0 && self.types.quals(t) & !ctype::DISTINCT != 0 {
                        return self.err(c, "the type in _Atomic(...) is not an array, function or qualified type");
                    }
                    named = Some(self.types.intern(TyKind::Atomic(t)));
                }
                Kind::AlignSpec => {
                    // `alignas(type)` or `alignas(constant)`; 0 has no effect.
                    let e = *ast.children(c).last().unwrap();
                    let a = if ast.kind(e) == Kind::TypeName {
                        let t = self.type_name(e)?;
                        self.types.size_align(t).map_or(1, |x| x.1)
                    } else {
                        self.const_eval(e)? as u64
                    };
                    if a != 0 && !a.is_power_of_two() {
                        return self.err(c, format!("`{}` is not a valid alignment", a));
                    }
                    st.align = st.align.max(a);
                }
                Kind::Attribute => self.check_attribute(c)?,
                _ => {}
            }
        }
        if st.typedef && st.align != 0 {
            return self.err(n, "an alignment specifier in a typedef");
        }
        // Type specifiers that do not go together.
        if named.is_none() {
            let integer = ch || short || int_ || long > 0 || int128 || signed || unsigned;
            let bad = (short && long > 0)
                || long > 2
                || (signed && unsigned)
                || (ch && (short || int_ || long > 0))
                || (long > 0 && (float || void || boolean || ch))
                || (long > 1 && double)
                || (short && (float || double || void || boolean))
                || (float && (double || void || boolean || integer))
                || (double && (void || boolean || (integer && long == 0)))
                || (void && (boolean || integer))
                || (boolean && integer);
            if bad {
                return self.err(n, "these type specifiers cannot be combined");
            }
        }
        // C23's `auto x = ...;`: no type given, so the initializer's.
        if saw_auto && self.std.c23() && !(void || boolean || float || double || ch || short || int128 || long > 0 || int_ || signed || unsigned) && named.is_none() {
            st.auto_type = true;
        }
        if let Some(t) = named {
            let t = if atomic { self.types.intern(TyKind::Atomic(t)) } else { t };
            if quals & ctype::RESTRICT != 0 && !self.types.is_ptr(t) {
                return self.err(n, "restrict qualifies a pointer type only");
            }
            let t = self.types.qualified(t, quals);
            return Ok((t, st));
        }
        let _ = atomic;
        let ty = if void {
            self.types.void()
        } else if boolean {
            self.types.boolean()
        } else if complex {
            return self.err(n, "complex types are not supported yet");
        } else if float {
            self.types.float(32)
        } else if double {
            if long > 0 {
                self.types.float(80)
            } else {
                self.types.float(64)
            }
        } else if ch {
            // `char`, `signed char` and `unsigned char` are three types.
            if signed {
                self.types.int(8, true)
            } else if unsigned {
                self.types.int(8, false)
            } else {
                self.types.char()
            }
        } else if short {
            self.types.int(16, !unsigned)
        } else if int128 {
            self.types.int(128, !unsigned)
        } else if long > 1 {
            self.types.long_long(!unsigned)
        } else if long > 0 {
            self.types.int(64, !unsigned)
        } else if int_ || signed || unsigned {
            self.types.int(32, !unsigned)
        } else {
            // Implicit int, which GNU C allows.
            self.types.int(32, true)
        };
        let ty = if atomic { self.types.intern(TyKind::Atomic(ty)) } else { ty };
        if quals & ctype::RESTRICT != 0 {
            return self.err(n, "restrict qualifies a pointer type only");
        }
        let ty = self.types.qualified(ty, quals);
        Ok((ty, st))
    }

    fn struct_spec(&mut self, n: NodeId) -> Res<CTy> {
        if let Some(&t) = self.spec_done.get(&n) {
            return Ok(t);
        }
        let t = self.struct_spec_once(n)?;
        self.spec_done.insert(n, t);
        Ok(t)
    }

    fn struct_spec_once(&mut self, n: NodeId) -> Res<CTy> {
        let ast = self.ast;
        let kids = ast.children(n);
        let union = ast.tokens_of(kids[0])[0].text() == "union";
        let name = kids.iter().find(|k| ast.kind(**k) == Kind::Name).map(|k| ast.tokens_of(*k)[0].sym());
        let members: Vec<NodeId> = kids.iter().copied().filter(|k| ast.kind(*k) == Kind::MemberDecl).collect();
        let has_body = ast.tokens_of(n).iter().any(|t| t.is("{"));
        let packed = kids.iter().any(|k| ast.kind(*k) == Kind::Attribute && ast.text(*k).contains("packed"));
        // Find or make the type.
        let found = name.and_then(|nm| if has_body { self.scopes.last().unwrap().tags.get(&nm).copied() } else { self.lookup_tag(nm) });
        if let Some(t) = found {
            // A tag is a structure's or a union's, not both (nor an enumeration's).
            match self.types.kind(t).clone() {
                TyKind::Record(id) if self.types.records[id as usize].union == union => {}
                _ => return self.err(n, format!("`{}` is a different kind of tag", name.map_or("", |s| s.as_str()))),
            }
        }
        let ty = match found {
            Some(t) => t,
            None => {
                let t = self.types.new_record(name, union);
                if let Some(nm) = name {
                    self.scopes.last_mut().unwrap().tags.insert(nm, t);
                }
                t
            }
        };
        if !has_body {
            return Ok(ty);
        }
        let mut out: Vec<Member> = Vec::new();
        let mut extra: Vec<u64> = Vec::new();
        for md in members {
            let mk = ast.children(md);
            let (base, mst) = self.specs(mk[0])?;
            let declarators: Vec<NodeId> = mk[1..].iter().copied().filter(|k| ast.kind(*k) == Kind::MemberDeclarator).collect();
            if declarators.is_empty() {
                // An anonymous struct or union member.
                if self.types.is_record(base) {
                    out.push(Member { name: None, ty: base, offset: 0, bits: None });
                    extra.push(mst.align);
                }
                continue;
            }
            for d in declarators {
                let dk = ast.children(d);
                let decl = dk.iter().copied().find(|k| matches!(ast.kind(*k), Kind::NameDecl | Kind::Pointer | Kind::ArrayDecl | Kind::FuncDecl | Kind::ParenDecl));
                let width = dk.iter().copied().find(|k| !matches!(ast.kind(*k), Kind::NameDecl | Kind::Pointer | Kind::ArrayDecl | Kind::FuncDecl | Kind::ParenDecl | Kind::Attribute)).map(|e| self.const_eval(e)).transpose()?;
                let (mty, mname) = self.derive(base, decl)?;
                self.check_alignas(d, mty, mst)?;
                if let Some(nm) = mname {
                    if out.iter().any(|m| m.name == Some(nm)) {
                        return self.err(d, format!("duplicate member `{}`", nm.as_str()));
                    }
                }
                if self.types.is_func(mty) || self.types.is_void(mty) {
                    return self.err(d, "a member cannot have a function or void type");
                }
                let flexible = matches!(self.types.kind(mty), TyKind::Array(e, None) if self.types.size_align(*e).is_some());
                if !flexible && self.types.size_align(mty).is_none() {
                    return self.err(d, "a member has an incomplete type");
                }
                if let (Some(w), Some((sz, _))) = (width, self.types.size_align(mty)) {
                    if w < 0 || w as u64 > sz * 8 || (w == 0 && mname.is_some()) {
                        return self.err(d, "the width of a bit-field does not fit its type");
                    }
                }
                out.push(Member { name: mname, ty: mty, offset: 0, bits: width.map(|w| (0, w as u32)) });
                extra.push(mst.align);
            }
        }
        // A flexible array member is the last member.
        for (k, m) in out.iter().enumerate() {
            if matches!(self.types.kind(m.ty), TyKind::Array(_, None)) && k + 1 != out.len() {
                return self.err(n, "a flexible array member is not the last member");
            }
        }
        // A second definition in the scope: C23 allows one with the same content.
        if let TyKind::Record(id) = self.types.kind(ty).clone() {
            if let Some(old) = self.types.records[id as usize].members.clone() {
                let same = old.len() == out.len() && old.iter().zip(&out).all(|(a, b)| a.name == b.name && a.ty == b.ty && a.bits.map(|x| x.1) == b.bits.map(|x| x.1));
                if !same {
                    return self.err(n, format!("redefinition of `{}`", name.map_or("", |s| s.as_str())));
                }
                return Ok(ty);
            }
        }
        self.types.complete_record_aligned(ty, out, packed, &extra);
        Ok(ty)
    }

    /// The standard attributes of an `[[...]]` list take what they are defined to: `deprecated` and
    /// `nodiscard` one string literal, the others nothing (6.7.12).
    pub(crate) fn check_attribute(&self, a: NodeId) -> Res<()> {
        let toks = self.ast.tokens_of(a);
        if toks.first().map(|t| t.text()) != Some("[") {
            return Ok(());
        }
        let mut i = 2;
        while i + 2 < toks.len() {
            // One attribute: [prefix ::] name [ ( arguments ) ]
            let mut name = toks[i].text();
            let mut vendor = false;
            if toks.get(i + 1).map(|t| t.text()) == Some("::") {
                vendor = true;
                i += 2;
                name = toks.get(i).map_or("", |t| t.text());
            }
            let name = name.trim_start_matches("__").trim_end_matches("__");
            i += 1;
            let mut args: Vec<&str> = Vec::new();
            if toks.get(i).map(|t| t.text()) == Some("(") {
                let mut depth = 0;
                while i < toks.len() {
                    match toks[i].text() {
                        "(" => depth += 1,
                        ")" => {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                        t if depth >= 1 => args.push(t),
                        _ => {}
                    }
                    i += 1;
                }
            }
            if !vendor {
                let (known, string_arg) = match name {
                    "deprecated" | "nodiscard" => (true, true),
                    "maybe_unused" | "fallthrough" | "noreturn" | "_Noreturn" | "reproducible" | "unsequenced" => (true, false),
                    _ => (false, false),
                };
                let string_ok = args.len() == 1 && args[0].starts_with('"');
                if known && ((!string_arg && !args.is_empty()) || (string_arg && !args.is_empty() && !string_ok)) {
                    return self.err(a, format!("the attribute `{}` is given an argument it does not take", name));
                }
            }
            if toks.get(i).map(|t| t.text()) == Some(",") {
                i += 1;
            } else {
                break;
            }
        }
        Ok(())
    }

    /// An alignment specifier may not make an object less strictly aligned than its type.
    pub(crate) fn check_alignas(&mut self, at: NodeId, ty: CTy, st: Storage) -> Res<()> {
        if st.align != 0 {
            if let Some((_, natural)) = self.types.size_align(ty) {
                if st.align < natural {
                    return self.err(at, format!("an alignment of {} is less strict than the type's {}", st.align, natural));
                }
            }
        }
        Ok(())
    }

    fn enum_spec(&mut self, n: NodeId) -> Res<CTy> {
        if let Some(&t) = self.spec_done.get(&n) {
            return Ok(t);
        }
        let t = self.enum_spec_once(n)?;
        self.spec_done.insert(n, t);
        Ok(t)
    }

    fn enum_spec_once(&mut self, n: NodeId) -> Res<CTy> {
        let ast = self.ast;
        let int = self.types.int(32, true);
        let kids = ast.children(n);
        let name = kids.iter().find(|k| ast.kind(**k) == Kind::Name).map(|k| ast.tokens_of(*k)[0].sym());
        // `enum E : type`: the underlying type, fixed (C23).
        let fixed = match kids.iter().find(|k| ast.kind(**k) == Kind::DeclSpecs) {
            Some(&d) => Some(self.specs(d)?.0),
            None => None,
        };
        let enumerators: Vec<NodeId> = kids.iter().copied().filter(|k| ast.kind(*k) == Kind::Enumerator).collect();
        if enumerators.is_empty() {
            // `enum E : T;` or a use of `enum E`: the type it was given, else int.
            let t = fixed.or_else(|| name.and_then(|nm| self.lookup_tag(nm))).unwrap_or(int);
            if let (Some(nm), Some(f)) = (name, fixed) {
                self.scopes.last_mut().unwrap().tags.insert(nm, f);
            }
            return Ok(t);
        }
        let (mut next, mut vals) = (0i64, Vec::new());
        for &c in &enumerators {
            let k = ast.children(c);
            let sym = ast.tokens_of(k[0])[0].sym();
            if let Some(&e) = k.iter().skip(1).find(|k| !matches!(ast.kind(**k), Kind::Attribute)) {
                next = self.const_eval(e)?;
            }
            if self.declared_here(sym).is_some() {
                return self.err(c, format!("redeclaration of `{}`", sym.as_str()));
            }
            // (Constants are usable in the rest of the list; int, or the fixed type, until the end.)
            self.declare(sym, Ent::Const(next, fixed.unwrap_or(int)));
            vals.push((c, sym, next));
            next = next.wrapping_add(1);
        }
        let ty = match fixed {
            Some(f) => {
                if let TyKind::Int { bits, signed } = self.types.kind(f).clone() {
                    for &(c, sym, v) in &vals {
                        let fits = if signed { (v as i128) >= -(1i128 << (bits - 1)) && (v as i128) < (1i128 << (bits - 1)) } else { v >= 0 && (bits >= 64 || (v as u128) < (1u128 << bits)) };
                        if !fits {
                            return self.err(c, format!("the value of `{}` does not fit the enumeration's type", sym.as_str()));
                        }
                    }
                }
                f
            }
            // Without one: int if every value fits it, else a type that holds them (long).
            None if vals.iter().all(|v| i32::try_from(v.2).is_ok()) => int,
            None => {
                let long = self.types.int(64, true);
                for &(_, sym, v) in &vals {
                    self.declare(sym, Ent::Const(v, long));
                }
                long
            }
        };
        if let Some(nm) = name {
            self.scopes.last_mut().unwrap().tags.insert(nm, ty);
        }
        Ok(ty)
    }

    pub(crate) fn type_name(&mut self, n: NodeId) -> Res<CTy> {
        let kids = self.ast.children(n);
        let (base, _) = self.specs(kids[0])?;
        Ok(self.derive(base, kids.get(1).copied())?.0)
    }

    /// Apply a declarator to a base type: the type declared, and the name.
    pub(crate) fn derive(&mut self, base: CTy, decl: Option<NodeId>) -> Res<(CTy, Option<Sym>)> {
        let Some(d) = decl else { return Ok((base, None)) };
        let ast = self.ast;
        let kids = ast.children(d);
        match ast.kind(d) {
            Kind::NameDecl => Ok((base, Some(ast.tokens_of(kids[0])[0].sym()))),
            Kind::Pointer => {
                let mut p = self.types.ptr(base);
                // `* const volatile`: the qualifiers are keywords before the inner declarator.
                let mut q = 0u8;
                for &k in kids {
                    if ast.kind(k) == Kind::Keyword {
                        match ast.tokens_of(k)[0].text() {
                            "const" | "__const" | "__const__" => q |= ctype::CONST,
                            "volatile" | "__volatile" | "__volatile__" => q |= ctype::VOLATILE,
                            "restrict" | "__restrict" | "__restrict__" => q |= ctype::RESTRICT,
                            _ => {}
                        }
                    }
                }
                p = self.types.qualified(p, q);
                let inner = kids.last().copied().filter(|k| matches!(ast.kind(*k), Kind::NameDecl | Kind::Pointer | Kind::ArrayDecl | Kind::FuncDecl | Kind::ParenDecl));
                self.derive(p, inner)
            }
            Kind::ParenDecl => self.derive(base, Some(kids[0])),
            Kind::ArrayDecl => {
                let is_decl = |k: NodeId| matches!(ast.kind(k), Kind::NameDecl | Kind::Pointer | Kind::ArrayDecl | Kind::FuncDecl | Kind::ParenDecl);
                let (inner, rest) = match kids.first() {
                    Some(&k) if is_decl(k) => (Some(k), &kids[1..]),
                    _ => (None, kids),
                };
                let size = match rest.iter().find(|k| !matches!(ast.kind(**k), Kind::Keyword | Kind::Op)) {
                    Some(&e) => match self.const_eval(e) {
                        Ok(n) => {
                            if n < 0 || (n == 0 && !self.std.gnu()) {
                                return self.err(e, "the size of an array is greater than zero");
                            }
                            Some(n as u64)
                        }
                        // Not constant: a variable length array, where one can be.
                        Err(_) if self.vla_ok => {
                            let id = self.nvla;
                            self.nvla += 1;
                            self.vla_pending.push((id, e));
                            Some(ctype::VLA_BASE + id as u64)
                        }
                        Err(err) => return Err(err),
                    },
                    None => None,
                };
                let a = self.types.array(base, size);
                self.derive(a, inner)
            }
            Kind::FuncDecl => {
                let (inner, pl) = match kids.len() {
                    2 => (Some(kids[0]), kids[1]),
                    _ => (None, kids[0]),
                };
                let f = self.func_type(base, pl)?;
                self.derive(f, inner)
            }
            k => self.err(d, format!("unexpected declarator {:?}", k)),
        }
    }

    /// `__attribute__((vector_size(N)))` after a declarator makes the type a vector of `N` bytes.
    pub(crate) fn apply_vector_attribute(&mut self, ty: CTy, attrs: &[NodeId]) -> CTy {
        for &a in attrs {
            if self.ast.kind(a) != Kind::Attribute {
                continue;
            }
            let toks = self.ast.tokens_of(a);
            let Some(p) = toks.iter().position(|t| matches!(t.text(), "vector_size" | "__vector_size__")) else { continue };
            let n = toks[p..].iter().find(|t| t.kind() == crate::lexer::Kind::Number).and_then(|t| parse_int(t.text()));
            if let (Some((bytes, _, _)), Some(es)) = (n, self.types.size_of(ty)) {
                if es > 0 && bytes % es == 0 {
                    return self.types.intern(TyKind::Vector(ty, bytes / es));
                }
            }
        }
        ty
    }

    /// A function type from its return type and `ParamList`.
    fn func_type(&mut self, ret: CTy, pl: NodeId) -> Res<CTy> {
        if self.types.is_array(ret) || self.types.is_func(ret) {
            return self.err(pl, "a function does not return an array or a function");
        }
        let (params, variadic) = self.params(pl)?;
        // Qualifiers on a parameter or the result are not part of a function's type.
        let tys = params.iter().map(|p| self.types.unqual(p.1)).collect();
        let ret = self.types.unqual(ret);
        Ok(self.types.func(ret, tys, variadic))
    }

    /// The parameters, with names, and whether the list ends in `...` or is unprototyped.
    pub(crate) fn params(&mut self, pl: NodeId) -> Res<(Vec<(Option<Sym>, CTy)>, bool)> {
        let ast = self.ast;
        let kids = ast.children(pl);
        let mut out = Vec::new();
        let mut variadic = false;
        // `f()` declares no prototype, before C23: any arguments. In C23 it is `f(void)`.
        if kids.is_empty() {
            return Ok((out, !self.std.c23()));
        }
        for &k in kids {
            match ast.kind(k) {
                Kind::Op => variadic = true,
                Kind::IdentList => {
                    if self.std.c23() {
                        return self.err(k, "an identifier list in a function declarator (old-style) is not C23");
                    }
                    let int = self.types.int(32, true);
                    for &n in ast.children(k) {
                        out.push((Some(ast.tokens_of(n)[0].sym()), int));
                    }
                }
                Kind::Param => {
                    let pk = ast.children(k);
                    let (base, _) = self.specs(pk[0])?;
                    let (mut ty, name) = self.derive(base, pk.get(1).copied())?;
                    // `void` alone is no parameter.
                    if self.types.is_void(ty) && name.is_none() && kids.len() == 1 {
                        return Ok((out, false));
                    }
                    // Arrays and functions become pointers.
                    if let TyKind::Array(e, _) = self.types.kind(ty).clone() {
                        ty = self.types.ptr(e);
                    } else if self.types.is_func(ty) {
                        ty = self.types.ptr(ty);
                    }
                    out.push((name, ty));
                }
                _ => {}
            }
        }
        Ok((out, variadic))
    }

    // ---- constant expressions ----

    /// The value of a floating constant expression (floating constants, parentheses, unary minus and
    /// plus, + - * /, casts of those), or `None` if `e` is not one.
    fn const_float(&mut self, e: NodeId) -> Option<f64> {
        let ast = self.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Number => {
                let t = ast.tokens_of(e)[0].text().to_ascii_lowercase().replace('\'', "");
                if t.starts_with("0x") || !(t.contains('.') || t.contains('e')) {
                    return None;
                }
                t.trim_end_matches(|c| c == 'f' || c == 'l').parse().ok()
            }
            Kind::Paren => self.const_float(kids[0]),
            Kind::Unary => {
                let v = self.const_float(kids[1])?;
                match ast.tokens_of(kids[0])[0].text() {
                    "-" => Some(-v),
                    "+" => Some(v),
                    _ => None,
                }
            }
            Kind::Binary => {
                let (a, b) = (self.const_float(kids[0])?, self.const_float(kids[2])?);
                match ast.tokens_of(kids[1])[0].text() {
                    "+" => Some(a + b),
                    "-" => Some(a - b),
                    "*" => Some(a * b),
                    "/" => Some(a / b),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(crate) fn const_eval(&mut self, e: NodeId) -> Res<i64> {
        let ast = self.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Number => {
                let t = ast.tokens_of(e)[0].text();
                match t {
                    "true" => Ok(1),
                    "false" | "nullptr" => Ok(0),
                    _ => parse_int(t).map(|x| x.0 as i64).ok_or_else(|| LowerError { loc: ast.loc(e), msg: format!("`{}` is not an integer constant", t) }),
                }
            }
            Kind::CharLit => Ok(expr::char_value(ast.tokens_of(e)[0].text()).map_err(|m| LowerError { loc: ast.loc(e), msg: m })?),
            Kind::Paren => self.const_eval(kids[0]),
            Kind::Name => match self.lookup(ast.tokens_of(e)[0].sym()) {
                Some(Ent::Const(v, _)) => Ok(*v),
                _ => self.err(e, format!("`{}` is not a constant", ast.text(e))),
            },
            Kind::Unary => {
                let v = self.const_eval(kids[1])?;
                Ok(match ast.tokens_of(kids[0])[0].text() {
                    "-" => v.wrapping_neg(),
                    "+" => v,
                    "~" => !v,
                    "!" => (v == 0) as i64,
                    o => return self.err(e, format!("`{}` is not allowed in a constant expression", o)),
                })
            }
            Kind::Binary => {
                let op = ast.tokens_of(kids[1])[0].text();
                if op == "&&" {
                    return Ok((self.const_eval(kids[0])? != 0 && self.const_eval(kids[2])? != 0) as i64);
                }
                if op == "||" {
                    return Ok((self.const_eval(kids[0])? != 0 || self.const_eval(kids[2])? != 0) as i64);
                }
                let (a, b) = (self.const_eval(kids[0])?, self.const_eval(kids[2])?);
                Ok(match op {
                    "+" => a.wrapping_add(b),
                    "-" => a.wrapping_sub(b),
                    "*" => a.wrapping_mul(b),
                    "/" | "%" if b == 0 => return self.err(e, "division by zero in a constant expression"),
                    "/" => a.wrapping_div(b),
                    "%" => a.wrapping_rem(b),
                    "<<" => a.wrapping_shl(b as u32),
                    ">>" => a.wrapping_shr(b as u32),
                    "&" => a & b,
                    "|" => a | b,
                    "^" => a ^ b,
                    "<" => (a < b) as i64,
                    ">" => (a > b) as i64,
                    "<=" => (a <= b) as i64,
                    ">=" => (a >= b) as i64,
                    "==" => (a == b) as i64,
                    "!=" => (a != b) as i64,
                    o => return self.err(e, format!("`{}` is not allowed in a constant expression", o)),
                })
            }
            Kind::Cond => {
                let c = self.const_eval(kids[0])?;
                match kids.len() {
                    3 => self.const_eval(if c != 0 { kids[1] } else { kids[2] }),
                    _ => {
                        if c != 0 {
                            Ok(c)
                        } else {
                            self.const_eval(kids[1])
                        }
                    }
                }
            }
            Kind::Comma => self.const_eval(*kids.last().unwrap()),
            Kind::Cast => {
                let t = self.type_name(kids[0])?;
                // `(int)3.9`: a floating constant cast at once to an integer type is an integer constant.
                let v = match self.const_float(kids[1]) {
                    Some(f) if self.types.is_integer(t) => f as i64,
                    _ => self.const_eval(kids[1])?,
                };
                Ok(self.wrap_to(v, t))
            }
            Kind::SizeofExpr => {
                let Some(t) = self.static_type(kids[0]) else { return self.err(e, "sizeof of an expression this compiler cannot type here") };
                let s = self.types.size_of(t).ok_or_else(|| LowerError { loc: ast.loc(e), msg: "sizeof of an incomplete type".into() })?;
                Ok(s as i64)
            }
            Kind::SizeofType | Kind::AlignofType => {
                let t = self.type_name(kids[0])?;
                let (s, a) = self.types.size_align(t).ok_or_else(|| LowerError { loc: ast.loc(e), msg: "sizeof of an incomplete type".into() })?;
                Ok(if ast.kind(e) == Kind::SizeofType { s } else { a } as i64)
            }
            k => self.err(e, format!("{:?} is not a constant expression", k)),
        }
    }

    /// `v` as it would be after conversion to integer type `t`.
    pub(crate) fn wrap_to(&self, v: i64, t: CTy) -> i64 {
        match self.types.kind(t) {
            TyKind::Bool => (v != 0) as i64,
            TyKind::Int { bits, signed } if *bits < 64 => {
                let m = (1i64 << *bits) - 1;
                let x = v & m;
                if *signed && x >> (*bits - 1) & 1 == 1 { x - (1i64 << *bits) } else { x }
            }
            _ => v,
        }
    }

    fn static_assert(&mut self, n: NodeId) -> Res {
        let kids = self.ast.children(n);
        if self.const_eval(kids[0])? == 0 {
            let msg = kids.get(1).map(|m| self.ast.text(*m)).unwrap_or_default();
            return self.err(n, format!("static assertion failed: {}", msg));
        }
        Ok(())
    }

    // ---- top-level declarations ----

    fn top_declaration(&mut self, m: &mut Module, d: NodeId) -> Res {
        let ast = self.ast;
        let kids = ast.children(d);
        let (base, st) = self.specs(kids[0])?;
        // A declaration declares something: a declarator, or a tag or enumerators (a diagnostic in
        // GNU C only if pedantic).
        if !self.std.gnu() && !kids[1..].iter().any(|k| ast.kind(*k) == Kind::InitDeclarator) {
            let tagged = ast.children(kids[0]).iter().any(|k| matches!(ast.kind(*k), Kind::StructSpec | Kind::EnumSpec));
            if !tagged {
                return self.err(d, "a declaration declares nothing");
            }
        }
        for &id in &kids[1..] {
            if ast.kind(id) != Kind::InitDeclarator {
                continue;
            }
            let ik = ast.children(id);
            let (mut ty, name) = self.derive(base, Some(ik[0]))?;
            let Some(name) = name else { continue };
            ty = self.apply_vector_attribute(ty, &ik[1..]);
            if st.typedef {
                if ik.iter().skip(1).any(|k| !matches!(ast.kind(*k), Kind::AsmLabel | Kind::Attribute)) {
                    return self.err(id, "a typedef has no initializer");
                }
                if let Some(Ent::Typedef(old)) = self.declared_here(name) {
                    if *old != ty {
                        return self.err(id, format!("`{}` redefined as a different type", name.as_str()));
                    }
                }
                self.declare(name, Ent::Typedef(ty));
                continue;
            }
            if self.types.is_func(ty) {
                if let Some(Ent::Func { ty: old, .. }) = self.declared_here(name) {
                    if !self.compatible(*old, ty) {
                        return self.err(id, format!("conflicting types for `{}`", name.as_str()));
                    }
                }
                let linkage = if st.static_ { Linkage::Internal } else { Linkage::External };
                // Keep what an earlier declaration said, unless this adds a prototype.
                self.declare(name, Ent::Func { ty, gid: None, linkage });
                continue;
            }
            let init = ik.iter().skip(1).copied().find(|k| !matches!(ast.kind(*k), Kind::AsmLabel | Kind::Attribute));
            self.global_variable(m, name, ty, init, st)?;
        }
        Ok(())
    }

    /// Whether two types declared for one name are compatible (6.2.7), allowing what completes or
    /// adds a prototype to the other.
    pub(crate) fn compatible(&self, a: CTy, b: CTy) -> bool {
        let (a, b) = (self.types.unqual(a), self.types.unqual(b));
        if a == b {
            return true;
        }
        match (self.types.kind(a), self.types.kind(b)) {
            (TyKind::Array(e1, n1), TyKind::Array(e2, n2)) => self.compatible(*e1, *e2) && (n1.is_none() || n2.is_none() || n1 == n2),
            (TyKind::Ptr(p1), TyKind::Ptr(p2)) => self.compatible(*p1, *p2),
            (TyKind::Func(f1), TyKind::Func(f2)) => {
                let unprototyped = |f: &ctype::CFunc| f.variadic && f.params.is_empty() && !self.std.c23();
                self.compatible(f1.ret, f2.ret)
                    && (unprototyped(f1) || unprototyped(f2) || (f1.variadic == f2.variadic && f1.params.len() == f2.params.len() && f1.params.iter().zip(&f2.params).all(|(x, y)| self.compatible(*x, *y))))
            }
            _ => false,
        }
    }

    /// A function definition: lowered now, unless it is `static` or `inline` and nothing has
    /// asked for it yet, when it waits to be used (so an unused one in a header costs nothing).
    fn function_def(&mut self, m: &mut Module, f: NodeId) -> Res {
        let ast = self.ast;
        let kids = ast.children(f);
        let (base, st) = self.specs(kids[0])?;
        let (ty, name) = self.derive(base, Some(kids[1]))?;
        let Some(name) = name else { return self.err(f, "a function needs a name") };
        if let Some(Ent::Func { ty: old, .. }) = self.declared_here(name) {
            if !self.compatible(*old, ty) {
                return self.err(f, format!("conflicting types for `{}`", name.as_str()));
            }
        }
        if st.inline && ast.kind(kids[1]) == Kind::FuncDecl && name.as_str() == "main" {
            return self.err(f, "main is not an inline function");
        }
        if st.static_ || st.inline {
            let referenced = matches!(self.lookup(name), Some(Ent::Func { gid: Some(_), .. }));
            if !referenced {
                self.declare_global_name(name, Ent::Func { ty, gid: None, linkage: Linkage::Internal });
                self.deferred.insert(name, f);
                return Ok(());
            }
        }
        self.emit_function(m, f)
    }

    fn emit_function(&mut self, m: &mut Module, f: NodeId) -> Res {
        let ast = self.ast;
        let kids = ast.children(f);
        let (base, st) = self.specs(kids[0])?;
        let (ty, name) = self.derive(base, Some(kids[1]))?;
        let Some(name) = name else { return self.err(f, "a function needs a name") };
        let TyKind::Func(ft) = self.types.kind(ty).clone() else { return self.err(f, "not a function") };
        let linkage = if st.static_ || st.inline { Linkage::Internal } else { Linkage::External };
        // The parameter names come from the declarator of the function itself.
        let pl = find_param_list(ast, kids[1]);
        let params = match pl {
            Some(p) => self.params(p)?.0,
            None => vec![],
        };
        let existing = match self.lookup(name) {
            Some(Ent::Func { gid, .. }) => *gid,
            _ => None,
        };
        self.declare_global_name(name, Ent::Func { ty, gid: existing, linkage });
        let body = *kids.last().unwrap();
        self.inline_external = st.inline && !st.static_;
        let done = self.lower_function(m, name, &ft, linkage, &params, body);
        self.inline_external = false;
        done?;
        let gid = m.find_global(name.as_str());
        self.declare_global_name(name, Ent::Func { ty, gid, linkage });
        Ok(())
    }
}

/// The `ParamList` of the function declarator a function definition's name is directly in.
fn find_param_list(ast: &Ast, d: NodeId) -> Option<NodeId> {
    let kids = ast.children(d);
    match ast.kind(d) {
        Kind::Pointer => kids.last().and_then(|k| find_param_list(ast, *k)),
        Kind::ParenDecl => find_param_list(ast, kids[0]),
        Kind::ArrayDecl => kids.first().and_then(|k| find_param_list(ast, *k)),
        Kind::FuncDecl => {
            if kids.len() == 2 {
                let inner = kids[0];
                let mut i = inner;
                while ast.kind(i) == Kind::ParenDecl {
                    i = ast.children(i)[0];
                }
                if ast.kind(i) == Kind::NameDecl {
                    return Some(kids[1]);
                }
                return find_param_list(ast, inner);
            }
            None
        }
        _ => None,
    }
}

/// An integer literal's value and whether it is unsigned or long, from its suffix.
pub(crate) fn parse_int(t: &str) -> Option<(u64, bool, u32)> {
    let s: String = t.chars().filter(|c| *c != '\'').collect();
    let lower = s.to_ascii_lowercase();
    let (radix, digits) = if let Some(r) = lower.strip_prefix("0x") {
        (16, r.to_string())
    } else if let Some(r) = lower.strip_prefix("0b") {
        (2, r.to_string())
    } else if lower.len() > 1 && lower.starts_with('0') {
        (8, lower[1..].to_string())
    } else {
        (10, lower.clone())
    };
    let body = digits.trim_end_matches(|c| c == 'u' || c == 'l');
    let suffix = &digits[body.len()..];
    let mut v: u64 = 0;
    for c in body.chars() {
        v = v.checked_mul(radix as u64)?.checked_add(c.to_digit(radix)? as u64)?;
    }
    Some((v, suffix.contains('u'), suffix.matches('l').count() as u32))
}

pub(crate) fn _unused(_: CFunc, _: Function) {}
