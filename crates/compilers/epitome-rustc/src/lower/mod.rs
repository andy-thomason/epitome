//! Lowering to Epitome IR: every function instance monomorphisation
//! found becomes an IR function, its body walked straight from the syntax
//! tree with type checking's tables (section 8 of the design).
//!
//! How values are held:
//!
//! - A type whose layout is one scalar (an integer, `bool`, `char`, a
//!   float, a thin pointer, or a struct wrapping one) is an SSA value of
//!   the matching IR type: `iN` by size (`bool` is `i8`), `float` or
//!   `double`, or `ptr`.
//! - A type of size zero is no value at all.
//! - Everything else (structs, enums, tuples, arrays, and pointers to
//!   unsized types, which are an address and a length or vtable) is kept
//!   in memory, and handled by its address.
//!
//! Every local is a stack slot (an `alloca` in the entry block), and
//! places (`a.b[i]`, `*p`) are address computations, so Epitome's
//! `mem2reg` and SROA make registers of them.
//!
//! Our own functions call each other with this ABI: a scalar argument is
//! passed as itself, a zero-sized one not at all, and anything in memory
//! by the address of a copy the callee may change (the callee copies it
//! into its own slot first, so a caller may pass the address of a place
//! it still uses). A result in memory is written through a pointer passed
//! first.
//!
//! Functions of the C convention (`extern "C"`: declared in `extern`
//! blocks, defined, or called through `extern "C" fn` pointers) pass
//! scalars as ours do, and aggregates as C does (`Cx::c_pass`): x86-64
//! System V classifies each eightbyte of one up to 16 bytes, as INTEGER or
//! SSE, and passes those in registers (one IR argument each, `i64` or
//! `double`), and larger ones on the stack (`byval`); AArch64 passes a
//! homogeneous floating-point aggregate in floating-point registers
//! (`[N x float]`), others up to 16 bytes in integer registers
//! (`[2 x i64]`), and larger ones by the address of a copy. A result too
//! large for registers is written at an address passed first (`sret`).
//!
//! Panics are `core`'s and `std`'s own code (`panic=abort`): an index out
//! of bounds or a division by zero calls `core`'s lang item for it, and
//! `core`'s `panic_impl` is the program's `#[panic_handler]`. A
//! `#[track_caller]` function takes its caller's `Location` last.
//! Arithmetic wraps, as in a release build.
//!
//! A function whose body uses something lowering does not support yet
//! becomes a body that traps, and the reason is kept: `--lower-stats`
//! counts them.

mod asm;
mod body;
mod drop;
mod eval;
mod frame;
mod image;
mod validity;
pub(crate) use image::Image;
pub(crate) use body::parse_str;
mod intrinsic;
mod reflect;
mod pat;
pub(crate) use body::{parse_char, parse_int};
pub(crate) use pat::{is_expr, is_pattern, is_type};
mod quad;
mod simd;
mod target_arm;
mod target_avx512;
mod target_simd;
mod target_x86b;

use crate::hash::{FastMap, FastSet};
use crate::layout::{Abi, Layout, LayoutCx, Prim, TargetData};
use crate::mono::{Item, MonoItems};
use crate::resolve::{DefId, DefKind, Resolver};
use crate::session::{ParsedCrate, Session};
use crate::ty::{List, Ty, TyCtxt, TyKind};
use crate::typeck::{Index, Solver, TypeckResults};
use epitome_ir::module::{Function as IrFunction, GlobalId, Linkage, Module};
use epitome_ir::types::TypeId;
use std::sync::Arc;

/// The machine the code is for, as far as lowering cares.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub triple: &'static str,
    pub data_layout: &'static str,
    /// The size of a pointer, in bytes.
    pub ptr_size: u64,
    /// The CPU every function is compiled for (`"target-cpu"`), as
    /// rustc's target gives it; none for the code generator's default.
    pub cpu: Option<&'static str>,
}

impl Target {
    pub fn x86_64_linux() -> Target {
        Target {
            triple: "x86_64-unknown-linux-gnu",
            data_layout: "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128",
            ptr_size: 8,
            cpu: None,
        }
    }

    /// A bare-metal RV64 machine (LP64D), for kernels.
    pub fn riscv64_none() -> Target {
        Target { triple: "riscv64-unknown-none-elf", data_layout: "e-m:e-p:64:64-i64:64-i128:128-n32:64-S128", ptr_size: 8, cpu: None }
    }

    /// macOS on Apple silicon: every Mac with it has the M1's features
    /// (LSE atomics among them, so atomics are instructions, not calls of
    /// helpers macOS does not have).
    pub fn aarch64_darwin() -> Target {
        Target {
            triple: "arm64-apple-macosx14.0.0",
            data_layout: "e-m:o-i64:64-i128:128-n32:64-S128-Fn32",
            ptr_size: 8,
            cpu: Some("apple-m1"),
        }
    }

    /// The machine this compiler runs on.
    pub fn host() -> Target {
        if cfg!(all(target_arch = "aarch64", target_os = "macos")) { Target::aarch64_darwin() } else { Target::x86_64_linux() }
    }
}

/// How a value of a type is held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Repr {
    /// Size zero (or no value at all): nothing.
    Zst,
    /// An SSA value of this IR type.
    Imm(TypeId),
    /// In memory, by address.
    Mem,
}

/// How a function takes its arguments and gives its result.
#[derive(Clone, Debug)]
pub(crate) struct FnAbi {
    pub inputs: Vec<Ty>,
    pub output: Ty,
    pub args: Vec<Repr>,
    pub ret: Repr,
    pub variadic: bool,
    /// Whether it takes its caller's `&'static Location` last, unseen
    /// (`#[track_caller]`).
    pub caller: bool,
    /// How each argument crosses the call: all `Pass::Own` but for
    /// aggregates of the C convention.
    pub pass: Vec<Pass>,
    pub pass_ret: Pass,
}

/// How an argument or the result of a function crosses a call, where the
/// C convention does not pass it as our own does.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Pass {
    /// As our own convention has it (by its `Repr`).
    Own,
    /// In registers: its bytes as these pieces, each `(offset, IR type)`
    /// an IR argument of its own; a result is one value, a struct of the
    /// pieces if there are several.
    Direct(Vec<(u64, TypeId)>),
    /// By the address of a copy the caller makes (`byval`: System V's, on
    /// the stack, which the code generator copies to; otherwise one in the
    /// caller's frame); a result is written at an address passed first
    /// (`sret`), which System V's callee gives back (`byval` here). `ty`
    /// is the value's bytes, for the attribute.
    Indirect { ty: TypeId, byval: bool },
}

impl FnAbi {
    /// Whether the result is written at an address passed first.
    pub fn sret(&self) -> bool {
        matches!(self.pass_ret, Pass::Indirect { .. }) || (self.pass_ret == Pass::Own && self.ret == Repr::Mem)
    }
}

/// A function of the module.
#[derive(Clone, Debug)]
pub(crate) struct Decl {
    pub g: GlobalId,
    pub abi: FnAbi,
    pub name: String,
}

/// A function (or static) lowering could not finish.
#[derive(Clone, Debug)]
pub struct Failure {
    pub item: Item,
    /// Its symbol.
    pub name: String,
    pub why: String,
}

/// What lowering made.
pub struct Lowered {
    pub module: Module,
    /// Functions defined.
    pub functions: usize,
    /// Each function lowering could not finish, with why: their bodies
    /// trap.
    pub failures: Vec<Failure>,
    /// Functions lowered but for something they use that is not supported
    /// yet (`dyn`, formatting), where they trap: only panics reach these
    /// in the programs so far.
    pub partial: Vec<Failure>,
    /// Comments for `--dump-ir`: the source of each statement, before its
    /// first instruction.
    notes: FastMap<GlobalId, Vec<(epitome_ir::module::BlockId, usize, String)>>,
    /// The Rust item each function is, for its heading.
    titles: FastMap<GlobalId, String>,
    /// The function each item is.
    decls: FastMap<Item, GlobalId>,
}

impl Lowered {
    /// Gives each function of a Rust function or closure the optimisation
    /// level of the crate it is written in (`"epitome-opt-level"`, which
    /// epitome-opt reads), where `level` names one: a generic function of
    /// `std` is optimised as `std` is, at whatever types it is used. The
    /// functions lowering makes (drop glue, shims) are left at the
    /// module's level.
    pub fn set_opt_levels(&mut self, r: &Resolver, level: impl Fn(u32) -> Option<String>) {
        for (it, &g) in &self.decls {
            let d = match *it {
                Item::Fn(d, _) | Item::Closure(_, d, _) => d,
                _ => continue,
            };
            let Some(l) = level(r.defs[d.0 as usize].krate) else { continue };
            if let epitome_ir::module::GlobalKind::Function(f) = &mut self.module.globals[g.index()].kind
                && f.has_body
            {
                f.fn_attrs.push(epitome_ir::module::Attr::Str { key: b"epitome-opt-level".to_vec(), value: Some(l.into_bytes()) });
            }
        }
    }

    /// Each function of a Rust function or closure, by symbol, with the
    /// crate it is written in and its heading (for `--fn-crates`); drop
    /// glue and shims are left out.
    pub fn fn_crates(&self, r: &Resolver) -> Vec<(String, u32, &str)> {
        let mut v: Vec<(String, u32, &str)> = (self.decls.iter())
            .filter_map(|(it, &g)| {
                let d = match *it {
                    Item::Fn(d, _) | Item::Closure(_, d, _) => d,
                    _ => return None,
                };
                let title = self.titles.get(&g).map_or("", String::as_str);
                Some((self.module.globals[g.index()].name.clone()?, r.defs[d.0 as usize].krate, title))
            })
            .collect();
        v.sort();
        v
    }

    /// Makes the functions `items` are external (those lowered), so that
    /// optimising keeps them, as for a library's.
    pub fn export(&mut self, items: &[Item]) {
        for it in items {
            if let Some(&g) = self.decls.get(it) {
                let p = &mut self.module.globals[g.index()].props;
                p.linkage = Linkage::External;
                p.explicit_linkage = false;
            }
        }
    }

    /// The module as text, each function headed by the item it is, and
    /// each statement's source as a comment before its instructions.
    pub fn dump(&self) -> String {
        use epitome_ir::printer::Place;
        let m = &self.module;
        let notes = |g: GlobalId, p: Place| -> Option<String> {
            let f = match &m.global(g).kind {
                epitome_ir::module::GlobalKind::Function(f) => f,
                _ => return None,
            };
            let mut out = Vec::new();
            if let Place::Block(b) = p
                && f.layout.first() == Some(&b)
                && let Some(t) = self.titles.get(&g)
            {
                out.push(t.clone());
            }
            if let Place::Inst(i) = p {
                for (b, k, text) in self.notes.get(&g).into_iter().flatten() {
                    if f.blocks[b.index()].insts.get(*k) == Some(&i) {
                        out.push(text.clone());
                    }
                }
            }
            (!out.is_empty()).then(|| out.join("\n"))
        };
        epitome_ir::printer::print_module_with(m, &notes)
    }
}

