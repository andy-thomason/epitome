//! Allocations, optimised: the C library's `malloc` and `calloc` where the
//! module has them (`libfuncs`).
//!
//! - **Allocations nothing reads go.** A `malloc` or `calloc` whose result is
//!   used only to be freed, stored to, or written by an `llvm.memset`,
//!   `llvm.memcpy` or `llvm.memmove` (as their destination, never as their
//!   source) does nothing but take and give back memory, so the allocation
//!   and every one of those uses go: a call whose result is unused, a buffer
//!   filled and freed. As for LLVM, the call is taken to succeed.
//! - **`free(NULL)` goes.**
//! - **`malloc` then `memset` to zero is `calloc(1, n)`.** The `memset` must be
//!   the first use of the pointer after the `malloc`, in the same block,
//!   of the same constant or value length, to zero bytes and not volatile.
//!
//! Each change is an elective one (autochop). The pass works on a
//! function, so it sees what inlining and folding have made of the calls.

use crate::fx::FxHashSet as HashSet;
use epitome_ir::module::*;

use crate::combine::eval;
use crate::ctx::Shared;
use crate::libfuncs::Lib;

/// Which library function a call is, and its arguments.
fn lib_call<'a>(sh: &Shared, op: &'a Op) -> Option<(Lib, &'a Call)> {
    let Op::Call(call) = op else { return None };
    let g = sh.direct_callee(call)?;
    Some((sh.lib(g)?, call))
}

/// Which `llvm.memset.`, `llvm.memcpy.` or `llvm.memmove.` a call is.
fn mem_intrinsic<'a>(sh: &Shared, op: &'a Op) -> Option<(&'static str, &'a Call)> {
    let Op::Call(call) = op else { return None };
    let g = sh.direct_callee(call)?;
    let name = sh.module.global(g).name.as_deref()?;
    ["llvm.memset.", "llvm.memcpy.", "llvm.memmove."]
        .into_iter()
        .find(|p| name.starts_with(p))
        .map(|p| (p, &**call))
}

fn is_zero(sh: &Shared, v: Value) -> bool {
    matches!(v, Value::Const(c) if eval::int_const(sh.consts(), sh.types(), c).is_some_and(|k| k.value == 0))
}

/// Whether `inst` is a use of the pointer `r` that does nothing with it
/// but write to it or free it.
fn harmless(sh: &Shared, op: &Op, r: LocalId) -> bool {
    let me = Value::Local(r);
    if let Some((Lib::Free, call)) = lib_call(sh, op) {
        return call.args.len() == 1 && call.args[0].value == me;
    }
    if let Some((kind, call)) = mem_intrinsic(sh, op) {
        let a: Vec<Value> = call.args.iter().map(|a| a.value).collect();
        return a.len() == 4 && a[0] == me && a[2] != me && (kind == "llvm.memset." || a[1] != me);
    }
    matches!(op, Op::Store { volatile: false, atomic: None, value, ptr, .. } if *ptr == me && *value != me)
}

/// Replaces what can be; returns how many changes.
pub fn run(sh: &Shared, f: &mut Function) -> usize {
    if !f.has_body || sh.intrinsics.libs.is_empty() {
        return 0;
    }
    let mut done = 0;
    let mut gone: HashSet<InstId> = HashSet::default();
    // Candidate allocations and `free(NULL)`.
    let mut allocs: Vec<(InstId, LocalId)> = Vec::new();
    for i in f.insts_in_order().collect::<Vec<_>>() {
        let op = &f.insts[i.index()].op;
        match lib_call(sh, op) {
            Some((Lib::Malloc | Lib::Calloc, _)) => {
                if let Some(r) = f.insts[i.index()].result {
                    allocs.push((i, r));
                }
            }
            Some((Lib::Free, call))
                if call.args.len() == 1
                    && matches!(call.args[0].value, Value::Const(c) if matches!(sh.consts().get(c).kind, ConstKind::Null))
                    && epitome_ir::chop::allow(|| format!("allocopt: free(NULL) in {}", epitome_ir::printer::inst_name(f, i))) =>
            {
                gone.insert(i);
                done += 1;
            }
            _ => {}
        }
    }
    if !allocs.is_empty() {
        let wanted: HashSet<LocalId> = allocs.iter().map(|&(_, r)| r).collect();
        let users = crate::users::Users::new(f, &[], |l| wanted.contains(&l));
        for &(i, r) in &allocs {
            let uses = users.of(r);
            if uses.iter().all(|&u| harmless(sh, &f.insts[u.index()].op, r))
                && epitome_ir::chop::allow(|| format!("allocopt: allocation {} that nothing reads", epitome_ir::printer::inst_name(f, i)))
            {
                gone.insert(i);
                gone.extend(uses.iter().copied());
                done += 1;
            }
        }
    }
    // `malloc` then `memset` to zero.
    if let Some(calloc) = sh.intrinsics.calloc {
        let calloc_ty = sh.published(calloc).map(|d| d.ty);
        for &b in &f.layout.clone() {
            let insts = f.blocks[b.index()].insts.clone();
            for (k, &i) in insts.iter().enumerate() {
                if gone.contains(&i) {
                    continue;
                }
                let Some((Lib::Malloc, call)) = lib_call(sh, &f.insts[i.index()].op) else { continue };
                let (Some(r), Some(size), Some(ty)) = (f.insts[i.index()].result, call.args.first().map(|a| a.value), calloc_ty)
                else {
                    continue;
                };
                // The first instruction after it that mentions the pointer.
                let Some(&m) = insts[k + 1..].iter().find(|&&j| {
                    let mut hit = false;
                    f.insts[j.index()].op.for_each_value(|v| hit |= *v == Value::Local(r));
                    hit
                }) else {
                    continue;
                };
                let Some(("llvm.memset.", set)) = mem_intrinsic(sh, &f.insts[m.index()].op) else { continue };
                let a: Vec<Value> = set.args.iter().map(|a| a.value).collect();
                if gone.contains(&m)
                    || a.len() != 4
                    || a[0] != Value::Local(r)
                    || !is_zero(sh, a[1])
                    || a[2] != size
                    || !is_zero(sh, a[3])
                    || !epitome_ir::chop::allow(|| format!("allocopt: {} as calloc", epitome_ir::printer::inst_name(f, i)))
                {
                    continue;
                }
                let Op::Call(c) = &mut f.insts[i.index()].op else { continue };
                c.callee = sh.global_ref(calloc);
                c.fn_ty = ty;
                c.args = vec![CallArg { value: sh.int(64, 1), attrs: vec![] }, CallArg { value: size, attrs: vec![] }];
                c.fn_attrs.clear();
                gone.insert(m);
                done += 1;
            }
        }
    }
    if !gone.is_empty() {
        for k in 0..f.layout.len() {
            let b = f.layout[k];
            f.blocks[b.index()].insts.retain(|i| !gone.contains(i));
        }
    }
    done
}
