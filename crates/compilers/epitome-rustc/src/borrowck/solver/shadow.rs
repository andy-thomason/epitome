//! The region solver run beside the loan checker (`EPITOME_REGION_SHADOW=1`;
//! `=2` also prints a line for each body). It builds a `Problem` from a body,
//! solves it, derives the region errors it would report and prints, to
//! stderr, those the checker does not report (`new`) and those the checker
//! reports that it does not (`missing`). It never changes the checker's
//! results: with the variable unset nothing here runs.
//!
//! Rule: constraints and facts may be dropped, never invented. A place or call
//! whose region structure is not known gets no constraints.

use super::{solve, BitSet, Problem, Solution, Universals};
use crate::ast::{Ast, NodeId};
use crate::borrowck::cfg::*;
use crate::borrowck::loans::{desc, Cx, Sym};
use crate::borrowck::moves::Raw;
use crate::error::{Code, ErrorKind};
use crate::hash::FastMap;
use crate::regions::sig::{RArg, RTy, Region};
use crate::session::Session;
use crate::ty::{Mutbl, ParamId, Ty, TyKind};
use crate::typeck::Solver;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::Instant;

/// 0: off; 1: disagreements and a summary; 2: also a line for each body.
pub fn mode() -> u8 {
    static M: OnceLock<u8> = OnceLock::new();
    *M.get_or_init(|| match std::env::var("EPITOME_REGION_SHADOW").as_deref() {
        Ok("1") => 1,
        Ok("2") => 2,
        Ok("3") => 3,
        _ => 0,
    })
}

static BODIES: AtomicU64 = AtomicU64::new(0);
static SKIPPED: AtomicU64 = AtomicU64::new(0);
static NANOS: AtomicU64 = AtomicU64::new(0);
static MAX_PV: AtomicU64 = AtomicU64::new(0);
static MAX_NANOS: AtomicU64 = AtomicU64::new(0);
static EDGES: AtomicU64 = AtomicU64::new(0);
static VARS: AtomicU64 = AtomicU64::new(0);
static POINTS: AtomicU64 = AtomicU64::new(0);
static LOANS: AtomicU64 = AtomicU64::new(0);
static NEW: AtomicU64 = AtomicU64::new(0);
static MISSING: AtomicU64 = AtomicU64::new(0);
static AGREE: AtomicU64 = AtomicU64::new(0);

/// More bits than this (points times variables) and a body is skipped.
const MAX_BITS: u64 = 64 << 20;

const CONFLICTS: &[Code] = &[Code::E0499, Code::E0502, Code::E0503, Code::E0505, Code::E0506];
const REGION_CODES: &[Code] = &[Code::E0499, Code::E0502, Code::E0503, Code::E0505, Code::E0506, Code::E0597, Code::E0716, Code::E0515, Code::E0521];

/// Prints a line to stderr and, if `EPITOME_REGION_SHADOW_LOG` names a file, appends it there
/// (a test run's children do not pass stderr on).
fn emit(line: String) {
    eprintln!("{line}");
    if let Some(f) = std::env::var_os("EPITOME_REGION_SHADOW_LOG")
        && let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(f)
    {
        use std::io::Write;
        let _ = writeln!(h, "{line}");
    }
}

/// Called after the checker has found `old` for `cfg`.
pub fn observe(sess: &Session, ast: &Ast<'_>, cx: &Cx<'_, '_>, cfg: &Cfg, solver: &mut Solver<'_, '_>, old: &[Raw]) {
    if mode() == 0 {
        return;
    }
    let t0 = Instant::now();
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analyze(cx, cfg, solver, &|n| ast.is_original(n), &|n| static_annotation(ast, n))));
    let ns = t0.elapsed().as_nanos() as u64;
    if let Err(e) = &found
        && mode() >= 2
    {
        emit(format!("shadow-panic: {} {:?}", cfg.name, e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))));
    }
    let Ok(Some(a)) = found else {
        SKIPPED.fetch_add(1, Relaxed);
        if mode() >= 2 {
            emit(format!("shadow-body: {} skipped", cfg.name));
        }
        return;
    };
    BODIES.fetch_add(1, Relaxed);
    NANOS.fetch_add(ns, Relaxed);
    MAX_NANOS.fetch_max(ns, Relaxed);
    MAX_PV.fetch_max(a.np as u64 * a.nv as u64, Relaxed);
    EDGES.fetch_add(a.edges as u64, Relaxed);
    VARS.fetch_add(a.nv as u64, Relaxed);
    POINTS.fetch_add(a.np as u64, Relaxed);
    LOANS.fetch_add(a.loans as u64, Relaxed);
    let at = |kind: &ErrorKind, node: NodeId| {
        let d = sess.diagnostic_at(ast, node, cfg.krate, kind.clone());
        (d.code, d.file, d.line)
    };
    let mut old_set: Vec<(Code, String, usize)> = old.iter().filter(|r| r.kind.code().is_some_and(|c| REGION_CODES.contains(&c))).map(|r| at(&r.kind, r.node)).collect();
    let mut new_set: Vec<(Code, String, usize)> = a.errors.iter().map(|(k, n)| at(k, *n)).collect();
    old_set.sort();
    old_set.dedup();
    new_set.sort();
    new_set.dedup();
    for e in &new_set {
        if old_set.contains(e) {
            AGREE.fetch_add(1, Relaxed);
        } else {
            NEW.fetch_add(1, Relaxed);
            emit(format!("shadow: {} {}:{} {} new", cfg.name, e.1, e.2, e.0));
        }
    }
    for e in &old_set {
        if !new_set.contains(e) {
            MISSING.fetch_add(1, Relaxed);
            emit(format!("shadow: {} {}:{} {} missing", cfg.name, e.1, e.2, e.0));
        }
    }
    if mode() >= 2 {
        emit(format!("shadow-body: {} P={} V={} E={} loans={} {}us", cfg.name, a.np, a.nv, a.edges, a.loans, ns / 1000));
    }
}

/// Active mode (default; `EPITOME_REGION_SOLVER=0` turns it off): the solver's E0597 and E0515
/// errors are added to the old checker's in a body where the old checker has none of that code (rustc reports one error per local, a node here is not).
pub fn active() -> bool {
    static M: OnceLock<bool> = OnceLock::new();
    *M.get_or_init(|| std::env::var("EPITOME_REGION_SOLVER").as_deref() != Ok("0"))
}

pub fn active_errors(sess: &Session, ast: &Ast<'_>, cx: &Cx<'_, '_>, cfg: &Cfg, solver: &mut Solver<'_, '_>, old: &[Raw]) -> Vec<Raw> {
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analyze(cx, cfg, solver, &|n| ast.is_original(n), &|n| static_annotation(ast, n))));
    let Ok(Some(a)) = found else { return Vec::new() };
    let at = |kind: &ErrorKind, node: NodeId| {
        let d = sess.diagnostic_at(ast, node, cfg.krate, kind.clone());
        (d.code, d.line)
    };
    let have: Vec<_> = old.iter().map(|r| at(&r.kind, r.node)).collect();
    let mut out: Vec<Raw> = Vec::new();
    // (Return type notation, `T: Trait<method(..): 'static>`, is not read: no conflict errors where it is written.)
    let mut rtn = None;
    for (k, n) in a.errors {
        let (c, l) = at(&k, n);
        if CONFLICTS.contains(&c) && *rtn.get_or_insert_with(|| ast.tokens.windows(5).any(|w| w[0].0 == "(" && w[1].0 == "." && w[2].0 == "." && w[3].0 == ")" && w[4].0 == ":")) {
            continue;
        }
        if !matches!(c, Code::E0597 | Code::E0515 | Code::E0713 | Code::E0521 | Code::E0716 | Code::E0499 | Code::E0502 | Code::E0503 | Code::E0505 | Code::E0506) || have.contains(&(c, l)) || (CONFLICTS.contains(&c) && have.iter().any(|h| CONFLICTS.contains(&h.0) && h.1 == l)) || (c != Code::E0515 && have.iter().any(|h| h.0 == c)) || out.iter().any(|r| at(&r.kind, r.node) == (c, l)) {
            continue;
        }
        out.push(Raw { kind: k, node: n, local: None, sub: 0, key: 0, upvar: None });
    }
    out
}

/// Called once, after the last body.
pub fn finish() {
    if mode() == 0 {
        return;
    }
    emit(format!(
        "shadow-summary: bodies={} skipped={} time={}ms slowest={}ms max_PV={} vars={} points={} edges={} loans={} agree={} new={} missing={}",
        BODIES.load(Relaxed),
        SKIPPED.load(Relaxed),
        NANOS.load(Relaxed) / 1_000_000,
        MAX_NANOS.load(Relaxed) / 1_000_000,
        MAX_PV.load(Relaxed),
        VARS.load(Relaxed),
        POINTS.load(Relaxed),
        EDGES.load(Relaxed),
        LOANS.load(Relaxed),
        AGREE.load(Relaxed),
        NEW.load(Relaxed),
        MISSING.load(Relaxed),
    ));
}

struct Analysis {
    errors: Vec<(ErrorKind, NodeId)>,
    np: usize,
    nv: usize,
    edges: usize,
    loans: usize,
}

/// Where a region of a closure body comes from: its environment (one slot for every capture),
/// slot `j` of parameter `k` (0-based, after the environment), slot `j` of the result, `'static`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Ext {
    Env,
    Par(u32, u32),
    Ret(u32),
    Static,
}

/// What a closure body requires of its regions: `(a, b)` is "what `a` holds outlives `b`" (a flow in
/// the body's constraint graph from `a` to `b`).
pub(crate) struct Summary {
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub pairs: Vec<(Ext, Ext)>,
}

struct LoanF {
    place: Place,
    mutbl: Mutbl,
    vid: u32,
    blk: u32,
    idx: u32,
    node: NodeId,
    /// A closure's capture by reference: it escapes like any loan, but conflicts are the old checker's.
    capture: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Acc {
    Read,
    Move,
    Write,
    Shared,
    Mut,
    // (A two-phase `&mut`: a mutable borrow to a mutable loan, a shared one to a shared loan.)
    Reserve,
}

struct B<'a, 'c, 's> {
    cx: &'a Cx<'c, 's>,
    cfg: &'a Cfg,
    /// Universal regions by name; `'static` is 0.
    uni: FastMap<Region, u32>,
    nu: u32,
    start: Vec<u32>,
    nv: u32,
    edges: Vec<(u32, u32, u32)>,
    /// The point each edge was made at (`u32::MAX`: holds everywhere); the polonius mode reads it.
    edge_pt: Vec<u32>,
    cur: u32,
    base: Vec<u32>,
    np: u32,
    inv: Vec<Vec<bool>>,
    loans: Vec<LoanF>,
    contra: std::cell::RefCell<FastMap<Ty, bool>>,
    /// The body's own signature (its where-clauses are what a call on a type parameter may rely on).
    env: Option<std::rc::Rc<crate::regions::sig::FnRegions>>,
    /// The declared types of some locals (`place_rty`).
    rtys: FastMap<u32, RTy>,
    /// The callee and type arguments of the call being built (for the explicit types the source writes).
    cur_call: Option<(crate::resolve::DefId, crate::ty::List)>,
    /// The explicit type arguments of the current call, lowered: (parameter, written type, its type).
    cur_user: Vec<(ParamId, RTy, Ty)>,
    /// Closure bodies: the slots standing for field `i` of the environment whose slot is `v`
    /// (`(v, i)`): each tied both ways to the environment's one slot (a closure type has one slot
    /// for all its captures).
    envf: std::cell::RefCell<FastMap<(u32, u32), u32>>,
    /// While true, `walk_full` only records the environment fields it meets in `env_pending`.
    env_scan: std::cell::Cell<bool>,
    env_n: std::cell::RefCell<FastMap<u32, u32>>,
    env_pending: std::cell::RefCell<Vec<(u32, u32, u32)>>,
}