/// What lowering a body reads.
pub(crate) struct Cx<'a, 's> {
    pub tcx: &'a TyCtxt<'s>,
    pub r: &'a Resolver<'s>,
    pub crates: &'a [ParsedCrate<'s>],
    pub typeck: &'a TypeckResults,
    pub index: &'a Index<'s>,
    pub lcx: LayoutCx<'a, 's>,
    pub fns: FastMap<Item, Decl>,
    /// Each `static`'s global.
    pub statics: FastMap<DefId, GlobalId>,
    /// Which types need dropping.
    pub drops: crate::drops::DropInfo,
    /// Each closure lowered so far, and whether it owns its captures (an
    /// `FnOnce` that moves out of them), so that its callers do not drop
    /// it after calling it.
    pub owning: std::cell::RefCell<FastMap<Item, bool>>,
    /// For each closure that captures nothing, a function of its
    /// signature that calls it (what it is as a function pointer).
    pub fnptr: FastMap<Item, Decl>,
    /// For each closure in a vtable of the `Fn` traits, its `call_once`
    /// there: it calls the closure, then drops its captures (unless the
    /// closure does).
    pub once: FastMap<Item, Decl>,
    /// A function item in a vtable of the `Fn` traits: a function taking
    /// the (empty) receiver first, which calls it.
    pub fnshim: FastMap<Ty, Decl>,
    /// The types a program took a `TypeId` of, by the id (`reflect.rs`).
    pub typeids: std::sync::Mutex<FastMap<u128, Ty>>,
    /// Whether the program calls `type_of`.
    pub reflect: std::sync::atomic::AtomicBool,
    /// `Option<usize>`, as `size_of_type_id` returns it.
    pub option_usize: std::sync::Mutex<Option<Ty>>,
    pub target: Target,
    /// Whether `core` and `std` are built with `panic = "immediate-abort"`,
    /// where each of their panic functions aborts before anything else.
    pub immediate_abort: bool,
    /// Whether panics unwind: calls that can leave a body with something to
    /// drop are `invoke`s, with a cleanup that drops it.
    pub unwinds: bool,
    /// Lowering for the compile-time evaluator.
    pub(crate) const_eval: bool,
    /// ... and the crates whose arithmetic is then checked.
    pub(crate) checked: FastSet<u32>,
}

impl<'a, 's> Cx<'a, 's> {
    /// Whether function `d` is `#[track_caller]`: itself, or (a trait
    /// impl's method) the trait's method it implements, which makes every
    /// impl's so (`SliceIndex::index`).
    pub fn track_caller(&self, d: DefId) -> bool {
        let (_, _, ast, node) = self.def_ast(d);
        if crate::session::has_attribute(ast, node, "track_caller") {
            return true;
        }
        let r = self.r;
        let def = &r.defs[d.0 as usize];
        let Some(imp) = def.parent.and_then(|m| r.modules[m.0 as usize].def) else { return false };
        let Some(tr) = self.tcx.impl_index.get(&imp).and_then(|&i| self.tcx.impls[i].trait_ref.as_ref()).map(|t| t.def) else { return false };
        match r.defs[tr.0 as usize].module.and_then(|m| r.modules[m.0 as usize].names.get(&(def.name, crate::resolve::Ns::Value))).map(|b| &b.res) {
            Some(crate::resolve::Res::Def(td)) => {
                let (_, _, ast, node) = self.def_ast(*td);
                crate::session::has_attribute(ast, node, "track_caller")
            }
            _ => false,
        }
    }

    pub fn solver(&self) -> Solver<'a, 's> {
        let mut s = Solver::new(self.tcx, self.r, self.crates, self.index);
        s.set_hidden(&self.typeck.hidden);
        s
    }

    pub fn layout(&self, t: Ty) -> Result<Arc<Layout>, String> {
        self.lcx.layout_of(t).map_err(|e| format!("no layout for {}: {e:?}", self.tcx.display(self.r, t)))
    }

    /// How a value of type `t` is held.
    pub fn repr(&self, m: &mut Module, t: Ty) -> Result<Repr, String> {
        let l = self.layout(t)?;
        Ok(match l.abi {
            Abi::Uninhabited => Repr::Zst,
            _ if l.size == 0 && l.is_sized() => Repr::Zst,
            Abi::Scalar(s) => Repr::Imm(match s.prim {
                Prim::Int { size, .. } => m.types.int(size as u32 * 8),
                Prim::Float { size: 2 } => m.types.half(),
                Prim::Float { size: 4 } => m.types.float(),
                Prim::Float { size: 8 } => m.types.double(),
                Prim::Float { .. } => m.types.intern(epitome_ir::types::Type::Fp128),
                Prim::Pointer => m.types.ptr(0),
            }),
            _ => Repr::Mem,
        })
    }

    /// How a function of these inputs and output takes and gives them:
    /// by our own convention, or by C's (`c`).
    pub fn abi(&self, m: &mut Module, inputs: Vec<Ty>, output: Ty, variadic: bool, c: bool) -> Result<FnAbi, String> {
        let args = inputs.iter().map(|&t| self.repr(m, t)).collect::<Result<Vec<_>, _>>()?;
        let ret = self.repr(m, output)?;
        let mut abi = FnAbi { pass: vec![Pass::Own; args.len()], pass_ret: Pass::Own, inputs, output, args, ret, variadic, caller: false };
        if c && (ret == Repr::Mem || abi.args.contains(&Repr::Mem)) {
            self.c_passes(m, &mut abi)?;
        }
        Ok(abi)
    }

    fn sysv(&self) -> bool {
        self.target.triple.starts_with("x86_64")
    }

    /// Works out `abi.pass` and `abi.pass_ret` for the C convention.
    fn c_passes(&self, m: &mut Module, abi: &mut FnAbi) -> Result<(), String> {
        use epitome_ir::types::Type;
        if self.target.triple.starts_with("riscv") {
            return Err("aggregates in RISC-V's C convention are not supported yet".into());
        }
        let mut solver = self.solver();
        let sysv = self.sysv();
        if abi.ret == Repr::Mem {
            abi.pass_ret = self.c_pass(&mut solver, m, abi.output)?;
            // System V's callee gives back the address it wrote at.
            if let Pass::Indirect { byval, .. } = &mut abi.pass_ret {
                *byval = sysv;
            }
        }
        // System V: an aggregate whose eightbytes do not all fit in the
        // registers left goes on the stack whole, as if it were larger.
        let (mut gp, mut sse): (usize, usize) = (6 - matches!(abi.pass_ret, Pass::Indirect { .. }) as usize, 8);
        for i in 0..abi.args.len() {
            match abi.args[i] {
                Repr::Zst => {}
                Repr::Imm(t) => match m.types.get(t) {
                    Type::Int(128) => {
                        if gp >= 2 {
                            gp -= 2;
                        }
                    }
                    Type::Int(_) | Type::Ptr(_) => gp = gp.saturating_sub(1),
                    _ => sse = sse.saturating_sub(1),
                },
                Repr::Mem => {
                    let mut p = self.c_pass(&mut solver, m, abi.inputs[i])?;
                    match &mut p {
                        Pass::Direct(pieces) if sysv => {
                            let ints = pieces.iter().filter(|(_, t)| matches!(m.types.get(*t), Type::Int(_))).count();
                            let fps = pieces.len() - ints;
                            if ints <= gp && fps <= sse {
                                gp -= ints;
                                sse -= fps;
                            } else {
                                let size = self.layout(abi.inputs[i])?.size;
                                p = Pass::Indirect { ty: bytes_type(m, size), byval: true };
                            }
                        }
                        // System V passes those it does not pass in
                        // registers on the stack (`byval`).
                        Pass::Indirect { byval, .. } => *byval = sysv,
                        _ => {}
                    }
                    abi.pass[i] = p;
                }
            }
        }
        Ok(())
    }

    /// How the C convention passes (or returns) a value of type `t`, which
    /// our own passes in memory.
    fn c_pass(&self, solver: &mut Solver, m: &mut Module, t: Ty) -> Result<Pass, String> {
        let l = self.layout(t)?;
        // A vector goes in a vector register, whole. (System V's of 8 bytes
        // is as a `double`; one over 16 is in memory, as without AVX.)
        if let Some(v) = self.c_vector(solver, m, t)?
            && (l.size == 16 || l.size == 8)
        {
            let ty = if self.sysv() && l.size == 8 { m.types.double() } else { v };
            return Ok(Pass::Direct(vec![(0, ty)]));
        }
        let mut leaves = Vec::new();
        self.scalar_leaves(solver, t, 0, &mut leaves)?;
        leaves.sort_by_key(|&(o, p)| (o, self.prim_size(p)));
        leaves.dedup();
        let indirect = |m: &mut Module| Pass::Indirect { ty: bytes_type(m, l.size), byval: false };
        // (System V's eightbytes take `f16`s; AAPCS64's aggregates of them
        // are not done.)
        if leaves.iter().any(|&(_, p)| matches!(p, Prim::Float { size: 16 }) || (!self.sysv() && matches!(p, Prim::Float { size: 2 }))) {
            return Err(format!("{} crosses a C call, with `f16` or `f128` in it (not supported yet)", self.tcx.display(self.r, t)));
        }
        if self.sysv() {
            // Each eightbyte is SSE if all it holds is floating-point,
            // INTEGER if anything else; an aggregate larger than 16 bytes,
            // or with a field not at its alignment, is MEMORY.
            if l.size > 16 || leaves.iter().any(|&(o, p)| o % self.prim_size(p).min(8) != 0) {
                return Ok(indirect(m));
            }
            let n = l.size.div_ceil(8) as usize;
            let mut int = vec![false; n];
            let mut any = vec![false; n];
            for &(o, p) in &leaves {
                let size = self.prim_size(p);
                for k in (o / 8)..(o + size).div_ceil(8) {
                    any[k as usize] = true;
                    int[k as usize] |= !matches!(p, Prim::Float { .. });
                }
            }
            let mut pieces = Vec::new();
            for (k, (&any, &int)) in any.iter().zip(&int).enumerate() {
                let bytes = (l.size - 8 * k as u64).min(8);
                let ty = if any && !int {
                    // (`half`s among them are in the same bits of the register.)
                    if bytes <= 4 {
                        m.types.float()
                    } else {
                        m.types.double()
                    }
                } else {
                    m.types.int(bytes.next_power_of_two() as u32 * 8)
                };
                pieces.push((8 * k as u64, ty));
            }
            // An eightbyte of padding alone, at the end, is not passed.
            while pieces.len() > 1 && !any[pieces.len() - 1] {
                pieces.pop();
            }
            return Ok(Pass::Direct(pieces));
        }
        // AAPCS64: a homogeneous floating-point aggregate (one to four of
        // one floating-point type, filling it) in floating-point registers.
        if let Some(&(_, Prim::Float { size })) = leaves.first()
            && (1..=4).contains(&leaves.len())
            && l.size == leaves.len() as u64 * size as u64
            && leaves.iter().enumerate().all(|(k, &(o, p))| p == Prim::Float { size } && o == k as u64 * size as u64)
        {
            let f = if size == 4 { m.types.float() } else { m.types.double() };
            return Ok(Pass::Direct(vec![(0, m.types.array(leaves.len() as u64, f))]));
        }
        let i64t = m.types.int(64);
        Ok(match l.size {
            0..=8 => Pass::Direct(vec![(0, i64t)]),
            // (A 16-byte aligned one in an even register pair.)
            9..=16 if l.align == 16 => Pass::Direct(vec![(0, m.types.int(128))]),
            9..=16 => Pass::Direct(vec![(0, m.types.array(2, i64t))]),
            _ => indirect(m),
        })
    }

