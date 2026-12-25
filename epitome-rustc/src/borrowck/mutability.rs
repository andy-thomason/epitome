//! Mutability: what is borrowed with `&mut` or assigned to, and is not
//! mutable (E0596, E0594).
//!
//! rustc's rule for whether a place can change:
//!
//! - a local only if it is declared `mut` (a temporary always is);
//! - a field, an array element: if what it is part of is;
//! - `*r` of a `&mut T`: yes, however `r` is declared (it need not be `mut` to
//!   be written through), but not if `r` itself is reached through a `&`;
//! - `*r` of a `&T` or a `*const T`: never;
//! - `*p` of a `*mut T`: always;
//! - the contents of a `Box`: if the box is.
//!
//! A variable assigned *as a whole* is E0384, which `moves` has: whether it
//! has a value already is what matters there.
//!
//! What a closure has captured is not asked (the graph does not say whether
//! it is changed through), so a closure body is not checked for it.

use crate::error::ErrorKind;
use super::cfg::*;
use super::moves::Raw;
use crate::ast::NodeId;
use crate::hash::{FastMap, FastSet};
use crate::ty::{ClosureId, Mutbl, Pred, Ty, TyCtxt, TyKind};

struct An<'a, 's> {
    cfg: &'a Cfg,
    tcx: &'a TyCtxt<'s>,
    fn_mut: &'a FastSet<ClosureId>,
    /// The body of a closure asked to be `Fn`: it changes nothing it captured.
    shared: bool,
    /// Edition 2021 or later: a closure captures the parts it uses.
    precise: bool,
    out: Vec<Raw>,
}