impl B<'_, '_, '_> {
    fn fresh(&mut self) -> u32 {
        self.nv += 1;
        self.nv - 1
    }

    fn edge(&mut self, a: u32, b: u32, node: u32) {
        if a != b {
            self.edges.push((a, b, node));
            self.edge_pt.push(self.cur);
        }
    }

    fn point(&self, b: u32, i: u32) -> u32 {
        self.base[b as usize] + i
    }

    fn slots(&self, t: Ty) -> u32 {
        self.cx.slots(t)
    }

    /// The variables of a place: `(first, count)`, if its regions are known.
    fn range(&self, p: &Place) -> Option<(u32, u32)> {
        let walk = self.walk(p)?;
        Some(walk.0)
    }

    /// The flows between the externals of a closure body (see `Summary`).
    fn summary(&self) -> Option<Summary> {
        let cfg = self.cfg;
        let tcx = self.cx.tcx;
        let l1 = cfg.locals.get(1)?;
        let env_v = match tcx.kind(l1.ty) {
            TyKind::Closure(..) => self.start[1],
            TyKind::Ref(_, i) if matches!(tcx.kind(i), TyKind::Closure(..)) => self.start[1] + 1,
            _ => return None,
        };
        let mut label: FastMap<u32, Ext> = FastMap::default();
        label.insert(env_v, Ext::Env);
        // (Every slot of an environment field is tied to the environment's: all are `Env`.)
        for &first in self.envf.borrow().values() {
            let n = self.env_n.borrow().get(&first).copied().unwrap_or(1);
            for k in 0..n {
                label.insert(first + k, Ext::Env);
            }
        }
        let mut params = Vec::new();
        for k in 2..=cfg.arg_count {
            let l = cfg.locals.get(k)?;
            params.push(l.ty);
            for j in 0..self.slots(l.ty) {
                label.insert(self.start[k] + j, Ext::Par(k as u32 - 2, j));
            }
        }
        for j in 0..self.slots(cfg.locals[0].ty) {
            label.insert(self.start[0] + j, Ext::Ret(j));
        }
        if label.len() > 64 {
            return None;
        }
        let mut adj: FastMap<u32, Vec<u32>> = FastMap::default();
        for &(a, b, _) in &self.edges {
            adj.entry(a).or_default().push(b);
        }
        let mut pairs: Vec<(Ext, Ext)> = Vec::new();
        let mut srcs: FastMap<Ext, Vec<u32>> = FastMap::default();
        for (&v, &e) in &label {
            srcs.entry(e).or_default().push(v);
        }
        for (x, vs) in srcs {
            let mut seen: std::collections::HashSet<u32> = vs.iter().copied().collect();
            let mut work = vs;
            while let Some(v) = work.pop() {
                for &w in adj.get(&v).map(|v| &v[..]).unwrap_or(&[]) {
                    if w == 0 {
                        pairs.push((x, Ext::Static));
                    } else if w < self.nu {
                        continue;
                    } else if let Some(&y) = label.get(&w) {
                        if y != x {
                            pairs.push((x, y));
                        }
                    } else if seen.insert(w) {
                        work.push(w);
                    }
                }
            }
        }
        pairs.sort_by_key(|p| format!("{p:?}"));
        pairs.dedup();
        Some(Summary { params, ret: cfg.locals[0].ty, pairs })
    }

    /// A closure passed to a callee for a parameter `F: Fn*(A..) -> R`: what its body requires, in the
    /// callee's regions.
    fn apply_closure_args(
        &mut self,
        sig: &crate::regions::sig::FnRegions,
        args: &[Operand],
        m: &mut FastMap<Region, u32>,
        pm: &mut FastMap<(ParamId, u32), u32>,
        node: u32,
    ) {
        use crate::regions::sig::RBound;
        for (a_idx, a) in args.iter().enumerate() {
            let Operand::Use(p) = a else { continue };
            let TyKind::Closure(c, _, _) = self.cx.tcx.kind(p.ty) else { continue };
            let Some(sm) = self.cx.exports.borrow().get(&c).cloned() else { continue };
            let Some((_, (s, 1))) = self.operand(a) else { continue };
            let Some(inp) = sig.inputs.get(a_idx) else { continue };
            let bounds: Vec<&RBound> = match inp {
                RTy::Param(q) => sig.bounds.iter().filter(|(t, _)| matches!(t, RTy::Param(x) if x == q)).map(|(_, b)| b).collect(),
                RTy::Opaque(_, bs) => bs.iter().collect(),
                _ => continue,
            };
            let Some(bd) = bounds.into_iter().find(|b| matches!(&*self.cx.r.defs[b.trait_def.0 as usize].name, "Fn" | "FnMut" | "FnOnce")) else { continue };
            let Some(RArg::Ty(RTy::Tuple(ins))) = bd.args.first() else { continue };
            if ins.len() != sm.params.len() {
                continue;
            }
            let mut vm: FastMap<Ext, u32> = FastMap::default();
            vm.insert(Ext::Env, s);
            vm.insert(Ext::Static, 0);
            let mut put = |this: &mut Self, vm: &mut FastMap<Ext, u32>, rt: &RTy, ty: Ty, mk: &dyn Fn(u32) -> Ext| {
                let mut d = Vec::new();
                desc(this.cx, rt, ty, &mut d);
                if d.len() != this.cx.slots(ty) as usize {
                    return;
                }
                for (j, sy) in d.iter().enumerate() {
                    let [y] = &sy[..] else { continue };
                    let v = match y {
                        Sym::Reg(Region::Bound(_)) | Sym::Reg(Region::Unknown) | Sym::ParAny(_) => continue,
                        Sym::Reg(Region::Static) => 0,
                        Sym::Reg(r) => match m.get(r) {
                            Some(&v) => v,
                            None => {
                                let v = this.fresh();
                                m.insert(*r, v);
                                v
                            }
                        },
                        Sym::Par(q, jj) => match pm.get(&(*q, *jj)) {
                            Some(&v) => v,
                            None => {
                                let v = this.fresh();
                                pm.insert((*q, *jj), v);
                                v
                            }
                        },
                    };
                    vm.insert(mk(j as u32), v);
                }
            };
            for (k, (it, pty)) in ins.iter().zip(&sm.params).enumerate() {
                put(self, &mut vm, it, *pty, &|j| Ext::Par(k as u32, j));
            }
            if let Some((_, out)) = bd.assoc.iter().find(|(n, _)| n == "Output") {
                put(self, &mut vm, out, sm.ret, &|j| Ext::Ret(j));
            }
            for &(x, y) in &sm.pairs {
                if let (Some(&vx), Some(&vy)) = (vm.get(&x), vm.get(&y)) {
                    self.edge(vx, vy, node);
                }
            }
        }
    }

    /// A direct call of a closure value: what flows from its parameters and captures into its
    /// environment and result (a parameter's region is the call's own: nothing is said between two).
    fn apply_closure_call(&mut self, o: &Operand, args: &[Operand], dest: &Place, node: u32) {
        let Operand::Use(p) = o else { return };
        let TyKind::Closure(c, _, _) = self.cx.tcx.kind(p.ty) else { return };
        let Some(sm) = self.cx.exports.borrow().get(&c).cloned() else { return };
        if sm.params.len() != args.len() {
            return;
        }
        let Some((_, (s, 1))) = self.operand(o) else { return };
        let mut vm: FastMap<Ext, u32> = FastMap::default();
        vm.insert(Ext::Env, s);
        vm.insert(Ext::Static, 0);
        for (k, a) in args.iter().enumerate() {
            if let Some((_, (st, n))) = self.operand(a)
                && n == self.slots(sm.params[k])
            {
                for j in 0..n {
                    vm.insert(Ext::Par(k as u32, j), st + j);
                }
            }
        }
        if let Some((st, n)) = self.range(dest)
            && n == self.slots(sm.ret)
        {
            for j in 0..n {
                vm.insert(Ext::Ret(j), st + j);
            }
        }
        for &(x, y) in &sm.pairs {
            // (A closure's parameter region is not known to the caller: only what flows out of it.)
            if matches!(y, Ext::Par(..)) {
                continue;
            }
            if let (Some(&vx), Some(&vy)) = (vm.get(&x), vm.get(&y)) {
                self.edge(vx, vy, node);
            }
        }
    }

    /// Closure bodies: give each environment field a block of slots tied to the environment's slot.
    fn build_env_fields(&mut self, order: &[crate::borrowck::cfg::Block]) {
        let cfg = self.cfg;
        self.env_scan.set(true);
        {
            let mut see = |p: &Place| {
                if p.proj.iter().any(|x| matches!(x, Proj::Field(..))) {
                    let _ = self.walk_full(p);
                }
            };
            let mut op = |o: &Operand, see: &mut dyn FnMut(&Place)| {
                if let Operand::Use(p) = o {
                    see(p)
                }
            };
            for blk in order {
                let data = &cfg.blocks[blk.0 as usize];
                for st in &data.stmts {
                    match &st.kind {
                        StmtKind::Assign(d, rv) => {
                            see(d);
                            match rv {
                                Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => op(o, &mut see),
                                Rvalue::Binary(_, a, b) => {
                                    op(a, &mut see);
                                    op(b, &mut see)
                                }
                                Rvalue::Aggregate(_, os) => os.iter().for_each(|o| op(o, &mut see)),
                                Rvalue::Ref(_, p) | Rvalue::AddrOf(_, p) | Rvalue::CaptureRef(p) | Rvalue::Discriminant(p) | Rvalue::Len(p) => see(p),
                            }
                        }
                        StmtKind::Drop(p) | StmtKind::MaybeInit(p) => see(p),
                        _ => {}
                    }
                }
                match &data.term {
                    Some((Term::Switch { discr, .. }, _)) => op(discr, &mut see),
                    Some((Term::Call { func, args, dest, .. }, _)) => {
                        if let Callee::Value(o) = func {
                            op(o, &mut see);
                        }
                        args.iter().for_each(|o| op(o, &mut see));
                        see(dest);
                    }
                    _ => {}
                }
            }
        }
        self.env_scan.set(false);
        let mut pending = std::mem::take(&mut *self.env_pending.borrow_mut());
        pending.sort_unstable();
        pending.dedup();
        for (v, i, n) in pending {
            let first = self.nv;
            self.nv += n;
            for k in 0..n {
                self.edge(v, first + k, 0);
                self.edge(first + k, v, 0);
            }
            self.envf.borrow_mut().insert((v, i), first);
            self.env_n.borrow_mut().insert(first, n);
        }
    }

    /// The range of the place, and the range of each reference it goes through.
    fn walk(&self, p: &Place) -> Option<((u32, u32), Vec<(Option<u32>, Mutbl)>)> {
        let (c, refs) = self.walk_full(p)?;
        Some((c?, refs))
    }

    /// Like `walk`, but the references gone through are returned even where the slots of the end are not known.
    fn walk_full(&self, p: &Place) -> Option<(Option<(u32, u32)>, Vec<(Option<u32>, Mutbl)>)> {
        let cx = self.cx;
        let mut t = self.cfg.locals[p.local.0 as usize].ty;
        if self.contravariant(t) {
            return None;
        }
        let mut cur = Some((self.start[p.local.0 as usize], self.slots(t)));
        let mut refs = Vec::new();
        let mut variant = 0u32;
        for pr in &p.proj {
            match pr {
                Proj::Deref => match cx.tcx.kind(t) {
                    TyKind::Ref(m, i) => {
                        refs.push((cur.map(|c| c.0), m));
                        cur = cur.map(|c| (c.0 + 1, self.slots(i)));
                    }
                    TyKind::Ptr(..) => cur = None,
                    _ if cx.is_box(t) => {
                        let i = cx.after(t, pr);
                        cur = cur.filter(|c| c.1 == self.slots(i));
                    }
                    _ => cur = None,
                },
                Proj::Downcast(v) => variant = *v,
                Proj::Field(_, f) => {
                    cur = match (cur, cx.tcx.kind(t)) {
                        (_, _) if self.slots(*f) == 0 => cur.map(|c| (c.0, 0)),
                        (Some(c), TyKind::Adt(d, args)) if !cx.is_box(t) => {
                            let Proj::Field(i, _) = pr else { unreachable!() };
                            let m = self.field_map(d, args, variant, *i, *f, c.1);
                            contiguous(&m).map(|first| (c.0 + first, m.len() as u32))
                        }
                        (Some(c), TyKind::Closure(..)) if c.1 == 1 => {
                            let Proj::Field(i, _) = pr else { unreachable!() };
                            let n = self.slots(*f);
                            if self.env_scan.get() {
                                self.env_pending.borrow_mut().push((c.0, *i, n));
                                None
                            } else {
                                self.envf.borrow().get(&(c.0, *i)).map(|&s| (s, n))
                            }
                        }
                        (Some(c), TyKind::Tuple(l)) => {
                            let Proj::Field(i, _) = pr else { unreachable!() };
                            let tys = cx.tcx.tys(l);
                            let off: u32 = tys.iter().take(*i as usize).map(|x| self.slots(*x)).sum();
                            Some((c.0 + off, self.slots(*f)))
                        }
                        _ => None,
                    }
                }
                Proj::Index(_, e) | Proj::ConstIndex(_, _, e, _) | Proj::Subslice(_, _, _, e) => {
                    cur = cur.map(|c| (c.0, self.slots(*e)));
                }
            }
            t = cx.after(t, pr);
        }
        let c = cur.filter(|c| c.1 == self.slots(p.ty));
        Some((c, refs))
    }

    /// The slots of field `i` of variant `v` of an ADT value (`n` slots), relative to the value's first slot.
    fn field_map(&self, d: crate::resolve::DefId, args: crate::ty::List, v: u32, i: u32, fty: Ty, n: u32) -> Vec<u32> {
        let cx = self.cx;
        let want = self.slots(fty) as usize;
        let none = vec![u32::MAX; want];
        if cx.tcx.lang.get("owned_box") == Some(&d) || cx.r.defs[d.0 as usize].kind == crate::resolve::DefKind::Union {
            return none;
        }
        let Some(fields) = cx.adt_fields(d) else { return none };
        let Some(rty) = fields.get(v as usize).and_then(|f| f.get(i as usize)) else { return none };
        let targs = cx.tcx.tys(args);
        let mut ds = Vec::new();
        desc(cx, rty, fty, &mut ds);
        if ds.len() != want {
            return none;
        }
        let nl = cx.lifetimes(d);
        let mut starts = Vec::new();
        let mut at = nl;
        for &a in &targs {
            starts.push(at);
            at += cx.slots(a);
        }
        if at != n {
            return none;
        }
        ds.into_iter()
            .map(|syms| match syms.first() {
                Some(Sym::Reg(Region::Param(k))) if syms.len() == 1 && *k < nl => *k,
                Some(Sym::Par(p, k)) if syms.len() == 1 => {
                    let ai = cx.tcx.params[p.0 as usize].index as usize;
                    match starts.get(ai) {
                        Some(s) if s + k < n => s + k,
                        _ => u32::MAX,
                    }
                }
                _ => u32::MAX,
            })
            .collect()
    }

    /// Whether a type has a contravariant argument somewhere (not modelled: it is left unconstrained).
    fn contravariant(&self, t: Ty) -> bool {
        if let Some(&c) = self.contra.borrow().get(&t) {
            return c;
        }
        let tcx = self.cx.tcx;
        let c = match tcx.kind(t) {
            TyKind::Ref(_, i) | TyKind::Array(i, _) | TyKind::Slice(i) | TyKind::Ptr(_, i) => self.contravariant(i),
            TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| self.contravariant(x)),
            TyKind::Adt(d, args) => {
                self.cx.var.of(d).is_some_and(|ps| ps.iter().any(|p| p.variance == crate::regions::variance::Variance::Contra)) || tcx.tys(args).into_iter().any(|x| self.contravariant(x))
            }
            _ => false,
        };
        self.contra.borrow_mut().insert(t, c);
        c
    }

    fn inv_at(&self, local: u32, vid: u32) -> bool {
        let s = self.start[local as usize];
        vid >= s && self.inv[local as usize].get((vid - s) as usize).copied().unwrap_or(false)
    }

    /// A value in `src` is assigned to `dst`.
    fn relate(&mut self, src: (u32, u32), dst: (u32, u32), dst_local: u32, node: u32) {
        if src.1 != dst.1 {
            return;
        }
        for k in 0..src.1 {
            self.edge(src.0 + k, dst.0 + k, node);
            if self.inv_at(dst_local, dst.0 + k) {
                self.edge(dst.0 + k, src.0 + k, node);
            }
        }
    }

    fn operand(&self, o: &Operand) -> Option<(Place, (u32, u32))> {
        match o {
            Operand::Use(p) => self.range(p).map(|r| (p.clone(), r)),
            Operand::Const(..) => None,
        }
    }

    fn assign(&mut self, d: &Place, rv: &Rvalue, st: &Stmt, b: u32, i: u32) {
        let node = st.node.0;
        let Some(dr) = self.range(d) else {
            if let Rvalue::Ref(m, p) = rv {
                self.add_loan(*m, p, st, b, i, None);
            }
            return;
        };
        let dl = d.local.0;
        match rv {
            Rvalue::Use(o) | Rvalue::Cast(o, _) => {
                if let Some((_, r)) = self.operand(o) {
                    self.relate(r, dr, dl, node);
                }
            }
            Rvalue::Ref(m, p) => {
                self.add_loan(*m, p, st, b, i, Some((dr, dl)));
            }

            Rvalue::Aggregate(AggKind::Tuple, ops) => {
                let mut off = 0;
                let mut rs = Vec::new();
                for o in ops {
                    let n = match o {
                        Operand::Use(p) => self.slots(p.ty),
                        Operand::Const(_, t) => self.slots(*t),
                    };
                    rs.push((self.operand(o), off, n));
                    off += n;
                }
                if off == dr.1 {
                    for (r, off, n) in rs {
                        if let Some((_, r)) = r {
                            self.relate(r, (dr.0 + off, n), dl, node);
                        }
                    }
                }
            }
            Rvalue::Aggregate(AggKind::Adt(d, v, args), ops) => {
                for (fi, o) in ops.iter().enumerate() {
                    let Some((p, r)) = self.operand(o) else { continue };
                    let m = self.field_map(*d, *args, *v, fi as u32, p.ty, dr.1);
                    if m.len() != r.1 as usize {
                        continue;
                    }
                    for (k, &t) in m.iter().enumerate() {
                        if t != u32::MAX {
                            self.relate((r.0 + k as u32, 1), (dr.0 + t, 1), dl, node);
                        }
                    }
                }
            }
            // A closure value has one slot, which holds what all its captures hold.
            Rvalue::Aggregate(AggKind::Closure(_), ops) if dr.1 == 1 => {
                for o in ops {
                    if let Some((_, r)) = self.operand(o) {
                        for k in 0..r.1 {
                            self.edge(r.0 + k, dr.0, node);
                        }
                    }
                }
            }
            Rvalue::Aggregate(AggKind::Array, ops) => {
                for o in ops {
                    if let Some((_, r)) = self.operand(o) {
                        self.relate(r, dr, dl, node);
                    }
                }
            }
            Rvalue::Repeat(o, _) => {
                if let Some((_, r)) = self.operand(o) {
                    self.relate(r, dr, dl, node);
                }
            }
            _ => {}
        }
    }

    fn add_loan(&mut self, m: Mutbl, p: &Place, st: &Stmt, b: u32, i: u32, dst: Option<((u32, u32), u32)>) {
        let r = self.fresh();
        let node = st.node.0;
        let id = self.loans.len();
        self.loans.push(LoanF { place: p.clone(), mutbl: m, vid: r, blk: b, idx: i, node: p.at.unwrap_or(st.node), capture: false });
        let _ = id;
        let Some((dr, dl)) = dst else { return };
        if dr.1 == 0 || !matches!(self.cx.tcx.kind(self.cfg.locals[dl as usize].ty), _) {
            return;
        }
        self.edge(r, dr.0, node);
        if let Some((pr, refs)) = self.walk_full(p) {
            // The reborrow: each reference gone through outlives the new one, up to a shared one.
            for (v, mm) in refs.iter().rev() {
                if let Some(v) = v {
                    self.edge(*v, r, node);
                }
                if *mm == Mutbl::Not || v.is_none() {
                    break;
                }
            }
            if let Some(pr) = pr
                && pr.1 + 1 == dr.1
            {
                self.relate(pr, (dr.0 + 1, pr.1), dl, node);
            }
        }
    }

    /// The explicit type arguments the source writes at the call `node` of `d`, lowered, for those that
    /// name `'static` or a lifetime of the function.
    fn user_types(&self, node: u32, d: crate::resolve::DefId, targs: crate::ty::List) -> Vec<(ParamId, RTy, Ty)> {
        use crate::ast::Kind;
        let cx = self.cx;
        let cfg = self.cfg;
        if cfg.closure.is_some() {
            return Vec::new();
        }
        let ast = &cx.crates[cfg.krate as usize].files[cfg.file as usize].ast;
        let at = cfg.call_paths.iter().find(|x| x.0.0 == node).map_or(NodeId(node), |x| x.1);
        let path = match ast.kind(at) {
            Kind::Call => ast.children(at).first().filter(|&&c| ast.kind(c) == Kind::PathExpr).and_then(|&c| ast.child(c, Kind::Path)),
            Kind::PathExpr | Kind::StructExpr => ast.child(at, Kind::Path),
            _ => None,
        };
        let seg = match ast.kind(at) {
            Kind::MethodCall => ast.child(at, Kind::Segment),
            _ => path.and_then(|p| ast.children(p).iter().rev().copied().find(|&s| ast.kind(s) == Kind::Segment)),
        };
        if seg.is_some_and(|s| ast.children(s).first().is_some_and(|&n| ast.token(n).0 == "Self")) {
            return Vec::new();
        }
        let mut pairs: Vec<(ParamId, NodeId)> = Vec::new();
        let tys = cx.tcx.tys(targs);
        let Some(gs) = cx.tcx.generics.get(d.0 as usize) else { return Vec::new() };
        if let Some(p) = path
            && let Some(q) = ast.children(p).iter().copied().find(|&s| ast.kind(s) == Kind::QSelf)
            && let Some(parent) = gs.parent
            && cx.r.defs[parent.0 as usize].kind == crate::resolve::DefKind::Trait
            && let Some(pg) = cx.tcx.generics.get(parent.0 as usize)
        {
            let kids = ast.children(q).to_vec();
            let mut own = pg.own.iter().copied().filter(|p| !cx.tcx.params[p.0 as usize].is_const);
            if let Some(selfp) = own.next()
                && cx.tcx.params[selfp.0 as usize].name == "Self"
                && let Some(&sn) = kids.first()
            {
                pairs.push((selfp, sn));
                let written: Vec<NodeId> = kids
                    .get(1)
                    .and_then(|&tr| ast.child(tr, Kind::Path))
                    .and_then(|p| ast.children(p).iter().rev().copied().find(|&s| ast.kind(s) == Kind::Segment))
                    .and_then(|s| ast.child(s, Kind::GenericArgs))
                    .map(|g| ast.children(g).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::AssocConstraint)).collect())
                    .unwrap_or_default();
                pairs.extend(own.zip(written));
            }
        }
        if let Some(g) = seg.and_then(|s| ast.child(s, Kind::GenericArgs)) {
            let given: Vec<NodeId> = ast.children(g).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Lifetime | Kind::AssocConstraint)).collect();
            for (&pid, &n) in gs.own.iter().zip(&given) {
                if !cx.tcx.params[pid.0 as usize].is_const {
                    pairs.push((pid, n));
                }
            }
        }
        let mut out = Vec::new();
        for (pid, n) in pairs {
            let Some(&t) = tys.get(cx.tcx.params[pid.0 as usize].index as usize) else { continue };
            if !crate::ty::lower::is_type(ast.kind(n)) {
                continue;
            }
            let Some(rty) = crate::regions::sig::annot_ty(cx.crates, cx.r, cx.tcx, cfg.owner, cfg.krate as usize, cfg.file as usize, n) else { continue };
            let mut rs = Vec::new();
            rty.regions(&mut rs);
            if rs.iter().any(|r| matches!(r, Region::Static | Region::Param(_))) {
                out.push((pid, rty, t));
            }
        }
        out
    }

    fn call(&mut self, def: crate::resolve::DefId, args: &[Operand], dest: &Place, node: u32) {
        let sig = self.cx.sig(def);
        self.call_sig(Some(def), sig, args, dest, node)
    }

    /// The declared type (with regions) of the value in a place, where it is known: a parameter,
    /// a static, or what a once-assigned temporary copies or reborrows from those.
    fn place_rty(&self, p: &Place) -> Option<RTy> {
        let mut t = self.rtys.get(&p.local.0)?.clone();
        for pr in &p.proj {
            if !matches!(pr, crate::borrowck::cfg::Proj::Deref) {
                return None;
            }
            t = match t {
                RTy::Ref(_, _, i) => *i,
                _ => return None,
            };
        }
        Some(t)
    }

    /// The signature a callable type declares: `fn(&'a u8)`, `dyn Fn(&'static u8)`, `F: Fn(&'a T)`.
    fn callable_sig(&self, t: &RTy, dyn_only: bool) -> Option<std::rc::Rc<crate::regions::sig::FnRegions>> {
        use crate::regions::sig::{FnRegions, RBound};
        let mut t = t;
        while let RTy::Ref(_, _, i) = t {
            t = i;
        }
        let from_bound = |b: &RBound| -> Option<FnRegions> {
            if !matches!(&*self.cx.r.defs[b.trait_def.0 as usize].name, "Fn" | "FnMut" | "FnOnce") {
                return None;
            }
            let Some(RArg::Ty(RTy::Tuple(ins))) = b.args.first() else { return None };
            let out = b.assoc.iter().find(|(n, _)| n == "Output").map(|(_, t)| t.clone()).unwrap_or(RTy::Plain);
            Some(FnRegions { inputs: ins.clone(), output: out, bound: 64, ..Default::default() })
        };
        let sig = match t {
            RTy::Dyn(_, bs) => bs.iter().find_map(from_bound)?,
            _ if dyn_only => return None,
            RTy::FnPtr(_, ins, out) => FnRegions { inputs: ins.clone(), output: (**out).clone(), bound: 64, ..Default::default() },
            RTy::Param(q) => self.env.as_ref()?.bounds.iter().filter(|(s, _)| matches!(s, RTy::Param(x) if x == q)).find_map(|(_, b)| from_bound(b))?,
            _ => return None,
        };
        Some(std::rc::Rc::new(sig))
    }

    /// The signature of a callee that is a value (`f(x)` with `f: &dyn Fn(&'static u8)`, a `fn`
    /// pointer, `F: Fn(&'a T)`), where the declared type of the value is known.
    fn value_sig(&self, o: &Operand) -> Option<std::rc::Rc<crate::regions::sig::FnRegions>> {
        let p = match o {
            Operand::Use(p) => p,
            Operand::Const(text, _) => {
                // (A constant named by text: only if every use of the text names one item.)
                let mut ds = self.cfg.const_defs.iter().filter(|(t, _)| t == text).map(|(_, d)| *d);
                let d = ds.next()?;
                if ds.any(|x| x != d) {
                    return None;
                }
                let t = crate::regions::sig::item_ty(self.cx.crates, self.cx.r, self.cx.tcx, d)?;
                return self.callable_sig(&t, false);
            }
        };
        self.callable_sig(&self.place_rty(p)?, false)
    }

    /// `Fn::call(&*f, (args,))` with `f: dyn Fn(..)` of known declared type: the signature as the
    /// call of a value (the arguments are one tuple).
    fn dyn_call_sig(&self, def: crate::resolve::DefId, args: &[Operand]) -> Option<std::rc::Rc<crate::regions::sig::FnRegions>> {
        let tr = crate::mono::trait_of(self.cx.r, def)?;
        if !matches!(&*self.cx.r.defs[tr.0 as usize].name, "Fn" | "FnMut" | "FnOnce") || args.len() != 2 {
            return None;
        }
        let Operand::Use(p) = &args[0] else { return None };
        let sg = self.callable_sig(&self.place_rty(p)?, true)?;
        let mut sg = (*sg).clone();
        sg.inputs = vec![RTy::Plain, RTy::Tuple(std::mem::take(&mut sg.inputs))];
        Some(std::rc::Rc::new(sg))
    }

    /// Fill `rtys` (see `place_rty`).
    fn build_rtys(&mut self, order: &[crate::borrowck::cfg::Block]) {
        let cfg = self.cfg;
        let mut assigned = vec![0u32; cfg.locals.len()];
        for blk in order {
            let data = &cfg.blocks[blk.0 as usize];
            for st in &data.stmts {
                match &st.kind {
                    StmtKind::Assign(d, _) | StmtKind::MaybeInit(d) if d.proj.is_empty() => assigned[d.local.0 as usize] += 1,
                    _ => {}
                }
            }
            if let Some((Term::Call { dest, .. }, _)) = &data.term
                && dest.proj.is_empty()
            {
                assigned[dest.local.0 as usize] += 1;
            }
        }
        if cfg.closure.is_none()
            && let Some(sg) = self.env.clone()
            && sg.inputs.len() == cfg.arg_count
        {
            for k in 1..=cfg.arg_count {
                if assigned[k] == 0 {
                    self.rtys.insert(k as u32, sg.inputs[k - 1].clone());
                }
            }
        }
        for &(l, d) in &cfg.static_defs {
            if assigned[l.0 as usize] <= 1
                && let Some(t) = crate::regions::sig::item_ty(self.cx.crates, self.cx.r, self.cx.tcx, d)
            {
                self.rtys.insert(l.0, t);
            }
        }
        for _ in 0..2 {
            for blk in order {
                for st in &cfg.blocks[blk.0 as usize].stmts {
                    let StmtKind::Assign(d, rv) = &st.kind else { continue };
                    if !d.proj.is_empty() || assigned[d.local.0 as usize] != 1 || self.rtys.contains_key(&d.local.0) {
                        continue;
                    }
                    let t = match rv {
                        Rvalue::Use(Operand::Use(p)) => self.place_rty(p),
                        Rvalue::Ref(m, p) => self.place_rty(p).map(|t| RTy::Ref(Region::Unknown, *m, Box::new(t))),
                        _ => None,
                    };
                    if let Some(t) = t {
                        self.rtys.insert(d.local.0, t);
                    }
                }
            }
        }
    }

    fn call_sig(&mut self, def: Option<crate::resolve::DefId>, sig: Option<std::rc::Rc<crate::regions::sig::FnRegions>>, args: &[Operand], dest: &Place, node: u32) {
        let name = |s: &Self| def.map_or("<value>".to_string(), |def| s.cx.r.defs[def.0 as usize].name.to_string());
        let Some(sig) = sig else {
            if mode() >= 3 {
                emit(format!("skip: no-sig {}", name(self)));
            }
            return;
        };
        if sig.inputs.len() != args.len() {
            if mode() >= 3 {
                emit(format!("skip: arity {}", name(self)));
            }
            return;
        }
        let mut m: FastMap<Region, u32> = FastMap::default();
        let mut pm: FastMap<(ParamId, u32), u32> = FastMap::default();
        let get = |s: &mut Self, m: &mut FastMap<Region, u32>, r: Region| -> u32 {
            match r {
                Region::Static => 0,
                Region::Unknown => s.fresh(),
                r => *m.entry(r).or_insert_with(|| s.fresh()),
            }
        };
        // The vid of a signature symbol: a region, or slot `j` of the type given for a parameter.
        let symv = |s: &mut Self, m: &mut FastMap<Region, u32>, pm: &mut FastMap<(ParamId, u32), u32>, y: &Sym| -> Option<u32> {
            match y {
                Sym::Reg(r) => Some(get(s, m, *r)),
                Sym::Par(p, j) => Some(*pm.entry((*p, *j)).or_insert_with(|| s.fresh())),
                Sym::ParAny(_) => None,
            }
        };
        let mut inv_pm: Vec<(u32, Sym)> = Vec::new();
        let late = def.is_some_and(|d| self.cx.crates[self.cx.r.defs[d.0 as usize].krate as usize].edition >= crate::lexer::Edition::E2024) || matches!(sig.output, RTy::Proj(_));
        for (a, inp) in args.iter().zip(sig.inputs.iter()) {
            let Some((p, (s, len))) = self.operand(a) else { continue };
            let mut d = Vec::new();
            desc(self.cx, inp, p.ty, &mut d);
            if d.len() != len as usize {
                if mode() >= 3 {
                    emit(format!("skip: arg-slots {} {:?} d={} len={}", name(self), inp, d.len(), len));
                }
                continue;
            }
            let mut inv = Vec::new();
            inv_slots(self.cx, p.ty, false, &mut inv);
            for k in 0..len {
                if let [y] = &d[k as usize][..] {
                    let Some(rv) = symv(self, &mut m, &mut pm, y) else { continue };
                    self.edge(s + k, rv, node);
                    if inv.get(k as usize).copied().unwrap_or(false) || self.inv_at(p.local.0, s + k) {
                        self.edge(rv, s + k, node);
                        // (Before edition 2024 an `impl Trait` captures only the lifetimes it names.)
                        if matches!(y, Sym::Par(..)) || (matches!(y, Sym::Reg(_)) && late) {
                            inv_pm.push((rv, y.clone()));
                        }
                    }
                }
            }
        }
        self.apply_closure_args(&sig, args, &mut m, &mut pm, node);
        // The types the source writes for the callee's parameters (`f::<&'static u32>`, `<&'a T as Tr>::f`, `dyn Any + 'static`).
        if def.is_some() && self.cur_call.is_some_and(|c| Some(c.0) == def) {
            for (pid, rty, ty) in self.cur_user.clone() {
                let mut d = Vec::new();
                desc(self.cx, &rty, ty, &mut d);
                if d.len() != self.cx.slots(ty) as usize {
                    continue;
                }
                for (j, sy) in d.iter().enumerate() {
                    if let [Sym::Reg(r @ (Region::Static | Region::Param(_)))] = sy[..]
                        && let Some(&u) = self.uni.get(&r)
                    {
                        let v = *pm.entry((pid, j as u32)).or_insert_with(|| self.fresh());
                        self.edge(u, v, node);
                        self.edge(v, u, node);
                    }
                }
            }
        }
        // `T: 'r` for a type parameter: every region of the type given for `T` outlives `'r`.
        for (t, r) in &sig.ty_outlives {
            if let RTy::Param(p) = t
                && !matches!(r, Region::Unknown)
            {
                let vs: Vec<u32> = pm.iter().filter(|((q, _), _)| q == p).map(|(_, v)| *v).collect();
                let y = get(self, &mut m, *r);
                for v in vs {
                    self.edge(v, y, node);
                }
            }
        }
        // `U: TryAsDynCompatible<'a>` for `U = dyn Trait + 'd` holds only for `'a == 'd` (a built-in impl).
        if mode() >= 3 && def.is_some_and(|d| self.cx.r.defs[d.0 as usize].name.starts_with("try_as")) {
            emit(format!("bounds {:?}", sig.bounds));
        }
        for (subj, b) in &sig.bounds {
            if let RTy::Param(pid) = subj
                && self.cx.r.defs[b.trait_def.0 as usize].name == "TryAsDynCompatible"
                && let [RArg::Region(ra)] = &b.args[..]
                && let Some(&v) = pm.get(&(*pid, 0))
            {
                let x = get(self, &mut m, *ra);
                self.edge(x, v, node);
                self.edge(v, x, node);
            }
        }
        // The instantiated argument types are well-formed: `&'r &'s T` needs `'s: 'r`.
        fn nested(t: &RTy, out: &mut Vec<(Region, Region)>) {
            if let RTy::Ref(r, _, i) = t {
                if let RTy::Ref(r2, _, _) = &**i {
                    out.push((*r2, *r));
                }
                // `&'r S<'a>` needs `'a: 'r` (what the type holds outlives the reference).
                if let RTy::Adt(..) = &**i {
                    let mut rs = Vec::new();
                    i.regions(&mut rs);
                    out.extend(rs.into_iter().map(|x| (x, *r)));
                }
                nested(i, out);
            }
        }
        let mut wfs = Vec::new();
        sig.inputs.iter().for_each(|t| nested(t, &mut wfs));
        for (x, y) in wfs {
            if matches!(x, Region::Unknown) || matches!(y, Region::Unknown) {
                continue;
            }
            let (x, y) = (get(self, &mut m, x), get(self, &mut m, y));
            self.edge(x, y, node);
        }
        for (a, b) in &sig.outlives {
            let (x, y) = (get(self, &mut m, *a), get(self, &mut m, *b));
            self.edge(x, y, node);
        }
        // A generic associated type in the signature (`T::Gat<'a, '_, 'static>`) is well-formed only
        // if its declared bounds hold (`type Gat<'a: 'b, 'b: 'c, 'c>`).
        fn gats(t: &RTy, out: &mut Vec<(crate::resolve::DefId, Vec<Region>)>) {
            match t {
                RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => gats(i, out),
                RTy::Tuple(ts) => ts.iter().for_each(|t| gats(t, out)),
                RTy::FnPtr(_, ins, o) => {
                    ins.iter().for_each(|t| gats(t, out));
                    gats(o, out);
                }
                RTy::Adt(_, a) => a.iter().for_each(|x| if let RArg::Ty(t) = x { gats(t, out) }),
                RTy::Proj(a) => {
                    if let Some(RArg::Assoc(d)) = a.last() {
                        let rs = a.iter().filter_map(|x| if let RArg::Region(r) = x { Some(*r) } else { None }).collect();
                        out.push((*d, rs));
                    }
                    a.iter().for_each(|x| if let RArg::Ty(t) = x { gats(t, out) });
                }
                _ => {}
            }
        }
        {
            let mut g = Vec::new();
            sig.inputs.iter().for_each(|t| gats(t, &mut g));
            gats(&sig.output, &mut g);
            if mode() >= 3 {
                emit(format!("gats {} out={:?}", g.len(), sig.output));
            }
            for (d, rs) in g {
                let Some(bs) = self.cx.adt_bounds(d) else { continue };
                for (a, b) in &bs.outlives {
                    if let (Region::Param(i), Region::Param(j)) = (a, b)
                        && let (Some(&ra), Some(&rb)) = (rs.get(*i as usize), rs.get(*j as usize))
                        && ra != Region::Unknown
                        && rb != Region::Unknown
                    {
                        let (x, y) = (get(self, &mut m, ra), get(self, &mut m, rb));
                        self.edge(x, y, node);
                    }
                }
            }
        }
        for (t, r) in &sig.ty_outlives {
            let mut rs = Vec::new();
            t.regions(&mut rs);
            let y = get(self, &mut m, *r);
            for x in rs {
                let x = get(self, &mut m, x);
                self.edge(x, y, node);
            }
        }
        // Every vid a symbol stands for (a parameter's slots are those the arguments gave).
        let expand = |s: &mut Self, m: &mut FastMap<Region, u32>, pm: &FastMap<(ParamId, u32), u32>, y: &Sym| -> Vec<u32> {
            match y {
                Sym::Reg(r) => vec![get(s, m, *r)],
                Sym::Par(p, j) => pm.get(&(*p, *j)).copied().into_iter().collect(),
                Sym::ParAny(p) => pm.iter().filter(|((q, _), _)| q == p).map(|(_, v)| *v).collect(),
            }
        };
        let mentions = |s: &mut Self, m: &mut FastMap<Region, u32>, pm: &FastMap<(ParamId, u32), u32>, t: &RTy| -> Vec<u32> {
            let mut ys = Vec::new();
            crate::borrowck::loans::params(t, &mut ys);
            let mut rs = Vec::new();
            t.regions(&mut rs);
            ys.extend(rs.into_iter().map(Sym::Reg));
            ys.iter().flat_map(|y| expand(s, m, pm, y)).collect()
        };
        // A method of a trait called on a type parameter of the body (`bar.call((&x,))` with
        // `F: Fn(&'a ())`): the arguments are what the body's own bound says.
        if let Some(env) = self.env.clone()
            && let Some(tr) = def.and_then(|d| crate::mono::trait_of(self.cx.r, d))
            && let Some(Operand::Use(p0)) = args.first()
        {
            let tps = self.cx.tcx.all_params(tr);
            let mut t0 = p0.ty;
            while let TyKind::Ref(_, i) = self.cx.tcx.kind(t0) {
                t0 = i;
            }
            if mode() >= 3 {
                emit(format!("env-call {} self={} bounds={:?}", name(self), self.cx.tcx.display(self.cx.r, t0), env.bounds.iter().map(|(s, b)| (s.clone(), b.trait_def)).collect::<Vec<_>>()));
            }
            if let TyKind::Param(pp) = self.cx.tcx.kind(t0) {
                for (subj, b) in &env.bounds {
                    if !(matches!(subj, RTy::Param(q) if *q == pp) && b.trait_def == tr) {
                        continue;
                    }
                    if mode() >= 3 {
                        emit(format!("env-bound match trait={:?} inputs={:?} tps={:?} bargs={:?}", tr, sig.inputs, tps, b.args));
                    }
                    for (inp, op) in sig.inputs.iter().zip(args).skip(1) {
                        let RTy::Param(q) = inp else { continue };
                        let Some(ix) = tps.iter().position(|x| x == q) else { continue };
                        let Some(RArg::Ty(bt)) = ix.checked_sub(1).and_then(|i| b.args.get(i)) else { continue };
                        let Some((p, (st, len))) = self.operand(op) else { continue };
                        let mut d = Vec::new();
                        desc(self.cx, bt, p.ty, &mut d);
                        if d.len() != len as usize {
                            continue;
                        }
                        for (k, y) in d.iter().enumerate() {
                            if let [Sym::Reg(r)] = y[..]
                                && let Some(&u) = self.uni.get(&r)
                            {
                                self.edge(st + k as u32, u, node);
                            }
                        }
                    }
                }
            }
        }
        // The types in a where-clause are well-formed: `&'r T` there means `T: 'r`
        // (`&'static S: Static` gives `S: 'static`).
        fn wf(cx: &Cx<'_, '_>, refs: bool, t: &RTy, out: &mut Vec<(Region, RTy)>) {
            match t {
                RTy::Ref(r, _, i) => {
                    if refs {
                        out.push((*r, (**i).clone()));
                    }
                    wf(cx, refs, i, out);
                }
                RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => wf(cx, refs, i, out),
                RTy::Tuple(ts) => ts.iter().for_each(|t| wf(cx, refs, t, out)),
                RTy::Adt(d, a) => {
                    a.iter().for_each(|x| if let RArg::Ty(t) = x { wf(cx, refs, t, out) });
                    // The ADT's own where-clauses (`struct S<T: 'static>`, `T: 'a`).
                    if let Some(bs) = cx.adt_bounds(*d)
                        && !bs.ty_outlives.is_empty()
                    {
                        let regs: Vec<Region> = a.iter().filter_map(|x| if let RArg::Region(r) = x { Some(*r) } else { None }).collect();
                        let others: Vec<&RArg> = a.iter().filter(|x| !matches!(x, RArg::Region(_))).collect();
                        let ps: Vec<_> = cx.tcx.all_params(*d);
                        for (subj, r) in &bs.ty_outlives {
                            let r = match r {
                                Region::Static => Region::Static,
                                Region::Param(i) => match regs.get(*i as usize) {
                                    Some(r) => *r,
                                    None => continue,
                                },
                                _ => continue,
                            };
                            if let RTy::Param(p) = subj
                                && let Some(ix) = ps.iter().position(|q| q == p)
                                && let Some(RArg::Ty(t)) = others.get(ix).copied()
                            {
                                out.push((r, t.clone()));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // The instantiated argument and result types are well-formed (`S<&'a T>` with `struct S<T: 'static>`).
        {
            let mut w = Vec::new();
            sig.inputs.iter().for_each(|t| wf(self.cx, false, t, &mut w));
            wf(self.cx, false, &sig.output, &mut w);
            for (r, inner) in w {
                if matches!(r, Region::Unknown) {
                    continue;
                }
                let y = get(self, &mut m, r);
                for x in mentions(self, &mut m, &pm, &inner) {
                    self.edge(x, y, node);
                }
            }
        }
        for (subj, b) in &sig.bounds {
            let mut w = Vec::new();
            wf(self.cx, true, subj, &mut w);
            for a in &b.args {
                if let RArg::Ty(t) = a {
                    wf(self.cx, true, t, &mut w);
                }
            }
            for (r, inner) in w {
                if matches!(r, Region::Unknown) {
                    continue;
                }
                let y = get(self, &mut m, r);
                for x in mentions(self, &mut m, &pm, &inner) {
                    self.edge(x, y, node);
                }
            }
        }
        // `I: Iterator<Item = X>`: what `X` holds comes from `I`.
        for (subj, b) in &sig.bounds {
            // (Not `FnOnce::Output`: a closure's result does not hold what the closure borrows.)
            if let RTy::Param(p) = subj
                && matches!(&*self.cx.r.defs[b.trait_def.0 as usize].name, "Iterator" | "IntoIterator" | "DoubleEndedIterator" | "Deref" | "DerefMut" | "Index" | "IndexMut")
            {
                let from = expand(self, &mut m, &pm, &Sym::ParAny(*p));
                for (_, x) in &b.assoc {
                    for t in mentions(self, &mut m, &pm, x) {
                        for &f in &from {
                            self.edge(f, t, node);
                        }
                    }
                }
            }
        }
        // `collect::<B>()` with `B: FromIterator<Self::Item>`: the result holds what the bound's
        // arguments do (the old checker's rule, `Vec<&T>: FromIterator<&T>`).
        let mut from_bound: Vec<u32> = Vec::new();
        if let RTy::Param(p) = &sig.output
            && borrows(self.cx, dest.ty)
            && sig.bounds.iter().any(|(t, b)| {
                // (Only the traits that build a value out of what the arguments hold: a bound such as
                // `Dst: TransmuteFrom<Src>` says nothing of regions.)
                matches!(t, RTy::Param(q) if q == p)
                    && !b.args.is_empty()
                    && matches!(&*self.cx.r.defs[b.trait_def.0 as usize].name, "FromIterator" | "From" | "Into" | "FromResidual" | "Sum" | "Product" | "Extend")
            })
            && !sig.inputs.iter().any(|t| matches!(t, RTy::Param(q) if q == p))
        {
            for (subj, b) in &sig.bounds {
                if matches!(subj, RTy::Param(q) if q == p) && matches!(&*self.cx.r.defs[b.trait_def.0 as usize].name, "FromIterator" | "From" | "Into" | "FromResidual" | "Sum" | "Product" | "Extend") {
                    for a in &b.args {
                        if let RArg::Ty(t) = a {
                            from_bound.extend(mentions(self, &mut m, &pm, t));
                        }
                    }
                }
            }
        }
        // An `impl Trait` result captures the type parameters of the function, invariantly: what a
        // parameter holds in an invariant place is tied to the result (what it holds elsewhere is not read).
        let mut tied = false;
        if matches!(sig.output, RTy::Opaque(..) | RTy::Proj(_))
            && let Some((s, 1)) = self.range(dest)
        {
            // (A projection holds only what it names; an `impl Trait` captures every type parameter.)
            if matches!(sig.output, RTy::Proj(_)) {
                let mut named = Vec::new();
                crate::borrowck::loans::params(&sig.output, &mut named);
                let mut regs = Vec::new();
                sig.output.regions(&mut regs);
                inv_pm.retain(|(_, y)| match y {
                    Sym::Par(p, _) => named.contains(&Sym::ParAny(*p)),
                    Sym::Reg(r) => regs.contains(r),
                    Sym::ParAny(_) => false,
                });
            }
            tied = !inv_pm.is_empty();
            for &(v, _) in &inv_pm {
                self.edge(v, s, node);
                self.edge(s, v, node);
            }
        }
        if let Some((s, len)) = self.range(dest) {
            for k in 0..len {
                for &f in &from_bound {
                    self.edge(f, s + k, node);
                }
            }
            let mut d = Vec::new();
            desc(self.cx, &sig.output, dest.ty, &mut d);
            // (A result tied to invariant slots is not also related to what the signature names: one slot would join them.)
            if d.len() == len as usize && !tied {
                let mut inv = Vec::new();
                inv_slots(self.cx, dest.ty, false, &mut inv);
                for k in 0..len {
                    if d[k as usize].len() > 1 || matches!(d[k as usize][..], [Sym::ParAny(_)]) {
                        // A projection: it holds what everything it mentions does.
                        for y in &d[k as usize] {
                            for v in expand(self, &mut m, &pm, y) {
                                self.edge(v, s + k, node);
                            }
                        }
                    } else if let [y] = &d[k as usize][..] {
                        let Some(rv) = symv(self, &mut m, &mut pm, y) else { continue };
                        self.edge(rv, s + k, node);
                        if inv.get(k as usize).copied().unwrap_or(false) || self.inv_at(dest.local.0, s + k) {
                            self.edge(s + k, rv, node);
                        }
                    }
                }
            }
        }
    }
}

/// The regions named in each part of the header of the impl a method is in: the trait reference
/// (before `for`) and the self type. `None` if the header cannot be read.
fn impl_header_parts(cx: &Cx<'_, '_>, owner: crate::resolve::DefId, sig: &crate::regions::sig::FnRegions) -> Option<Vec<Vec<Region>>> {
    let p = crate::regions::sig::parent_of(cx.r, owner)?;
    let pd = &cx.r.defs[p.0 as usize];
    if pd.kind != crate::resolve::DefKind::Impl {
        return None;
    }
    let ast = &cx.crates[pd.krate as usize].files[pd.file as usize].ast;
    let toks = &ast.tokens;
    let mut i = ast.node(pd.node).first as usize;
    let end = (ast.node(pd.node).end as usize).min(toks.len());
    while i < end && toks[i].0 != "impl" {
        i += 1;
    }
    i += 1;
    if toks.get(i).map(|t| t.0) == Some("<") {
        let mut depth = 0i32;
        while i < end {
            match toks[i].0 {
                "<" => depth += 1,
                ">" => depth -= 1,
                ">>" => depth -= 2,
                _ => {}
            }
            i += 1;
            if depth <= 0 {
                break;
            }
        }
    }
    let mut parts: Vec<Vec<Region>> = vec![Vec::new()];
    while i < end {
        let t = toks[i].0;
        if t == "where" || t == "{" {
            break;
        }
        if t == "for" && toks.get(i + 1).map(|t| t.0) != Some("<") {
            parts.push(Vec::new());
        } else if t.starts_with('\'') {
            if t == "'static" {
                parts.last_mut()?.push(Region::Static);
            } else if t == "'_" {
                return None;
            } else {
                let k = sig.lifetimes.iter().position(|l| l.parent && l.name.trim_start_matches('\'') == t.trim_start_matches('\''))?;
                parts.last_mut()?.push(Region::Param(k as u32));
            }
        }
        i += 1;
    }
    Some(parts)
}

/// The universal regions of a signature and what is known of them.
// An ADT's declared `T: 'r` bounds are implied by its appearance in the signature
// (`-> S<&'a T>` with `struct S<T: 'static>` implies `'a: 'static`).
pub(crate) fn adt_implied(cx: &Cx<'_, '_>, t: &RTy, out: &mut Vec<(Region, Region)>) {
    match t {
        RTy::Ref(_, _, i) | RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => adt_implied(cx, i, out),
        RTy::Tuple(ts) => ts.iter().for_each(|t| adt_implied(cx, t, out)),
        RTy::Adt(d, a) => {
            a.iter().for_each(|x| if let RArg::Ty(t) = x { adt_implied(cx, t, out) });
            if let Some(bs) = cx.adt_bounds(*d)
                && !bs.ty_outlives.is_empty()
            {
                let regs: Vec<Region> = a.iter().filter_map(|x| if let RArg::Region(r) = x { Some(*r) } else { None }).collect();
                let others: Vec<&RArg> = a.iter().filter(|x| !matches!(x, RArg::Region(_))).collect();
                let ps: Vec<_> = cx.tcx.all_params(*d);
                for (subj, r) in &bs.ty_outlives {
                    let r = match r {
                        Region::Static => Region::Static,
                        Region::Param(i) => match regs.get(*i as usize) {
                            Some(r) => *r,
                            None => continue,
                        },
                        _ => continue,
                    };
                    if let RTy::Param(p) = subj
                        && let Some(ix) = ps.iter().position(|q| q == p)
                        && let Some(RArg::Ty(t)) = others.get(ix).copied()
                    {
                        let mut inner = Vec::new();
                        t.regions(&mut inner);
                        out.extend(inner.into_iter().map(|x| (x, r)));
                    }
                }
            }
        }
        _ => {}
    }
}

/// Does the signature imply that some region outlives `'static` (`-> S<&'a T>`, `struct S<T: 'static>`)?
pub(crate) fn sig_implies_static(cx: &Cx<'_, '_>, sig: &crate::regions::sig::FnRegions) -> bool {
    let mut v = Vec::new();
    for t in sig.inputs.iter().chain(std::iter::once(&sig.output)) {
        adt_implied(cx, t, &mut v);
    }
    v.iter().any(|(_, r)| *r == Region::Static)
}

fn universals(cx: &Cx<'_, '_>, cfg: &Cfg) -> (FastMap<Region, u32>, Universals, Option<std::rc::Rc<crate::regions::sig::FnRegions>>) {
    let mut uni: FastMap<Region, u32> = FastMap::default();
    uni.insert(Region::Static, 0);
    let sig = if cfg.closure.is_none() { cx.sig(cfg.owner) } else { None };
    let Some(sig) = sig else {
        // A closure body: the regions of its result and parameters belong to its caller (a local
        // of the body flowing into them escapes), and nothing is known of how they relate.
        if cfg.closure.is_some() {
            for k in 0..=cfg.arg_count.min(cfg.locals.len().saturating_sub(1)) {
                for j in 0..cx.slots(cfg.locals[k].ty) {
                    let n = uni.len() as u32;
                    uni.insert(Region::Param(0x4000_0000 + (k as u32) * 4096 + j), n);
                }
            }
            let mut rel = Universals::new(uni.len());
            for a in 0..uni.len() {
                for b2 in 0..uni.len() {
                    rel.add(a, b2);
                }
            }
            rel.close();
            return (uni, rel, None);
        }
        return (uni, Universals::new(1), None);
    };
    let mut all = Vec::new();
    sig.inputs.iter().for_each(|t| t.regions(&mut all));
    sig.output.regions(&mut all);
    for (a, b) in &sig.outlives {
        all.push(*a);
        all.push(*b);
    }
    for r in all {
        if r != Region::Unknown {
            let n = uni.len() as u32;
            uni.entry(r).or_insert(n);
        }
    }
    // Regions only a where-clause names (`F: Fn(&'a ())`) are universal too: what the body hands
    // to such a bound must outlive them.
    let mut from_bounds = Vec::new();
    for (subj, b) in &sig.bounds {
        subj.regions(&mut from_bounds);
        for a in &b.args {
            if let RArg::Ty(t) = a {
                t.regions(&mut from_bounds);
            }
        }
    }
    for (t, r) in &sig.ty_outlives {
        t.regions(&mut from_bounds);
        from_bounds.push(*r);
    }
    for r in from_bounds {
        if matches!(r, Region::Param(_)) {
            let n = uni.len() as u32;
            uni.entry(r).or_insert(n);
        }
    }
    let mut rel = Universals::new(uni.len());
    let mut pairs: Vec<(Region, Region)> = sig.outlives.clone();
    fn implied(t: &RTy, out: &mut Vec<(Region, Region)>) {
        let mut all = Vec::new();
        t.regions(&mut all);
        match t {
            RTy::Ref(a, _, i) => {
                let mut inner = Vec::new();
                i.regions(&mut inner);
                out.extend(inner.into_iter().map(|x| (x, *a)));
                implied(i, out);
            }
            RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => implied(i, out),
            RTy::Tuple(ts) => ts.iter().for_each(|t| implied(t, out)),
            RTy::Adt(..) | RTy::Dyn(..) | RTy::FnPtr(..) | RTy::Proj(_) | RTy::Opaque(..) => {
                // (What of a type is not known is taken as tied together.)
                for &a in &all {
                    for &b in &all {
                        out.push((a, b));
                    }
                }
            }
            RTy::Plain | RTy::Param(_) => {}
        }
    }
    for t in sig.inputs.iter().chain(std::iter::once(&sig.output)) {
        implied(t, &mut pairs);
    }
    for t in sig.inputs.iter().chain(std::iter::once(&sig.output)) {
        adt_implied(cx, t, &mut pairs);
    }
    for (a, b) in pairs {
        if let (Some(&x), Some(&y)) = (uni.get(&a), uni.get(&b)) {
            rel.add(x as usize, y as usize);
        }
    }
    // An impl's header implies bounds: the regions written in one part of it (the trait reference,
    // the self type) are taken as tied among themselves; those of different parts are not related.
    // An anonymous region, or a header that cannot be read, ties everything (as before).
    let from_impl = sig.lifetimes.iter().any(|l| l.parent) || uni.keys().any(|r| matches!(r, Region::ImplAnon(_)));
    if from_impl {
        let mut tie_all = uni.keys().any(|r| matches!(r, Region::ImplAnon(_)));
        if !tie_all {
            match impl_header_parts(cx, cfg.owner, &sig) {
                Some(parts) => {
                    for part in parts {
                        for &a in &part {
                            for &b2 in &part {
                                if let (Some(&x), Some(&y)) = (uni.get(&a), uni.get(&b2)) {
                                    rel.add(x as usize, y as usize);
                                }
                            }
                        }
                    }
                }
                None => tie_all = true,
            }
        }
        if tie_all {
            for a in 0..uni.len() {
                for b2 in 0..uni.len() {
                    rel.add(a, b2);
                }
            }
        }
    }
    rel.close();
    (uni, rel, Some(sig))
}

/// Whether the pattern `n` of a `let` is followed by a type that names `'static`
/// (`let res: &'static T = ..`): the value must outlive `'static`.
fn static_annotation(ast: &Ast<'_>, n: NodeId) -> bool {
    let end = ast.node(n).end as usize;
    let toks = &ast.tokens;
    let first = ast.node(n).first as usize;
    if !toks[first.saturating_sub(2)..first].iter().any(|t| t.0 == "let") {
        return false;
    }
    if toks.get(end).map(|t| t.0) != Some(":") {
        return false;
    }
    toks[end + 1..].iter().take(30).take_while(|t| !matches!(t.0, "=" | ";" | ")" | "{")).any(|t| t.0 == "'static")
}

/// Whether a call is of a `const fn` (its result may be promoted when its arguments are constants:
/// a call of anything else is a temporary of its own).
fn is_const_fn(cx: &Cx<'_, '_>, f: &Callee) -> bool {
    let Callee::Fn(d, _) = f else { return false };
    let def = &cx.r.defs[d.0 as usize];
    let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
    // (Only `#[rustc_promotable]` const fns are promoted in a fn body: `&String::new()` is a temporary.)
    ast.children(def.node).iter().any(|&c| ast.kind(c) == crate::ast::Kind::Keyword && ast.token(c).0 == "const") && crate::session::has_attribute(ast, def.node, "rustc_promotable")
}

fn contiguous(m: &[u32]) -> Option<u32> {
    let f = *m.first()?;
    (f != u32::MAX && m.iter().enumerate().all(|(k, &x)| x == f + k as u32)).then_some(f)
}

fn analyze(cx: &Cx<'_, '_>, cfg: &Cfg, solver: &mut Solver<'_, '_>, original: &dyn Fn(NodeId) -> bool, static_ann: &dyn Fn(NodeId) -> bool) -> Option<Analysis> {
    if matches!(cx.r.defs[cfg.owner.0 as usize].kind, crate::resolve::DefKind::Const | crate::resolve::DefKind::Static | crate::resolve::DefKind::AssocConst) {
        return None;
    }
    let polonius = cx.polonius.get(cfg.krate as usize).copied().unwrap_or(false);
    let alpha = cx.polonius_alpha.get(cfg.krate as usize).copied().unwrap_or(false);
    if polonius && !(alpha && polonius_on()) {
        return None;
    }
    let order = cfg.reachable();
    let mut base = vec![0u32; cfg.blocks.len()];
    let mut np = 0u32;
    for b in &order {
        base[b.0 as usize] = np;
        np += cfg.blocks[b.0 as usize].stmts.len() as u32 + 1;
    }
    let (uni, rel, sig) = universals(cx, cfg);
    let nu = uni.len() as u32;
    let mut start = Vec::with_capacity(cfg.locals.len());
    let mut nv = nu;
    for l in &cfg.locals {
        start.push(nv);
        nv += cx.slots(l.ty);
    }
    if (np as u64) * (nv as u64) > MAX_BITS || nv > 300_000 {
        return None;
    }
    let inv: Vec<Vec<bool>> = cfg
        .locals
        .iter()
        .map(|l| {
            let mut v = Vec::new();
            inv_slots(cx, l.ty, false, &mut v);
            v
        })
        .collect();
    let mut b = B { cx, cfg, uni, nu, start, nv, edges: Vec::new(), edge_pt: Vec::new(), cur: u32::MAX, base, np, inv, loans: Vec::new(), contra: Default::default(), env: sig.clone(), rtys: Default::default(), cur_call: None, cur_user: Vec::new(), envf: Default::default(), env_scan: Default::default(), env_n: Default::default(), env_pending: Default::default() };
    // Parameters are their declared regions; the result must fit the declared one.
    if let Some(sig) = &sig
        && sig.inputs.len() == cfg.arg_count
    {
        for k in 1..=cfg.arg_count {
            let l = &cfg.locals[k];
            let mut d = Vec::new();
            desc(cx, &sig.inputs[k - 1], l.ty, &mut d);
            if d.len() == cx.slots(l.ty) as usize {
                for (j, s) in d.iter().enumerate() {
                    if let [Sym::Reg(r)] = s[..]
                        && let Some(&u) = b.uni.get(&r)
                    {
                        let v = b.start[k] + j as u32;
                        b.edge(u, v, 0);
                        b.edge(v, u, 0);
                    }
                }
            }
        }
        let l = &cfg.locals[0];
        let mut d = Vec::new();
        desc(cx, &sig.output, l.ty, &mut d);
        if d.len() == cx.slots(l.ty) as usize {
            for (j, s) in d.iter().enumerate() {
                if let [Sym::Reg(r)] = s[..]
                    && let Some(&u) = b.uni.get(&r)
                {
                    let v = b.start[0] + j as u32;
                    b.edge(v, u, 0);
                    if b.inv_at(0, v) {
                        b.edge(u, v, 0);
                    }
                }
            }
        }
    }
    // A `let` with a written type: the variable's regions are the annotation's (`'static`, a named
    // lifetime of the function); an elided or inferred region is left alone.
    if sig.is_some() && cfg.closure.is_none() {
        for &(l, n) in &cfg.local_annots {
            let Some(t) = crate::regions::sig::annot_ty(cx.crates, cx.r, cx.tcx, cfg.owner, cfg.krate as usize, cfg.file as usize, n) else { continue };
            let lt = cfg.locals[l.0 as usize].ty;
            let mut d = Vec::new();
            desc(cx, &t, lt, &mut d);
            if d.len() != cx.slots(lt) as usize {
                continue;
            }
            for (j, s) in d.iter().enumerate() {
                if let [Sym::Reg(r @ (Region::Static | Region::Param(_)))] = s[..]
                    && let Some(&u) = b.uni.get(&r)
                {
                    let v = b.start[l.0 as usize] + j as u32;
                    b.edge(u, v, 0);
                    b.edge(v, u, 0);
                }
            }
        }
    }
    if cfg.closure.is_some() {
        for k in 0..=cfg.arg_count.min(cfg.locals.len().saturating_sub(1)) {
            for j in 0..cx.slots(cfg.locals[k].ty) {
                if let Some(&u) = b.uni.get(&Region::Param(0x4000_0000 + (k as u32) * 4096 + j)) {
                    let v = b.start[k] + j;
                    if k == 0 {
                        b.edge(v, u, 0);
                    } else {
                        b.edge(u, v, 0);
                        b.edge(v, u, 0);
                    }
                }
            }
        }
    }
    b.build_rtys(&order);
    if cfg.closure.is_some() {
        b.build_env_fields(&order);
    }
    // Constraints from the statements.
    for blk in &order {
        let data = &cfg.blocks[blk.0 as usize];
        for (i, st) in data.stmts.iter().enumerate() {
            if let StmtKind::Assign(d, rv) = &st.kind {
                if cfg.fakes.contains(&d.local) {
                    continue;
                }
                b.cur = b.point(blk.0, i as u32);
                b.assign(d, rv, st, blk.0, i as u32);
                b.cur = u32::MAX;
            }
        }
        b.cur = b.point(blk.0, data.stmts.len() as u32);
        if let Some((Term::Call { func: Callee::Fn(def, targs), args, dest, .. }, node)) = &data.term {
            // A trait method: the signature of the impl method it runs (it relates `Self` and the
            // trait's parameters as the impl says), else the trait's.
            let target = if crate::mono::trait_of(cx.r, *def).is_some() {
                let tys = cx.tcx.tys(*targs);
                solver.resolve_method(*def, &tys).map_or(*def, |x| x.0)
            } else {
                *def
            };
            b.cur_call = Some((*def, *targs));
            b.cur_user = b.user_types(node.0, *def, *targs);
            if let Some(sg) = b.dyn_call_sig(*def, args) {
                b.call_sig(None, Some(sg), args, dest, node.0);
            } else if !b.cur_user.is_empty() && target != *def {
                // (Explicit types are written for the trait method's parameters.)
                b.call(*def, args, dest, node.0);
            } else {
                b.call(target, args, dest, node.0);
            }
            b.cur_call = None;
            b.cur_user.clear();
        } else if let Some((Term::Call { func: Callee::Value(o), args, dest, .. }, node)) = &data.term
            && let Some(sg) = b.value_sig(o)
        {
            b.call_sig(None, Some(sg), args, dest, node.0);
        } else if let Some((Term::Call { func: Callee::Value(o), args, dest, .. }, node)) = &data.term
            && matches!(o, Operand::Use(p) if matches!(cx.tcx.kind(p.ty), TyKind::Closure(..)))
        {
            b.apply_closure_call(o, args, dest, node.0);
        } else if let Some((Term::Call { func, .. }, _)) = &data.term
            && mode() >= 3
        {
            match func {
                Callee::Value(Operand::Use(p)) => emit(format!("skip: callee-not-fn value local{} nproj{} argc{} in {} ty {}", p.local.0, p.proj.len(), cfg.arg_count, cfg.name, cx.tcx.display(cx.r, p.ty))),
                Callee::Value(Operand::Const(c, t)) => emit(format!("skip: callee-not-fn value const {c} in {} ty {}", cfg.name, cx.tcx.display(cx.r, *t))),
                _ => emit("skip: callee-not-fn other".to_string()),
            }
        }
        b.cur = u32::MAX;
    }
    if mode() >= 3 {
        let who = |v: u32| -> String {
            if v < b.nu {
                return format!("u{v}");
            }
            for (i, st) in b.start.iter().enumerate() {
                let n = cx.slots(cfg.locals[i].ty);
                if v >= *st && v < *st + n {
                    return format!("_{i}({})[{}]", cfg.locals[i].name.as_deref().unwrap_or("-"), v - st);
                }
            }
            format!("t{v}")
        };
        emit(format!("dump-body {}", cx.r.defs[cfg.owner.0 as usize].name));
        for (i, l) in cfg.locals.iter().enumerate() {
            if cx.slots(l.ty) > 0 {
                emit(format!("  local _{i} {} slots={} inv={:?}", cx.tcx.display(cx.r, l.ty), cx.slots(l.ty), b.inv[i]));
            }
        }
        for (e, pt) in b.edges.iter().zip(&b.edge_pt) {
            emit(format!("  edge {} -> {} @{} pt{}", who(e.0), who(e.1), e.2, pt));
        }
    }
    // Liveness (use-live; a drop uses what has a `Drop` impl).
    let nl = cfg.locals.len();
    let dense: Vec<Option<usize>> = {
        let mut n = 0;
        cfg.locals.iter().map(|l| (cx.slots(l.ty) > 0).then(|| { n += 1; n - 1 })).collect()
    };
    let nd = dense.iter().flatten().count();
    // (A local moved whole somewhere may not be dropped: that is a conditional drop, not a use.)
    let mut moved = vec![false; nl];
    let mut note_move = |o: &Operand, moved: &mut Vec<bool>| {
        if let Operand::Use(p) = o
            && p.proj.is_empty()
        {
            moved[p.local.0 as usize] = true;
        }
    };
    for blk in &order {
        let data = &cfg.blocks[blk.0 as usize];
        for s in &data.stmts {
            if let StmtKind::Assign(_, rv) = &s.kind {
                match rv {
                    Rvalue::Use(o) | Rvalue::Cast(o, _) | Rvalue::Unary(_, o) | Rvalue::Repeat(o, _) => note_move(o, &mut moved),
                    Rvalue::Binary(_, a, b2) => {
                        note_move(a, &mut moved);
                        note_move(b2, &mut moved);
                    }
                    Rvalue::Aggregate(_, os) => os.iter().for_each(|o| note_move(o, &mut moved)),
                    _ => {}
                }
            }
        }
        if let Some((Term::Call { args, .. }, _)) = &data.term {
            args.iter().for_each(|o| note_move(o, &mut moved));
        }
    }
    // (A type whose `Drop` impl has `#[may_dangle]` parameters does not use what they hold: not read further.)
    let dangles = |t: Ty| -> bool {
        match cx.tcx.kind(t) {
            TyKind::Adt(d, _) => {
                let (a, b) = cx.may_dangle(d);
                a.iter().chain(b.iter()).any(|&x| x)
            }
            _ => false,
        }
    };
    let drops: Vec<bool> = cfg.locals.iter().enumerate().map(|(i, l)| cx.slots(l.ty) > 0 && !moved[i] && solver.has_drop_impl(l.ty) && !dangles(l.ty)).collect();
    let place_uses = |p: &Place, out: &mut Vec<usize>| {
        out.push(p.local.0 as usize);
        for pr in &p.proj {
            if let Proj::Index(l, _) = pr {
                out.push(l.0 as usize);
            }
        }
    };
    let has_deref = |p: &Place| p.proj.iter().any(|x| matches!(x, Proj::Deref));
    let op_uses = |o: &Operand, out: &mut Vec<usize>| {
        if let Operand::Use(p) = o {
            place_uses(p, out);
        }
    };
    // (uses, def) of a statement and of a terminator.
    let stmt_fx = |s: &Stmt| -> (Vec<usize>, Option<usize>) {
        let mut u = Vec::new();
        let mut def = None;
        match &s.kind {
            StmtKind::Assign(d, rv) => {
                match rv {
                    Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => op_uses(o, &mut u),
                    Rvalue::Binary(_, a, b) => {
                        op_uses(a, &mut u);
                        op_uses(b, &mut u);
                    }
                    Rvalue::Aggregate(_, os) => os.iter().for_each(|o| op_uses(o, &mut u)),
                    Rvalue::Ref(_, p) | Rvalue::AddrOf(_, p) | Rvalue::CaptureRef(p) => {
                        // (Borrowing a variable uses it.)
                        place_uses(p, &mut u)
                    }
                    Rvalue::Discriminant(p) | Rvalue::Len(p) => place_uses(p, &mut u),
                }
                if d.proj.is_empty() {
                    def = Some(d.local.0 as usize);
                } else if has_deref(d) {
                    u.push(d.local.0 as usize);
                }
            }
            StmtKind::StorageLive(l) | StmtKind::StorageDead(l) => def = Some(l.0 as usize),
            StmtKind::Drop(p) => {
                if drops[p.local.0 as usize] {
                    u.push(p.local.0 as usize);
                }
            }
            StmtKind::MaybeInit(_) => {}
        }
        (u, def)
    };
    let term_fx = |t: &Term| -> (Vec<usize>, Option<usize>) {
        let mut u = Vec::new();
        let mut def = None;
        match t {
            Term::Switch { discr, .. } => op_uses(discr, &mut u),
            Term::Call { func, args, dest, .. } => {
                if let Callee::Value(o) = func {
                    op_uses(o, &mut u);
                }
                args.iter().for_each(|o| op_uses(o, &mut u));
                if dest.proj.is_empty() {
                    def = Some(dest.local.0 as usize);
                } else if has_deref(dest) {
                    u.push(dest.local.0 as usize);
                }
            }
            Term::Return => u.push(0),
            _ => {}
        }
        (u, def)
    };
    let step = |live: &mut BitSet, uses: &[usize], def: Option<usize>| {
        // (Backwards: the definition first, then the uses.)
        if let Some(Some(d)) = def.map(|d| dense[d]) {
            let mut one = BitSet::new(nd);
            one.insert(d);
            let keep: Vec<usize> = live.iter().filter(|&x| x != d).collect();
            *live = BitSet::new(nd);
            keep.into_iter().for_each(|x| {
                live.insert(x);
            });
        }
        for &u in uses {
            if let Some(d) = dense[u] {
                live.insert(d);
            }
        }
    };
    let succ_blocks = |bk: usize| -> Vec<Block> { cfg.blocks[bk].term.as_ref().map(|t| t.0.successors()).unwrap_or_default() };
    let mut live_in: Vec<BitSet> = (0..cfg.blocks.len()).map(|_| BitSet::new(nd)).collect();
    let block_in = |bk: usize, live_in: &Vec<BitSet>| -> BitSet {
        let mut live = BitSet::new(nd);
        for s in succ_blocks(bk) {
            live.union(&live_in[s.0 as usize]);
        }
        if let Some((t, _)) = &cfg.blocks[bk].term {
            let (u, d) = term_fx(t);
            step(&mut live, &u, d);
        }
        for s in cfg.blocks[bk].stmts.iter().rev() {
            let (u, d) = stmt_fx(s);
            step(&mut live, &u, d);
        }
        live
    };
    loop {
        let mut ch = false;
        for blk in order.iter().rev() {
            let n = block_in(blk.0 as usize, &live_in);
            if n != live_in[blk.0 as usize] {
                live_in[blk.0 as usize] = n;
                ch = true;
            }
        }
        if !ch {
            break;
        }
    }
    let mut live: Vec<(u32, u32)> = Vec::new();
    let local_of_dense: Vec<usize> = (0..nl).filter(|&l| dense[l].is_some()).collect();
    for blk in &order {
        let bk = blk.0 as usize;
        let data = &cfg.blocks[bk];
        let mut cur = BitSet::new(nd);
        for s in succ_blocks(bk) {
            cur.union(&live_in[s.0 as usize]);
        }
        let mut record = |cur: &BitSet, pt: u32, live: &mut Vec<(u32, u32)>| {
            for dl in cur.iter() {
                let l = local_of_dense[dl];
                for k in 0..cx.slots(cfg.locals[l].ty) {
                    live.push((b.start[l] + k, pt));
                }
            }
        };
        if let Some((t, _)) = &data.term {
            let (u, d) = term_fx(t);
            step(&mut cur, &u, d);
            record(&cur, b.point(blk.0, data.stmts.len() as u32), &mut live);
        }
        for (i, s) in data.stmts.iter().enumerate().rev() {
            let (u, d) = stmt_fx(s);
            step(&mut cur, &u, d);
            record(&cur, b.point(blk.0, i as u32), &mut live);
        }
    }
    // `let x: &'static T`: the borrow `x` holds outlives `'static` (not a return: rustc blames the annotation).
    let mut annotated: Vec<u32> = Vec::new();
    for (i, l) in cfg.locals.iter().enumerate() {
        if let Some(n) = l.node
            && matches!(cx.tcx.kind(l.ty), TyKind::Ref(..))
            && static_ann(n)
        {
            b.edge(b.start[i], 0, 0);
            annotated.push(b.start[i]);
        }
    }
    if let Some(c) = cfg.closure
        && let Some(sm) = b.summary()
    {
        cx.exports.borrow_mut().insert(c, std::rc::Rc::new(sm));
    }
    // Solve.
    let nvt = b.nv as usize;
    let edge_pt = std::mem::take(&mut b.edge_pt);
    let problem = Problem { nu: nu as usize, nv: nvt, np: np as usize, edges: std::mem::take(&mut b.edges), live };
    // Polonius: edges by point, and which variables are live at each point.
    let mut inv_vid = vec![false; nvt];
    if polonius {
        for (i, iv) in b.inv.iter().enumerate() {
            for (k, &x) in iv.iter().enumerate() {
                if x && (b.start[i] as usize + k) < nvt {
                    inv_vid[b.start[i] as usize + k] = true;
                }
            }
        }
    }
    let mut adj_all: Vec<Vec<(u32, u32)>> = Vec::new();
    let (pt_edges, global_edges, live_at) = if polonius {
        adj_all = vec![Vec::new(); nvt];
        for (e, &q) in problem.edges.iter().zip(&edge_pt) {
            adj_all[e.0 as usize].push((e.1, q));
        }
        let mut pe: Vec<Vec<(u32, u32)>> = vec![Vec::new(); np as usize];
        let mut ge = Vec::new();
        for (e, &q) in problem.edges.iter().zip(&edge_pt) {
            if q == u32::MAX {
                ge.push((e.0, e.1));
            } else {
                pe[q as usize].push((e.0, e.1));
            }
        }
        let mut la: Vec<BitSet> = (0..np).map(|_| BitSet::new(nvt)).collect();
        for &(v, q) in &problem.live {
            la[q as usize].insert(v as usize);
        }
        for l in la.iter_mut() {
            for u in 0..nu as usize {
                l.insert(u);
            }
        }
        (pe, ge, la)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    let sol = solve(&problem);
    let mut errors: Vec<(ErrorKind, NodeId)> = Vec::new();
    // The universal check.
    if sig.is_some() {
        let names: Vec<Region> = {
            let mut v = vec![Region::Static; nu as usize];
            for (r, &i) in &b.uni {
                v[i as usize] = *r;
            }
            v
        };
        let _ = names;
        let weak: Vec<bool> = {
            let mut w = vec![false; nu as usize];
            for (r, &i) in &b.uni {
                w[i as usize] = matches!(r, Region::Elided(_) | Region::ImplAnon(_) | Region::Bound(_));
            }
            if let Some(sig) = &sig {
                // (A region only a where-clause names: what it implies is not read.)
                let mut in_sig = Vec::new();
                sig.inputs.iter().chain(std::iter::once(&sig.output)).for_each(|t| t.regions(&mut in_sig));
                for (r, &i) in &b.uni {
                    if !in_sig.contains(r) && *r != Region::Static {
                        w[i as usize] = true;
                    }
                }
                fn inside(t: &RTy, in_adt: bool, out: &mut Vec<Region>) {
                    match t {
                        RTy::Ref(r, _, i) => {
                            if in_adt {
                                out.push(*r);
                            }
                            inside(i, in_adt, out)
                        }
                        RTy::Ptr(_, i) | RTy::Slice(i) | RTy::Array(i) => inside(i, in_adt, out),
                        RTy::Tuple(ts) => ts.iter().for_each(|t| inside(t, in_adt, out)),
                        RTy::Plain | RTy::Param(_) => {}
                        other => {
                            // (An argument of a type: what its where-clauses imply is not read.)
                            let _ = in_adt;
                            other.regions(out);
                        }
                    }
                }
                let mut v = Vec::new();
                sig.inputs.iter().chain(std::iter::once(&sig.output)).for_each(|t| inside(t, false, &mut v));
                for r in v {
                    if let Some(&i) = b.uni.get(&r) {
                        w[i as usize] = true;
                    }
                }
            }
            w
        };
        for u in 1..nu as usize {
            for v in sol.ends(u).iter() {
                if mode() >= 3 {
                    emit(format!("  uni-check u{u} ends v{v} weak={} {} rel={} wit={:?}", weak[u], weak[v], rel.outlives(u, v), witness(&problem, u as u32, v as u32)));
                }
                if weak[u] || weak[v] {
                    continue;
                }
                if v != u && !rel.outlives(u, v) {
                    if let Some(w) = witness(&problem, u as u32, v as u32) {
                        errors.push((ErrorKind::EscapesFunction, NodeId(w)));
                    }
                }
            }
        }
    }
    // The loans.
    let mut ret_reach: Option<Vec<Vec<(u32, u32)>>> = None;
    let ret_vids: Vec<u32> = (0..cx.slots(cfg.locals[0].ty)).map(|k| b.start[0] + k).collect();
    // What is read or written at each point.
    let mut copy: FastMap<Ty, bool> = FastMap::default();
    let mut accs: Vec<Vec<(Place, Acc, NodeId)>> = vec![Vec::new(); np as usize];
    let mut copy_of = |t: Ty, solver: &mut Solver<'_, '_>| *copy.entry(t).or_insert_with(|| matches!(cx.tcx.kind(t), TyKind::Ref(Mutbl::Mut, _)) || solver.may_be_copy(t));
    let mut access_op = |o: &Operand, node: NodeId, out: &mut Vec<(Place, Acc, NodeId)>, solver: &mut Solver<'_, '_>| {
        if let Operand::Use(p) = o {
            let at = p.at.unwrap_or(node);
            if matches!(cx.tcx.kind(p.ty), TyKind::Ref(Mutbl::Mut, _)) {
                out.push((p.project(Proj::Deref, p.ty), Acc::Mut, at));
            } else if copy_of(p.ty, solver) {
                out.push((p.clone(), Acc::Read, at));
            } else {
                out.push((p.clone(), Acc::Move, at));
            }
        }
    };
    for blk in &order {
        let data = &cfg.blocks[blk.0 as usize];
        for (i, s) in data.stmts.iter().enumerate() {
            let out = &mut accs[b.point(blk.0, i as u32) as usize];
            if let StmtKind::Assign(d, rv) = &s.kind {
                if cfg.fakes.contains(&d.local) {
                    continue;
                }
                match rv {
                    Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => access_op(o, s.node, out, solver),
                    Rvalue::Binary(_, x, y) => {
                        access_op(x, s.node, out, solver);
                        access_op(y, s.node, out, solver);
                    }
                    Rvalue::Aggregate(_, os) => os.iter().for_each(|o| access_op(o, s.node, out, solver)),
                    Rvalue::Ref(m, p) => out.push((p.clone(), if *m == Mutbl::Mut { if s.two_phase { Acc::Reserve } else { Acc::Mut } } else { Acc::Shared }, p.at.unwrap_or(s.node))),
                    // (A discriminant read is not an access: a one-variant enum is not looked at.)
                    Rvalue::Discriminant(p) if !matches!(cx.tcx.kind(p.ty), TyKind::Adt(d, _) if cx.tcx.adts.get(&d).is_some_and(|a| a.variants.len() == 1)) => out.push((p.clone(), Acc::Read, p.at.unwrap_or(s.node))),
                    Rvalue::Discriminant(_) => {}
                    _ => {}
                }
                out.push((d.clone(), Acc::Write, d.at.unwrap_or(s.node)));
            }
        }
        if let Some((t, node)) = &data.term {
            let out = &mut accs[b.point(blk.0, data.stmts.len() as u32) as usize];
            match t {
                Term::Call { args, dest, .. } => {
                    for a in args {
                        access_op(a, *node, out, solver);
                    }
                    out.push((dest.clone(), Acc::Write, dest.at.unwrap_or(*node)));
                }
                Term::Switch { discr, .. } => access_op(discr, *node, out, solver),
                _ => {}
            }
        }
    }
    let call_dests: crate::hash::FastSet<u32> = order
        .iter()
        .filter_map(|bl| match &cfg.blocks[bl.0 as usize].term {
            // (A call of constants only may be promoted.)
            Some((Term::Call { dest, args, func, .. }, _)) if dest.proj.is_empty() && (!is_const_fn(cx, func) || args.iter().any(|a| matches!(a, Operand::Use(p) if !cfg.fn_paths.iter().any(|f| f.0 == p.local) && !matches!(cx.tcx.kind(p.ty), TyKind::FnDef(..) | TyKind::FnPtr(..))))) => Some(dest.local.0),
            _ => None,
        })
        .collect();
    let stmt_at = |pt: u32| -> Option<(u32, u32)> {
        let k = order.iter().rev().find(|bl| b.base[bl.0 as usize] <= pt)?;
        Some((k.0, pt - b.base[k.0 as usize]))
    };
    let succs = |pt: u32| -> Vec<u32> {
        let (bl, i) = stmt_at(pt).unwrap();
        let data = &cfg.blocks[bl as usize];
        if (i as usize) < data.stmts.len() {
            vec![pt + 1]
        } else {
            succ_blocks(bl as usize).into_iter().map(|s| b.base[s.0 as usize]).collect()
        }
    };
    let skip_scopes = b.env.as_ref().is_some_and(|sg| sg.ty_outlives.iter().any(|(t, _)| !matches!(t, RTy::Param(_))));
    let mut nloans = 0;
    for l in &b.loans {
        let p = &l.place;
        let local = &cfg.locals[p.local.0 as usize];
        let (owned, shared_behind) = {
            let mut t = local.ty;
            let (mut owned, mut sb) = (true, false);
            for pr in &p.proj {
                if matches!(pr, Proj::Deref) {
                    match cx.tcx.kind(t) {
                        TyKind::Ref(m, _) => {
                            owned = false;
                            sb |= m == Mutbl::Not;
                        }
                        TyKind::Ptr(..) => {
                            owned = false;
                            sb = true;
                        }
                        _ => {}
                    }
                }
                t = cx.after(t, pr);
            }
            (owned, sb)
        };
        let ignored = shared_behind
            || local.kind == LocalKind::Static
            || cfg.promoted_temps.contains(&p.local)
            || cfg.cell_temps.contains(&p.local)
            || cfg.fakes.contains(&p.local)
            || matches!(cx.tcx.kind(local.ty), TyKind::Closure(..) | TyKind::AsyncBlock(..) | TyKind::Coroutine(..) | TyKind::GenBlock(..))
            || (local.kind == LocalKind::Temp && !call_dests.contains(&p.local.0));
        let two_phase_mut = {
            let (bl, i) = (l.blk, l.idx);
            cfg.blocks[bl as usize].stmts[i as usize].two_phase && l.mutbl == Mutbl::Mut
        };
        // (What a macro made, such as `pin!`'s `super let`, is not modelled.)
        if mode() >= 3 {
            emit(format!("  loan of _{} vid {} ignored={} two_phase={} original={} pts={} ends={:?}", p.local.0, l.vid, ignored, two_phase_mut, original(l.node), sol.points(l.vid as usize).iter().count(), sol.ends(l.vid as usize).iter().collect::<Vec<_>>()));
        }
        if ignored || !original(l.node) {
            continue;
        }
        nloans += 1;
        if mode() >= 3 {
            for bl in &order {
                for (i, st) in cfg.blocks[bl.0 as usize].stmts.iter().enumerate() {
                    if let StmtKind::StorageDead(x) = &st.kind
                        && *x == p.local
                    {
                        let q = b.point(bl.0, i as u32);
                        let lv: Vec<u32> = problem.live.iter().filter(|(_, pt)| *pt == q).map(|(v, _)| *v).collect();
                        emit(format!("  loan {} StorageDead at pt {q} in-pts={} live-vids={:?}", l.vid, sol.points(l.vid as usize).contains(q as usize), lv));
                    }
                }
            }
        }
        let origin = b.point(l.blk, l.idx);
        let pol_pts;
        let pol_ends;
        let (pts, ends) = if polonius {
            let (p, e) = polonius_scope(np, nvt, nu, &succs, origin, l.vid, &pt_edges, &global_edges, &live_at, &adj_all, &ret_vids, &inv_vid);
            pol_pts = p;
            pol_ends = e;
            (&pol_pts, &pol_ends)
        } else {
            (sol.points(l.vid as usize), sol.ends(l.vid as usize))
        };
        // Where the loan reaches the returned value (not through a universal region: that would
        // join every use of `'static`), and the node of the edge that gets it there.
        let reach = ret_reach.get_or_insert_with(|| {
            let mut adj = vec![Vec::new(); nvt];
            for e in &problem.edges {
                adj[e.0 as usize].push((e.1, e.2));
            }
            adj
        });
        let ret_node = {
            let mut seen = vec![false; nvt];
            let mut stack = vec![(l.vid, 0u32)];
            let mut found = None;
            while let Some((v, w)) = stack.pop() {
                if std::mem::replace(&mut seen[v as usize], true) {
                    continue;
                }
                if ret_vids.contains(&v) {
                    found = Some(if w != 0 { NodeId(w) } else { l.node });
                    break;
                }
                for &(y, n) in &reach[v as usize] {
                    if (y as usize) >= nu as usize && !annotated.contains(&y) {
                        stack.push((y, if n != 0 { n } else { w }));
                    }
                }
            }
            found
        };
        // A local with a destructor that may read what it holds: rustc reports the borrow as
        // still in use when the destructor runs (E0597), once per local.
        let dtor = !matches!(cx.tcx.kind(local.ty), TyKind::Ref(..)) && solver.has_drop_impl(local.ty) && !dangles(local.ty);
        let report = |escapes: bool, reaches_end: bool, errors: &mut Vec<(ErrorKind, NodeId)>| {
            let hidden = matches!(cx.tcx.kind(cfg.locals[0].ty), TyKind::Opaque(..)) && (local.kind != LocalKind::Arg || ret_node == Some(l.node));
            if dtor && !p.proj.is_empty() && (escapes || reaches_end) {
                errors.push((ErrorKind::BorrowedByDestructor, l.node));
            } else if let (Some(n), false) = (ret_node, hidden) {
                errors.push((ErrorKind::ReturnsLocalData, n));
            } else {
                let kind = if local.kind == LocalKind::Temp { ErrorKind::TemporaryDropped } else { ErrorKind::DoesNotLiveLongEnough };
                errors.push((kind, l.node));
            }
        };
        // Escapes: the loan must outlast a universal region.
        let escapes = owned && !ends.is_empty();
        if escapes {
            report(true, false, &mut errors);
        }
        // (A where-clause that bounds an associated type or opaque result by a region, such as
        // `for<'a> T::Assoc<'a>: 'static`, is not read: what the call returns holds no loan.)
        if skip_scopes {
            continue;
        }
        // Where it is in scope.
        let mut seen = BitSet::new(np as usize);
        // (A two-phase borrow is only a shared one until the call that uses it.)
        let mut stack: Vec<u32> = if two_phase_mut {
            // (Activation: the first call, on each path, that takes the reference.)
            let StmtKind::Assign(rd, _) = &cfg.blocks[l.blk as usize].stmts[l.idx as usize].kind else { continue };
            let mut starts = Vec::new();
            let mut seen = BitSet::new(np as usize);
            let mut work = succs(origin);
            while let Some(q) = work.pop() {
                if !seen.insert(q as usize) {
                    continue;
                }
                let Some((bl, i)) = stmt_at(q) else { continue };
                let data = &cfg.blocks[bl as usize];
                if i as usize == data.stmts.len()
                    && let Some((Term::Call { args, .. }, _)) = &data.term
                    && args.iter().any(|a| matches!(a, Operand::Use(a) if a.local == rd.local))
                {
                    starts.extend(succs(q));
                    continue;
                }
                if let Some(StmtKind::Assign(d, _)) = data.stmts.get(i as usize).map(|s| &s.kind)
                    && d.local == rd.local
                {
                    continue;
                }
                work.extend(succs(q));
            }
            starts
        } else {
            succs(origin)
        };
        while let Some(q) = stack.pop() {
            if !pts.contains(q as usize) || !seen.insert(q as usize) {
                continue;
            }
            let Some((bl, i)) = stmt_at(q) else { continue };
            let data = &cfg.blocks[bl as usize];
            let mut killed = false;
            let mut skip = false;
            if let Some(s) = data.stmts.get(i as usize) {
                match &s.kind {
                    StmtKind::StorageDead(x) if *x == p.local => {
                        if mode() >= 3 {
                            emit(format!("  loan {} reaches StorageDead owned={owned} escapes={escapes}", l.vid));
                        }
                        if owned && !escapes {
                            report(false, true, &mut errors);
                        }
                        continue;
                    }
                    StmtKind::Assign(d, _) if d.local == p.local => {
                        killed = d.proj.is_empty() && !p.proj.is_empty();
                        skip = killed;
                    }
                    _ => {}
                }
            } else if let Some((Term::Call { dest, .. }, _)) = &data.term
                && dest.local == p.local
            {
                killed = dest.proj.is_empty() && !p.proj.is_empty();
                skip = killed;
            }
            if !skip {
                for (ap, kind, node) in &accs[q as usize] {
                    if l.capture || !conflicts(cx, cfg, p, ap, *kind) {
                        continue;
                    }
                    let e = match (l.mutbl, kind) {
                        (Mutbl::Mut, Acc::Read) => ErrorKind::UseWhileMutBorrowed,
                        (_, Acc::Move) => ErrorKind::MoveBorrowed,
                        (_, Acc::Write) => ErrorKind::AssignBorrowed,
                        (Mutbl::Mut, Acc::Shared) => ErrorKind::SharedWhileMutBorrowed,
                        (Mutbl::Mut, Acc::Mut | Acc::Reserve) => ErrorKind::MutBorrowTwice,
                        (Mutbl::Not, Acc::Mut) => ErrorKind::MutWhileShared,
                        _ => continue,
                    };
                    errors.push((e, *node));
                }
                // (An assignment to a prefix of the borrowed place kills the loan, after the error.)
                if accs[q as usize].iter().any(|(ap, k, _)| *k == Acc::Write && ap.local == p.local && ap.proj.len() <= p.proj.len() && ap.proj[..] == p.proj[..ap.proj.len()]) {
                    killed = true;
                }
            }
            if !killed {
                stack.extend(succs(q));
            }
        }
    }
    errors.sort_by_key(|e| (e.1, format!("{:?}", e.0)));
    errors.dedup();
    Some(Analysis { errors, np: np as usize, nv: nvt, edges: problem.edges.len(), loans: nloans })
}

/// Whether an access of kind `k` to `a` conflicts with a loan of `l`.
fn polonius_on() -> bool {
    static M: OnceLock<bool> = OnceLock::new();
    *M.get_or_init(|| std::env::var("EPITOME_POLONIUS").as_deref() != Ok("0"))
}

/// The location-sensitive scope of a loan (Polonius alpha): the loan sits in origin `r` after
/// `origin`; a subset edge `a: b` made at a point moves the loan from `a` to `b` there and on; the
/// loan is in scope at a point where an origin that holds it is live. Returns those points, and
/// the universal regions (as a set) that ever hold it.
#[allow(clippy::too_many_arguments)]
fn polonius_scope(np: u32, nv: usize, nu: u32, succs: &dyn Fn(u32) -> Vec<u32>, origin: u32, r: u32, pt_edges: &[Vec<(u32, u32)>], global: &[(u32, u32)], live_at: &[BitSet], adj_all: &[Vec<(u32, u32)>], ret: &[u32], inv_vid: &[bool]) -> (BitSet, BitSet) {
    let closure = |s: &mut BitSet, q: u32| loop {
        let mut ch = false;
        for &(a, b) in global.iter().chain(pt_edges[q as usize].iter()) {
            if s.contains(a as usize) && s.insert(b as usize) {
                ch = true;
            }
        }
        if !ch {
            break;
        }
    };
    let mut ins: Vec<Option<BitSet>> = vec![None; np as usize];
    let mut ends = BitSet::new(nu as usize);
    let mut work = Vec::new();
    let mut flow = |out: &BitSet, from: u32, ins: &mut Vec<Option<BitSet>>, work: &mut Vec<u32>, ends: &mut BitSet| {
        for u in 0..nu as usize {
            if out.contains(u) {
                ends.insert(u);
            }
        }
        for s in succs(from) {
            let slot = ins[s as usize].get_or_insert_with(|| BitSet::new(nv));
            if slot.union(out) || !work.contains(&s) && false {
                work.push(s);
            }
        }
    };
    let mut start = BitSet::new(nv);
    start.insert(r as usize);
    closure(&mut start, origin);
    flow(&start, origin, &mut ins, &mut work, &mut ends);
    while let Some(q) = work.pop() {
        let mut out = ins[q as usize].clone().unwrap();
        closure(&mut out, q);
        flow(&out, q, &mut ins, &mut work, &mut ends);
    }
    // A dead origin holding the loan also reaches universal regions (an escape) insensitively.
    {
        let mut seen = BitSet::new(nv);
        let mut st: Vec<usize> = Vec::new();
        for q in 0..np as usize {
            if let Some(s) = &ins[q] {
                st.extend(s.iter().filter(|&v| v >= nu as usize && !live_at[q].contains(v)));
            }
        }
        while let Some(v) = st.pop() {
            if !seen.insert(v) {
                continue;
            }
            if v < nu as usize {
                ends.insert(v);
            } else {
                st.extend(adj_all[v].iter().map(|&(x, _)| x as usize));
            }
        }
    }
    let reach: Vec<BitSet> = (0..np)
        .map(|p| {
            let mut r = BitSet::new(np as usize);
            let mut st = succs(p);
            while let Some(x) = st.pop() {
                if r.insert(x as usize) {
                    st.extend(succs(x));
                }
            }
            r
        })
        .collect();
    let mut pts = BitSet::new(np as usize);
    for q in 0..np as usize {
        if let Some(s) = &ins[q]
            && (s.iter().any(|v| live_at[q].contains(v)) || {
                // A dead origin holding the loan reaches live ones through the location-insensitive edges (not the universal ones: those are position dependent).
                // (The chain must use an edge made on another path than `q`'s: one made at a point
                // that reaches `q` was applied on the way there, one at a point `q` reaches is applied
                // when that point is; a later edge may follow an edge of another path.)
                let mut seen = [BitSet::new(nv), BitSet::new(nv)];
                let mut st: Vec<(usize, bool)> = s.iter().filter(|&v| !live_at[q].contains(v)).map(|v| (v, false)).collect();
                let mut hit = false;
                while let Some((v, par)) = st.pop() {
                    if v < nu as usize || ret.contains(&(v as u32)) || !seen[par as usize].insert(v) {
                        continue;
                    }
                    if par && inv_vid[v] && live_at[q].contains(v) {
                        hit = true;
                        break;
                    }
                    for &(x, p) in &adj_all[v] {
                        if p == u32::MAX {
                            st.push((x as usize, par));
                        } else if p as usize == q || reach[p as usize].contains(q) {
                        } else if reach[q].contains(p as usize) {
                            if par {
                                st.push((x as usize, par));
                            }
                        } else {
                            st.push((x as usize, true));
                        }
                    }
                }
                hit
            })
        {
            pts.insert(q);
        }
    }
    (pts, ends)
}

fn conflicts(cx: &Cx<'_, '_>, cfg: &Cfg, l: &Place, a: &Place, k: Acc) -> bool {
    if l.local != a.local {
        return false;
    }
    let n = l.proj.len().min(a.proj.len());
    for i in 0..n {
        match (&l.proj[i], &a.proj[i]) {
            (Proj::Field(x, _), Proj::Field(y, _)) if x != y => return false,
            (Proj::Downcast(x), Proj::Downcast(y)) if x != y => return false,
            // (The parts of a slice pattern are taken as apart.)
            (Proj::ConstIndex(..) | Proj::Subslice(..), Proj::ConstIndex(..) | Proj::Subslice(..)) if l.proj[i] != a.proj[i] => return false,
            _ => {}
        }
    }
    if k == Acc::Write && a.proj.len() < l.proj.len() {
        // (Assigning to a reference does not touch what it was lent.)
        let mut t = cfg.locals[l.local.0 as usize].ty;
        for (i, pr) in l.proj.iter().enumerate() {
            if i >= a.proj.len() && matches!(pr, Proj::Deref) && matches!(cx.tcx.kind(t), TyKind::Ref(..) | TyKind::Ptr(..)) {
                return false;
            }
            t = cx.after(t, pr);
        }
    }
    true
}

/// The node of an edge on a path from `u` to `v` (the last with a node).
fn witness(p: &Problem, u: u32, v: u32) -> Option<u32> {
    let mut adj: FastMap<u32, Vec<(u32, u32)>> = FastMap::default();
    for e in &p.edges {
        adj.entry(e.0).or_default().push((e.1, e.2));
    }
    let mut seen = crate::hash::FastSet::default();
    let mut stack = vec![(u, 0u32)];
    while let Some((x, w)) = stack.pop() {
        if x == v {
            return (w != 0).then_some(w);
        }
        if !seen.insert(x) {
            continue;
        }
        for &(y, n) in adj.get(&x).into_iter().flatten() {
            stack.push((y, if n != 0 { n } else { w }));
        }
    }
    None
}

#[allow(dead_code)]
fn _unused(_: &Solution) {}

/// Which slots of `t` are invariant (under a `&mut`, or by an ADT's variance). Unlike
/// `Cx::invariant_slots`, a parameter the variance table calls unused or contravariant is still
/// invariant behind a `&mut` (`&mut HashMap<&str, V>`): the table is imprecise there, and behind
/// `&mut` every use is invariant.
fn inv_slots(cx: &Cx<'_, '_>, t: Ty, inv: bool, out: &mut Vec<bool>) {
    use crate::regions::variance::{ParamKind, Variance};
    let tcx = cx.tcx;
    let start = out.len();
    let want = cx.slots(t) as usize;
    match tcx.kind(t) {
        TyKind::Ref(m, i) => {
            out.push(inv);
            inv_slots(cx, i, inv || m == Mutbl::Mut, out);
        }
        TyKind::Adt(d, args) => {
            if let Some(ps) = cx.var.of(d) {
                let lts: Vec<Variance> = ps.iter().filter(|p| p.kind == ParamKind::Lifetime).map(|p| p.variance).collect();
                let tys: Vec<Variance> = ps.iter().filter(|p| p.kind == ParamKind::Type).map(|p| p.variance).collect();
                for v in lts {
                    out.push(inv || v == Variance::Inv);
                }
                for (j, a) in tcx.tys(args).into_iter().enumerate() {
                    match tys.get(j) {
                        Some(Variance::Co) => inv_slots(cx, a, inv, out),
                        Some(Variance::Inv) => inv_slots(cx, a, true, out),
                        _ if inv => inv_slots(cx, a, true, out),
                        _ => out.extend(std::iter::repeat_n(false, cx.slots(a) as usize)),
                    }
                }
            }
        }
        TyKind::Tuple(l) => {
            for a in tcx.tys(l) {
                inv_slots(cx, a, inv, out);
            }
        }
        TyKind::Array(e, _) | TyKind::Slice(e) => inv_slots(cx, e, inv, out),
        // (An `impl Trait` is invariant in what it captures.)
        TyKind::Opaque(..) | TyKind::Projection(..) => out.push(true),
        _ => {}
    }
    out.resize(start + want, false);
}

/// Whether a value of type `t` can hold a borrow.
fn borrows(cx: &Cx<'_, '_>, t: Ty) -> bool {
    let tcx = cx.tcx;
    match tcx.kind(t) {
        TyKind::Ref(..) | TyKind::Opaque(..) | TyKind::Closure(..) | TyKind::AsyncBlock(..) | TyKind::Coroutine(..) | TyKind::GenBlock(..) => true,
        TyKind::Adt(d, args) => cx.lifetimes(d) > 0 || tcx.tys(args).into_iter().any(|a| borrows(cx, a)),
        TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|a| borrows(cx, a)),
        TyKind::Array(e, _) | TyKind::Slice(e) => borrows(cx, e),
        _ => false,
    }
}
