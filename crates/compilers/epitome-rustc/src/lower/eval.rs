//! Compile-time evaluation by running lowered code (`image.rs`): the
//! lengths and const arguments the syntax-tree evaluator (`consteval.rs`)
//! cannot work out, and each constant, to report those that panic or
//! overflow.

use super::{Cx, body, image};
use crate::ast::{Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::hash::FastSet;
use crate::mono::{Item, MonoItems};
use crate::resolve::{DefId, DefKind, Res, Resolver};
use crate::session::{ParsedCrate, Session};
use crate::ty::{Const, IntTy, List, Ty, TyCtxt, TyKind, UintTy};
use crate::error::{Code, ErrorKind};
use crate::typeck::{Index, TypeckResults};
use epitome_ir::module::{GlobalId, Module};

/// An expression to evaluate.
#[derive(Clone, Copy)]
pub(crate) struct Target {
    pub k: u32,
    pub f: u32,
    pub init: NodeId,
    pub ty: Ty,
    /// The generic constant it is of, at its arguments.
    pub of: Option<(DefId, List)>,
}

/// The value of a constant that can be read off without running anything:
/// an integer or `bool` literal, a newtype of one (`DwTag(0x11)`), or one
/// of `core::mem::SizedTypeProperties`, which follow from a type's layout.
/// None of these can panic. `None` for any other, which is run.
fn direct(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], lcx: &crate::layout::LayoutCx, t: &Target) -> Option<image::Image> {
    let ptr = lcx.target.ptr_size as usize;
    let image = |bytes: Vec<u8>| Some(image::Image { allocs: vec![image::Alloc { bytes, init: Vec::new(), align: 0, ptrs: Vec::new(), dead: false, tid: Vec::new() }] });
    let word = |v: u64| v.to_le_bytes()[..ptr].to_vec();
    if let Some((d, l)) = t.of
        && r.def_path(d).starts_with("core::mem::SizedTypeProperties::")
    {
        let layout = lcx.layout_of(*tcx.tys(l).first()?).ok()?;
        let (size, align) = (layout.size, layout.align);
        let isize_max = u64::MAX >> (65 - 8 * ptr);
        return match r.defs[d.0 as usize].name {
            "SIZE" => image(word(size)),
            "ALIGN" | "ALIGNMENT" => image(word(align)),
            "IS_ZST" => image(vec![u8::from(size == 0)]),
            "MAX_SLICE_LEN" => image(word(isize_max.checked_div(size).unwrap_or(u64::MAX))),
            "LAYOUT" => image([word(size), word(align)].concat()),
            _ => None,
        };
    }
    let ast = &crates[t.k as usize].files[t.f as usize].ast;
    let size = lcx.layout_of(t.ty).ok()?.size as usize;
    let literal = |n: NodeId, ty: Ty| {
        if ast.kind(n) != Kind::Literal || !matches!(tcx.kind(ty), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Bool) {
            return None;
        }
        let v = crate::consteval::literal(ast.token(n).0)?.int()?;
        v.to_le_bytes().get(..size).map(<[u8]>::to_vec)
    };
    match ast.kind(t.init) {
        Kind::Literal => image(literal(t.init, t.ty)?),
        Kind::Call => {
            let TyKind::Adt(d, _) = tcx.kind(t.ty) else { return None };
            let adt = tcx.adts.get(&d)?;
            let ([variant], crate::ty::AdtKind::Struct) = (&adt.variants[..], adt.kind) else { return None };
            let [field] = &variant.fields[..] else { return None };
            let [callee, args] = ast.children(t.init)[..] else { return None };
            let [arg] = ast.children(args)[..] else { return None };
            // The call is of this struct's own constructor (the path is a
            // node within the callee).
            let mut path = callee;
            while r.res_of(t.k as usize, t.f as usize, path).is_none() {
                path = *ast.children(path).first()?;
            }
            if !matches!(r.res_of(t.k as usize, t.f as usize, path), Some(&crate::resolve::Res::Def(c)) if c == d) || lcx.layout_of(field.ty).ok()?.size as usize != size {
                return None;
            }
            image(literal(arg, field.ty)?)
        }
        _ => None,
    }
}

/// Lowers target `e` (the `i`th) and runs it.
pub(super) fn run(cx: &Cx, m: &mut Module, i: usize, e: &Target, pending: &FastSet<GlobalId>, statics: &FastSet<GlobalId>, mutable: &FastSet<GlobalId>) -> Result<image::Image, image::Stop> {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let size = cx.layout(e.ty).ok()?.size;
        if size > image::LARGEST {
            return None;
        }
        let i8t = m.types.int(8);
        let array = m.types.array(size, i8t);
        let zero = m.const_zero(array);
        let g = epitome_ir::module::Global::builder(&format!("epitome.const.{i}")).init(zero).build(m);
        let (params, args) = match e.of {
            Some((d, l)) => (cx.tcx.all_params(d), cx.tcx.tys(l).to_vec()),
            None => (Vec::new(), Vec::new()),
        };
        let f = match body::lower_value_init(cx, m, (e.k, e.f, e.init), (params, args), e.ty, g, &format!("epitome.const.{i}.init")) {
            Ok(f) => f,
            Err(why) => {
                // `EPITOME_CONST_WHY` set: why a constant was not run.
                if std::env::var_os("EPITOME_CONST_WHY").is_some() {
                    eprintln!("constant not run: {why}");
                }
                return None;
            }
        };
        Some(image::run(m, image::Job { init: f, target: g, size, pending, mutable: (!e.of.is_some_and(|(d, _)| cx.r.defs[d.0 as usize].kind == DefKind::Static)).then_some(mutable), portable: Some(statics) }))
    }));
    got.ok().flatten().unwrap_or(Err(image::Stop::Unsupported))
}

/// Whether node `n` is written in something generic.
fn in_generic(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], k: u32, f: u32, n: NodeId) -> bool {
    let ast = &crates[k as usize].files[f as usize].ast;
    r.defs.iter().enumerate().any(|(i, def)| {
        if def.krate != k || def.file != f || def.parent.is_none() || !matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::AssocConst | DefKind::Const) {
            return false;
        }
        if tcx.all_params(DefId(i as u32)).is_empty() {
            return false;
        }
        let mut nodes = Vec::new();
        crate::typeck::collect_nodes(ast, def.node, &mut nodes);
        nodes.contains(&n)
    })
}

