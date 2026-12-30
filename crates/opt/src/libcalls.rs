//! `printf` calls that are `puts` or `putchar`, made so. When the result is
//! not used (`puts` returns a different value) and `printf` is the C
//! library's (`libfuncs::identify`):
//!
//! - `printf("text\n")`, a constant format with no `%` and no other
//!   newline-free ending, becomes `puts("text")`; the format `"\n"` alone is
//!   `putchar(10)`;
//! - `printf("%s\n", s)` becomes `puts(s)`;
//! - `printf("%c", c)` with an `i32` argument becomes `putchar(c)`.
//!
//! `memcpy`, `memmove` and `memset` (a constant byte) are the `llvm.memcpy`,
//! `llvm.memmove` and `llvm.memset` intrinsics, which the memory passes
//! know and which the code generator makes loads and stores of when the
//! length is small and constant; a use of the result (the destination) is
//! the destination. (64-bit pointers only.)
//!
//! A format that ends in no newline would need `fwrite` on `stdout`; it is
//! left as it is. The new string (the format without its newline) is a new
//! private constant, so this runs once over the module, before the
//! functions are optimised in parallel, while globals can still be added.
//! Each rewrite is an elective change (autochop). Calls that inlining or
//! constant folding make later are not seen.

use std::collections::HashSet;

use epitome_ir::module::*;
use epitome_ir::types::Type;

/// What a call becomes.
enum Plan {
    /// `puts` of a new string (the format without its last byte, the newline).
    PutsText(Vec<u8>),
    /// `puts` of this pointer.
    PutsArg(Value),
    /// `putchar` of this character.
    Putchar(Value),
    /// `putchar(10)`.
    Newline,
}

/// Rewrites the `printf` calls that are `puts` or `putchar`; returns how
/// many.
pub fn run(m: &mut Module) -> usize {
    printf_calls(m) + memory_calls(m)
}

fn printf_calls(m: &mut Module) -> usize {
    let Some(printf) = m.globals.iter().position(|g| g.name.as_deref() == Some("printf")) else { return 0 };
    let printf = GlobalId(printf as u32);
    if crate::libfuncs::identify(m, printf) != Some(crate::libfuncs::Lib::Printf) {
        return 0;
    }
    let (i32t, ptr) = (m.types.int(32), m.types.ptr(0));
    // Plans, by function and instruction.
    let mut plans: Vec<(usize, InstId, Plan)> = Vec::new();
    for (gi, g) in m.globals.iter().enumerate() {
        let GlobalKind::Function(f) = &g.kind else { continue };
        if !f.has_body {
            continue;
        }
        let mut used: HashSet<LocalId> = HashSet::new();
        for i in f.insts_in_order() {
            f.insts[i.index()].op.for_each_value(|v| {
                if let Value::Local(l) = v {
                    used.insert(*l);
                }
            });
        }
        for i in f.insts_in_order() {
            let inst = &f.insts[i.index()];
            let Op::Call(call) = &inst.op else { continue };
            if inst.result.is_some_and(|r| used.contains(&r)) || !calls(m, call.callee, printf) {
                continue;
            }
            let Some(fmt) = text_of(m, call.args.first().map(|a| a.value)) else { continue };
            let args: Vec<Value> = call.args[1..].iter().map(|a| a.value).collect();
            let plan = match (&fmt[..], &args[..]) {
                (b"\n", []) => Plan::Newline,
                (_, []) if fmt.last() == Some(&b'\n') && !fmt.contains(&b'%') => {
                    Plan::PutsText(fmt[..fmt.len() - 1].to_vec())
                }
                (b"%s\n", [s]) if has_type(m, f, *s, ptr) => Plan::PutsArg(*s),
                (b"%c", [c]) if has_type(m, f, *c, i32t) => Plan::Putchar(*c),
                _ => continue,
            };
            if epitome_ir::chop::allow(|| format!("libcalls: printf as puts or putchar in @{}", g.name.as_deref().unwrap_or("?"))) {
                plans.push((gi, i, plan));
            }
        }
    }
    if plans.is_empty() {
        return 0;
    }
    let puts_ty = m.types.function(i32t, &[ptr], false);
    let putchar_ty = m.types.function(i32t, &[i32t], false);
    let puts = declare(m, "puts", puts_ty, &[ptr]);
    let putchar = declare(m, "putchar", putchar_ty, &[i32t]);
    let done = plans.len();
    for (gi, i, plan) in plans {
        let (callee, ty, arg): (GlobalId, _, Value) = match plan {
            Plan::PutsText(mut bytes) => {
                let source = &m.globals[gi];
                let unnamed = source.props.unnamed_addr;
                bytes.push(0);
                let i8t = m.types.int(8);
                let arr = m.types.array(bytes.len() as u64, i8t);
                let init = m.consts.intern(Constant { ty: arr, kind: ConstKind::Bytes(bytes) });
                let g = GlobalId(m.globals.len() as u32);
                m.globals.push(Global {
                    name: Some(format!(".str.puts.{}", g.0)),
                    props: GlobalProps { linkage: Linkage::Private, unnamed_addr: unnamed, ..Default::default() },
                    attachments: vec![],
                    kind: GlobalKind::Variable(GlobalVar {
                        constant: true,
                        externally_initialized: false,
                        ty: arr,
                        init: Some(init),
                        section: None,
                        comdat: None,
                        align: Some(1),
                        code_model: None,
                        sanitizer: vec![],
                        attrs: vec![],
                    }),
                });
                m.global_order.push(g);
                let c = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Global(g) });
                (puts, puts_ty, Value::Const(c))
            }
            Plan::PutsArg(s) => (puts, puts_ty, s),
            Plan::Putchar(c) => (putchar, putchar_ty, c),
            Plan::Newline => {
                let c = m.consts.intern(Constant {
                    ty: i32t,
                    kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(32, 10)),
                });
                (putchar, putchar_ty, Value::Const(c))
            }
        };
        let target = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Global(callee) });
        let GlobalKind::Function(f) = &mut m.globals[gi].kind else { continue };
        let Op::Call(call) = &mut f.insts[i.index()].op else { continue };
        call.callee = Value::Const(target);
        call.fn_ty = ty;
        call.args = vec![CallArg { value: arg, attrs: vec![] }];
        call.fn_attrs.clear();
    }
    done
}