    /// The IR vector type of `t`, if it is a vector (`repr(simd)`), or a
    /// struct of one and nothing else.
    fn c_vector(&self, solver: &mut Solver, m: &mut Module, t: Ty) -> Result<Option<epitome_ir::types::TypeId>, String> {
        use crate::layout::Fields;
        let TyKind::Adt(d, _) = self.tcx.kind(t) else { return Ok(None) };
        let Some(adt) = self.tcx.adts.get(&d).filter(|a| a.kind == crate::ty::AdtKind::Struct) else { return Ok(None) };
        let n = adt.variants[0].fields.len();
        if !self.lcx.is_simd(d) {
            let size = self.layout(t)?.size;
            for i in 0..n {
                let ft = self.field_ty(solver, t, 0, i)?;
                if self.layout(ft)?.size == size {
                    return self.c_vector(solver, m, ft);
                }
            }
            return Ok(None);
        }
        // Its lanes: its fields, or the elements of its one array field.
        let first = self.field_ty(solver, t, 0, 0)?;
        let (lanes, elem) = match self.tcx.kind(first) {
            TyKind::Array(e, _) if n == 1 => match self.layout(first)?.fields {
                Fields::Array { count, .. } => (count, e),
                _ => return Ok(None),
            },
            _ => (n as u64, first),
        };
        Ok(match self.repr(m, elem)? {
            Repr::Imm(e) => Some(m.types.vector(lanes as u32, e)),
            _ => None,
        })
    }

    fn prim_size(&self, p: Prim) -> u64 {
        match p {
            Prim::Int { size, .. } | Prim::Float { size } => size as u64,
            Prim::Pointer => self.target.ptr_size,
        }
    }

    /// The scalars a value of type `t` is made of, at their offsets (from
    /// `at`): every variant's, of an enum, and every field's, of a union.
    fn scalar_leaves(&self, solver: &mut Solver, t: Ty, at: u64, out: &mut Vec<(u64, Prim)>) -> Result<(), String> {
        use crate::layout::{Fields, Variants};
        let l = self.layout(t)?;
        match l.abi {
            _ if l.size == 0 => return Ok(()),
            Abi::Scalar(s) => {
                out.push((at, s.prim));
                return Ok(());
            }
            Abi::ScalarPair(a, b) => {
                let sb = self.prim_size(b.prim);
                out.push((at, a.prim));
                out.push((at + self.prim_size(a.prim).div_ceil(sb) * sb, b.prim));
                return Ok(());
            }
            Abi::Uninhabited => return Err(format!("{} crosses a C call, and has no values", self.tcx.display(self.r, t))),
            Abi::Aggregate { .. } => {}
        }
        if let Variants::Multiple { tag, tag_offset, variants, .. } = &l.variants {
            out.push((at + tag_offset, tag.prim));
            for (v, vl) in variants.iter().enumerate() {
                let n = match &vl.fields {
                    Fields::Arbitrary { offsets, .. } => offsets.len(),
                    _ => 0,
                };
                for i in 0..n {
                    let ft = self.field_ty(solver, t, v as u32, i)?;
                    self.scalar_leaves(solver, ft, at + vl.offset(i), out)?;
                }
            }
            return Ok(());
        }
        match &l.fields {
            Fields::Arbitrary { offsets, .. } => {
                for (i, &o) in offsets.iter().enumerate() {
                    // (A future's frame is room for bytes, not a value.)
                    if i == 1 && matches!(self.tcx.kind(t), TyKind::AsyncBlock(..) | TyKind::GenBlock(..) | TyKind::Coroutine(..)) {
                        continue;
                    }
                    let ft = self.field_ty(solver, t, 0, i)?;
                    self.scalar_leaves(solver, ft, at + o, out)?;
                }
            }
            Fields::Array { stride, count } => {
                let e = self.field_ty(solver, t, 0, 0)?;
                for k in 0..*count {
                    self.scalar_leaves(solver, e, at + k * stride, out)?;
                }
            }
            Fields::Union(n) => {
                for i in 0..*n as usize {
                    let ft = self.field_ty(solver, t, 0, i)?;
                    self.scalar_leaves(solver, ft, at, out)?;
                }
            }
            Fields::Primitive => return Err(format!("{} crosses a C call, and is not understood", self.tcx.display(self.r, t))),
        }
        Ok(())
    }