/// The closures whose bodies change what they captured: `FnMut` (or `FnOnce`),
/// so that calling one needs it to be mutable.
pub fn mutating_closures(cfgs: &[Cfg], tcx: &TyCtxt, precise_of: &dyn Fn(u32) -> bool) -> FastSet<ClosureId> {
    let mut out = FastSet::default();
    let none = FastSet::default();
    // A closure that changes what a `&` reaches (where it captures the parts it
    // uses) is in error already: calling it is not asked to be `mut`.
    let broken = |cfg: &Cfg| {
        let an = An { cfg, tcx, fn_mut: &none, shared: false, precise: precise_of(cfg.krate), out: Vec::new() };
        cfg.reachable().into_iter().any(|b| {
            cfg.blocks[b.0 as usize].stmts.iter().any(|s| match &s.kind {
                StmtKind::Assign(dest, rv) => {
                    (!dest.proj.is_empty() && an.through_shared(dest))
                        || matches!(rv, Rvalue::Ref(Mutbl::Mut, p) | Rvalue::AddrOf(Mutbl::Mut, p) if an.through_shared(p))
                }
                _ => false,
            })
        })
    };
    // (Again for what calls what has just been found.)
    loop {
        let before = out.len();
        for cfg in cfgs {
            let Some(c) = cfg.closure else { continue };
            let in_env = |p: &Place| p.local == Local(1) && matches!(p.proj.first(), Some(Proj::Field(..)));
            let changes = cfg.reachable().into_iter().any(|b| {
                let data = &cfg.blocks[b.0 as usize];
                let calls = matches!(&data.term, Some((Term::Call { func: Callee::Value(Operand::Use(p)), .. }, _))
                    if in_env(p) && matches!(tcx.kind(p.ty), TyKind::Closure(c, _, _) if out.contains(&c)));
                // A captured `&mut` handed on is reborrowed mutably.
                let passes_mut = matches!(&data.term, Some((Term::Call { args, .. }, _))
                    if args.iter().any(|a| matches!(a, Operand::Use(p) if in_env(p) && matches!(tcx.kind(p.ty), TyKind::Ref(Mutbl::Mut, _)))));
                calls
                    || passes_mut
                    || data.stmts.iter().any(|s| match &s.kind {
                        StmtKind::Assign(dest, rv) => {
                            (!dest.proj.is_empty() && in_env(dest)) || matches!(rv, Rvalue::Ref(Mutbl::Mut, p) | Rvalue::AddrOf(Mutbl::Mut, p) if in_env(p))
                        }
                        _ => false,
                    })
            });
            if changes && !broken(cfg) {
                out.insert(c);
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// The closure trait each closure is passed where it is asked for, the one
/// that allows least: 0 `Fn`, 1 `FnMut`, 2 `FnOnce` (and no more).
pub fn asked_kinds(cfgs: &[Cfg], tcx: &TyCtxt) -> FastMap<ClosureId, u8> {
    let mut out: FastMap<ClosureId, u8> = FastMap::default();
    let kind_of = |tr: &crate::ty::TraitRef| ["fn", "fn_mut", "fn_once"].iter().position(|l| tcx.lang.get(l) == Some(&tr.def));
    for cfg in cfgs {
        // A closure that flows into the return place of a fn returning
        // `impl Fn()` or `Box<dyn Fn()>` is asked to be what the bound says.
        let rt = cfg.locals[0].ty;
        let bounds: Vec<crate::ty::TraitRef> = match tcx.kind(rt) {
            TyKind::Opaque(o, _) => tcx.opaque(o).bounds.clone(),
            TyKind::Adt(d, l) if tcx.lang.get("owned_box") == Some(&d) => match tcx.tys(l).first().map(|t| tcx.kind(*t)) {
                Some(TyKind::Dyn(dy)) => tcx.dyn_of(dy).traits.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let mut seeds: Vec<(u32, usize)> = Vec::new();
        if let Some(k) = bounds.iter().filter_map(|t| kind_of(t)).min() {
            seeds.push((0, k));
        }
        // A closure made into a `Box<dyn FnMut()>` (or a reference to a `dyn`) is
        // asked to be what that says.
        for b in cfg.reachable() {
            for s in &cfg.blocks[b.0 as usize].stmts {
                if let StmtKind::Assign(dest, Rvalue::Cast(Operand::Use(_), _)) = &s.kind
                    && dest.proj.is_empty()
                {
                    let dy = match tcx.kind(dest.ty) {
                        TyKind::Adt(d, l) if tcx.lang.get("owned_box") == Some(&d) => tcx.tys(l).first().copied(),
                        TyKind::Ref(_, x) => Some(x),
                        _ => None,
                    };
                    if let Some(dy) = dy
                        && let TyKind::Dyn(dy) = tcx.kind(dy)
                        && let Some(k) = tcx.dyn_of(dy).traits.iter().filter_map(|t| kind_of(t)).min()
                    {
                        seeds.push((dest.local.0, k));
                    }
                }
            }
        }
        for (seed, k) in seeds {
            let mut carry: FastSet<u32> = FastSet::default();
            carry.insert(seed);
            let blocks: Vec<_> = cfg.reachable().into_iter().collect();
            loop {
                let n = carry.len();
                for b in &blocks {
                    let data = &cfg.blocks[b.0 as usize];
                    for s in &data.stmts {
                        let StmtKind::Assign(dest, rv) = &s.kind else { continue };
                        if !carry.contains(&dest.local.0) {
                            continue;
                        }
                        match rv {
                            Rvalue::Use(Operand::Use(p)) | Rvalue::Cast(Operand::Use(p), _) => {
                                carry.insert(p.local.0);
                            }
                            Rvalue::Aggregate(_, os) => {
                                for o in os {
                                    if let Operand::Use(p) = o {
                                        carry.insert(p.local.0);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some((Term::Call { args, dest, .. }, _)) = &data.term
                        && carry.contains(&dest.local.0)
                    {
                        for a in args {
                            if let Operand::Use(p) = a {
                                carry.insert(p.local.0);
                            }
                        }
                    }
                }
                if carry.len() == n {
                    break;
                }
            }
            for b in &blocks {
                for s in &cfg.blocks[b.0 as usize].stmts {
                    if let StmtKind::Assign(dest, Rvalue::Aggregate(AggKind::Closure(c), _)) = &s.kind
                        && carry.contains(&dest.local.0)
                    {
                        let e = out.entry(*c).or_insert(k as u8);
                        *e = (*e).min(k as u8);
                    }
                }
            }
        }
        for b in cfg.reachable() {
            let Some((Term::Call { func: Callee::Fn(d, targs), .. }, _)) = &cfg.blocks[b.0 as usize].term else { continue };
            let params = tcx.all_params(*d);
            for (&p, t) in params.iter().zip(tcx.tys(*targs)) {
                let TyKind::Closure(c, _, _) = tcx.kind(t) else { continue };
                let mut owner = Some(*d);
                while let Some(o) = owner {
                    for pred in &tcx.predicates[o.0 as usize] {
                        let Pred::Trait(s, tr) = pred else { continue };
                        if !matches!(tcx.kind(*s), TyKind::Param(q) if q == p) {
                            continue;
                        }
                        // (An `async` closure is asked by `AsyncFn` and `AsyncFnMut` the same way; `AsyncFnOnce` asks nothing of how it is used.)
                        let Some(k) = ["fn", "fn_mut", "fn_once"].iter().chain(["async_fn", "async_fn_mut"].iter().filter(|_| cfg.async_closures.contains(&c))).position(|l| tcx.lang.get(l) == Some(&tr.def)) else { continue };
                        let k = k % 3;
                        let e = out.entry(c).or_insert(k as u8);
                        *e = (*e).min(k as u8);
                    }
                    owner = tcx.generics[o.0 as usize].parent;
                }
            }
        }
    }
    out
}

/// The mutability errors of a body.
pub fn check(cfg: &Cfg, tcx: &TyCtxt, fn_mut: &FastSet<ClosureId>, asked: &FastMap<ClosureId, u8>, precise: bool) -> Vec<Raw> {
    let shared = cfg.closure.is_some_and(|c| asked.get(&c) == Some(&0));
    let mut an = An { cfg, tcx, fn_mut, shared, precise, out: Vec::new() };
    for b in cfg.reachable() {
        let data = &cfg.blocks[b.0 as usize];
        for s in &data.stmts {
            if let StmtKind::Assign(dest, rv) = &s.kind {
                an.stmt(dest, rv, s.node, s.in_guard);
                // A closure made in a guard that changes a variable the arm's
                // patterns bind borrows it mutably: it is immutable there.
                if s.in_guard
                    && let Rvalue::Aggregate(AggKind::Closure(c), ops) = rv
                    && fn_mut.contains(c)
                    && ops.iter().any(|o| matches!(o, Operand::Use(t) if cfg.blocks.iter().flat_map(|b| b.stmts.iter()).any(|s2| matches!(&s2.kind,
                        StmtKind::Assign(d2, Rvalue::CaptureRef(src)) if d2.local == t.local && !s2.moved && cfg.guard_locals.contains(&src.local)))))
                {
                    an.err(ErrorKind::BorrowAsMutable, s.node);
                }
                // A closure that changes what it captures, made in a body that
                // is asked to be `Fn`, takes it from the environment mutably.
                if an.shared
                    && let Rvalue::Aggregate(AggKind::Closure(c), ops) = rv
                    && an.fn_mut.contains(c)
                    && ops.iter().any(|o| matches!(o, Operand::Use(t) if cfg.blocks.iter().flat_map(|b| b.stmts.iter()).any(|s2| matches!(&s2.kind,
                        StmtKind::Assign(d2, Rvalue::CaptureRef(src)) if d2.local == t.local && src.local == Local(1) && matches!(src.proj.first(), Some(Proj::Field(..)))))))
                {
                    an.err(ErrorKind::BorrowAsMutable, s.node);
                }
            }
        }
        // A closure that changes what it captured, called: it is borrowed
        // mutably to be.
        if let Some((Term::Call { func: Callee::Value(Operand::Use(p)), .. }, node)) = &data.term
            && let TyKind::Closure(c, _, _) = tcx.kind(p.ty)
            && an.fn_mut.contains(&c)
            // (One asked to be `Fn` is wrong inside, not where it is called.)
            && asked.get(&c) != Some(&0)
            && !an.can_change(p)
        {
            an.err(ErrorKind::BorrowAsMutable, p.at.unwrap_or(*node));
        }
    }
    let mut seen = std::collections::HashSet::new();
    an.out.retain(|r| seen.insert((r.kind.to_string(), r.node)));
    // A variable that should have been `mut`, borrowed so more than once, is
    // one error, where it is declared.
    let mut times: FastMap<u32, u32> = FastMap::default();
    for r in &an.out {
        if let Some(l) = r.local {
            *times.entry(l.0).or_default() += 1;
        }
    }
    let mut told = FastSet::default();
    an.out.retain_mut(|r| {
        let Some(l) = r.local.take() else { return true };
        let Some(at) = cfg.locals[l.0 as usize].node.filter(|_| times[&l.0] > 1) else { return true };
        r.node = at;
        told.insert(l.0)
    });
    an.out
}

impl<'a, 's> An<'a, 's> {
    fn pointee(&self, t: Ty) -> Option<Ty> {
        match self.tcx.kind(t) {
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) => Some(x),
            TyKind::Adt(d, l) if self.tcx.lang.get("owned_box") == Some(&d) => self.tcx.tys(l).first().copied(),
            _ => None,
        }
    }

    fn is_box(&self, t: Ty) -> bool {
        matches!(self.tcx.kind(t), TyKind::Adt(d, _) if self.tcx.lang.get("owned_box") == Some(&d))
    }

    /// The type after `projs`, starting from `ty`.
    fn type_after(&self, mut ty: Ty, projs: &[Proj]) -> Ty {
        for pr in projs {
            ty = match pr {
                Proj::Field(_, t) => *t,
                Proj::Deref => self.pointee(ty).unwrap_or(ty),
                Proj::Index(_, e) | Proj::ConstIndex(_, _, e, _) => *e,
                Proj::Subslice(_, _, _, e) => self.tcx.mk(TyKind::Slice(*e)),
                Proj::Downcast(_) => ty,
            };
        }
        ty
    }

    /// Whether what `projs` pick out of a variable of type `ty` (`var_mut`:
    /// declared `mut`, or a temporary) can be changed. `local_ok`: the
    /// variable need not be `mut` (the place is only being written through).
    fn mutable(&self, ty: Ty, var_mut: bool, projs: &[Proj], local_ok: bool) -> bool {
        let Some((last, init)) = projs.split_last() else { return var_mut || local_ok };
        match last {
            Proj::Field(..) | Proj::Downcast(_) | Proj::Index(..) | Proj::ConstIndex(..) | Proj::Subslice(..) => self.mutable(ty, var_mut, init, local_ok),
            Proj::Deref => {
                let base = self.type_after(ty, init);
                match self.tcx.kind(base) {
                    TyKind::Ref(Mutbl::Mut, _) => self.mutable(ty, var_mut, init, true),
                    TyKind::Ref(Mutbl::Not, _) | TyKind::Ptr(Mutbl::Not, _) => false,
                    TyKind::Ptr(Mutbl::Mut, _) => true,
                    _ if self.is_box(base) => self.mutable(ty, var_mut, init, local_ok),
                    // Not known: not an error.
                    _ => true,
                }
            }
        }
    }

    /// What a closure captured is the variable it came from: the first field
    /// of the environment, and (if held by reference) the `*` after it, are
    /// the variable; whether it is `mut` is what it was declared.
    fn can_change(&self, p: &Place) -> bool {
        if self.cfg.closure.is_some()
            && p.local == Local(1)
            && let Some(Proj::Field(i, _)) = p.proj.first()
            && let Some(&(var_mut, by_value, ty)) = self.cfg.upvars.get(*i as usize)
        {
            let rest = if by_value { &p.proj[1..] } else { p.proj.get(2..).unwrap_or(&[]) };
            // (Only what a raw pointer reaches can be changed by an `Fn`.)
            if self.shared {
                return rest.iter().enumerate().any(|(i, x)| *x == Proj::Deref && matches!(self.tcx.kind(self.type_after(ty, &rest[..i])), TyKind::Ptr(Mutbl::Mut, _)));
            }
            return self.mutable(ty, var_mut, rest, false);
        }
        let d = &self.cfg.locals[p.local.0 as usize];
        let var_mut = match d.kind {
            LocalKind::Temp | LocalKind::Return => true,
            LocalKind::Var | LocalKind::Arg | LocalKind::Static => d.mutable,
        };
        // A `&mut` in a static that is not `static mut` is behind a shared
        // path: it cannot be reborrowed to change.
        if d.kind == LocalKind::Static
            && !d.mutable
            && (0..p.proj.len()).any(|i| p.proj[i] == Proj::Deref && matches!(self.tcx.kind(self.type_after(d.ty, &p.proj[..i])), TyKind::Ref(Mutbl::Mut, _)))
        {
            return false;
        }
        self.mutable(d.ty, var_mut, &p.proj, false)
    }

    /// In a closure that captures the parts it uses: a change to what a `&`
    /// reached from a captured variable points to. The closure cannot take
    /// that part mutably, so the error is of the closure, not of the change.
    fn through_shared(&self, p: &Place) -> bool {
        if !self.precise || self.shared || self.cfg.closure.is_none() || p.local != Local(1) {
            return false;
        }
        let Some(Proj::Field(i, _)) = p.proj.first() else { return false };
        let Some(&(_, by_value, ty)) = self.cfg.upvars.get(*i as usize) else { return false };
        let rest = if by_value { &p.proj[1..] } else { p.proj.get(2..).unwrap_or(&[]) };
        rest.iter().enumerate().any(|(k, x)| *x == Proj::Deref && matches!(self.tcx.kind(self.type_after(ty, &rest[..k])), TyKind::Ref(Mutbl::Not, _)))
    }

    fn never_whole(&self, p: &Place, node: NodeId) -> bool {
        // (A union's fields are one: the first field written gives the whole
        // its value, and it is the first only that is the error of `moves`.)
        let mut ty = self.cfg.locals[p.local.0 as usize].ty;
        for pr in &p.proj {
            if matches!(pr, Proj::Field(..)) && matches!(self.tcx.kind(ty), TyKind::Adt(d, _) if self.tcx.adts.get(&d).is_some_and(|a| a.kind == crate::ty::AdtKind::Union)) {
                let first = self.cfg.blocks.iter().flat_map(|b| b.stmts.iter()).find(|s| matches!(&s.kind, StmtKind::Assign(d, _) if d.local == p.local));
                return first.is_some_and(|s| s.node == node);
            }
            ty = self.type_after(ty, std::slice::from_ref(pr));
        }
        self.cfg.locals[p.local.0 as usize].kind == LocalKind::Var
            && !p.proj.is_empty()
            && !p.proj.contains(&Proj::Deref)
            && !self.cfg.blocks.iter().any(|b| {
                b.stmts.iter().any(|s| matches!(&s.kind, StmtKind::Assign(d, _) if d.local == p.local && d.proj.is_empty()))
                    || matches!(&b.term, Some((Term::Call { dest, .. }, _)) if dest.local == p.local && dest.proj.is_empty())
            })
    }

    fn err(&mut self, kind: ErrorKind, node: NodeId) {
        self.out.push(Raw { kind, node, local: None, sub: 0, key: 0, upvar: None });
    }

    fn stmt(&mut self, dest: &Place, rv: &Rvalue, node: NodeId, in_guard: bool) {
        // What the patterns of an arm bind is immutable for its guard.
        if in_guard
            && let Rvalue::Ref(Mutbl::Mut, p) | Rvalue::AddrOf(Mutbl::Mut, p) = rv
            && self.cfg.guard_locals.contains(&p.local)
        {
            self.err(ErrorKind::BorrowAsMutable, p.at.unwrap_or(node));
            return;
        }
        // `&mut p`, `&raw mut p`: p must be able to change.
        if let Rvalue::Ref(Mutbl::Mut, p) | Rvalue::AddrOf(Mutbl::Mut, p) = rv
            // (A `Reborrow` value reborrowed is a `Ref` into a non-reference.)
            && !(matches!(rv, Rvalue::Ref(..)) && !matches!(self.tcx.kind(dest.ty), TyKind::Ref(..)))
            && !self.can_change(p)
        {
            let at = if self.through_shared(p) { self.cfg.node } else { p.at.unwrap_or(node) };
            let d = &self.cfg.locals[p.local.0 as usize];
            let skip = match p.proj.first() {
                Some(Proj::Field(k, _)) if self.cfg.closure.is_some() && p.local == Local(1) => self.cfg.upvars.get(*k as usize).is_some_and(|u| !u.1) as usize,
                _ => 0,
            };
            if (0..p.proj.len()).any(|i| !(skip == 1 && i == 1) && p.proj[i] == Proj::Deref && matches!(self.tcx.kind(self.type_after(d.ty, &p.proj[..i])), TyKind::Ref(Mutbl::Not, _))) {
                self.err(ErrorKind::BorrowBehindShared, at);
            } else {
                self.err(ErrorKind::BorrowAsMutable, at);
            }
            // (The variable's own fault: not what a reference lets through.)
            let d = &self.cfg.locals[p.local.0 as usize];
            if matches!(d.kind, LocalKind::Var | LocalKind::Arg)
                && !d.mutable
                && !p.proj.contains(&Proj::Deref)
                && !(self.cfg.closure.is_some() && p.local == Local(1))
                && let Some(last) = self.out.last_mut()
            {
                last.local = Some(p.local);
            }
        }
        // `p.f = v`, `*r = v`, `a[i] = v`: p must be able to change. (A whole
        // variable is E0384, in `moves`; a whole static is here.)
        let whole_static = dest.proj.is_empty() && self.cfg.locals[dest.local.0 as usize].kind == LocalKind::Static;
        // (Giving a part of a variable that never has a whole value is the
        // error of that, in `moves`.)
        if (!dest.proj.is_empty() || whole_static) && !self.can_change(dest) && !self.never_whole(dest, node) {
            if self.through_shared(dest) {
                self.err(ErrorKind::BorrowAsMutable, self.cfg.node);
            } else {
                self.err(ErrorKind::AssignImmutable, dest.at.unwrap_or(node));
            }
        }
    }
}
