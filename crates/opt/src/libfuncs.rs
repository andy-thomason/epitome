//! The C library's functions, recognised, and what is known of them.
//!
//! A declaration is the library's function when its name is one of the
//! standard ones, it has no body, it is visible to the linker, and its type
//! is the standard one (`size_t` is as wide as a pointer). Not a function
//! that merely shares a name: `void @printf(ptr)` is not the C `printf`.
//!
//! [`identify`] says which; [`annotate`] gives the declarations the
//! attributes the standard guarantees (`strlen` reads only what its
//! argument points to, does not unwind and returns; `malloc`'s result
//! aliases nothing), so the passes that read attributes (alias analysis,
//! common subexpressions, dead calls) can treat them as they do any
//! function they know. Both are off with `Options::libfuncs` (the
//! equivalent of `-fno-builtin`, or a freestanding program).

use epitome_ir::module::*;
use epitome_ir::types::Type;

/// The functions known.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lib {
    Printf,
    Puts,
    Putchar,
    Strlen,
    Strcmp,
    Strncmp,
    Memcmp,
    Memcpy,
    Memmove,
    Memset,
    Malloc,
    Calloc,
    Realloc,
    Free,
    Abs,
    Labs,
    Llabs,
}

/// Each function's name, its type as `ret(params)` (`i32` an int, `p` a
/// pointer, `z` a `size_t` (also `long`), `v` void, `...` varargs), and what it is.
const TABLE: &[(&str, &str, Lib)] = &[
    ("printf", "i32(p,...)", Lib::Printf),
    ("puts", "i32(p)", Lib::Puts),
    ("putchar", "i32(i32)", Lib::Putchar),
    ("strlen", "z(p)", Lib::Strlen),
    ("strcmp", "i32(p,p)", Lib::Strcmp),
    ("strncmp", "i32(p,p,z)", Lib::Strncmp),
    ("memcmp", "i32(p,p,z)", Lib::Memcmp),
    ("memcpy", "p(p,p,z)", Lib::Memcpy),
    ("memmove", "p(p,p,z)", Lib::Memmove),
    ("memset", "p(p,i32,z)", Lib::Memset),
    ("malloc", "p(z)", Lib::Malloc),
    ("calloc", "p(z,z)", Lib::Calloc),
    ("realloc", "p(p,z)", Lib::Realloc),
    ("free", "v(p)", Lib::Free),
    ("abs", "i32(i32)", Lib::Abs),
    ("labs", "z(z)", Lib::Labs),
    ("llabs", "i64(i64)", Lib::Llabs),
];

/// A type in the table's shorthand: `None` for one it has no letter for.
fn short(m: &Module, ty: epitome_ir::types::TypeId) -> Option<String> {
    Some(match m.types.get(ty) {
        Type::Void => "v".into(),
        Type::Ptr(0) => "p".into(),
        Type::Int(n) => format!("i{n}"),
        _ => return None,
    })
}

/// Which library function the declaration `g` is, if it is one.
pub fn identify(m: &Module, g: GlobalId) -> Option<Lib> {
    let global = &m.globals[g.index()];
    let name = global.name.as_deref()?;
    let (_, shape, lib) = TABLE.iter().find(|(n, _, _)| *n == name)?;
    let GlobalKind::Function(f) = &global.kind else { return None };
    if f.has_body || !matches!(global.props.linkage, Linkage::External | Linkage::ExternWeak) {
        return None;
    }
    let size_bits = epitome_ir::layout::pointer_bits(m.data_layout.as_deref(), 0);
    let Type::Function { ret, params, varargs } = m.types.get(f.ty) else { return None };
    let mut parts: Vec<String> = Vec::new();
    for &p in params {
        parts.push(short(m, p)?);
    }
    if *varargs {
        parts.push("...".into());
    }
    let have = format!("{}({})", short(m, *ret)?, parts.join(","));
    (have == normalise(shape, size_bits)).then_some(*lib)
}

/// A shape with `z` written as the pointer's integer type.
fn normalise(shape: &str, size_bits: u32) -> String {
    shape.replace('z', &format!("i{size_bits}"))
}