/// Whether type checking found something wrong in node `n`.
fn spoilt(crates: &[ParsedCrate], res: &TypeckResults, k: u32, f: u32, n: NodeId) -> bool {
    let ast = &crates[k as usize].files[f as usize].ast;
    let mut nodes = vec![n];
    crate::typeck::collect_nodes(ast, n, &mut nodes);
    let nodes: FastSet<NodeId> = nodes.into_iter().collect();
    res.errors.iter().any(|e| e.0 == k && e.1 == f && e.3.code().is_some() && nodes.contains(&e.2))
}

/// The defaults written for the constant parameters, of a primitive type,
/// of the crates `only`.
fn defaults(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], only: &[u32]) -> Vec<Target> {
    let mut out = Vec::new();
    for p in &tcx.params {
        let (k, f, node) = p.at;
        if !p.is_const || !only.contains(&k) {
            continue;
        }
        // (An alias's are not looked at.)
        if r.defs[p.owner.0 as usize].kind == DefKind::TypeAlias {
            continue;
        }
        let ast = &crates[k as usize].files[f as usize].ast;
        let Some(init) = ast.children(node).iter().rev().copied().find(|&c| super::pat::is_expr(ast.kind(c))) else { continue };
        let written = ast.text(node).to_string();
        let Some((_, rest)) = written.split_once(':') else { continue };
        let Some(kind) = crate::consteval::prim_named(rest.split('=').next().unwrap_or("").trim()) else { continue };
        if ast.kind(init) != Kind::Literal {
            out.push(Target { k, f, init, ty: tcx.mk(kind), of: None });
        }
    }
    out
}

/// The discriminants written as expressions in the enums of the crates
/// `only`.
fn discriminants(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], only: &[u32]) -> Vec<Target> {
    let mut out = Vec::new();
    for (i, def) in r.defs.iter().enumerate() {
        if !only.contains(&def.krate) || def.kind != DefKind::Enum || !tcx.all_params(DefId(i as u32)).is_empty() {
            continue;
        }
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        let repr = ast
            .children(def.node)
            .iter()
            .filter(|&&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains("repr"))
            .find_map(|&c| ast.text(c).split(|x: char| !x.is_alphanumeric()).find_map(crate::consteval::prim_named));
        let ty = tcx.mk(repr.unwrap_or(TyKind::Int(IntTy::Isize)));
        let mut nodes = Vec::new();
        collect_variants(ast, def.node, &mut nodes);
        for v in nodes {
            if let Some(init) = ast.children(v).iter().copied().find(|&c| super::pat::is_expr(ast.kind(c)))
                && ast.kind(init) != Kind::Literal
            {
                out.push(Target { k: def.krate, f: def.file, init, ty, of: None });
            }
        }
    }
    out
}

fn collect_variants(ast: &crate::ast::Ast, n: NodeId, out: &mut Vec<NodeId>) {
    for &c in ast.children(n) {
        if ast.kind(c) == Kind::Variant {
            out.push(c);
        } else {
            collect_variants(ast, c, out);
        }
    }
}

/// What evaluating constant (or static) `d` at `args`, of type `ty`, takes:
/// nothing for a literal.
fn target_of(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], d: DefId, args: List, ty: Option<Ty>) -> Option<Target> {
    let def = &r.defs[d.0 as usize];
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    let init = ast.children(def.node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x)))?;
    let ty = ty.filter(|&t| !tcx.has_error(t))?;
    (ast.kind(init) != Kind::Literal).then_some(Target { k: def.krate, f: def.file, init, ty, of: Some((d, args)) })
}