    /// The type of field `i` of variant `v` (0 for a struct) of `t`.
    pub fn field_ty(&self, solver: &mut Solver, t: Ty, v: u32, i: usize) -> Result<Ty, String> {
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Adt(d, l) => {
                let adt = tcx.adts.get(&d).ok_or("not an ADT")?;
                let f = adt.variants.get(v as usize).and_then(|x| x.fields.get(i)).ok_or("no such field")?;
                let ft = crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
                let ft = crate::mono::reveal(tcx, &self.typeck.hidden, ft);
                Ok(solver.normalize(ft))
            }
            TyKind::Tuple(l) => tcx.tys(l).get(i).copied().ok_or_else(|| "no such tuple field".into()),
            TyKind::Array(e, _) | TyKind::Slice(e) => Ok(e),
            TyKind::Pat(x, ..) if i == 0 => Ok(x),
            TyKind::Closure(c, _, l) => {
                let tys = self.lcx.upvar_tys(c, l).ok_or("closure captures not known")?;
                tys.get(i).copied().ok_or_else(|| "no such capture".into())
            }
            TyKind::AsyncBlock(c, _, l) | TyKind::GenBlock(c, _, l, _) | TyKind::Coroutine(c, _, l) => {
                let (upvars, _) = self.lcx.async_parts(c, l).ok_or("async captures not known")?;
                Ok(match i {
                    0 => tcx.mk(TyKind::Uint(match self.lcx.async_tag(c, l) {
                        1 => crate::ty::UintTy::U8,
                        2 => crate::ty::UintTy::U16,
                        _ => crate::ty::UintTy::U32,
                    })),
                    1 => tcx.mk(TyKind::Ptr(crate::ty::Mutbl::Mut, tcx.mk(TyKind::Uint(crate::ty::UintTy::U8)))),
                    _ => tcx.mk(TyKind::Tuple(tcx.list(upvars))),
                })
            }
            _ => Err(format!("field of {}", tcx.display(self.r, t))),
        }
    }

    /// The IR type of a function with this ABI.
    pub fn ir_fn_type(m: &mut Module, abi: &FnAbi) -> (TypeId, Vec<TypeId>) {
        let (ret, params) = Cx::ir_params(m, abi);
        (ret, params.into_iter().map(|p| p.0).collect())
    }

    /// The IR result type of a function with this ABI, and its parameters'
    /// types and attributes (`sret`, `byval`).
    pub fn ir_params(m: &mut Module, abi: &FnAbi) -> (TypeId, Vec<(TypeId, Option<epitome_ir::module::Attr>)>) {
        use epitome_ir::module::Attr;
        let ptr = m.types.ptr(0);
        let mut params = Vec::new();
        match abi.pass_ret {
            Pass::Indirect { ty, .. } => params.push((ptr, Some(Attr::Type { name: "sret".into(), ty }))),
            _ if abi.sret() => params.push((ptr, None)),
            _ => {}
        }
        for (a, p) in abi.args.iter().zip(&abi.pass) {
            match (a, p) {
                (_, Pass::Direct(pieces)) => params.extend(pieces.iter().map(|&(_, t)| (t, None))),
                (_, Pass::Indirect { ty, byval: true }) => params.push((ptr, Some(Attr::Type { name: "byval".into(), ty: *ty }))),
                (_, Pass::Indirect { .. }) => params.push((ptr, None)),
                (Repr::Zst, _) => {}
                (Repr::Imm(t), _) => params.push((*t, None)),
                (Repr::Mem, _) => params.push((ptr, None)),
            }
        }
        if abi.caller {
            params.push((ptr, None));
        }
        let ret = match (&abi.pass_ret, abi.ret) {
            (Pass::Direct(pieces), _) if pieces.len() == 1 => pieces[0].1,
            (Pass::Direct(pieces), _) => {
                let tys: Vec<TypeId> = pieces.iter().map(|p| p.1).collect();
                m.types.struct_of(&tys)
            }
            // System V's callee gives back the address it wrote at.
            (Pass::Indirect { byval: true, .. }, _) => ptr,
            (_, Repr::Imm(t)) => t,
            _ => m.types.void(),
        };
        (ret, params)
    }

    /// A function of this ABI, named `name`, to declare or define.
    pub fn fn_spec(m: &mut Module, name: &str, abi: &FnAbi) -> epitome_ir::build::FunctionSpec {
        let (ret, params) = Cx::ir_params(m, abi);
        let mut spec = IrFunction::builder(name).returns(ret);
        for (p, a) in params {
            spec = spec.param("", p);
            if let Some(a) = a {
                spec = spec.param_attribute(a);
            }
        }
        if abi.variadic {
            spec = spec.varargs();
        }
        spec
    }

    /// The signature of function `d` at `args`, made concrete.
    pub fn signature(&self, solver: &mut Solver, d: DefId, args: &[Ty]) -> Result<(Vec<Ty>, Ty, bool, bool), String> {
        let sig = self.tcx.fn_sig[d.0 as usize].ok_or_else(|| format!("{} has no signature", self.r.def_path(d)))?;
        let sig = self.tcx.sig_of(sig);
        let params = self.tcx.all_params(d);
        let sub = |solver: &mut Solver, t: Ty| crate::mono::sub(self.tcx, &self.typeck.hidden, solver, t, &params, args);
        let inputs: Vec<Ty> = self.tcx.tys(sig.inputs).into_iter().map(|t| sub(solver, t)).collect();
        let output = sub(solver, sig.output);
        Ok((inputs, output, matches!(sig.abi, crate::ty::Abi::C | crate::ty::Abi::CUnwind | crate::ty::Abi::System | crate::ty::Abi::SystemUnwind), sig.variadic))
    }

    /// The type of closure `c` in its owner `d` at `l`.
    pub fn closure_ty(&self, solver: &mut Solver, c: crate::ty::ClosureId, d: DefId, l: List) -> Result<Ty, String> {
        let (k, f, node) = self.tcx.closure_at(c);
        let t = self.typeck.types[k as usize][f as usize].get(node.0 as usize).copied().flatten().ok_or("closure without a type")?;
        Ok(crate::mono::sub(self.tcx, &self.typeck.hidden, solver, t, &self.tcx.all_params(d), &self.tcx.tys(l)))
    }

    /// Whether closure `c` is an `async` block or function (its body is the
    /// `poll` of a future), not a closure.
    pub fn is_async_closure(&self, c: crate::ty::ClosureId) -> bool {
        let (k, f, n) = self.tcx.closure_at(c);
        self.crates[k as usize].files[f as usize].ast.kind(n) != crate::ast::Kind::Closure
            || self.typeck.types[k as usize][f as usize].get(n.0 as usize).copied().flatten().is_some_and(|t| matches!(self.tcx.kind(t), TyKind::Coroutine(..)))
    }

    /// The function an `async` body is written in (an `async fn` is its own).
    pub fn async_owner(&self, c: crate::ty::ClosureId) -> Option<DefId> {
        self.typeck.closure_owners.get(&c).copied().or_else(|| self.tcx.def_at.get(&self.tcx.closure_at(c)).copied())
    }

    /// The future of `async` body `c`, in its function at `l`.
    pub fn async_ty(&self, solver: &mut Solver, c: crate::ty::ClosureId, d: DefId, l: List) -> Result<Ty, String> {
        let (k, f, node) = self.tcx.closure_at(c);
        if self.crates[k as usize].files[f as usize].ast.kind(node) == crate::ast::Kind::Fn {
            let sig = self.tcx.fn_sig[d.0 as usize].map(|s| self.tcx.sig_of(s)).ok_or("async fn without a signature")?;
            return Ok(crate::mono::sub(self.tcx, &self.typeck.hidden, solver, sig.output, &self.tcx.all_params(d), &self.tcx.tys(l)));
        }
        self.closure_ty(solver, c, d, l)
    }

    /// An `async` body's `poll`: `fn(&mut Future, &mut Context) -> Poll<Output>`.
    fn async_abi(&self, solver: &mut Solver, m: &mut Module, c: crate::ty::ClosureId, d: DefId, l: List) -> Result<FnAbi, String> {
        let tcx = self.tcx;
        let t = self.async_ty(solver, c, d, l)?;
        if let TyKind::GenBlock(_, y, _, false) = tcx.kind(t) {
            let opt = *tcx.lang.get("Option").ok_or("no `Option`")?;
            let inputs = vec![tcx.mk(TyKind::Ref(crate::ty::Mutbl::Mut, t))];
            let output = tcx.mk(TyKind::Adt(opt, tcx.list(vec![y])));
            return self.abi(m, inputs, output, false, false);
        }
        // A coroutine's `resume`: `fn(&mut Coroutine, Resume) -> CoroutineState<Yield, Return>`.
        if let TyKind::Coroutine(_, parts, _) = tcx.kind(t) {
            let TyKind::Tuple(pl) = tcx.kind(parts) else { return Err("coroutine without its types".into()) };
            let pl = tcx.tys(pl);
            let st = *tcx.lang.get("coroutine_state").ok_or("no `CoroutineState`")?;
            let inputs = vec![tcx.mk(TyKind::Ref(crate::ty::Mutbl::Mut, t)), pl[0]];
            let output = tcx.mk(TyKind::Adt(st, tcx.list(vec![pl[1], pl[2]])));
            return self.abi(m, inputs, output, false, false);
        }
        let TyKind::AsyncBlock(_, out, _) = tcx.kind(t) else { return Err("async body of no future type".into()) };
        let ctx = *tcx.lang.get("Context").ok_or("no `Context`")?;
        let poll = *tcx.lang.get("Poll").ok_or("no `Poll`")?;
        let inputs = vec![
            tcx.mk(TyKind::Ref(crate::ty::Mutbl::Mut, t)),
            tcx.mk(TyKind::Ref(crate::ty::Mutbl::Mut, tcx.mk(TyKind::Adt(ctx, tcx.list(Vec::new()))))),
        ];
        let output = tcx.mk(TyKind::Adt(poll, tcx.list(vec![out])));
        self.abi(m, inputs, output, false, false)
    }

    /// A closure's function takes a pointer to the closure (its captures)
    /// first, then its parameters.
    pub fn closure_abi(&self, solver: &mut Solver, m: &mut Module, c: crate::ty::ClosureId, d: DefId, l: List) -> Result<FnAbi, String> {
        if self.is_async_closure(c) {
            return self.async_abi(solver, m, c, d, l);
        }
        let t = self.closure_ty(solver, c, d, l)?;
        let TyKind::Closure(_, s, _) = self.tcx.kind(t) else { return Err("closure of no closure type".into()) };
        let sig = self.tcx.sig_of(s);
        let mut inputs = vec![self.tcx.mk(TyKind::Ref(crate::ty::Mutbl::Mut, t))];
        inputs.extend(self.tcx.tys(sig.inputs));
        self.abi(m, inputs, sig.output, false, false)
    }

    /// A description of `t` that tells any two types apart and is the same
    /// on every run: items by path, closures by where they are written.
    pub fn type_key(&self, t: Ty, out: &mut String) {
        let tcx = self.tcx;
        let list = |cx: &Self, l: List, out: &mut String| {
            out.push('<');
            for x in tcx.tys(l) {
                cx.type_key(x, out);
                out.push(',');
            }
            out.push('>');
        };
        match tcx.kind(t) {
            TyKind::Adt(d, l) | TyKind::FnDef(d, l) => {
                let (k, f, _, n) = self.def_ast(d);
                out.push_str(&format!("{}@{k}:{f}:{}", self.r.def_path(d), n.0));
                list(self, l, out);
            }
            TyKind::Closure(c, _, l) => {
                let (k, f, n) = tcx.closure_at(c);
                out.push_str(&format!("closure@{k}:{f}:{}", n.0));
                list(self, l, out);
            }
            TyKind::AsyncBlock(c, _, l) | TyKind::GenBlock(c, _, l, _) | TyKind::Coroutine(c, _, l) => {
                let (k, f, n) = tcx.closure_at(c);
                out.push_str(&format!("async@{k}:{f}:{}", n.0));
                list(self, l, out);
            }
            TyKind::Tuple(l) => {
                out.push_str("tuple");
                list(self, l, out);
            }
            TyKind::Ref(m, x) | TyKind::Ptr(m, x) => {
                out.push_str(match (tcx.kind(t), m) {
                    (TyKind::Ref(..), crate::ty::Mutbl::Not) => "&",
                    (TyKind::Ref(..), _) => "&mut ",
                    (_, crate::ty::Mutbl::Not) => "*const ",
                    _ => "*mut ",
                });
                self.type_key(x, out);
            }
            TyKind::Slice(x) => {
                out.push('[');
                self.type_key(x, out);
                out.push(']');
            }
            TyKind::Array(x, c) => {
                out.push('[');
                self.type_key(x, out);
                out.push_str("; ");
                self.const_key(c, out);
                out.push(']');
            }
            TyKind::ConstArg(c) => self.const_key(c, out),
            _ => out.push_str(&tcx.display(self.r, t)),
        }
    }

    /// A constant for `type_key`: its value, or, when the evaluator cannot
    /// work it out, where it is written, so that two such constants are
    /// not taken for the same one.
    fn const_key(&self, c: crate::ty::ConstId, out: &mut String) {
        match (self.lcx.eval_const(c, &Default::default()), self.tcx.const_of(c)) {
            (Some(v), _) => out.push_str(&v.to_string()),
            (None, crate::ty::Const::Expr(k, f, n)) => out.push_str(&format!("expr@{k}:{f}:{}", n.0)),
            (None, c) => out.push_str(&format!("{c:?}")),
        }
    }

    /// The node and file of a definition.
    pub fn def_ast(&self, d: DefId) -> (u32, u32, &'a crate::ast::Ast<'s>, crate::ast::NodeId) {
        let def = &self.r.defs[d.0 as usize];
        (def.krate, def.file, &self.crates[def.krate as usize].files[def.file as usize].ast, def.node)
    }

    /// The `"target-features"` of function `d` (`+avx,+avx2`), from its
    /// `#[target_feature(enable = "...")]`s: each feature and those it
    /// implies, in LLVM's names, as rustc gives them (x86-64 only, so far).
    pub fn target_features(&self, d: DefId, target: Target) -> Option<String> {
        let (_, _, ast, node) = self.def_ast(d);
        let table = match target.triple {
            t if t.starts_with("x86_64") => x86_64_features(),
            _ => return None,
        };
        let mut out: Vec<&str> = Vec::new();
        for (name, a) in crate::session::attributes(ast, node) {
            if name != "target_feature" {
                continue;
            }
            let inner = ast.child(a, crate::ast::Kind::TokenTree).map(|tt| ast.text(tt)).unwrap_or_default();
            // `(enable = "a,b")`: the string's features.
            let Some(list) = inner.split_once('"').and_then(|(_, rest)| rest.split_once('"')).map(|(l, _)| l) else {
                continue;
            };
            for f in list.split(',').map(str::trim) {
                for llvm in table.get(f).into_iter().flatten() {
                    if !out.contains(&llvm.as_str()) {
                        out.push(llvm);
                    }
                }
            }
        }
        (!out.is_empty()).then(|| out.join(","))
    }

    /// The IR attributes for the inlining and coldness of each function
    /// and closure in `items`, by item: `#[inline(never)]` is `noinline`,
    /// `#[inline(always)]` `alwaysinline` and `#[cold]` `cold`, as rustc
    /// gives them (`cfg_attr`s are expanded by now). A closure has its own
    /// (`#[inline(never)] |x| ...`, an `AttrExpr` around it), not its
    /// function's. Shims and drop glue have none.
    ///
    /// A plain `#[inline]` gives nothing, where rustc gives `inlinehint`:
    /// it is there to make a body available to other crates, which a
    /// whole-program build has anyway, and the inliner's bonus for it made
    /// `std`'s formatting 12% slower and a hello world 3 KB bigger.
    pub fn inline_attrs<'i>(&self, items: impl Iterator<Item = &'i Item>) -> FastMap<Item, Vec<&'static str>> {
        let items: Vec<Item> = items.copied().collect();
        // The `AttrExpr` around each closure, in the files closures are in.
        let mut wrapped: FastMap<(u32, u32, crate::ast::NodeId), crate::ast::NodeId> = FastMap::default();
        let mut files: Vec<(u32, u32)> = items
            .iter()
            .filter_map(|it| match *it {
                Item::Closure(c, _, _) => {
                    let (k, f, _) = self.tcx.closure_at(c);
                    Some((k, f))
                }
                _ => None,
            })
            .collect();
        files.sort_unstable();
        files.dedup();
        for (k, f) in files {
            let ast = &self.crates[k as usize].files[f as usize].ast;
            for n in 0..ast.nodes.len() as u32 {
                let n = crate::ast::NodeId(n);
                if ast.kind(n) == crate::ast::Kind::AttrExpr
                    && let Some(&e) = ast.children(n).last()
                    && ast.kind(e) == crate::ast::Kind::Closure
                {
                    wrapped.insert((k, f, e), n);
                }
            }
        }
        let mut out = FastMap::default();
        for it in items {
            let (ast, node) = match it {
                Item::Fn(d, _) => {
                    let (_, _, ast, node) = self.def_ast(d);
                    (ast, node)
                }
                Item::Closure(c, _, _) => {
                    let (k, f, node) = self.tcx.closure_at(c);
                    let Some(&w) = wrapped.get(&(k, f, node)) else { continue };
                    (&self.crates[k as usize].files[f as usize].ast, w)
                }
                _ => continue,
            };
            let mut words = Vec::new();
            for (name, a) in crate::session::attributes(ast, node) {
                let w = match name.as_str() {
                    "cold" => "cold",
                    "inline" => match ast.child(a, crate::ast::Kind::TokenTree).map(|tt| ast.text(tt)) {
                        Some(t) if t.contains("never") => "noinline",
                        Some(t) if t.contains("always") => "alwaysinline",
                        _ => continue,
                    },
                    _ => continue,
                };
                if !words.contains(&w) {
                    words.push(w);
                }
            }
            if !words.is_empty() {
                out.insert(it, words);
            }
        }
        out
    }

    /// The name a function (or static) has in the object file: its own for
    /// `#[no_mangle]`, `#[export_name]` and foreign items, else its path and
    /// arguments, made safe for an assembler, with a hash that tells
    /// instances apart.
    pub fn symbol(&self, d: DefId, args: List) -> String {
        let (k, f, ast, node) = self.def_ast(d);
        let kind = self.r.defs[d.0 as usize].kind;
        if matches!(kind, DefKind::ForeignFn | DefKind::ForeignStatic) {
            return crate::session::attribute_value(ast, node, "link_name").unwrap_or_else(|| self.r.defs[d.0 as usize].name.to_string());
        }
        if let Some(n) = crate::session::attribute_value(ast, node, "export_name") {
            return n;
        }
        // `#[rustc_std_internal_symbol]`: a function one standard library
        // crate defines and another declares (`__rust_start_panic`), by its
        // name on both sides.
        if crate::session::has_attribute(ast, node, "no_mangle") || crate::session::has_attribute(ast, node, "rustc_std_internal_symbol") {
            return self.r.defs[d.0 as usize].name.to_string();
        }
        // A kernel (`#[epitome::target(..)]`): by its path, the same in
        // the pass for its machine and in the host's.
        if crate::device::kernel_target(ast, node).is_some() {
            return crate::device::kernel_symbol(&crate::mono::item_path(self.r, self.tcx, d));
        }
        let mut text = crate::mono::item_path(self.r, self.tcx, d);
        let a = self.tcx.tys(args);
        if !a.is_empty() {
            let s: Vec<String> = a.iter().map(|&t| self.tcx.display(self.r, t)).collect();
            text = format!("{text}<{}>", s.join(", "));
        }
        // The hash is of where the item is written (two impls of a trait
        // for one type print alike) and of its arguments in full: paths,
        // not just names, and where each closure is.
        let mut key = format!("{k}:{f}:{}", node.0);
        for &t in &a {
            key.push('|');
            self.type_key(t, &mut key);
        }
        let h = crate::hash::fnv(key.as_bytes());
        let safe: String = text.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '.' }).collect();
        let mut safe = safe.replace("..", ".");
        safe.truncate(120);
        format!("_R{safe}.{h:016x}")
    }
}