/// Whether `callee` is the address of function `g`.
fn calls(m: &Module, callee: Value, g: GlobalId) -> bool {
    matches!(callee, Value::Const(c) if m.consts.get(c).kind == ConstKind::Global(g))
}

/// Whether `v` has type `ty` (a local's, or a constant's).
fn has_type(m: &Module, f: &Function, v: Value, ty: epitome_ir::types::TypeId) -> bool {
    match v {
        Value::Local(l) => f.locals[l.index()].ty == ty,
        Value::Const(c) => m.consts.get(c).ty == ty,
        Value::Metadata(_) => false,
    }
}

/// The bytes before the final NUL of the string a pointer constant names: a
/// constant global initialised by `c"...\00"` with no other NUL.
fn text_of(m: &Module, v: Option<Value>) -> Option<Vec<u8>> {
    let Value::Const(c) = v? else { return None };
    let ConstKind::Global(g) = m.consts.get(c).kind else { return None };
    let GlobalKind::Variable(var) = &m.globals[g.index()].kind else { return None };
    if !var.constant {
        return None;
    }
    let ConstKind::Bytes(b) = &m.consts.get(var.init?).kind else { return None };
    let (last, text) = b.split_last()?;
    (*last == 0 && !text.contains(&0)).then(|| text.to_vec())
}

/// Finds or declares an external function.
fn declare(m: &mut Module, name: &str, ty: epitome_ir::types::TypeId, params: &[epitome_ir::types::TypeId]) -> GlobalId {
    if let Some(i) = m.globals.iter().position(|g| g.name.as_deref() == Some(name)) {
        return GlobalId(i as u32);
    }
    let mut f = Function { ty, ..Default::default() };
    for (k, &t) in params.iter().enumerate() {
        let local = f.add_local(None, t, LocalDef::Param(k as u32));
        f.params.push(Param { local, attrs: vec![] });
    }
    let g = GlobalId(m.globals.len() as u32);
    m.globals.push(Global {
        name: Some(name.to_string()),
        props: GlobalProps::default(),
        attachments: vec![],
        kind: GlobalKind::Function(Box::new(f)),
    });
    m.global_order.push(g);
    g
}