impl Session {
    /// Evaluates at compile time what needs running to be known: first the
    /// array lengths and const arguments the syntax-tree evaluator cannot,
    /// leaving their values in `tcx`, then each constant of the last crate,
    /// giving an error for each that panics. `res` need only be what has
    /// been checked so far: the bodies needed are checked here.
    #[allow(clippy::too_many_arguments)]
    pub fn const_eval<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        res: &mut TypeckResults,
        mono: &MonoItems,
        target: super::Target,
    ) -> Vec<Diagnostic> {
        self.evaluate_constants(crates, r, tcx, index, res, mono, target, &[crates.len() as u32 - 1])
    }

    /// The errors evaluating the constants of the crates `only` gives, for
    /// those that type checking found nothing wrong with.
    pub fn constant_diagnostics<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, res: &mut TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        let only: Vec<u32> = only.iter().copied().filter(|&k| crates[k as usize].errors.is_empty()).collect();
        if only.is_empty() {
            return Vec::new();
        }
        let index = Index::new(tcx, r);
        // What the program uses, if it has generic constants, whose values
        // depend on how they are used.
        let generic = |k: u32| {
            r.defs.iter().enumerate().any(|(i, d)| d.krate == k && matches!(d.kind, DefKind::Const | DefKind::AssocConst) && !tcx.all_params(DefId(i as u32)).is_empty())
                // Or a `const { }` block in a generic function, which is
                // evaluated at each instance.
                || r.defs.iter().enumerate().any(|(i, d)| {
                    d.krate == k && matches!(d.kind, DefKind::Fn | DefKind::AssocFn) && d.parent.is_some() && !tcx.all_params(DefId(i as u32)).is_empty() && {
                        let ast = &crates[k as usize].files[d.file as usize].ast;
                        let mut nodes = Vec::new();
                        crate::typeck::collect_nodes(ast, d.node, &mut nodes);
                        nodes.iter().any(|&n| ast.kind(n) == Kind::ConstBlock)
                    }
                })
        };
        let roots: Vec<Item> = only.iter().copied().filter(|&k| generic(k)).flat_map(|k| crate::mono::roots(r, tcx, crates, k, false)).collect();
        let mono = if roots.is_empty() {
            MonoItems { items: Vec::new(), uses: 0, unresolved: Vec::new() }
        } else {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.collect_mono_items_lazily(crates, r, tcx, &index, res, roots)));
            got.unwrap_or(MonoItems { items: Vec::new(), uses: 0, unresolved: Vec::new() })
        };
        let mut diags = self.evaluate_constants(crates, r, tcx, &index, res, &mono, super::Target::host(), &only);
        let mismatches = self.length_mismatches(crates, r, tcx, &index, res, &only);
        // (A value of the wrong length is told by its type, not its contents.)
        diags.extend(self.static_self_access(crates, r, tcx, &index, &only));
        diags.retain(|d| !(d.code == Code::E0080 && mismatches.iter().any(|m| m.file == d.file && m.line == d.line)));
        diags.extend(mismatches);
        diags.extend(self.global_asm_constants(crates, &only));
        diags.extend(self.field_default_constants(crates, &only));
        diags
    }

    /// A field default (`x: u8 = 130 + 130`, `= panic!(..)`) of a struct with no parameters is
    /// a constant: one that panics or plainly overflows is an error of it.
    fn field_default_constants(&self, crates: &[ParsedCrate], only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for &k in only {
            for file in &crates[k as usize].files {
                let ast = &file.ast;
                for i in 0..ast.nodes.len() as u32 {
                    let f = crate::ast::NodeId(i);
                    if ast.kind(f) != Kind::FieldDef {
                        continue;
                    }
                    let kids = ast.children(f);
                    let (Some(&ty), Some(&val)) = (kids.iter().find(|&&c| crate::ty::lower::is_type(ast.kind(c))), kids.iter().rev().find(|&&c| crate::lower::is_expr(ast.kind(c)))) else { continue };
                    let bad = match ast.kind(val) {
                        Kind::MacroCall => ast.child(val, Kind::Path).is_some_and(|p| ast.text(p) == "panic").then(|| "evaluation panicked".to_string()),
                        Kind::Binary if ast.children(val).len() == 3 => {
                            let (a, op, b) = (ast.children(val)[0], ast.text(ast.children(val)[1]), ast.children(val)[2]);
                            let lit = |n: NodeId| ast.text(n).trim_end_matches(|c: char| c.is_alphabetic() || c == '_' || c.is_ascii_digit() && false).replace('_', "").parse::<u128>().ok();
                            let bits = match ast.text(ty).as_str() {
                                "u8" => 8,
                                "u16" => 16,
                                "u32" => 32,
                                "u64" => 64,
                                _ => 0,
                            };
                            match (lit(a), lit(b)) {
                                _ if matches!(op.as_str(), "/" | "%") && ast.kind(b) == Kind::Literal && lit(b) == Some(0) => Some("attempt to divide by zero".to_string()),
                                (Some(x), Some(y)) if bits > 0 && ast.kind(a) == Kind::Literal && ast.kind(b) == Kind::Literal => {
                                    let max = (1u128 << bits) - 1;
                                    let r = match op.as_str() {
                                        "+" => x.checked_add(y),
                                        "*" => x.checked_mul(y),
                                        "-" => x.checked_sub(y),
                                        _ => Some(0),
                                    };
                                    r.is_none_or(|r| r > max).then(|| "attempt to compute, which would overflow".to_string())
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    };
                    if let Some(why) = bad {
                        out.push(self.diagnostic_at(ast, val, k, ErrorKind::ConstPanic(why)));
                    }
                }
            }
        }
        out
    }

    /// `global_asm!("..", const 1 << 500)`: the operands are constants of type `i32` (or the
    /// one named); those that plainly overflow or divide by zero are errors of the constant.
    fn global_asm_constants(&self, crates: &[ParsedCrate], only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for &k in only {
            for file in &crates[k as usize].files {
                let ast = &file.ast;
                for i in 0..ast.nodes.len() as u32 {
                    let n = crate::ast::NodeId(i);
                    if ast.kind(n) != Kind::MacroCall || !ast.child(n, Kind::Path).is_some_and(|p| ast.text(p) == "global_asm" || ast.text(p).ends_with("::global_asm")) {
                        continue;
                    }
                    let text = ast.text(n);
                    for part in text.split("const ").skip(1) {
                        let expr: String = part.chars().take_while(|&c| c != ',' && c != ')').collect();
                        let toks: Vec<&str> = expr.split_whitespace().collect();
                        if let [a, op, b] = toks[..]
                            && a.trim_end_matches(|c: char| c.is_alphabetic() || c == '_').parse::<u128>().is_ok()
                            && let Ok(b) = b.trim_end_matches(|c: char| c.is_alphabetic() || c == '_').parse::<u128>()
                        {
                            let why = match op {
                                "<<" | ">>" if b >= 32 => Some("attempt to shift with overflow"),
                                "/" if b == 0 => Some("attempt to divide by zero"),
                                "%" if b == 0 => Some("attempt to calculate the remainder with a divisor of zero"),
                                _ => None,
                            };
                            if let Some(why) = why {
                                out.push(self.diagnostic_at(ast, n, k, ErrorKind::ConstPanic(why.into())));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// A static whose initialiser reads (or writes through) itself, or
    /// assigns to a static: errors in evaluation whatever it computes.
    fn static_self_access(&self, crates: &[ParsedCrate], r: &Resolver, tcx: &TyCtxt, index: &Index, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let lcx = crate::layout::LayoutCx::new(tcx, r, crates, index, crate::layout::TargetData { ptr_size: 8 });
        for (i, def) in r.defs.iter().enumerate() {
            if !matches!(def.kind, DefKind::Static | DefKind::Const) || !only.contains(&def.krate) {
                continue;
            }
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            let Some(init) = ast.children(def.node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x))) else { continue };
            // (Its type being too big is said once, at the item.)
            let huge_type = tcx.type_of(DefId(i as u32)).and_then(|t| lcx.layout_of(t).ok()).is_some_and(|l| l.size >= 1 << 47);
            // A dereference of an integer written as an address.
            {
                let mut st = vec![(init, Kind::Block)];
                while let Some((n, parent)) = st.pop() {
                    let kind = ast.kind(n);
                    if matches!(kind, Kind::Fn | Kind::Closure) {
                        continue;
                    }
                    let kids: Vec<NodeId> = ast.children(n).iter().copied().collect();
                    // An array of bytes too big to make.
                    if kind == Kind::ArrayRepeat
                        && !huge_type
                        && kids.len() == 2
                        && ast.kind(kids[0]) == Kind::Literal
                        && lcx.eval(def.krate, def.file, kids[1], &Default::default()).and_then(|v| v.int()).is_some_and(|n| n >= (1 << 47) - 1 || n < 0)
                    {
                        out.push(self.diagnostic_at(ast, n, def.krate, ErrorKind::ConstPanic("tried to allocate more memory than available to compiler".into())));
                    }
                    if kind == Kind::Unary && parent != Kind::Borrow && kids.len() == 2 && ast.text(kids[0]).trim() == "*" {
                        let mut o = kids[1];
                        while ast.kind(o) == Kind::Paren && ast.children(o).len() == 1 {
                            o = ast.children(o)[0];
                        }
                        let ok = ast.kind(o) == Kind::Cast && {
                            let c: Vec<NodeId> = ast.children(o).iter().copied().collect();
                            c.len() == 2 && ast.kind(c[0]) == Kind::Literal && ast.text(c[1]).trim_start().starts_with('*') && crate::consteval::literal(ast.token(c[0]).0).is_some()
                        };
                        if ok {
                            out.push(self.diagnostic_at(ast, n, def.krate, ErrorKind::ConstPanic("memory access failed: dangling pointer".into())));
                        }
                    }
                    st.extend(kids.into_iter().map(|c| (c, kind)));
                }
            }
            // `-Zunleash-the-miri-inside-of-you`: the checks that a constant
            // calls only `const` functions are off, so evaluation meets
            // what it cannot do.
            if self.cfg_of(def.krate as usize).is_some_and(|c| c.is_set("epitome_unleash")) {
                let mut st = vec![(init, Kind::Block)];
                while let Some((n, parent)) = st.pop() {
                    let kind = ast.kind(n);
                    if matches!(kind, Kind::Fn | Kind::Closure) {
                        continue;
                    }
                    let kids: Vec<NodeId> = ast.children(n).iter().copied().collect();
                    let mut why: Option<String> = None;
                    let res_def = |p: NodeId| match r.res_of(def.krate as usize, def.file as usize, p) {
                        Some(crate::resolve::Res::Def(d)) => Some(d),
                        _ => None,
                    };
                    if kind == Kind::Call
                        && let Some(&f) = kids.first()
                        && ast.kind(f) == Kind::PathExpr
                    {
                        let text = ast.text(f);
                        let text = text.trim();
                        let target = kids[0];
                        let known = ast.children(target).first().copied().and_then(res_def);
                        match known {
                            Some(d) if r.defs[d.0 as usize].kind == DefKind::Fn => {
                                let fd = &r.defs[d.0 as usize];
                                let fast = &crates[fd.krate as usize].files[fd.file as usize].ast;
                                let is_const = ast.children(target).first().is_some() && fast.children(fd.node).iter().any(|&c| fast.kind(c) == Kind::Keyword && fast.token(c).0 == "const");
                                if !is_const {
                                    why = Some(format!("calling non-const function `{}`", r.defs[d.0 as usize].name));
                                } else if let Some(&args) = kids.get(1) {
                                    // A `const fn` that calls one of its parameters, given a function that is not `const`, or
                                    // a pointer of another calling convention than the parameter's.
                                    let params: Vec<(String, String)> = fast
                                        .child(fd.node, Kind::Params)
                                        .map(|l| fast.children(l).iter().filter(|&&p| fast.kind(p) == Kind::Param).map(|&p| {
                                            let name = fast.children(p).iter().find(|&&c| crate::lower::is_pattern(fast.kind(c))).map(|&c| fast.text(c).trim().to_string()).unwrap_or_default();
                                            let ty = fast.children(p).iter().find(|&&c| crate::ty::lower::is_type(fast.kind(c))).map(|&c| fast.text(c).trim().to_string()).unwrap_or_default();
                                            (name, ty)
                                        }).collect())
                                        .unwrap_or_default();
                                    let body_text = fast.child(fd.node, Kind::Block).map(|b| fast.text(b)).unwrap_or_default();
                                    let actual: Vec<NodeId> = ast.children(args).iter().copied().filter(|&a| super::pat::is_expr(ast.kind(a))).collect();
                                    for ((name, ty), &a) in params.iter().zip(&actual) {
                                        if name.is_empty() || !ty.contains("fn(") || !body_text.contains(&format!("{name}(")) {
                                            continue;
                                        }
                                        let mut arg = a;
                                        // (An `unsafe` block around it.)
                                        let atext = ast.text(arg);
                                        if ty.starts_with("extern \"Rust\"") && atext.contains("extern \"C\" fn") {
                                            why = Some("calling a function with calling convention \"C\" using calling convention \"Rust\"".into());
                                        }
                                        while ast.kind(arg) == Kind::Paren && ast.children(arg).len() == 1 {
                                            arg = ast.children(arg)[0];
                                        }
                                        if ast.kind(arg) == Kind::PathExpr
                                            && let Some(ad) = ast.children(arg).first().copied().and_then(res_def)
                                        {
                                            let mut target = *ad;
                                            // A constant that is a function: what it is set to.
                                            if r.defs[ad.0 as usize].kind == DefKind::Const {
                                                let cd = &r.defs[ad.0 as usize];
                                                let cast = &crates[cd.krate as usize].files[cd.file as usize].ast;
                                                if let Some(&e) = cast.children(cd.node).iter().find(|&&c| cast.kind(c) == Kind::PathExpr)
                                                    && let Some(&Res::Def(t)) = r.res_of(cd.krate as usize, cd.file as usize, cast.children(e)[0])
                                                {
                                                    target = t;
                                                }
                                            }
                                            let td = &r.defs[target.0 as usize];
                                            if td.kind == DefKind::Fn {
                                                let tast = &crates[td.krate as usize].files[td.file as usize].ast;
                                                let tconst = tast.children(td.node).iter().any(|&c| tast.kind(c) == Kind::Keyword && tast.token(c).0 == "const");
                                                if !tconst {
                                                    why = Some(format!("calling non-const function `{}`", td.name));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            None if text == "Box::new" => why = Some("calling non-const function `Box::<i32>::new`".into()),
                            _ => {}
                        }
                    }
                    if kind == Kind::PathExpr
                        && let Some(&p) = kids.first()
                        && let Some(d) = res_def(p)
                        && r.defs[d.0 as usize].kind == DefKind::Static
                    {
                        let sd = &r.defs[d.0 as usize];
                        let sast = &crates[sd.krate as usize].files[sd.file as usize].ast;
                        let thread_local = sast.children(sd.node).iter().any(|&c| sast.kind(c) == Kind::Attribute && sast.text(c).contains("thread_local"));
                        let external = !sast.children(sd.node).iter().any(|&c| super::pat::is_expr(sast.kind(c)));
                        if thread_local {
                            why = Some(format!("cannot access thread local static `{}`", sd.name));
                        } else if external && parent != Kind::Borrow {
                            why = Some(format!("cannot access extern static `{}`", sd.name));
                        }
                    }
                    if kind == Kind::MacroCall && ast.child(n, Kind::Path).is_some_and(|p| ast.text(p).trim().trim_end_matches('!').ends_with("asm")) {
                        why = Some("inline assembly is not supported".into());
                    }
                    if kind == Kind::Cast
                        && kids.len() == 2
                        && ast.text(kids[1]).trim() == "usize"
                        && ast.kind(kids[0]) == Kind::Cast
                        && ast.children(kids[0]).get(1).is_some_and(|&t| ast.text(t).trim_start().starts_with('*'))
                    {
                        why = Some("exposing pointers is not possible at compile-time".into());
                    }
                    if let Some(why) = why {
                        out.push(self.diagnostic_at(ast, n, def.krate, ErrorKind::ConstPanic(why)));
                    }
                    st.extend(kids.into_iter().map(|c| (c, kind)));
                }
            }
            // A binding of a type with a drop that is not `const`, dropped at the block's end.
            if self.cfg_of(def.krate as usize).is_some_and(|c| c.is_set("epitome_unleash")) && ast.kind(init) == Kind::Block {
                let non_const_drop = |name: &str| {
                    ast.children(ast.root).iter().any(|&im| {
                        ast.kind(im) == Kind::Impl && {
                            let w: Vec<&str> = ast.tokens_of(im).iter().map(|t| t.0).take(4).collect();
                            w.len() == 4 && w[0] == "impl" && w[1] == "Drop" && w[2] == "for" && w[3] == name
                        }
                    })
                };
                let stmts: Vec<NodeId> = ast.children(init).to_vec();
                for (si, &st) in stmts.iter().enumerate() {
                    if ast.kind(st) != Kind::LetStmt {
                        continue;
                    }
                    let Some(&pat) = ast.children(st).iter().find(|&&c| ast.kind(c) == Kind::IdentPat) else { continue };
                    let binding = ast.token(pat).ident_name();
                    let ty_name = ast.children(st).iter().find_map(|&c| (crate::ty::lower::is_type(ast.kind(c))).then(|| ast.text(c).trim().to_string()))
                        .or_else(|| ast.children(st).iter().find_map(|&c| (ast.kind(c) == Kind::PathExpr).then(|| ast.text(c).trim().to_string())));
                    let Some(ty_name) = ty_name else { continue };
                    let used = stmts[si + 1..].iter().any(|&o| ast.tokens_of(o).iter().any(|t| t.0 == binding));
                    if !used && non_const_drop(&ty_name)
                        && let Some(end) = ast.tokens_of(init).last()
                        && let Some(src) = self.sources.find(end.0)
                    {
                        let l = src.locate(end.0);
                        let kind = ErrorKind::ConstPanic("calling non-const function `<T as Drop>::drop`".into());
                        out.push(Diagnostic { krate: def.krate, file: l.name, line: l.line, col: l.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                    }
                }
            }
            if def.kind != DefKind::Static {
                continue;
            }
            let mut stack = vec![(init, Kind::Block, false)];
            while let Some((n, parent, lhs)) = stack.pop() {
                let kind = ast.kind(n);
                if matches!(kind, Kind::Fn | Kind::Closure) {
                    continue;
                }
                let kids: Vec<NodeId> = ast.children(n).iter().copied().collect();
                if kind == Kind::PathExpr
                    && let Some(&p) = kids.first()
                    && let Some(crate::resolve::Res::Def(d)) = r.res_of(def.krate as usize, def.file as usize, p)
                    && r.defs[d.0 as usize].kind == DefKind::Static
                {
                    let own = d.0 as usize == i;
                    let why = if lhs && !own {
                        Some("modifying a static's initial value from another static's initializer")
                    } else if own && parent != Kind::Borrow {
                        Some("encountered static that tried to access itself during initialization")
                    } else {
                        None
                    };
                    if let Some(why) = why {
                        out.push(self.diagnostic_at(ast, n, def.krate, ErrorKind::ConstPanic(why.to_string())));
                    }
                }
                let assign = kind == Kind::Binary && kids.len() == 3 && ast.text(kids[1]).trim() == "=";
                for (j, &c) in kids.iter().enumerate() {
                    stack.push((c, kind, assign && j == 0));
                }
            }
        }
        // Arrays too big to make in an array length or a `const { }` block.
        for &k in only {
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let ast = &file.ast;
                let mut roots = Vec::new();
                for i in 0..ast.nodes.len() as u32 {
                    let n = NodeId(i);
                    match ast.kind(n) {
                        Kind::ConstBlock => roots.push(n),
                        Kind::ArrayType if ast.children(n).len() == 2 => roots.push(ast.children(n)[1]),
                        Kind::ArrayRepeat if ast.children(n).len() == 2 => roots.push(ast.children(n)[1]),
                        _ => {}
                    }
                }
                for root in roots {
                    let mut st = vec![root];
                    while let Some(n) = st.pop() {
                        if ast.kind(n) == Kind::Fn {
                            continue;
                        }
                        let kids: Vec<NodeId> = ast.children(n).iter().copied().collect();
                        if ast.kind(n) == Kind::ArrayRepeat
                            && kids.len() == 2
                            && ast.kind(kids[0]) == Kind::Literal
                            && lcx.eval(k, f as u32, kids[1], &Default::default()).and_then(|v| v.int()).is_some_and(|n| n >= (1 << 47) - 1 || n < 0)
                        {
                            out.push(self.diagnostic_at(ast, n, k, ErrorKind::ConstPanic("values of the type are too big for the target architecture".into())));
                        }
                        // A `static mut` read while a length is worked out.
                        if ast.kind(n) == Kind::PathExpr
                            && let Some(&p) = kids.first()
                            && let Some(&crate::resolve::Res::Def(d)) = r.res_of(k as usize, f, p)
                            && r.defs[d.0 as usize].kind == DefKind::Static
                        {
                            let sd = &r.defs[d.0 as usize];
                            let sast = &crates[sd.krate as usize].files[sd.file as usize].ast;
                            if sast.children(sd.node).iter().any(|&c| sast.kind(c) == Kind::Keyword && sast.token(c).0 == "mut") {
                                out.push(self.diagnostic_at(ast, n, k, ErrorKind::ConstPanic("constant accesses mutable global memory".into())));
                            }
                        }
                        st.extend(kids);
                    }
                }
            }
        }
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out.dedup();
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_constants<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        res: &mut TypeckResults,
        mono: &MonoItems,
        target: super::Target,
        only: &[u32],
    ) -> Vec<Diagnostic> {
        let usize_ty = tcx.mk(TyKind::Uint(UintTy::Usize));
        let mut diags = Vec::new();
        let mut per_instance = Vec::new();
        // A constant may depend on the size of a future (`size_of`), which is
        // known once the bodies of the futures are lowered: do that first.
        if Session::has_futures(tcx, crates, mono) {
            let _ = self.lower_with(crates, r, tcx, index, res, mono, target, &[]);
        }
        self.record_lengths(crates, r, tcx, index, target, only);
        // Lengths first, in rounds: one may need another.
        let lcx = crate::layout::LayoutCx::new(tcx, r, crates, index, crate::layout::TargetData { ptr_size: target.ptr_size });
        let mut lengths: Vec<Target> = tcx
            .const_exprs()
            .into_iter()
            // (A negative length is an overflow that is to be said.)
            .filter(|&c| lcx.eval_const(c, &Default::default()).is_none_or(|v| v < 0))
            .filter_map(|c| match tcx.const_of(c) {
                Const::Expr(k, f, init) if only.contains(&k) => Some(Target { k, f, init, ty: usize_ty, of: None }),
                _ => None,
            })
            .collect();
        lengths.sort_by_key(|t| (t.k, t.f, t.init.0));
        if !lengths.is_empty() {
            self.typeck_exprs(crates, r, tcx, index, &lengths.iter().map(|t| (t.k, t.f, t.init, t.ty)).collect::<Vec<_>>(), res);
        }
        while !lengths.is_empty() {
            let roots = lengths.iter().map(|t| Item::ConstExpr(t.k, t.f, t.init)).collect();
            let outcomes = self.evaluate(crates, r, tcx, index, res, target, roots, &lengths);
            let before = lengths.len();
            let mut rest = Vec::new();
            for (t, o) in lengths.into_iter().zip(outcomes) {
                match o {
                    Ok(img) => {
                        let v = img.allocs[0].bytes.iter().rev().fold(0u128, |v, &b| v << 8 | b as u128);
                        tcx.evaluated.lock().unwrap().insert((t.k, t.f, t.init), v);
                    }
                    // (A length that is a constant, which says its own error.)
                    Err(image::Stop::Panic(..)) if crates[t.k as usize].files[t.f as usize].ast.kind(t.init) == Kind::PathExpr => {}
                    Err(image::Stop::Panic(why, at)) if !res.errors.iter().any(|e| e.0 == t.k && e.3.code().is_some()) => diags.push(self.const_error(crates, &t, why, at)),
                    Err(image::Stop::Panic(..)) => {}
                    Err(image::Stop::Unsupported) => rest.push(t),
                }
            }
            lengths = rest;
            if lengths.len() == before {
                break;
            }
        }
        // Each constant and static of the program that is not generic.
        let mut items: Vec<(Item, DefId, Target)> = Vec::new();
        let empty = tcx.list(Vec::new());
        for i in 0..r.defs.len() as u32 {
            let d = DefId(i);
            let def = &r.defs[d.0 as usize];
            if !only.contains(&def.krate) || !matches!(def.kind, DefKind::Const | DefKind::AssocConst | DefKind::Static) || !tcx.all_params(d).is_empty() {
                continue;
            }
            let item = if def.kind == DefKind::Static { Item::Static(d) } else { Item::Const(d, empty) };
            items.extend(target_of(r, tcx, crates, d, empty, tcx.type_of(d)).map(|t| (item, d, t)));
        }
        // And each generic constant the program uses, at its arguments.
        let mut solver = crate::typeck::Solver::new(tcx, r, crates, index);
        for &it in &mono.items {
            let Item::Const(d, l) = it else { continue };
            if tcx.all_params(d).is_empty() && only.contains(&r.defs[d.0 as usize].krate) {
                continue;
            }
            let ty = tcx.type_of(d).map(|t| crate::mono::sub(tcx, &res.hidden, &mut solver, t, &tcx.all_params(d), &tcx.tys(l)));
            items.extend(target_of(r, tcx, crates, d, l, ty).map(|t| (it, d, t)));
        }
        if !items.is_empty() {
            self.typeck_owners(crates, r, tcx, index, &items.iter().map(|c| c.1).collect::<Vec<_>>(), res);
            // Not those with something wrong in them.
            items.retain(|(_, d, t)| !spoilt(crates, res, t.k, t.f, r.defs[d.0 as usize].node));
            // A value too big to be made at compile time.
            items.retain(|(_, d, t)| {
                if !only.contains(&r.defs[d.0 as usize].krate) {
                    return true;
                }
                // (Or the type of what it refers to.)
                let mut pointee = t.ty;
                while let TyKind::Ref(_, x) | TyKind::Slice(x) = tcx.kind(pointee) {
                    pointee = x;
                }
                match lcx.layout_of(pointee) {
                    Ok(l) if l.size >= 1 << 47 => {
                        diags.push(self.const_error(crates, t, "values of the type are too big for the target architecture".into(), None));
                        false
                    }
                    _ => true,
                }
            });
            // Those plain enough to read off need no lowering.
            items.retain(|(item, _, t)| {
                let Some(img) = direct(r, tcx, crates, &lcx, t) else { return true };
                if let Item::Const(d, l) = *item {
                    tcx.const_images.lock().unwrap().insert((d, l), std::sync::Arc::new(img));
                }
                false
            });
            let roots = items.iter().map(|c| c.0).collect();
            let targets: Vec<Target> = items.iter().map(|c| c.2).collect();
            let outcomes = if targets.is_empty() { Vec::new() } else { self.evaluate(crates, r, tcx, index, res, target, roots, &targets) };
            // Where each constant that failed is written, to tell a constant
            // that failed in its own text from one that read another that
            // failed (the error is said once, at the first).
            let spans: Vec<Option<(String, usize, usize)>> = items
                .iter()
                .zip(&outcomes)
                .map(|((_, _, t), o)| match o {
                    Err(image::Stop::Panic(..)) => Some(self.init_lines(crates, t)),
                    _ => None,
                })
                .collect();
            let mut failures: Vec<(usize, String, Option<(u64, u32, u32)>)> = Vec::new();
            for (i, o) in outcomes.iter().enumerate() {
                if let Err(image::Stop::Panic(why, at)) = o {
                    failures.push((i, why.clone(), *at));
                }
            }
            // The names a constant's initialiser mentions.
            let mentions = |i: usize, name: &str| {
                let t = &items[i].2;
                crates[t.k as usize].files[t.f as usize].ast.tokens_of(t.init).iter().any(|x| x.0 == name)
            };
            let secondary = |i: usize| {
                let Some((_, why, at)) = failures.iter().find(|f| f.0 == i) else { return false };
                // Its panic is within another failed constant's text; or the
                // same one, in a constant that names it.
                let inside = at.is_some_and(|(file, line, _)| {
                    spans.iter().enumerate().any(|(j, s)| {
                        j != i
                            && s.as_ref().is_some_and(|(name, a, b)| {
                                (*a..=*b).contains(&(line as usize)) && file == crate::hash::fnv(crate::sysroot::remap(name).as_bytes())
                            })
                            && !spans[i].as_ref().is_some_and(|(_, a, b)| (*a..=*b).contains(&(line as usize)))
                    })
                });
                inside || failures.iter().any(|f| f.0 != i && items[f.0].2.k == items[i].2.k && f.1 == *why && f.2.is_none() && at.is_none() && mentions(i, r.defs[items[f.0].1.0 as usize].name))
            };
            let secondaries: Vec<bool> = (0..items.len()).map(secondary).collect();
            for (i, ((item, d, t), o)) in items.into_iter().zip(outcomes).enumerate() {
                match o {
                    Ok(img) if only.contains(&r.defs[d.0 as usize].krate) && !crates[t.k as usize].files[t.f as usize].ast.tokens_of(t.init).iter().any(|x| x.0 == "return") && let Some(why) = super::validity::validate(&lcx, &img, t.ty, { let toks = crates[t.k as usize].files[t.f as usize].ast.tokens_of(t.init); toks.iter().any(|x| x.0 == "let") && (matches!(item, Item::Static(_)) || !toks.windows(2).any(|w| w[0].0 == "&" && w[1].0 == "{")) }) => {
                        let mut e = self.const_error(crates, &t, why.clone(), None);
                        // A reference made by `&*p` of a null or dangling `p`
                        // is told where it is made.
                        let ast = &crates[t.k as usize].files[t.f as usize].ast;
                        let mut tail = t.init;
                        while matches!(ast.kind(tail), Kind::Block | Kind::Paren) {
                            match ast.children(tail).iter().rev().copied().find(|&c| !matches!(ast.kind(c), Kind::Keyword | Kind::Attribute)) {
                                Some(c) => tail = c,
                                None => break,
                            }
                        }
                        if ast.kind(tail) == Kind::Borrow && (why.contains("null reference") || why.contains("dangling reference")) && ast.children(tail).iter().any(|&c| ast.kind(c) == Kind::Unary && ast.text(ast.children(c)[0]).trim() == "*") {
                            e = self.diagnostic_at(ast, tail, t.k, ErrorKind::ConstPanic(why));
                        }
                        diags.push(e);
                    }
                    Ok(img) => {
                        if let Item::Const(d, l) = item {
                            tcx.const_images.lock().unwrap().insert((d, l), std::sync::Arc::new(img));
                        }
                    }
                    Err(image::Stop::Panic(..)) if secondaries[i] => {}
                    Err(image::Stop::Panic(why, at)) if only.contains(&r.defs[d.0 as usize].krate) => {
                        // (One for each instance of a generic constant.)
                        let e = self.const_error(crates, &t, why, at);
                        if tcx.all_params(d).is_empty() { diags.push(e) } else { per_instance.push(e) }
                    }
                    Err(_) => {}
                }
            }
        }
        // Enum discriminants, constant parameters' defaults and `const
        // { .. }` blocks.
        let mut exprs = discriminants(r, tcx, crates, only);
        exprs.extend(defaults(r, tcx, crates, only));
        self.typeck_exprs(crates, r, tcx, index, &exprs.iter().map(|t| (t.k, t.f, t.init, t.ty)).collect::<Vec<_>>(), res);
        for &k in only {
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                for (n, t) in res.types[k as usize][f].iter().enumerate() {
                    let n = NodeId(n as u32);
                    if let Some(ty) = *t
                        && file.ast.kind(n) == Kind::ConstBlock
                        && !tcx.has_error(ty)
                        // (In generic code, one is evaluated only for the
                        // arguments the code is used at.)
                        && !in_generic(r, tcx, crates, k, f as u32, n)
                    {
                        exprs.push(Target { k, f: f as u32, init: n, ty, of: None });
                    }
                }
            }
        }
        exprs.retain(|t| !spoilt(crates, res, t.k, t.f, t.init));
        // The `const { }` blocks of generic functions, at each instance.
        {
            let mut solver = crate::typeck::Solver::new(tcx, r, crates, index);
            for &it in &mono.items {
                let Item::Fn(d, l) = it else { continue };
                let def = &r.defs[d.0 as usize];
                let params = tcx.all_params(d);
                if params.is_empty() || !only.contains(&def.krate) || !matches!(def.kind, DefKind::Fn | DefKind::AssocFn) {
                    continue;
                }
                let ast = &crates[def.krate as usize].files[def.file as usize].ast;
                let mut nodes = Vec::new();
                crate::typeck::collect_nodes(ast, def.node, &mut nodes);
                if spoilt(crates, res, def.krate, def.file, def.node) {
                    continue;
                }
                for n in nodes {
                    if ast.kind(n) != Kind::ConstBlock {
                        continue;
                    }
                    let Some(Some(ty)) = res.types[def.krate as usize][def.file as usize].get(n.0 as usize).copied() else { continue };
                    if tcx.has_error(ty) {
                        continue;
                    }
                    let ty = crate::mono::sub(tcx, &res.hidden, &mut solver, ty, &params, &tcx.tys(l));
                    exprs.push(Target { k: def.krate, f: def.file, init: n, ty, of: Some((d, l)) });
                }
            }
        }
        if !exprs.is_empty() {
            let roots = exprs.iter().map(|t| t.of.map_or(Item::ConstExpr(t.k, t.f, t.init), |(d, l)| Item::Fn(d, l))).collect();
            let outcomes = self.evaluate(crates, r, tcx, index, res, target, roots, &exprs);
            for (t, o) in exprs.iter().zip(outcomes) {
                match o {
                    // A discriminant (or the like) that calls a `const fn`:
                    // its value, for the layout of the enum to read.
                    Ok(img) if t.of.is_none() && matches!(tcx.kind(t.ty), TyKind::Int(_) | TyKind::Uint(_) | TyKind::Bool | TyKind::Char) => {
                        let bytes = &img.allocs[0].bytes;
                        let mut v = bytes.iter().rev().fold(0u128, |v, &b| v << 8 | b as u128);
                        if matches!(tcx.kind(t.ty), TyKind::Int(_)) && !bytes.is_empty() && bytes.len() < 16 && bytes[bytes.len() - 1] & 0x80 != 0 {
                            v |= !0u128 << (8 * bytes.len());
                        }
                        tcx.evaluated.lock().unwrap().insert((t.k, t.f, t.init), v);
                    }
                    Err(image::Stop::Panic(why, at)) => diags.push(self.const_error(crates, t, why, at)),
                    _ => {}
                }
            }
        }
        diags.extend(self.impossible_bounds(crates, r, tcx, index, only, usize_ty));
        diags.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        diags.dedup();
        diags.extend(per_instance);
        diags.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        diags
    }

    /// Constants (and the lengths and `const { }` blocks of functions) that
    /// are under a where clause that cannot hold, with no parameters:
    /// rustc replaces what has one by `unreachable`, so evaluating it is
    /// an error.
    fn impossible_bounds<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, index: &Index<'s>, only: &[u32], usize_ty: Ty) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let mut solver = crate::typeck::Solver::new(tcx, r, crates, index);
        for (i, def) in r.defs.iter().enumerate() {
            let d = DefId(i as u32);
            if !only.contains(&def.krate) || !matches!(def.kind, DefKind::Fn | DefKind::AssocFn | DefKind::Const | DefKind::AssocConst) || !tcx.all_params(d).is_empty() {
                continue;
            }
            let mut bad = false;
            let mut at = Some(d);
            while let Some(x) = at {
                if tcx.predicates[x.0 as usize].iter().any(|p| solver.pred_fails(p)) {
                    bad = true;
                    break;
                }
                at = tcx.generics[x.0 as usize].parent;
            }
            if !bad {
                continue;
            }
            let why = || "entering unreachable code".to_string();
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            if matches!(def.kind, DefKind::Const | DefKind::AssocConst) {
                if let Some(ty) = tcx.type_of(d)
                    && !tcx.has_error(ty)
                    && let Some(init) = ast.children(def.node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x)))
                    // (A bare path to another constant says that one's error.)
                    && ast.kind(init) != Kind::PathExpr
                {
                    let t = Target { k: def.krate, f: def.file, init, ty, of: Some((d, tcx.list(Vec::new()))) };
                    out.push(self.const_error(crates, &t, why(), None));
                }
                continue;
            }
            let mut nodes = Vec::new();
            crate::typeck::collect_nodes(ast, def.node, &mut nodes);
            for n in nodes {
                let root = match ast.kind(n) {
                    Kind::ConstBlock => Some(n),
                    Kind::ArrayType | Kind::ArrayRepeat if ast.children(n).len() == 2 => Some(ast.children(n)[1]),
                    _ => None,
                };
                if let Some(init) = root {
                    out.push(self.const_error(crates, &Target { k: def.krate, f: def.file, init, ty: usize_ty, of: None }, why(), None));
                }
            }
        }
        out
    }

    /// Leaves in `tcx` the values of the constant expressions of the crates
    /// `only` that the syntax-tree evaluator works out, for type checking
    /// to compare. (Not of those in generic code.)
    fn record_lengths<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, index: &Index<'s>, target: super::Target, only: &[u32]) {
        let lcx = crate::layout::LayoutCx::new(tcx, r, crates, index, crate::layout::TargetData { ptr_size: target.ptr_size });
        for c in tcx.const_exprs() {
            if let Const::Expr(k, f, n) = tcx.const_of(c)
                && only.contains(&k)
                && !in_generic(r, tcx, crates, k, f, n)
                && let Some(v) = lcx.eval_const(c, &Default::default())
                && v >= 0
            {
                tcx.evaluated.lock().unwrap().insert((k, f, n), v as u128);
            }
        }
    }

    /// The mismatched types that only knowing the constants' values shows:
    /// the bodies of the crates `only` that `res` has are checked again.
    pub fn length_mismatches<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, index: &Index<'s>, res: &TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        // (With something wrong in a constant, a length's value may be
        // too.)
        let broken: FastSet<u32> = r
            .defs
            .iter()
            .filter(|d| only.contains(&d.krate) && matches!(d.kind, DefKind::Const | DefKind::AssocConst) && spoilt(crates, res, d.krate, d.file, d.node))
            .map(|d| d.krate)
            .collect();
        let known: FastSet<u32> = tcx.evaluated.lock().unwrap().keys().map(|x| x.0).collect();
        let only: Vec<u32> = only.iter().copied().filter(|k| known.contains(k) && !broken.contains(k)).collect();
        let only = &only[..];
        if only.is_empty() {
            return Vec::new();
        }
        let owners: Vec<DefId> = res.checked.iter().copied().filter(|d| only.contains(&r.defs[d.0 as usize].krate)).collect();
        let mut again = TypeckResults::empty(crates);
        self.typeck_owners(crates, r, tcx, index, &owners, &mut again);
        let before = self.typeck_diagnostics(crates, res, only);
        let mut found = self.typeck_diagnostics(crates, &again, only);
        found.retain(|d| d.code == Code::E0308 && !before.contains(d));
        found
    }

    /// Lowers what `roots` reach and runs each of `targets`.
    #[allow(clippy::too_many_arguments)]
    fn evaluate<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        res: &mut TypeckResults,
        target: super::Target,
        mut roots: Vec<Item>,
        targets: &[Target],
    ) -> Vec<Result<image::Image, image::Stop>> {
        roots.extend(crate::mono::check_roots(r, tcx));
        let mono = self.collect_const_items(crates, r, tcx, index, res, roots);
        self.lower_with(crates, r, tcx, index, res, &mono, target, targets).1
    }

    /// The file name and first and last lines of the initialiser of `t`.
    fn init_lines(&self, crates: &[ParsedCrate], t: &Target) -> (String, usize, usize) {
        let ast = &crates[t.k as usize].files[t.f as usize].ast;
        let d = self.diagnostic_at(ast, t.init, t.k, ErrorKind::ConstPanic(String::new()));
        let last = ast.node(t.init).end.max(1) - 1;
        let tok = ast.token_origin(last as usize).0;
        let end = self.sources.find(tok).map_or(d.line, |s| s.locate(tok).line);
        (d.file, d.line, end.max(d.line))
    }

    fn const_error(&self, crates: &[ParsedCrate], t: &Target, why: String, panicked: Option<(u64, u32, u32)>) -> Diagnostic {
        let ast = &crates[t.k as usize].files[t.f as usize].ast;
        // (Within parentheses, the value itself: `(i8::MIN - 1,)`.)
        let mut at = t.init;
        while matches!(ast.kind(at), Kind::Paren | Kind::Tuple) && ast.children(at).len() == 1 {
            at = ast.children(at)[0];
        }
        let mut d = self.diagnostic_at(ast, at, t.k, ErrorKind::ConstPanic(why));
        // Where it panicked, if that is within the constant's own text: of
        // a panic in what it calls, the call is where to look.
        let last = ast.node(t.init).end.max(1) - 1;
        let tok = ast.token_origin(last as usize).0;
        let end = self.sources.find(tok).map_or(0, |s| s.locate(tok).line);
        if let Some((file, line, col)) = panicked
            && (d.line..=end).contains(&(line as _))
            && file == crate::hash::fnv(crate::sysroot::remap(&d.file).as_bytes())
        {
            (d.line, d.col) = (line as _, col as _);
        }
        d
    }
}