impl Session {
    /// Lowers the function instances of `mono` to one IR module for
    /// `target`.
    #[allow(clippy::too_many_arguments)]
    pub fn lower<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        typeck: &TypeckResults,
        mono: &MonoItems,
        target: Target,
    ) -> Lowered {
        self.lower_with(crates, r, tcx, index, typeck, mono, target, &[]).0
    }

    /// `lower`; with `evals`, lowering for compile-time evaluation (with
    /// overflow checked), and what each of them evaluates to.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lower_with<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        typeck: &TypeckResults,
        mono: &MonoItems,
        target: Target,
        evals: &[eval::Target],
    ) -> (Lowered, Vec<Result<image::Image, image::Stop>>) {
        // A future holds its frame, whose size is what its body needs: found
        // by lowering, so lowering is repeated, with the sizes the last pass
        // found (kept in `tcx`), until no body needs more than its future was
        // laid out with.
        let mut pass = 0;
        loop {
            let (lowered, outcomes, need) = self.lower_pass(crates, r, tcx, index, typeck, mono, target, evals);
            pass += 1;
            if need.is_empty() || pass >= 12 {
                return (lowered, outcomes);
            }
            let mut sizes = tcx.frame_sizes.lock().unwrap();
            for (k, v) in need {
                let e = sizes.entry(k).or_insert(0);
                *e = crate::layout::merge_shape(*e, v);
            }
        }
    }

    /// Whether `mono` has an `async` or `gen` body, and so futures whose layouts need frame sizes.
    pub(crate) fn has_futures(tcx: &TyCtxt, crates: &[ParsedCrate], mono: &MonoItems) -> bool {
        mono.items.iter().any(|it| {
            let Item::Closure(c, ..) = *it else { return false };
            let (k, f, n) = tcx.closure_at(c);
            crates[k as usize].files[f as usize].ast.kind(n) != crate::ast::Kind::Closure
        })
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn lower_pass<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        typeck: &TypeckResults,
        mono: &MonoItems,
        target: Target,
        evals: &[eval::Target],
    ) -> (Lowered, Vec<Result<image::Image, image::Stop>>, FastMap<(crate::ty::ClosureId, crate::ty::List), u64>) {
        let mut lcx = LayoutCx::new(tcx, r, crates, index, TargetData { ptr_size: target.ptr_size });
        lcx.typeck = Some(typeck);
        let mut m = Module {
            triple: Some(target.triple.as_bytes().to_vec()),
            data_layout: Some(target.data_layout.as_bytes().to_vec()),
            ..Default::default()
        };
        let drops = crate::drops::DropInfo::new(tcx);
        let mut cx =
            Cx { tcx, r, crates, typeck, index, lcx, fns: FastMap::default(), statics: FastMap::default(), drops, owning: Default::default(), fnptr: FastMap::default(), once: FastMap::default(), fnshim: FastMap::default(), typeids: Default::default(), reflect: Default::default(), option_usize: Default::default(), immediate_abort: false, unwinds: false, target, const_eval: !evals.is_empty(), checked: evals.iter().map(|e| e.k).collect() };
        cx.immediate_abort = self.cfg_of(0).is_some_and(|c| c.has_value("panic", "immediate-abort"));
        cx.unwinds = self.cfg_of(0).is_some_and(|c| c.has_value("panic", "unwind"))
            && tcx.lang.contains_key("eh_personality")
            && cx.crates.iter().any(|c| c.name == "panic_unwind");
        let mut failures = Vec::new();
        let mut solver = cx.solver();

        // Every function is declared first, so that bodies can call any of
        // them; in order of name, so the module does not depend on the
        // order monomorphisation found them in.
        let mut named: Vec<(String, Item)> = Vec::new();
        for &it in &mono.items {
            match it {
                Item::Fn(d, l) => named.push((cx.symbol(d, l), it)),
                Item::Foreign(d) if matches!(r.defs[d.0 as usize].kind, DefKind::ForeignFn | DefKind::AssocFn | DefKind::Fn) => {
                    named.push((cx.symbol(d, tcx.list(Vec::new())), it))
                }
                Item::Static(d) => named.push((cx.symbol(d, tcx.list(Vec::new())), it)),
                Item::Closure(c, d, l) => {
                    let (_, _, node) = tcx.closure_at(c);
                    let owner = cx.symbol(d, l);
                    named.push((format!("{owner}.closure.{}", node.0), it))
                }
                Item::DropGlue(t) => named.push((drop::glue_symbol(&cx, t), it)),
                _ => {}
            }
        }
        named.sort_by(|a, b| a.0.cmp(&b.0));
        // Items of one name are one instance (constant arguments written
        // apart, of the same value): the first is declared, and the
        // others share its declaration, whichever order they came in.
        let mut same = Vec::new();
        named.dedup_by(|a, b| {
            let dup = a.0 == b.0;
            if dup {
                same.push((a.1, b.1));
            }
            dup
        });
        let mut static_inits = Vec::new();
        for (name, it) in &named {
            match *it {
                Item::Fn(d, _) | Item::Foreign(d) => {
                    let l = if let Item::Fn(_, l) = *it { l } else { tcx.list(Vec::new()) };
                    let args = tcx.tys(l);
                    let abi = cx.signature(&mut solver, d, &args).and_then(|(i, o, c, v)| cx.abi(&mut m, i, o, v, c));
                    let mut abi = match abi {
                        Ok(a) => a,
                        Err(e) => {
                            failures.push(Failure { item: *it, name: name.clone(), why: e });
                            continue;
                        }
                    };
                    let foreign = matches!(it, Item::Foreign(_));
                    abi.caller = !foreign && cx.track_caller(d);
                    // An LLVM intrinsic of vectors (`core::arch`'s, by
                    // `link_name`) or aggregates takes them as values, where
                    // this ABI passes them in memory: SIMD is not lowered
                    // yet, so it is not declared, and calls of it fail.
                    if foreign && name.starts_with("llvm.") && (abi.ret == Repr::Mem || abi.args.contains(&Repr::Mem)) {
                        continue;
                    }
                    let (_, _, ast, node) = cx.def_ast(d);
                    let exported = foreign
                        || crate::session::has_attribute(ast, node, "no_mangle")
                        || crate::session::has_attribute(ast, node, "rustc_std_internal_symbol")
                        || crate::device::kernel_target(ast, node).is_some()
                        || crate::session::attribute_value(ast, node, "export_name").is_some();
                    let mut spec = Cx::fn_spec(&mut m, name, &abi);
                    if !exported {
                        spec = spec.linkage(Linkage::Internal);
                    }
                    let g = spec.declare(&mut m);
                    cx.fns.insert(*it, Decl { g, abi, name: name.clone() });
                }
                Item::Closure(c, d, l) => {
                    let abi = cx.closure_abi(&mut solver, &mut m, c, d, l);
                    let abi = match abi {
                        Ok(a) => a,
                        Err(e) => {
                            failures.push(Failure { item: *it, name: name.clone(), why: e });
                            continue;
                        }
                    };
                    let (ret, params) = Cx::ir_fn_type(&mut m, &abi);
                    let mut spec = IrFunction::builder(name).returns(ret).linkage(Linkage::Internal);
                    for p in params {
                        spec = spec.param("", p);
                    }
                    let g = spec.declare(&mut m);
                    cx.fns.insert(*it, Decl { g, abi, name: name.clone() });
                    // One that captures nothing can be a function pointer:
                    // a function of its signature that calls it.
                    if typeck.captures.get(&c).is_none_or(|v| v.is_empty())
                        && let Ok(TyKind::Closure(_, s, _)) = cx.closure_ty(&mut solver, c, d, l).map(|t| tcx.kind(t))
                        && let sig = tcx.sig_of(s)
                        && let Ok(abi) = cx.abi(&mut m, tcx.tys(sig.inputs).to_vec(), sig.output, false, false)
                    {
                        let fname = format!("{name}.fnptr");
                        let (ret, params) = Cx::ir_fn_type(&mut m, &abi);
                        let mut spec = IrFunction::builder(&fname).returns(ret).linkage(Linkage::Internal);
                        for p in params {
                            spec = spec.param("", p);
                        }
                        let g = spec.declare(&mut m);
                        cx.fnptr.insert(*it, Decl { g, abi, name: fname });
                    }
                }
                Item::DropGlue(t) => {
                    // `fn(*mut T)`.
                    let unit = tcx.mk(TyKind::Tuple(tcx.list(Vec::new())));
                    let pt = tcx.mk(TyKind::Ptr(crate::ty::Mutbl::Mut, t));
                    let abi = match cx.abi(&mut m, vec![pt], unit, false, false) {
                        Ok(a) => a,
                        Err(e) => {
                            failures.push(Failure { item: *it, name: name.clone(), why: e });
                            continue;
                        }
                    };
                    let (ret, params) = Cx::ir_fn_type(&mut m, &abi);
                    let mut spec = IrFunction::builder(name).returns(ret).linkage(Linkage::Internal);
                    for p in params {
                        spec = spec.param("", p);
                    }
                    let g = spec.declare(&mut m);
                    cx.fns.insert(*it, Decl { g, abi, name: name.clone() });
                }
                Item::Static(d) => match body::define_static(&cx, &mut m, d, name) {
                    Ok((g, needs_init)) => {
                        cx.statics.insert(d, g);
                        if needs_init {
                            static_inits.push((*it, d, g, name.clone()));
                        }
                    }
                    Err(e) => failures.push(Failure { item: *it, name: name.clone(), why: e }),
                },
                _ => {}
            }
        }

        for (it, first) in same {
            if let Some(d) = cx.fns.get(&first).cloned() {
                cx.fns.insert(it, d);
            }
        }
        // Each closure in a vtable of the `Fn` traits: its `call_once`.
        let fn_traits: Vec<DefId> = ["fn", "fn_mut", "fn_once"].iter().filter_map(|l| tcx.lang.get(l).copied()).collect();
        for &it in &mono.items {
            let Item::VTable(t, tr, _) = it else { continue };
            let TyKind::Closure(c, _, l) = tcx.kind(t) else { continue };
            if !fn_traits.contains(&tr) {
                continue;
            }
            let Some(&owner) = typeck.closure_owners.get(&c) else { continue };
            let closure = Item::Closure(c, owner, l);
            if cx.once.contains_key(&closure) {
                continue;
            }
            let Some(decl) = cx.fns.get(&closure).cloned() else { continue };
            let name = format!("{}.once", decl.name);
            let (ret, params) = Cx::ir_fn_type(&mut m, &decl.abi);
            let mut spec = IrFunction::builder(&name).returns(ret).linkage(Linkage::Internal);
            for p in params {
                spec = spec.param("", p);
            }
            let g = spec.declare(&mut m);
            cx.once.insert(closure, Decl { g, abi: decl.abi.clone(), name });
        }
        // Each function item in a vtable of the `Fn` traits: a shim with
        // the receiver's address first, as a closure's function has.
        for &it in &mono.items {
            let Item::VTable(t, tr, _) = it else { continue };
            let TyKind::FnDef(d, l) = tcx.kind(t) else { continue };
            if !fn_traits.contains(&tr) || cx.fnshim.contains_key(&t) {
                continue;
            }
            let Ok((mut inputs, output, c, variadic)) = cx.signature(&mut solver, d, &tcx.tys(l)) else { continue };
            let thin = tcx.mk(TyKind::Ptr(crate::ty::Mutbl::Not, tcx.mk(TyKind::Uint(crate::ty::UintTy::U8))));
            inputs.insert(0, thin);
            let Ok(abi) = cx.abi(&mut m, inputs, output, variadic, c) else { continue };
            let name = format!("{}.fnshim", crate::hash::fnv(tcx.display(r, t).as_bytes()));
            let (ret, params) = Cx::ir_fn_type(&mut m, &abi);
            let mut spec = IrFunction::builder(&name).returns(ret).linkage(Linkage::Internal);
            for p in params {
                spec = spec.param("", p);
            }
            let g = spec.declare(&mut m);
            cx.fnshim.insert(t, Decl { g, abi, name });
        }

        let mut notes = FastMap::default();
        let mut titles = FastMap::default();
        let mut functions = 0;
        let mut partial = Vec::new();
        // Closures first, so that every call of one by `call_once` knows
        // whether the closure drops its own captures: each is lowered not
        // owning them; those that move out of one (`FnOnce`), and those
        // that called a closure not lowered yet, are lowered again.
        let closures: Vec<&(String, Item)> = named.iter().filter(|x| matches!(x.1, Item::Closure(..))).collect();
        let mut again = Vec::new();
        for (name, it) in closures {
            let Some(decl) = cx.fns.get(it).cloned() else { continue };
            functions += 1;
            if let Item::Closure(c, d, l) = *it {
                titles.insert(decl.g, format!("closure at node {} in {}", tcx.closure_at(c).2.0, item_title(&cx, d, l)));
            }
            let (moved, unknown) = lower_item(&cx, &mut m, *it, &decl, name, false, &mut notes, &mut partial, &mut failures);
            cx.owning.borrow_mut().insert(*it, moved);
            if moved || unknown {
                again.push((name.clone(), *it, decl, moved));
            }
        }
        for (name, it, decl, owns) in again {
            if let epitome_ir::module::GlobalKind::Function(f) = &mut m.globals[decl.g.index()].kind {
                f.has_body = false;
            }
            failures.retain(|f| f.item != it);
            partial.retain(|f| f.item != it);
            lower_item(&cx, &mut m, it, &decl, &name, owns, &mut notes, &mut partial, &mut failures);
        }
        // Closures' `call_once` in vtables.
        let mut once: Vec<(Item, Decl)> = cx.once.iter().map(|(&i, d)| (i, d.clone())).collect();
        once.sort_by(|a, b| a.1.name.cmp(&b.1.name));
        for (it, shim) in once {
            let Some(closure) = cx.fns.get(&it).cloned() else { continue };
            let owns = cx.owning.borrow().get(&it).copied().unwrap_or(false);
            let drop = match (owns, it) {
                (false, Item::Closure(c, d, l)) => cx
                    .closure_ty(&mut solver, c, d, l)
                    .ok()
                    .filter(|&t| cx.drops.needs_drop(tcx, typeck, &mut solver, t))
                    .and_then(|t| cx.fns.get(&Item::DropGlue(t)).cloned()),
                _ => None,
            };
            once_shim(&mut m, &shim, &closure, drop.as_ref());
        }
        // Function items in vtables: each calls its function.
        let mut shims: Vec<(Ty, Decl)> = cx.fnshim.iter().map(|(&t, d)| (t, d.clone())).collect();
        shims.sort_by(|a, b| a.1.name.cmp(&b.1.name));
        for (t, shim) in shims {
            let TyKind::FnDef(d, l) = tcx.kind(t) else { continue };
            let target = match crate::mono::instance(r, crates, tcx, &mut solver, d, tcx.tys(l).to_vec()) {
                crate::mono::Resolved::Item(it) => cx.fns.get(&it).cloned(),
                _ => None,
            };
            let Some(target) = target else { continue };
            fndef_shim(&mut m, &shim, &target);
        }
        // Closures as function pointers: each calls its closure, with no
        // captures.
        for (it, thunk) in &cx.fnptr {
            let Some(closure) = cx.fns.get(it) else { continue };
            fnptr_thunk(&mut m, thunk, closure);
        }
        for (name, it) in &named {
            if let Item::DropGlue(t) = *it {
                let Some(decl) = cx.fns.get(it).cloned() else { continue };
                functions += 1;
                titles.insert(decl.g, format!("drop glue of {}", tcx.display(r, t)));
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop::lower_drop_glue(&cx, &mut m, t, &decl)));
                let why = match got {
                    Ok(Ok(())) => continue,
                    Ok(Err(e)) => e,
                    Err(_) => "internal error".into(),
                };
                body::trap_body(&mut m, &decl);
                failures.push(Failure { item: *it, name: name.clone(), why });
                continue;
            }
            let Item::Fn(d, l) = *it else { continue };
            let Some(decl) = cx.fns.get(it).cloned() else { continue };
            // Only declared, if the evaluator never runs it.
            if cx.const_eval && crate::mono::not_run_when_evaluating(r, tcx, d) {
                continue;
            }
            functions += 1;
            titles.insert(decl.g, item_title(&cx, d, l));
            lower_item(&cx, &mut m, *it, &decl, name, false, &mut notes, &mut partial, &mut failures);
        }
        // `core::mem::type_info`: the `Type`s, if the program asks for one.
        if let Err(e) = reflect::define(&cx, &mut m) {
            failures.push(Failure { item: Item::Fn(crate::resolve::DefId(0), tcx.list(Vec::new())), name: "epitome.type_of".to_string(), why: e });
        }
        // Statics whose values the evaluator does not know: a function
        // each that computes the value, run here (`image.rs`) for the
        // static's initialiser, or if that cannot be, before `main`.
        let mut ctors = Vec::new();
        let mut inits = Vec::new();
        for (it, d, g, name) in static_inits {
            let fname = format!("{name}.init");
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body::lower_static_init(&cx, &mut m, d, g, &fname)));
            match got {
                Ok(Ok(f)) => {
                    functions += 1;
                    titles.insert(f, format!("the value of static {}", r.def_path(d)));
                    let size = tcx.type_of(d).and_then(|t| cx.layout(t).ok()).map(|l| l.size);
                    inits.push((g, f, size, name));
                }
                Ok(Err(e)) => failures.push(Failure { item: it, name: fname, why: e }),
                Err(_) => failures.push(Failure { item: it, name: fname, why: "internal error".into() }),
            }
        }
        // In rounds, as one may read another.
        let mut pending: FastSet<GlobalId> = inits.iter().map(|x| x.0).collect();
        loop {
            let before = inits.len();
            let mut rest = Vec::new();
            for (g, f, size, name) in inits {
                let img = size.and_then(|n| {
                    let job = image::Job { init: f, target: g, size: n, pending: &pending, mutable: None, portable: None };
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| image::run(&m, job))).ok().and_then(Result::ok)
                });
                match img.and_then(|img| image::constant(&mut m, &img, &name)) {
                    Some(c) => {
                        pending.remove(&g);
                        let ty = m.consts.get(c).ty;
                        if let epitome_ir::module::GlobalKind::Variable(v) = &mut m.globals[g.index()].kind {
                            v.ty = ty;
                            v.init = Some(c);
                        }
                    }
                    None => rest.push((g, f, size, name)),
                }
            }
            inits = rest;
            if inits.len() == before {
                break;
            }
        }
        ctors.extend(inits.into_iter().map(|x| x.1));
        let statics: FastSet<GlobalId> = cx.statics.values().copied().collect();
        let mutable: FastSet<GlobalId> = cx
            .statics
            .iter()
            .filter(|(d, _)| {
                let (_, _, ast, node) = cx.def_ast(**d);
                ast.children(node).iter().any(|&c| ast.kind(c) == crate::ast::Kind::Keyword && ast.token(c).0 == "mut")
            })
            .map(|(_, &g)| g)
            .collect();
        let outcomes = evals.iter().enumerate().map(|(i, e)| eval::run(&cx, &mut m, i, e, &pending, &statics, &mutable)).collect();
        if !ctors.is_empty() {
            global_ctors(&mut m, &ctors);
        }
        default_allocator(&cx, &mut m);
        // With `std`: the C `main`, which runs the program's `main`
        // through `std`'s `lang_start`.
        if let Some(e) = entry_point(&cx, &mut m, mono) {
            failures.push(Failure { item: e.0, name: "main".into(), why: e.1 });
        }
        failures.sort_by(|a, b| a.name.cmp(&b.name));
        partial.sort_by(|a, b| a.name.cmp(&b.name));
        // Each function's target features (once its body is in: a body
        // replaces its declaration); a closure has its function's.
        for (&it, decl) in &cx.fns {
            if let Item::Fn(d, _) | Item::Closure(_, d, _) = it
                && let Some(fs) = cx.target_features(d, target)
            {
                add_target_features(&mut m, decl.g, fs);
            }
        }
        // Each function's `#[inline(never)]`, `#[inline(always)]` and
        // `#[cold]` (a closure has its own, not its function's), then the
        // calls of cold functions.
        let mut cold = FastSet::default();
        for (it, words) in cx.inline_attrs(cx.fns.keys()) {
            let decl = &cx.fns[&it];
            if words.contains(&"cold") {
                cold.insert(decl.g);
            }
            if let epitome_ir::module::GlobalKind::Function(f) = &mut m.globals[decl.g.index()].kind {
                f.fn_attrs.extend(words.into_iter().map(|w| epitome_ir::module::Attr::Word(w.into())));
            }
        }
        mark_cold_calls(&mut m, &cold);
        // Every function defined: the target's CPU.
        if let Some(cpu) = target.cpu {
            for g in &mut m.globals {
                if let epitome_ir::module::GlobalKind::Function(f) = &mut g.kind
                    && f.has_body
                    && !f.fn_attrs.iter().any(|a| matches!(a, epitome_ir::module::Attr::Str { key, .. } if key.as_slice() == b"target-cpu"))
                {
                    f.fn_attrs.push(epitome_ir::module::Attr::Str { key: b"target-cpu".to_vec(), value: Some(cpu.as_bytes().to_vec()) });
                }
            }
        }
        mark_unnamed_addr(&mut m);
        let decls = cx.fns.iter().map(|(&it, d)| (it, d.g)).collect();
        let need = std::mem::take(&mut *cx.lcx.frame_need.lock().unwrap());
        (Lowered { module: m, functions, failures, partial, notes, titles, decls }, outcomes, need)
    }
}

