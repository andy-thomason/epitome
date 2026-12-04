//! Compile-time evaluation by running lowered code (`image.rs`): the
//! lengths and const arguments the syntax-tree evaluator (`consteval.rs`)
//! cannot work out, and each constant, to report those that panic or
//! overflow.

use super::{Cx, body, image};
use crate::ast::NodeId;
use crate::borrowck::Diagnostic;
use crate::mono::Item;
use crate::resolve::{DefId, DefKind, Resolver};
use crate::session::{ParsedCrate, Session};
use crate::ty::{Const, Ty, TyCtxt, TyKind, UintTy};
use crate::error::ErrorKind;
use crate::typeck::{Index, TypeckResults};
use epitome_ir::module::Module;

/// An expression to evaluate.
#[derive(Clone, Copy)]
pub(crate) struct Target {
    pub k: u32,
    pub f: u32,
    pub init: NodeId,
    pub ty: Ty,
}

/// Lowers target `e` (the `i`th) and runs it.
pub(super) fn run(cx: &Cx, m: &mut Module, i: usize, e: &Target) -> Result<image::Image, image::Stop> {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let size = cx.layout(e.ty).ok()?.size;
        let i8t = m.types.int(8);
        let array = m.types.array(size, i8t);
        let zero = m.const_zero(array);
        let g = epitome_ir::module::Global::builder(&format!("epitome.const.{i}")).init(zero).build(m);
        let f = body::lower_value_init(cx, m, (e.k, e.f, e.init), e.ty, g, &format!("epitome.const.{i}.init")).ok()?;
        Some(image::run(m, f, g, size))
    }));
    got.ok().flatten().unwrap_or(Err(image::Stop::Unsupported))
}

/// The expression giving constant `d` its value.
fn init_of(r: &Resolver, crates: &[ParsedCrate], d: DefId) -> Option<NodeId> {
    let def = &r.defs[d.0 as usize];
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    ast.children(def.node).iter().rev().copied().find(|&x| super::pat::is_expr(ast.kind(x)))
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
        target: super::Target,
    ) -> Vec<Diagnostic> {
        let last = crates.len() as u32 - 1;
        let usize_ty = tcx.mk(TyKind::Uint(UintTy::Usize));
        let mut diags = Vec::new();
        // Lengths first, in rounds: one may need another.
        let lcx = crate::layout::LayoutCx::new(tcx, r, crates, index, crate::layout::TargetData { ptr_size: target.ptr_size });
        let mut lengths: Vec<Target> = tcx
            .const_exprs()
            .into_iter()
            .filter(|&c| lcx.eval_const(c, &Default::default()).is_none())
            .filter_map(|c| match tcx.const_of(c) {
                Const::Expr(k, f, init) if k == last => Some(Target { k, f, init, ty: usize_ty }),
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
                        let v = img.bytes.iter().rev().fold(0u128, |v, &b| v << 8 | b as u128);
                        tcx.evaluated.lock().unwrap().insert((t.k, t.f, t.init), v);
                    }
                    Err(image::Stop::Panic(why)) => diags.push(self.const_error(crates, &t, why)),
                    Err(image::Stop::Unsupported) => rest.push(t),
                }
            }
            lengths = rest;
            if lengths.len() == before {
                break;
            }
        }
        // Each constant that is not generic.
        let mut consts: Vec<(DefId, Target)> = Vec::new();
        for i in 0..r.defs.len() as u32 {
            let d = DefId(i);
            let def = &r.defs[d.0 as usize];
            if def.krate != last || !matches!(def.kind, DefKind::Const | DefKind::AssocConst) || !tcx.all_params(d).is_empty() {
                continue;
            }
            let Some(init) = init_of(r, crates, d) else { continue };
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            if ast.kind(init) == crate::ast::Kind::Literal {
                continue;
            }
            let Some(ty) = tcx.type_of(d) else { continue };
            if tcx.has_error(ty) {
                continue;
            }
            consts.push((d, Target { k: def.krate, f: def.file, init, ty }));
        }
        if !consts.is_empty() {
            self.typeck_owners(crates, r, tcx, index, &consts.iter().map(|c| c.0).collect::<Vec<_>>(), res);
        }
        if !consts.is_empty() {
            let empty = tcx.list(Vec::new());
            let roots = consts.iter().map(|c| Item::Const(c.0, empty)).collect();
            let targets: Vec<Target> = consts.iter().map(|c| c.1).collect();
            let outcomes = self.evaluate(crates, r, tcx, index, res, target, roots, &targets);
            for (t, o) in targets.iter().zip(outcomes) {
                if let Err(image::Stop::Panic(why)) = o {
                    diags.push(self.const_error(crates, t, why));
                }
            }
        }
        diags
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
        let mono = self.collect_mono_items_lazily(crates, r, tcx, index, res, roots);
        self.lower_with(crates, r, tcx, index, res, &mono, target, targets).1
    }

    fn const_error(&self, crates: &[ParsedCrate], t: &Target, why: String) -> Diagnostic {
        let ast = &crates[t.k as usize].files[t.f as usize].ast;
        self.diagnostic_at(ast, t.init, t.k, ErrorKind::ConstPanic(why))
    }
}