/// The attributes `lib` is known to have: on the function, its result, and
/// each parameter.
fn known(lib: Lib) -> (Vec<Attr>, Vec<Attr>, Vec<Vec<Attr>>) {
    let w = |s: &str| Attr::Word(s.to_string());
    let memory = |t: &str| Attr::Parens { name: "memory".into(), text: t.to_string() };
    let none: Vec<Attr> = vec![];
    let read = vec![w("readonly"), w("nocapture")];
    let write = vec![w("writeonly"), w("nocapture")];
    let touch = vec![w("nocapture")];
    match lib {
        // Reads the strings it is given, and nothing else.
        Lib::Strlen => (vec![w("nounwind"), w("willreturn"), memory("argmem: read")], none, vec![read]),
        Lib::Strcmp | Lib::Strncmp | Lib::Memcmp => {
            let mut p = vec![read.clone(), read];
            if lib != Lib::Strcmp {
                p.push(vec![]);
            }
            (vec![w("nounwind"), w("willreturn"), memory("argmem: read")], none, p)
        }
        Lib::Memcpy | Lib::Memmove => {
            (vec![w("nounwind"), w("willreturn"), memory("argmem: readwrite")], none, vec![write, read, vec![]])
        }
        Lib::Memset => (vec![w("nounwind"), w("willreturn"), memory("argmem: write")], none, vec![write, vec![], vec![]]),
        // Pure.
        Lib::Abs | Lib::Labs | Lib::Llabs => (vec![w("nounwind"), w("willreturn"), memory("none")], none, vec![vec![]]),
        // A new object nothing else points to.
        Lib::Malloc | Lib::Calloc => (vec![w("nounwind"), w("willreturn")], vec![w("noalias")], vec![vec![], vec![]]),
        Lib::Realloc => (vec![w("nounwind"), w("willreturn")], vec![w("noalias")], vec![vec![], vec![]]),
        Lib::Free => (vec![w("nounwind"), w("willreturn")], none, vec![touch]),
        // Effects on the outside world: only that the format string is read
        // and not kept.
        Lib::Printf | Lib::Puts => (vec![w("nounwind")], none, vec![read]),
        Lib::Putchar => (vec![w("nounwind")], none, vec![vec![]]),
    }
}

/// Gives each library declaration the attributes it is known to have, where
/// it does not already; returns how many declarations changed.
pub fn annotate(m: &mut Module) -> usize {
    let mut changed = 0;
    for gi in 0..m.globals.len() {
        let Some(lib) = identify(m, GlobalId(gi as u32)) else { continue };
        let (fn_attrs, ret_attrs, params) = known(lib);
        let name = m.globals[gi].name.clone().unwrap_or_default();
        if !epitome_ir::chop::allow(|| format!("libfuncs: attributes of {name}")) {
            continue;
        }
        let have = |list: &[Attr], a: &Attr| {
            list.iter().any(|x| match (x, a) {
                (Attr::Word(p), Attr::Word(q)) => p == q,
                (Attr::Parens { name: p, .. }, Attr::Parens { name: q, .. }) => p == q,
                _ => false,
            })
        };
        let GlobalKind::Function(f) = &mut m.globals[gi].kind else { continue };
        let mut any = false;
        for a in fn_attrs {
            if !have(&f.fn_attrs, &a) {
                f.fn_attrs.push(a);
                any = true;
            }
        }
        for a in ret_attrs {
            if !have(&f.ret_attrs, &a) {
                f.ret_attrs.push(a);
                any = true;
            }
        }
        for (p, attrs) in f.params.iter_mut().zip(params) {
            for a in attrs {
                if !have(&p.attrs, &a) {
                    p.attrs.push(a);
                    any = true;
                }
            }
        }
        changed += usize::from(any);
    }
    changed
}

/// Declares `ptr @calloc(i64, i64)` where the module declares the C
/// library's `malloc` and no `calloc`, so that the optimiser can make
/// `malloc` then `memset` to zero a `calloc` (`allocopt.rs`). An unused
/// declaration is deleted again at the end. Only for 64-bit pointers.
pub fn declare_calloc(m: &mut Module) {
    if epitome_ir::layout::pointer_bits(m.data_layout.as_deref(), 0) != 64 {
        return;
    }
    if m.globals.iter().any(|g| g.name.as_deref() == Some("calloc")) {
        return;
    }
    if !(0..m.globals.len()).any(|g| identify(m, GlobalId(g as u32)) == Some(Lib::Malloc)) {
        return;
    }
    let (ptr, i64t) = (m.types.ptr(0), m.types.int(64));
    let ty = m.types.function(ptr, &[i64t, i64t], false);
    let mut f = Function { ty, ..Default::default() };
    for k in 0..2 {
        let local = f.add_local(None, i64t, LocalDef::Param(k));
        f.params.push(Param { local, attrs: vec![] });
    }
    let g = GlobalId(m.globals.len() as u32);
    m.globals.push(Global {
        name: Some("calloc".to_string()),
        props: GlobalProps::default(),
        attachments: vec![],
        kind: GlobalKind::Function(Box::new(f)),
    });
    m.global_order.push(g);
}