/// Defines `shim`, closure `closure`'s `call_once` in a vtable: it calls
/// the closure with its own arguments, then drops the captures (through
/// `drop`, the closure's drop glue, if it does not drop them itself).
/// Defines `shim`, which takes a function item's receiver (nothing to
/// look at) and its arguments, and calls `target` with the arguments.
fn fndef_shim(m: &mut Module, shim: &Decl, target: &Decl) {
    let (ret, params) = Cx::ir_fn_type(m, &shim.abi);
    let mut spec = IrFunction::builder(&shim.name).returns(ret).linkage(Linkage::Internal);
    for &p in &params {
        spec = spec.param("", p);
    }
    let mut b = spec.begin(m);
    b.block("start");
    let mut args: Vec<_> = (0..params.len()).map(|i| b.param(i)).collect();
    // The receiver is after the result's address, if it is returned in memory.
    args.remove(shim.abi.sret() as usize);
    let r = b.call(target.g, &args);
    match r {
        Some(v) if matches!(shim.abi.ret, Repr::Imm(_)) => b.ret(v),
        _ => b.ret_void(),
    }
    let _ = b.finish();
}

fn once_shim(m: &mut Module, shim: &Decl, closure: &Decl, drop: Option<&Decl>) {
    let (ret, params) = Cx::ir_fn_type(m, &shim.abi);
    let mut spec = IrFunction::builder(&shim.name).returns(ret).linkage(Linkage::Internal);
    for &p in &params {
        spec = spec.param("", p);
    }
    let mut b = spec.begin(m);
    b.block("start");
    let args: Vec<_> = (0..params.len()).map(|i| b.param(i)).collect();
    let r = b.call(closure.g, &args);
    if let Some(d) = drop {
        // The captures' address: the first argument after the result's.
        let env = args[shim.abi.sret() as usize];
        b.call(d.g, &[env]);
    }
    match r {
        Some(v) if matches!(shim.abi.ret, Repr::Imm(_)) => b.ret(v),
        _ => b.ret_void(),
    }
    let _ = b.finish();
}