/// `memcpy`, `memmove` and `memset` calls as the intrinsics; returns how
/// many.
fn memory_calls(m: &mut Module) -> usize {
    use crate::libfuncs::{Lib, identify};
    if epitome_ir::layout::pointer_bits(m.data_layout.as_deref(), 0) != 64 {
        return 0;
    }
    let libs: Vec<Option<Lib>> = (0..m.globals.len())
        .map(|g| identify(m, GlobalId(g as u32)).filter(|l| matches!(l, Lib::Memcpy | Lib::Memmove | Lib::Memset)))
        .collect();
    if libs.iter().all(Option::is_none) {
        return 0;
    }
    // (function, instruction, which); the arguments are read when the call is
    // rewritten, since an earlier rewrite may have replaced one of them.
    let mut plans: Vec<(usize, InstId, Lib)> = Vec::new();
    for (gi, g) in m.globals.iter().enumerate() {
        let GlobalKind::Function(f) = &g.kind else { continue };
        if !f.has_body {
            continue;
        }
        for i in f.insts_in_order() {
            let Op::Call(call) = &f.insts[i.index()].op else { continue };
            let Value::Const(c) = call.callee else { continue };
            let ConstKind::Global(callee) = m.consts.get(c).kind else { continue };
            let Some(lib) = libs.get(callee.index()).copied().flatten() else { continue };
            let args: Vec<Value> = call.args.iter().map(|a| a.value).collect();
            if args.len() != 3 || !call.bundles.is_empty() {
                continue;
            }
            // memset's byte must be a constant, to be the intrinsic's i8.
            if lib == Lib::Memset && !matches!(args[1], Value::Const(c) if matches!(m.consts.get(c).kind, ConstKind::Int(_) | ConstKind::Zero)) {
                continue;
            }
            if epitome_ir::chop::allow(|| format!("libcalls: {:?} as an intrinsic in @{}", lib, g.name.as_deref().unwrap_or("?"))) {
                plans.push((gi, i, lib));
            }
        }
    }
    if plans.is_empty() {
        return 0;
    }
    let (void, ptr, i64t, i1t, i8t) = (m.types.void(), m.types.ptr(0), m.types.int(64), m.types.int(1), m.types.int(8));
    let copy_ty = m.types.function(void, &[ptr, ptr, i64t, i1t], false);
    let set_ty = m.types.function(void, &[ptr, i8t, i64t, i1t], false);
    let memcpy = declare(m, "llvm.memcpy.p0.p0.i64", copy_ty, &[ptr, ptr, i64t, i1t]);
    let memmove = declare(m, "llvm.memmove.p0.p0.i64", copy_ty, &[ptr, ptr, i64t, i1t]);
    let memset = declare(m, "llvm.memset.p0.i64", set_ty, &[ptr, i8t, i64t, i1t]);
    let no = m.consts.intern(Constant { ty: i1t, kind: ConstKind::Int(epitome_ir::apint::ApInt::from_i64(1, 0)) });
    let done = plans.len();
    for (gi, i, lib) in plans {
        let (callee, ty) = match lib {
            Lib::Memcpy => (memcpy, copy_ty),
            Lib::Memmove => (memmove, copy_ty),
            _ => (memset, set_ty),
        };
        let GlobalKind::Function(f) = &m.globals[gi].kind else { continue };
        let Op::Call(old) = &f.insts[i.index()].op else { continue };
        let rest: Vec<Value> = old.args.iter().map(|a| a.value).collect();
        let dest = rest[0];
        let rest = rest[1..].to_vec();
        let second = if lib == Lib::Memset {
            let Value::Const(c) = rest[0] else { continue };
            let byte = match &m.consts.get(c).kind {
                ConstKind::Int(a) => a.low_u64() & 0xff,
                _ => 0,
            };
            Value::Const(m.consts.intern(Constant {
                ty: i8t,
                kind: ConstKind::Int(epitome_ir::apint::ApInt::from_u64(8, byte)),
            }))
        } else {
            rest[0]
        };
        let target = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Global(callee) });
        let GlobalKind::Function(f) = &mut m.globals[gi].kind else { continue };
        let result = f.insts[i.index()].result;
        let Op::Call(call) = &mut f.insts[i.index()].op else { continue };
        call.callee = Value::Const(target);
        call.fn_ty = ty;
        call.args = [dest, second, rest[1], Value::Const(no)]
            .into_iter()
            .map(|value| CallArg { value, attrs: vec![] })
            .collect();
        call.fn_attrs.clear();
        call.ret_attrs.clear();
        if let Some(r) = result {
            // The library's result is the destination.
            f.replace_uses(Value::Local(r), dest);
            f.insts[i.index()].result = None;
        }
    }
    done
}