/// Defines `thunk`, a closure that captures nothing as a function: it calls
/// the closure (`closure`) with no captures (a null pointer for them) and
/// its own arguments.
fn fnptr_thunk(m: &mut Module, thunk: &Decl, closure: &Decl) {
    let (ret, params) = Cx::ir_fn_type(m, &thunk.abi);
    let mut spec = IrFunction::builder(&thunk.name).returns(ret).linkage(Linkage::Internal);
    for &p in &params {
        spec = spec.param("", p);
    }
    let mut b = spec.begin(m);
    b.block("start");
    let ptr = b.module().types.ptr(0);
    let null = b.module().const_zero(ptr);
    let mut args: Vec<_> = (0..params.len()).map(|i| b.param(i)).collect();
    // After the result's address, if it is returned in memory.
    let at = thunk.abi.sret() as usize;
    if closure.abi.args.first().is_some_and(|r| *r != Repr::Zst) {
        args.insert(at, null);
    }
    match b.call(closure.g, &args) {
        Some(v) if matches!(thunk.abi.ret, Repr::Imm(_)) => b.ret(v),
        _ => b.ret_void(),
    }
    let _ = b.finish();
}

/// Lowers function (or closure) `it` into `decl`: its notes, or a failure
/// (and a body that traps). Gives whether (a closure not owning its
/// captures) it moved out of one, and whether it called a closure whose
/// kind was not known yet.
#[allow(clippy::too_many_arguments)]
fn lower_item(
    cx: &Cx,
    m: &mut Module,
    it: Item,
    decl: &Decl,
    name: &str,
    owns_env: bool,
    notes: &mut FastMap<GlobalId, Vec<(epitome_ir::module::BlockId, usize, String)>>,
    partial: &mut Vec<Failure>,
    failures: &mut Vec<Failure>,
) -> (bool, bool) {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body::lower_fn(cx, m, it, decl, owns_env)));
    let why = match got {
        Ok(Ok((n, t, moved, unknown))) => {
            notes.insert(decl.g, n);
            if !t.is_empty() {
                partial.push(Failure { item: it, name: name.to_string(), why: format!("traps where it uses {}", t.join(", ")) });
            }
            return (moved, unknown);
        }
        Ok(Err(e)) => e,
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()));
            format!("internal error: {}", msg.unwrap_or_default())
        }
    };
    body::trap_body(m, decl);
    failures.push(Failure { item: it, name: name.to_string(), why });
    (false, false)
}

/// The functions `alloc` calls to allocate, and `std`'s own allocator's
/// functions that they call when no `#[global_allocator]` defines them.
pub const DEFAULT_ALLOCATOR: [(&str, &str); 4] = [
    ("__rust_alloc", "__rdl_alloc"),
    ("__rust_dealloc", "__rdl_dealloc"),
    ("__rust_realloc", "__rdl_realloc"),
    ("__rust_alloc_zeroed", "__rdl_alloc_zeroed"),
];

/// The allocator shim with no `#[global_allocator]` (as rustc makes it):
/// each of `alloc`'s allocation functions that is declared and not
/// defined calls `std`'s (`__rdl_alloc` and the rest), passing its
/// arguments on; `__rust_no_alloc_shim_is_unstable_v2` does nothing, and
/// `__rust_alloc_error_handler` aborts.
fn default_allocator(cx: &Cx, m: &mut Module) {
    let rdl = |name: &str| {
        cx.fns.iter().find_map(|(it, d)| match *it {
            Item::Fn(f, _) if cx.r.defs[f.0 as usize].name == name => Some(d.g),
            _ => None,
        })
    };
    let declared = |m: &Module, name: &str| -> Option<(TypeId, Vec<TypeId>)> {
        let g = m.find_global(name)?;
        match &m.global(g).kind {
            epitome_ir::module::GlobalKind::Function(f) if !f.has_body => {
                let epitome_ir::types::Type::Function { ret, params, .. } = m.types.get(f.ty).clone() else { return None };
                Some((ret, params.to_vec()))
            }
            _ => None,
        }
    };
    if rdl(DEFAULT_ALLOCATOR[0].1).is_none() {
        return;
    }
    for (shim, target) in DEFAULT_ALLOCATOR {
        let (Some((ret, params)), Some(t)) = (declared(m, shim), rdl(target)) else { continue };
        let mut spec = IrFunction::builder(shim).returns(ret);
        for &p in &params {
            spec = spec.param("", p);
        }
        let mut b = spec.begin(m);
        b.block("start");
        let args: Vec<_> = (0..params.len()).map(|i| b.param(i)).collect();
        match b.call(t, &args) {
            Some(v) => b.ret(v),
            None => b.ret_void(),
        }
        let _ = b.finish();
    }
    if let Some((ret, params)) = declared(m, "__rust_no_alloc_shim_is_unstable_v2") {
        let mut spec = IrFunction::builder("__rust_no_alloc_shim_is_unstable_v2").returns(ret);
        for &p in &params {
            spec = spec.param("", p);
        }
        let mut b = spec.begin(m);
        b.block("start");
        b.ret_void();
        let _ = b.finish();
    }
    if let Some((ret, params)) = declared(m, "__rust_alloc_error_handler") {
        let mut spec = IrFunction::builder("__rust_alloc_error_handler").returns(ret);
        for &p in &params {
            spec = spec.param("", p);
        }
        let mut b = spec.begin(m);
        b.block("start");
        let void = b.module().types.void();
        let trap = b.module().declare("llvm.trap", void, &[], false);
        b.call(trap, &[]);
        b.unreachable();
        let _ = b.finish();
    }
}

/// The C `main(argc, argv)` of a program with `std`: `lang_start::<T>`
/// (`std::rt`'s, the `start` lang item) of the program's `main`, `argc`,
/// `argv` and the default `SIGPIPE` handling, its result the exit status.
/// Nothing if there is no such `main` or no `std`; a failure if it cannot
/// be made.
fn entry_point(cx: &Cx, m: &mut Module, mono: &MonoItems) -> Option<(Item, String)> {
    let tcx = cx.tcx;
    let start = *tcx.lang.get("start")?;
    let empty = tcx.list(Vec::new());
    // The program's `main`: the last crate's.
    let main = mono
        .items
        .iter()
        .filter_map(|&it| match it {
            Item::Fn(d, l) if l == empty && cx.r.defs[d.0 as usize].name == "main" && cx.r.defs[d.0 as usize].kind == DefKind::Fn => Some(d),
            _ => None,
        })
        .max_by_key(|&d| cx.r.defs[d.0 as usize].krate)?;
    let main_it = Item::Fn(main, empty);
    let (_, _, ast, node) = cx.def_ast(main);
    if crate::session::has_attribute(ast, node, "no_mangle") {
        return None;
    }
    let out = tcx.sig_of(tcx.fn_sig[main.0 as usize]?).output;
    let start_it = Item::Fn(start, tcx.list(vec![out]));
    let (Some(md), Some(sd)) = (cx.fns.get(&main_it), cx.fns.get(&start_it)) else {
        return Some((main_it, "`main` or `lang_start` was not declared".into()));
    };
    let ints: Vec<TypeId> = sd.abi.args.iter().map(|r| match r {
        Repr::Imm(t) => Some(*t),
        _ => None,
    }).collect::<Option<Vec<_>>>().unwrap_or_default();
    if ints.len() != 4 || !matches!(sd.abi.ret, Repr::Imm(_)) {
        return Some((start_it, "`lang_start` has an unexpected signature".into()));
    }
    let i32t = m.types.int(32);
    let ptr = m.types.ptr(0);
    let mut b = IrFunction::builder("main").returns(i32t).param("argc", i32t).param("argv", ptr).begin(m);
    b.block("start");
    let f = b.module().global_value(md.g);
    let argc = b.param(0);
    let argc = b.sext(argc, ints[1]);
    let argv = b.param(1);
    let sigpipe = b.const_int(ints[3], 0);
    let r = b.call(sd.g, &[f, argc, argv, sigpipe]).expect("`lang_start` gives a value");
    let r = b.trunc(r, i32t);
    b.ret(r);
    b.finish().err().map(|e| (start_it, e.to_string()))
}

/// Each Rust target feature of x86-64, and the LLVM features rustc turns
/// on for it (`x86_64_features.txt`, from `gen_target_features.py`).
fn x86_64_features() -> &'static FastMap<String, Vec<String>> {
    static TABLE: std::sync::OnceLock<FastMap<String, Vec<String>>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        include_str!("x86_64_features.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once(' '))
            .map(|(rust, llvm)| (rust.to_string(), llvm.split(',').map(str::to_string).collect()))
            .collect()
    })
}

/// Marks each direct call of a function in `cold` `cold` too, as rustc
/// does, so that the inliner treats the path to it as cold whether or not
/// it looks at the callee.
fn mark_cold_calls(m: &mut Module, cold: &FastSet<GlobalId>) {
    use epitome_ir::module::{Attr, ConstKind, GlobalKind, Value};
    if cold.is_empty() {
        return;
    }
    let consts = &m.consts;
    for g in &mut m.globals {
        let GlobalKind::Function(f) = &mut g.kind else { continue };
        for i in &mut f.insts {
            if let Some(c) = i.op.call_mut()
                && let Value::Const(k) = c.callee
                && let ConstKind::Global(callee) = consts.get(k).kind
                && cold.contains(&callee)
                && !c.fn_attrs.iter().any(|a| matches!(a, Attr::Word(w) if w == "cold"))
            {
                c.fn_attrs.push(Attr::Word("cold".into()));
            }
        }
    }
}

/// Marks every function defined, and every private constant (string
/// literals, vtables, promoted constants: not `static`s, which are
/// internal), `unnamed_addr`, as rustc does: Rust promises neither a
/// function's nor a constant's address is unique, so the optimiser may
/// merge identical ones.
fn mark_unnamed_addr(m: &mut Module) {
    use epitome_ir::module::{GlobalKind, UnnamedAddr};
    for g in &mut m.globals {
        let ours = match &g.kind {
            GlobalKind::Function(f) => f.has_body,
            GlobalKind::Variable(v) => v.constant && g.props.linkage == Linkage::Private,
            _ => false,
        };
        if ours {
            g.props.unnamed_addr = UnnamedAddr::Global;
        }
    }
}

/// Gives function `g` the attribute `"target-features"="fs"`.
fn add_target_features(m: &mut Module, g: GlobalId, fs: String) {
    if let epitome_ir::module::GlobalKind::Function(f) = &mut m.globals[g.index()].kind {
        f.fn_attrs.push(epitome_ir::module::Attr::Str { key: b"target-features".to_vec(), value: Some(fs.into_bytes()) });
    }
}

/// `@llvm.global_ctors`: each of `fs` run before `main`, in order.
fn global_ctors(m: &mut Module, fs: &[GlobalId]) {
    use epitome_ir::module::{ConstKind, Constant, Value};
    let i32t = m.types.int(32);
    let ptr = m.types.ptr(0);
    let entry = m.types.struct_of(&[i32t, ptr, ptr]);
    let mut entries = Vec::new();
    for &f in fs {
        let prio = Constant::int(&m.types, i32t, 65535);
        let prio = m.consts.intern(prio);
        let Value::Const(fc) = m.global_value(f) else { unreachable!("a global's address is a constant") };
        let null = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Null });
        entries.push(m.consts.intern(Constant { ty: entry, kind: ConstKind::Struct(vec![prio, fc, null]) }));
    }
    let ty = m.types.array(entries.len() as u64, entry);
    let init = Value::Const(m.consts.intern(Constant { ty, kind: ConstKind::Array(entries) }));
    epitome_ir::module::Global::builder("llvm.global_ctors").init(init).linkage(Linkage::Appending).build(m);
}

/// An array of `size` bytes, for `sret` and `byval`.
fn bytes_type(m: &mut Module, size: u64) -> TypeId {
    let i8t = m.types.int(8);
    m.types.array(size, i8t)
}

/// `fn path<args>`, with the source location.
fn item_title(cx: &Cx, d: DefId, l: List) -> String {
    let a = cx.tcx.tys(l);
    let args = if a.is_empty() {
        String::new()
    } else {
        let s: Vec<String> = a.into_iter().map(|t| cx.tcx.display(cx.r, t)).collect();
        format!("<{}>", s.join(", "))
    };
    let (k, f, _, _) = cx.def_ast(d);
    let file = &cx.crates[k as usize].files[f as usize].source.name;
    let file = file.rsplit('/').next().unwrap_or(file);
    format!("fn {}{args} ({file})", crate::mono::item_path(cx.r, cx.tcx, d))
}

/// Whether `t` is a type lowering treats as a primitive for operators:
/// numbers, `bool`, `char` and raw pointers.
pub(crate) fn is_prim(tcx: &TyCtxt, t: Ty) -> bool {
    matches!(tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Bool | TyKind::Char | TyKind::Ptr(..) | TyKind::FnPtr(_))
}

#[cfg(test)]
mod tests {
    use crate::mono::Item;
    use crate::session::{CrateRoot, Options, Session};

    /// `core` from the toolchain's rust-src, if it is installed.
    fn core_src() -> Option<std::path::PathBuf> {
        let out = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
        let root = std::path::PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
        let core = root.join("lib/rustlib/src/rust/library/core/src/lib.rs");
        core.exists().then_some(core)
    }

    /// `#[inline(never)]`, `#[inline(always)]` and `#[cold]` (written
    /// directly, through `cfg_attr`, and on a closure) become `noinline`,
    /// `alwaysinline` and `cold`; a plain `#[inline]` gives nothing; and a
    /// call of a cold function is cold.
    #[test]
    fn inline_and_cold_attributes() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let dir = std::env::temp_dir().join(format!("epitome-rustc-inline-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("attrs.rs");
        std::fs::write(
            &file,
            "#![no_std]\n#![no_main]\n#![feature(stmt_expr_attributes)]\n\
             #[inline(never)] fn never(x: i32) -> i32 { x + 1 }\n\
             #[inline(always)] fn always(x: i32) -> i32 { x + 2 }\n\
             #[inline] fn hint(x: i32) -> i32 { x + 3 }\n\
             #[cold] #[inline(never)] fn chilly(x: i32) -> i32 { x + 4 }\n\
             #[cfg_attr(all(), inline(never), cold)] fn via_cfg_attr(x: i32) -> i32 { x + 5 }\n\
             #[track_caller] #[cold] fn tracked(x: i32) -> i32 { core::panic::Location::caller().line() as i32 + x }\n\
             #[unsafe(no_mangle)] pub extern \"C\" fn main() -> i32 {\n\
                 let k = #[inline(never)] |y: i32| y * 3;\n\
                 never(1) + always(2) + hint(3) + chilly(4) + via_cfg_attr(5) + tracked(6) + k(7)\n\
             }\n\
             #[panic_handler] fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }\n",
        )
        .unwrap();
        let mut options = Options { threads: 2, ..Default::default() };
        options.cfg = Some(crate::cfg::CfgSet::x86_64_linux());
        let session = Session::new(options);
        let roots = vec![CrateRoot::new("core", &core), CrateRoot::new("program", &file)];
        let program = roots.len() as u32 - 1;
        let mut crates = session.parse_crates(roots);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let index = crate::typeck::Index::new(&tcx, &r);
        let res = session.typeck_with(&crates, &r, &tcx, &index);
        let roots = crate::mono::roots(&r, &tcx, &crates, program, false);
        let mono = session.collect_mono_items(&crates, &r, &tcx, &index, &res, roots);
        let lowered = session.lower(&crates, &r, &tcx, &index, &res, &mono, super::Target::x86_64_linux());
        let _ = std::fs::remove_dir_all(&dir);
        let text = lowered.module.to_string();
        // Each function's attributes, by the name it is defined under.
        let attrs = |name: &str| -> String {
            let line = text.lines().find(|l| l.starts_with("define") && l.contains(&format!("program.{name}."))).unwrap_or_else(|| panic!("no {name} in\n{text}"));
            line[line.rfind(')').unwrap()..].to_string()
        };
        assert!(attrs("never").contains(" noinline"), "{}", attrs("never"));
        assert!(attrs("always").contains(" alwaysinline"), "{}", attrs("always"));
        assert!(!attrs("hint").contains("inline"), "{}", attrs("hint"));
        assert!(attrs("chilly").contains(" cold noinline"), "{}", attrs("chilly"));
        assert!(attrs("via_cfg_attr").contains(" noinline cold"), "{}", attrs("via_cfg_attr"));
        assert!(attrs("tracked").contains(" cold"), "{}", attrs("tracked"));
        // The closure has its own `#[inline(never)]`; `main` has none.
        let closure = text.lines().find(|l| l.starts_with("define") && l.contains("@main.closure.")).unwrap_or_else(|| panic!("no closure in\n{text}"));
        assert!(closure.contains(") unnamed_addr noinline"), "{closure}");
        let main = text.lines().find(|l| l.starts_with("define i32 @main(")).unwrap();
        assert!(!main.contains("noinline"), "{main}");
        // The calls of the cold functions are cold; the others are not.
        let calls: Vec<&str> = text.lines().filter(|l| l.contains("call ") && l.contains("@_Rprogram.")).collect();
        for c in &calls {
            let cold = ["chilly", "via_cfg_attr", "tracked"].iter().any(|n| c.contains(&format!("program.{n}.")));
            assert_eq!(c.trim_end().ends_with(" cold"), cold, "{c}");
        }
        assert!(calls.len() >= 6, "{calls:#?}");
    }

    /// Each program of `tests/run` lowers with `core`: none of its own
    /// functions fails, and the module prints as IR that parses back.
    /// `core` is configured for x86-64 Linux, the target lowered for,
    /// whatever the host, so `core::arch::x86_64` is there on any machine.
    #[test]
    fn run_programs_lower() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/run");
        let mut programs: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect();
        programs.sort();
        assert!(programs.len() >= 5, "programs: {programs:?}");
        // The programs side by side, each on a compiler's stack.
        let next = std::sync::atomic::AtomicUsize::new(0);
        let check = |file: &std::path::PathBuf| {
            let mut cfg = crate::cfg::CfgSet::x86_64_linux();
            let mut options = Options { threads: 4, ..Default::default() };
            if !std::fs::read_to_string(&file).unwrap().contains("#![no_std]") {
                for (n, v) in crate::sysroot::std_cfg() {
                    match v {
                        Some(v) => cfg.set_value(n, v),
                        None => cfg.set(n),
                    };
                }
                options.env = crate::sysroot::std_env("x86_64");
            }
            options.cfg = Some(cfg);
            let session = Session::new(options);
            let text = std::fs::read_to_string(&file).unwrap();
            let with_std = !text.contains("#![no_std]");
            let mut roots = if with_std {
                crate::sysroot::std_crates(core.ancestors().nth(3).unwrap(), false).unwrap()
            } else {
                vec![CrateRoot::new("core", &core)]
            };
            let alloc = core.ancestors().nth(3).unwrap().join("alloc/src/lib.rs");
            if !with_std && text.contains("extern crate alloc;") {
                roots.push(CrateRoot::new("alloc", &alloc));
            }
            roots.push(CrateRoot::new("program", &file));
            let program = roots.len() as u32 - 1;
            let mut crates = session.parse_crates(roots);
            session.expand(&mut crates);
            let r = session.resolve(&crates);
            let tcx = session.collect_types(&crates, &r);
            let index = crate::typeck::Index::new(&tcx, &r);
            let res = session.typeck_with(&crates, &r, &tcx, &index);
            let roots = crate::mono::roots(&r, &tcx, &crates, program, false);
            let mono = session.collect_mono_items(&crates, &r, &tcx, &index, &res, roots);
            let lowered = session.lower(&crates, &r, &tcx, &index, &res, &mono, super::Target::x86_64_linux());
            let own: Vec<String> = lowered
                .failures
                .iter()
                .filter(|f| {
                    let d = match f.item {
                        Item::Fn(d, _) | Item::Closure(_, d, _) | Item::Static(d) | Item::Foreign(d) | Item::Intrinsic(d, _) | Item::Const(d, _) => d,
                        Item::VTable(..) | Item::ConstExpr(..) => return false,
                        // Drop glue the program needs, of whatever type
                        // (but for what `std`'s backtrace symbolizer holds:
                        // its crates, `addr2line` and `object`, are not built).
                        Item::DropGlue(_) => return !f.why.contains("{error}"),
                    };
                    r.defs[d.0 as usize].krate == program
                })
                .map(|f| format!("{}: {}", f.name, f.why))
                .collect();
            assert!(own.is_empty(), "{}: not lowered: {own:#?}", file.display());
            let text = lowered.module.to_string();
            assert!(text.contains("define i32 @main("), "{}: no main", file.display());
            if let Err(e) = epitome_ir::parse_module(&text) {
                panic!("{}: the IR does not parse: {e}", file.display());
            }
            // The dump quotes the source.
            assert!(lowered.dump().contains("; fn "), "{}: no headings in the dump", file.display());
        };
        let jobs = std::thread::available_parallelism().map_or(1, |n| n.get() / 4).max(1);
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..jobs)
                .map(|_| {
                    std::thread::Builder::new()
                        .stack_size(256 << 20)
                        .spawn_scoped(scope, || {
                            while let Some(file) = programs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                                check(file);
                            }
                        })
                        .unwrap()
                })
                .collect();
            // (A program's failure is the test's, with its message.)
            for w in workers {
                if let Err(e) = w.join() {
                    std::panic::resume_unwind(e);
                }
            }
        });
    }
}
