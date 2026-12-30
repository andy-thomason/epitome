//! Moves and initialisation: a value used before it has one (E0381) or after
//! it moved (E0382), a variable assigned twice that is not `mut` (E0384), and
//! what cannot be moved out of: a borrow (E0507), an array or slice element
//! (E0508), a type with a destructor (E0509).
//!
//! Each place the body names has a *move path*: a local, or a field of one (or
//! the contents of a `Box`). Three sets of them are followed through the
//! graph, each "may" (a path is in it if it is on any way here): not
//! initialised, moved, and initialised. A use of a path asks about it, what it
//! is part of and what is part of it: a moved field is a partly moved value.
//!
//! Whether a use of a place copies or moves it is the type's: `may_be_copy`
//! says "copy" unless it is known not to be, so an error that is not there is
//! never made for want of knowing.

use crate::error::{Code, ErrorKind};
use super::cfg::*;
use crate::ast::NodeId;
use crate::hash::{FastMap, FastSet};
use crate::ty::{ClosureId, Ty, TyCtxt, TyKind};
use crate::typeck::Solver;

/// An error found, before it has a position.
#[derive(Clone, Debug)]
pub struct Raw {
    pub kind: ErrorKind,
    pub node: NodeId,
    /// The variable it is about: of those that a variable has not got a value
    /// or has moved, only the first use (in the source) is reported.
    pub local: Option<Local>,
    /// What tells two errors at one place apart (the field of a struct update).
    pub sub: u32,
    /// Which of what moved it is about (one error for each).
    pub key: usize,
    /// The captured variable (of a closure's environment) it is about.
    pub upvar: Option<u32>,
}

/// Where the numbers of an array's elements start (among a struct's fields).
const ELEM: u32 = 1 << 20;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Step {
    /// A field (of this variant, for an enum's).
    Field(Option<u32>, u32),
    /// The contents of a `Box`.
    BoxDeref,
}

#[derive(Clone)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(n: usize) -> Bits {
        Bits(vec![0; n.div_ceil(64)])
    }
    fn get(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 == 1
    }
    fn set(&mut self, i: usize, v: bool) {
        if v {
            self.0[i / 64] |= 1 << (i % 64);
        } else {
            self.0[i / 64] &= !(1 << (i % 64));
        }
    }
    /// `self` with `o` added; whether that changed it.
    fn union(&mut self, o: &Bits) -> bool {
        let mut changed = false;
        for (a, b) in self.0.iter_mut().zip(&o.0) {
            let n = *a | *b;
            changed |= n != *a;
            *a = n;
        }
        changed
    }
}

#[derive(Clone)]
struct State {
    uninit: Bits,
    moved: Bits,
    init: Bits,
    /// Where each moved path was moved (those that reach here): rustc tells
    /// errors about one path apart by these.
    sites: std::collections::BTreeSet<(usize, NodeId)>,
}

impl State {
    fn union(&mut self, o: &State) -> bool {
        let a = self.uninit.union(&o.uninit);
        let b = self.moved.union(&o.moved);
        let c = self.init.union(&o.init);
        let n = self.sites.len();
        self.sites.extend(o.sites.iter().copied());
        a | b | c | (self.sites.len() != n)
    }
}

struct PathInfo {
    local: Local,
    parent: Option<usize>,
    /// The step from the parent.
    step: Option<Step>,
    /// Itself and everything below it.
    below: Vec<usize>,
}

/// Where a place stops being something to follow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stop {
    /// All of it is a path.
    No,
    /// Through a reference or pointer.
    Deref,
    /// Into an array or slice, by an index.
    Index,
}

struct An<'a, 'b, 's> {
    cfg: &'a Cfg,
    tcx: &'a TyCtxt<'s>,
    solver: &'a mut Solver<'b, 's>,
    paths: Vec<PathInfo>,
    index: FastMap<(Local, Vec<Step>), usize>,
    copy: FastMap<Ty, bool>,
    out: Vec<Raw>,
    reporting: bool,
    /// The statement being checked is in a match guard.
    in_guard: bool,
    /// The closures that can be called once only (see `calls_once`).
    once: &'a FastSet<ClosureId>,
    /// The closures that change what they captured: not copies of one another,
    /// as what they hold of it is a `&mut`.
    fn_mut: &'a FastSet<ClosureId>,
    /// The body of a closure asked to be `Fn` or `FnMut`: it moves nothing
    /// out of what it captured.
    repeats: bool,
    /// `Pin<&mut T>` is reborrowed where it is passed on (`pin_ergonomics`).
    pin_reborrow: bool,
    sub: u32,
    /// Which operand of an aggregate is being used (from 1), else 0.
    hint: u32,
    key: usize,
    /// The captured variable the error being made is about.
    upvar: Option<u32>,
    /// The statement being checked gives the return place a value.
    to_ret: bool,
    /// Where each block is in reverse post-order, and where the errors are.
    rpo: Vec<u32>,
    cur: u32,
    at_rpo: FastMap<(NodeId, Option<Local>, usize), u32>,
}

/// The errors of moves and initialisation in a body.
/// `order` is where a node is in the file: of several errors about one variable,
/// the first is the one.
/// Whether `cfg` is the body of a closure that moves out of what it captured:
/// it is only `FnOnce`, so calling it takes it.
pub fn calls_once<'b, 's>(cfg: &Cfg, tcx: &TyCtxt<'s>, solver: &mut Solver<'b, 's>) -> bool {
    if cfg.closure.is_none() {
        return false;
    }
    let mut an = An { rpo: reverse_post_order(cfg), cur: 0, at_rpo: FastMap::default(), sub: 0, hint: 0, key: 0, upvar: None, to_ret: false, pin_reborrow: false, cfg, tcx, solver, paths: Vec::new(), index: FastMap::default(), copy: FastMap::default(), out: Vec::new(), reporting: false, in_guard: false, once: &Default::default(), fn_mut: &Default::default(), repeats: false };
    let mut types = Vec::new();
    let mut take = |o: &Operand| {
        // (A `move(e)`'s value is the closure's own, moved out of it.)
        if let Operand::Const(n, t) = o
            && n == "move"
        {
            types.push(*t);
        }
        if let Operand::Use(p) = o
            && p.local == Local(1)
            && let Some((Proj::Field(i, _), rest)) = p.proj.split_first()
            && cfg.upvars.get(*i as usize).is_some_and(|u| u.1)
            && !rest.contains(&Proj::Deref)
        {
            types.push(p.ty);
        }
    };
    for b in cfg.reachable() {
        let data = &cfg.blocks[b.0 as usize];
        for s in &data.stmts {
            let StmtKind::Assign(_, rv) = &s.kind else { continue };
            match rv {
                Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => take(o),
                Rvalue::Binary(op, a, b) if !matches!(op.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=") => {
                    take(a);
                    take(b);
                }
                Rvalue::Aggregate(_, os) => os.iter().for_each(&mut take),
                _ => {}
            }
        }
        if let Some((Term::Call { args, .. }, _)) = &data.term {
            args.iter().for_each(&mut take);
        }
    }
    types.into_iter().any(|t| !matches!(tcx.kind(t), TyKind::Never) && !an.is_copy(t))
}

pub fn check<'b, 's>(cfg: &Cfg, tcx: &TyCtxt<'s>, solver: &mut Solver<'b, 's>, once: &FastSet<ClosureId>, fn_mut: &FastSet<ClosureId>, asked: &FastMap<ClosureId, u8>, order: &dyn Fn(NodeId) -> u32, pin_reborrow: bool) -> Vec<Raw> {
    let mut an = An { rpo: reverse_post_order(cfg), cur: 0, at_rpo: FastMap::default(), sub: 0, hint: 0, key: 0, upvar: None, to_ret: false, pin_reborrow, cfg, tcx, solver, paths: Vec::new(), index: FastMap::default(), copy: FastMap::default(), out: Vec::new(), reporting: false, in_guard: false, once, fn_mut, repeats: cfg.closure.is_some_and(|c| asked.get(&c).is_some_and(|&k| k < 2)) };
    an.run();
    let mut seen = std::collections::HashSet::new();
    an.out.retain(|r| seen.insert((r.kind.code(), r.node, r.sub, r.local, if r.kind.code() == Some(Code::E0508) { r.key } else { 0 })));
    // One error for a variable that is not there (rustc does the same): the
    // first use in the source.
    let mut first: FastMap<(Option<Code>, Local, usize), NodeId> = FastMap::default();
    for r in &an.out {
        if let (Some(l), Some(Code::E0381 | Code::E0382)) = (r.local, r.kind.code()) {
            // (The first in the order rustc visits the blocks: the later branch
            // of a loop's head, where the loop is left, comes first.)
            let rk = |n: NodeId| (an.at_rpo.get(&(n, r.local, r.key)).copied().unwrap_or(0), order(n));
            let e = first.entry((r.kind.code(), l, r.key)).or_insert(r.node);
            if rk(r.node) < rk(*e) {
                *e = r.node;
            }
        }
    }
    an.out.retain(|r| match (r.local, r.kind.code()) {
        (Some(l), Some(Code::E0381 | Code::E0382)) => first[&(r.kind.code(), l, r.key)] == r.node,
        _ => true,
    });
    an.out
}

impl<'a, 'b, 's> An<'a, 'b, 's> {
    // ---- paths ----

    fn pointee(&self, t: Ty) -> Option<Ty> {
        match self.tcx.kind(t) {
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) => Some(x),
            TyKind::Adt(d, l) if self.tcx.lang.get("owned_box") == Some(&d) => self.tcx.tys(l).first().copied(),
            _ => None,
        }
    }

    fn copies_by_structure(&mut self, t: Ty) -> bool {
        match self.tcx.kind(t) {
            TyKind::Pat(x, ..) => self.is_copy(x),
            TyKind::Adt(d, l) if self.pin_reborrow && self.tcx.lang.get("pin") == Some(&d) => {
                matches!(self.tcx.tys(l).first().map(|&x| self.tcx.kind(x)), Some(TyKind::Ref(crate::ty::Mutbl::Mut, _)))
            }
            _ => false,
        }
    }

    /// Whether `t` has no size known: a slice, `str` or `dyn`, or a struct
    /// that ends in one.
    fn is_unsized(&self, t: Ty) -> bool {
        match self.tcx.kind(t) {
            TyKind::Slice(_) | TyKind::Str | TyKind::Dyn(_) => true,
            TyKind::Adt(d, l) => {
                let Some(adt) = self.tcx.adts.get(&d) else { return false };
                if adt.kind != crate::ty::AdtKind::Struct {
                    return false;
                }
                let Some(f) = adt.variants.first().and_then(|v| v.fields.last()) else { return false };
                let ft = crate::ty::collect::subst(self.tcx, f.ty, &self.tcx.all_params(d), &self.tcx.tys(l));
                self.is_unsized(ft)
            }
            _ => false,
        }
    }

    fn is_box(&self, t: Ty) -> bool {
        matches!(self.tcx.kind(t), TyKind::Adt(d, _) if self.tcx.lang.get("owned_box") == Some(&d))
    }

    /// The steps of the part of `p` that is a path, and where the rest starts.
    fn steps(&self, p: &Place) -> (Vec<Step>, Stop) {
        let mut ty = self.cfg.locals[p.local.0 as usize].ty;
        let mut steps = Vec::new();
        let mut variant = None;
        for pr in &p.proj {
            match pr {
                Proj::Downcast(v) => variant = Some(*v),
                Proj::Field(i, fty) => {
                    // The fields of a union are one: giving one a value gives
                    // them all.
                    let union = matches!(self.tcx.kind(ty), TyKind::Adt(d, _) if self.tcx.adts.get(&d).is_some_and(|a| a.kind == crate::ty::AdtKind::Union));
                    steps.push(Step::Field(variant.take(), if union { 0 } else { *i }));
                    ty = *fty;
                }
                Proj::Deref => {
                    if self.is_box(ty) {
                        steps.push(Step::BoxDeref);
                        ty = self.pointee(ty).unwrap_or(ty);
                    } else {
                        return (steps, Stop::Deref);
                    }
                }
                Proj::ConstIndex(k, from_end, e, _) => match self.array_len(ty) {
                    Some(n) if *k <= n && (*from_end && *k >= 1 || !*from_end && *k < n) => {
                        let idx = if *from_end { n - *k } else { *k };
                        steps.push(Step::Field(None, ELEM + idx as u32));
                        ty = *e;
                    }
                    _ => return (steps, Stop::Index),
                },
                Proj::Index(..) | Proj::Subslice(..) => return (steps, Stop::Index),
            }
        }
        (steps, Stop::No)
    }

    fn array_len(&self, t: Ty) -> Option<u64> {
        match self.tcx.kind(t) {
            TyKind::Array(_, c) => match self.tcx.const_of(c) {
                crate::ty::Const::Value(v) if v < 4096 => Some(v as u64),
                _ => None,
            },
            _ => None,
        }
    }

    /// For `a[from..len - to]` of an array of known length held by value: the
    /// paths of the elements it is, and of the array.
    fn sub_paths(&self, p: &Place) -> Option<Vec<usize>> {
        let i = p.proj.iter().position(|x| matches!(x, Proj::Subslice(..)))?;
        let Proj::Subslice(from, to, _, _) = p.proj[i] else { return None };
        let mut base = p.clone();
        base.proj.truncate(i);
        let (mut steps, stop) = self.steps(&base);
        if stop != Stop::No {
            return None;
        }
        let n = self.array_len(self.type_before(p, i))?;
        let mut v = Vec::new();
        for k in from..n.saturating_sub(to) {
            steps.push(Step::Field(None, ELEM + k as u32));
            v.extend(self.index.get(&(p.local, steps.clone())).copied());
            steps.pop();
        }
        Some(v)
    }

    fn ensure(&mut self, local: Local, steps: &[Step]) -> usize {
        let mut parent = None;
        let mut idx = 0;
        for n in 0..=steps.len() {
            let key = (local, steps[..n].to_vec());
            idx = match self.index.get(&key) {
                Some(&i) => i,
                None => {
                    let i = self.paths.len();
                    self.paths.push(PathInfo { local, parent, step: n.checked_sub(1).map(|k| steps[k].clone()), below: Vec::new() });
                    self.index.insert(key, i);
                    i
                }
            };
            parent = Some(idx);
        }
        idx
    }

    /// The path of the part of `p` that is one.
    fn locate(&self, p: &Place) -> Option<(usize, Stop)> {
        let (steps, stop) = self.steps(p);
        self.index.get(&(p.local, steps)).map(|&i| (i, stop))
    }

    fn collect_places(&mut self) {
        let mut places: Vec<Place> = Vec::new();
        let op = |o: &Operand, v: &mut Vec<Place>| {
            if let Operand::Use(p) = o {
                v.push(p.clone());
            }
        };
        for b in self.cfg.reachable() {
            let data = &self.cfg.blocks[b.0 as usize];
            for s in &data.stmts {
                match &s.kind {
                    StmtKind::Assign(d, rv) => {
                        places.push(d.clone());
                        match rv {
                            Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => op(o, &mut places),
                            Rvalue::Binary(_, a, b) => {
                                op(a, &mut places);
                                op(b, &mut places);
                            }
                            Rvalue::Aggregate(_, os) => os.iter().for_each(|o| op(o, &mut places)),
                            Rvalue::Ref(_, p) | Rvalue::AddrOf(_, p) | Rvalue::CaptureRef(p) | Rvalue::Discriminant(p) | Rvalue::Len(p) => places.push(p.clone()),
                        }
                    }
                    StmtKind::StorageLive(l) | StmtKind::StorageDead(l) => places.push(Place::local(*l, self.cfg.locals[l.0 as usize].ty)),
                    StmtKind::Drop(_) => {}
                    StmtKind::MaybeInit(p) => places.push(p.clone()),
                }
            }
            match data.term.as_ref().map(|t| &t.0) {
                Some(Term::Switch { discr, .. }) => op(discr, &mut places),
                Some(Term::Call { func, args, dest, .. }) => {
                    if let Callee::Value(o) = func {
                        op(o, &mut places);
                    }
                    args.iter().for_each(|o| op(o, &mut places));
                    places.push(dest.clone());
                }
                _ => {}
            }
        }
        for i in 0..self.cfg.locals.len() {
            self.ensure(Local(i as u32), &[]);
        }
        for p in &places {
            let (steps, _) = self.steps(p);
            self.ensure(p.local, &steps);
            if let Some(i) = p.proj.iter().position(|x| matches!(x, Proj::Subslice(..)))
                && let Proj::Subslice(from, to, _, _) = p.proj[i]
            {
                let mut base = p.clone();
                base.proj.truncate(i);
                let (mut steps, stop) = self.steps(&base);
                if let (Stop::No, Some(n)) = (stop, self.array_len(self.type_before(p, i))) {
                    for k in from..n.saturating_sub(to) {
                        steps.push(Step::Field(None, ELEM + k as u32));
                        self.ensure(p.local, &steps);
                        steps.pop();
                    }
                }
            }
        }
        // What is below each path.
        let n = self.paths.len();
        let mut below: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
        for i in (0..n).rev() {
            if let Some(par) = self.paths[i].parent {
                let b = std::mem::take(&mut below[i]);
                below[par].extend(b.iter().copied());
                below[i] = b;
            }
        }
        for (i, b) in below.into_iter().enumerate() {
            self.paths[i].below = b;
        }
    }

    // ---- the analysis ----

    fn run(&mut self) {
        self.collect_places();
        let n = self.paths.len();
        let reach = self.cfg.reachable();
        // At the start: the parameters have values, nothing else does.
        let mut entry = State { uninit: Bits::new(n), moved: Bits::new(n), init: Bits::new(n), sites: Default::default() };
        for (i, d) in self.cfg.locals.iter().enumerate() {
            let root = self.index[&(Local(i as u32), Vec::new())];
            let arg = d.kind == LocalKind::Arg;
            for &p in &self.paths[root].below.clone() {
                entry.uninit.set(p, !arg);
                entry.init.set(p, arg);
            }
        }
        let empty = State { uninit: Bits::new(n), moved: Bits::new(n), init: Bits::new(n), sites: Default::default() };
        let mut states: Vec<Option<State>> = vec![None; self.cfg.blocks.len()];
        states[0] = Some(entry);
        let mut work: Vec<Block> = vec![Cfg::ENTRY];
        while let Some(b) = work.pop() {
            let mut st = states[b.0 as usize].clone().unwrap_or_else(|| empty.clone());
            self.block(b, &mut st);
            let succs = self.cfg.blocks[b.0 as usize].term.as_ref().map(|t| t.0.successors()).unwrap_or_default();
            for s in succs {
                match &mut states[s.0 as usize] {
                    Some(old) => {
                        if old.union(&st) {
                            work.push(s);
                        }
                    }
                    slot @ None => {
                        *slot = Some(st.clone());
                        work.push(s);
                    }
                }
            }
        }
        // Again, now to say what is wrong.
        self.reporting = true;
        for b in reach {
            if let Some(st) = &states[b.0 as usize] {
                let mut st = st.clone();
                self.block(b, &mut st);
            }
        }
    }

    fn block(&mut self, b: Block, st: &mut State) {
        self.cur = self.rpo[b.0 as usize];
        let data = &self.cfg.blocks[b.0 as usize];
        for s in &data.stmts {
            self.stmt(s, st);
        }
        if let Some((t, node)) = &data.term {
            self.term(t, *node, st);
        }
    }

    fn err(&mut self, kind: ErrorKind, node: NodeId, local: Option<Local>) {
        if self.reporting {
            let sub = std::mem::take(&mut self.sub);
            let key = std::mem::take(&mut self.key);
            let at = self.at_rpo.entry((node, local, key)).or_insert(self.cur);
            *at = (*at).min(self.cur);
            let upvar = self.upvar.take();
            self.out.push(Raw { kind, node, local, sub, key, upvar });
        }
    }

    fn is_copy(&mut self, t: Ty) -> bool {
        if let Some(&c) = self.copy.get(&t) {
            return c;
        }
        // A `&mut` is reborrowed where it is passed on, which typeck does not
        // always say: taken as a copy. So is `Pin<&mut T>`, and a pattern
        // type is as copy as the type it narrows. Nor is what has no size
        // moved.
        let c = matches!(self.tcx.kind(t), TyKind::Ref(crate::ty::Mutbl::Mut, _))
            || self.solver.may_be_copy(t)
            || self.is_unsized(t)
            || self.copies_by_structure(t);
        self.copy.insert(t, c);
        c
    }

    fn stmt(&mut self, s: &Stmt, st: &mut State) {
        self.in_guard = s.in_guard;
        match &s.kind {
            StmtKind::StorageLive(l) | StmtKind::StorageDead(l) => {
                // A variable that has just come, or gone, has no value.
                let root = self.index[&(*l, Vec::new())];
                for &p in &self.paths[root].below.clone() {
                    st.uninit.set(p, true);
                    st.moved.set(p, false);
                    st.init.set(p, false);
                }
            }
            StmtKind::Drop(_) => {}
            StmtKind::MaybeInit(p) => {
                if let Some((path, Stop::No)) = self.locate(p) {
                    for &q in &self.paths[path].below.clone() {
                        st.uninit.set(q, false);
                        st.moved.set(q, false);
                        st.init.set(q, true);
                    }
                }
            }
            StmtKind::Assign(dest, rv) => {
                self.to_ret = dest.local == Local(0);
                match rv {
                    // A `&mut` a pattern binds by value is moved out of what it
                    // matched (not reborrowed, as one passed on is).
                    // (A block's tail, a variable: noted when it is lowered.)
                    Rvalue::Use(Operand::Use(p)) if s.moved && p.proj.is_empty() && !self.solver.may_be_copy(p.ty) => self.mov(p, s.node, st),
                    Rvalue::Use(Operand::Use(p))
                        if dest.proj.is_empty()
                            && !p.proj.is_empty()
                            && self.cfg.locals[dest.local.0 as usize].kind == LocalKind::Var
                            && matches!(self.tcx.kind(p.ty), TyKind::Ref(crate::ty::Mutbl::Mut, _))
                            && !self.solver.may_be_copy(p.ty) =>
                    {
                        self.mov(p, s.node, st)
                    }
                    Rvalue::Use(o) | Rvalue::Unary(_, o) | Rvalue::Cast(o, _) | Rvalue::Repeat(o, _) => self.operand(o, s.node, st),
                    Rvalue::Binary(op, a, b) => {
                        // A comparison takes what it compares by reference.
                        let cmp = matches!(op.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=");
                        for o in [a, b] {
                            match o {
                                Operand::Use(p) if cmp => self.read(p, s.node, st),
                                _ => self.operand(o, s.node, st),
                            }
                        }
                    }
                    Rvalue::Aggregate(kind, os) => {
                        for (oi, o) in os.iter().enumerate() {
                            self.hint = oi as u32 + 1;
                            // A closure that captures a `&mut` by value has it
                            // (it is not reborrowed as an argument is).
                            match o {
                                Operand::Use(p)
                                    if matches!(kind, AggKind::Closure(c) if self.cfg.move_closures.contains(c) || self.in_guard)
                                        && matches!(self.tcx.kind(p.ty), TyKind::Ref(crate::ty::Mutbl::Mut, _))
                                        && !self.solver.may_be_copy(p.ty) =>
                                {
                                    self.mov(p, s.node, st)
                                }
                                // A `&mut` given to a tuple constructor's parameter of
                                // a type parameter (`Err(k)`) is moved: it is reborrowed
                                // only where a `&mut` is written.
                                Operand::Use(p)
                                    if p.proj.is_empty()
                                        && matches!(self.tcx.kind(p.ty), TyKind::Ref(crate::ty::Mutbl::Mut, _))
                                        && !self.solver.may_be_copy(p.ty)
                                        && let AggKind::Adt(d, v, _) = kind
                                        && let Some(var) = self.tcx.adts.get(d).and_then(|a| a.variants.get(*v as usize))
                                        && var.kind == crate::ty::CtorKind::Tuple
                                        && var.fields.get(oi).is_some_and(|f| matches!(self.tcx.kind(f.ty), TyKind::Param(_))) =>
                                {
                                    self.mov(p, s.node, st)
                                }
                                _ => self.operand(o, s.node, st),
                            }
                        }
                        self.hint = 0;
                    }
                    Rvalue::Ref(_, p) | Rvalue::AddrOf(_, p) | Rvalue::Discriminant(p) | Rvalue::Len(p) => self.read(p, s.node, st),
                    Rvalue::CaptureRef(p) => self.read_shallow(p, s.node, st),
                }
                self.assign(dest, s.node, st);
            }
        }
    }

    fn term(&mut self, t: &Term, node: NodeId, st: &mut State) {
        match t {
            Term::Switch { discr, .. } => self.operand(discr, node, st),
            Term::Call { func, args, dest, .. } => {
                if let Callee::Value(o) = func {
                    match o {
                        Operand::Use(p) if !p.proj.contains(&Proj::Deref) && matches!(self.tcx.kind(p.ty), TyKind::Closure(c, _, _) if self.once.contains(&c)) => self.mov(p, node, st),
                        // (Calling a closure that changes what it captured
                        // borrows it.)
                        Operand::Use(p) if matches!(self.tcx.kind(p.ty), TyKind::Closure(c, _, _) if self.fn_mut.contains(&c)) => self.read(p, node, st),
                        // (Nor does calling one that is `Fn`, if it is not `Copy`: it is
                        // borrowed before the arguments are made, where one that moves
                        // it is the error (`E0505`) the loans find.)
                        Operand::Use(p) if !p.proj.contains(&Proj::Deref) && matches!(self.tcx.kind(p.ty), TyKind::Closure(..)) => {}
                        _ => self.operand(o, node, st),
                    }
                }
                for (i, a) in args.iter().enumerate() {
                    // A `&mut` passed where the parameter is a type parameter
                    // is moved (it is reborrowed only where a `&mut` is
                    // written).
                    if let (Operand::Use(p), Callee::Fn(d, _)) = (a, func)
                        && matches!(self.tcx.kind(p.ty), TyKind::Ref(crate::ty::Mutbl::Mut, _))
                        && !self.solver.may_be_copy(p.ty)
                        && let Some(Some(sig)) = self.tcx.fn_sig.get(d.0 as usize)
                        && let Some(&decl) = self.tcx.tys(self.tcx.sig_of(*sig).inputs).get(i)
                        && matches!(self.tcx.kind(decl), TyKind::Param(_))
                    {
                        self.mov(p, node, st);
                        continue;
                    }
                    // A slice passed by value (`unsized_fn_params`) out of a
                    // reference: an element of a non-`Copy` slice cannot be moved.
                    if let Operand::Use(p) = a
                        && matches!(self.tcx.kind(p.ty), TyKind::Slice(_))
                        && p.proj.last() == Some(&Proj::Deref)
                        && !self.is_box(self.type_before(p, p.proj.len() - 1))
                    {
                        self.err(ErrorKind::MoveOutOfSlice, p.at.unwrap_or(node), None);
                        continue;
                    }
                    self.operand(a, node, st);
                }
                self.assign(dest, node, st);
            }
            _ => {}
        }
    }

    fn operand(&mut self, o: &Operand, node: NodeId, st: &mut State) {
        if let Operand::Use(p) = o {
            // No value of type `!` is made: what uses it is not reached.
            if matches!(self.tcx.kind(p.ty), TyKind::Never) {
                return;
            }
            if let Some(Proj::Subslice(_, _, _, e)) = p.proj.last()
                && (self.sub_paths(p).is_some()
                    // (Of an array behind a reference: a move out of it.)
                    || !self.in_closure_env(p) && p.proj.contains(&Proj::Deref) && matches!(self.tcx.kind(self.type_before(p, p.proj.len() - 1)), TyKind::Array(..)))
            {
                // (An array's part has a size: it moves unless its elements copy.)
                if self.is_copy(*e) {
                    self.read(p, node, st);
                } else {
                    self.mov(p, node, st);
                }
                return;
            }
            if self.is_copy(p.ty) && !matches!(self.tcx.kind(p.ty), TyKind::Closure(c, _, _) if self.fn_mut.contains(&c)) {
                // A `&mut` that is `Copy` (by a bound that cannot hold) copied
                // out from behind a `&`: an implicit `&mut **t`.
                if matches!(self.tcx.kind(p.ty), TyKind::Ref(crate::ty::Mutbl::Mut, _)) && self.to_ret && !p.proj.is_empty() && self.solver.implements_lang(p.ty, "copy") {
                    let mut ty = self.cfg.locals[p.local.0 as usize].ty;
                    let mut behind = false;
                    for pr in &p.proj {
                        match pr {
                            Proj::Field(_, t) => ty = *t,
                            Proj::Deref => {
                                behind |= matches!(self.tcx.kind(ty), TyKind::Ref(crate::ty::Mutbl::Not, _));
                                ty = self.pointee(ty).unwrap_or(ty);
                            }
                            _ => {}
                        }
                    }
                    if behind {
                        self.err(ErrorKind::BorrowBehindShared, p.at.unwrap_or(node), None);
                    }
                }
                self.read(p, node, st);
            } else {
                self.mov(p, node, st);
            }
        }
    }

    /// Asks whether the part of `p` that is a path can be used.
    fn read(&mut self, p: &Place, node: NodeId, st: &State) {
        if let Some(v) = self.sub_paths(p) {
            for q in v {
                self.check_use(q, p.at.unwrap_or(node), st);
            }
            return;
        }
        let Some((path, _)) = self.locate(p) else { return };
        self.check_use(path, p.at.unwrap_or(node), st);
    }

    fn root_local(&self, path: usize) -> Local {
        self.paths[path].local
    }

    /// `read`, but not of the parts: what is moved out of a variable does not
    /// stop a closure capturing the rest.
    fn read_shallow(&mut self, p: &Place, node: NodeId, st: &State) {
        let Some((path, _)) = self.locate(p) else { return };
        self.check_use_in(path, p.at.unwrap_or(node), st, false);
    }

    fn check_use(&mut self, path: usize, node: NodeId, st: &State) {
        self.check_use_in(path, node, st, true);
    }

    fn check_use_in(&mut self, path: usize, node: NodeId, st: &State, parts: bool) {
        let local = self.root_local(path);
        // What it is part of, itself, and what is part of it.
        let mut related: Vec<usize> = if parts { self.paths[path].below.clone() } else { vec![path] };
        let mut up = self.paths[path].parent;
        while let Some(a) = up {
            related.push(a);
            up = self.paths[a].parent;
        }
        if self.cfg.locals[local.0 as usize].kind == LocalKind::Var
            && related.iter().any(|&r| st.moved.get(r))
            && related.iter().any(|&r| st.uninit.get(r))
        {
            self.err(ErrorKind::Uninitialized, node, Some(local));
        } else if let Some(&m) = related.iter().filter(|&&r| st.moved.get(r)).min() {
            self.key = self.site_key(st, m);
            // (Of a closure's captured variable: which one.)
            if local == Local(1) && self.cfg.closure.is_some() {
                let mut at = path;
                while let Some(par) = self.paths[at].parent {
                    if self.paths[par].parent.is_none() {
                        break;
                    }
                    at = par;
                }
                if let Some(Step::Field(_, i)) = self.paths[at].step {
                    self.upvar = Some(i);
                }
            }
            self.err(ErrorKind::UseOfMoved, node, Some(local));
        } else if related.iter().any(|&r| st.uninit.get(r)) {
            self.err(ErrorKind::Uninitialized, node, Some(local));
        }
    }

    /// The type of the place after the first `n` projections.
    /// Whether `p` is what a closure captured: a field of its environment.
    fn in_closure_env(&self, p: &Place) -> bool {
        self.cfg.closure.is_some() && p.local == Local(1) && matches!(p.proj.first(), Some(Proj::Field(..)))
    }

    fn type_before(&self, p: &Place, n: usize) -> Ty {
        let mut ty = self.cfg.locals[p.local.0 as usize].ty;
        for pr in &p.proj[..n] {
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

    fn mov(&mut self, p: &Place, node: NodeId, st: &mut State) {
        let node = p.at.unwrap_or(node);
        if self.in_guard && self.cfg.guard_locals.contains(&p.local) && !self.solver.may_be_copy(p.ty) {
            self.err(ErrorKind::MoveOutOfBorrow, node, None);
            return;
        }
        let Some((path, mut stop)) = self.locate(p) else { return };
        let sub = self.sub_paths(p);
        match &sub {
            Some(v) => {
                for &q in v {
                    self.check_use(q, node, st);
                }
                stop = Stop::No;
            }
            None => self.check_use(path, node, st),
        }
        if self.cfg.locals[p.local.0 as usize].kind == LocalKind::Static {
            self.err(ErrorKind::MoveOutOfStatic, node, None);
            return;
        }
        // What cannot be moved out of. (An element of an array or slice is
        // the more particular error, behind a reference or not.)
        let mut behind = false;
        for (i, pr) in p.proj.iter().enumerate() {
            let base = self.type_before(p, i);
            match pr {
                Proj::Deref if !self.is_box(base) => behind = true,
                Proj::Subslice(..) if sub.is_some() && !behind => {}
                Proj::Index(..) | Proj::Subslice(..) => {
                    self.err(ErrorKind::MoveOutOfIndex, node, None);
                    return;
                }
                Proj::ConstIndex(..) if behind || matches!(self.tcx.kind(base), TyKind::Slice(_)) => {
                    // (One error for each place it is moved out of.)
                    {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        (p.local, &p.proj[..i]).hash(&mut h);
                        self.key = (h.finish() as usize) | 1;
                    }
                    self.err(ErrorKind::MoveOutOfSlice, node, None);
                    return;
                }
                Proj::Field(..) if !behind && self.solver.has_drop_impl(base) => {
                    self.sub = self.hint;
                    self.err(ErrorKind::MoveOutOfDrop, node, None);
                    return;
                }
                _ => {}
            }
        }
        if behind {
            // What a closure moves out of a variable it has by reference is
            // not an error of the closure's: how it captured it is typeck's
            // guess.
            // (The one deref a variable held by reference has is the capture's;
            // another, through a reference the variable is, is a real one.)
            let derefs = p.proj.iter().enumerate().filter(|(i, pr)| **pr == Proj::Deref && !self.is_box(self.type_before(p, *i))).count();
            let captured = match p.proj.first() {
                Some(Proj::Field(i, _)) if self.in_closure_env(p) => usize::from(!self.cfg.upvars.get(*i as usize).is_some_and(|u| u.1)),
                _ => 0,
            };
            if !self.in_closure_env(p) || self.repeats || derefs > captured {
                // (Of an `async` closure's captured variable, the error is at the closure.)
                let at = if self.repeats && self.in_closure_env(p) && self.cfg.closure.is_some_and(|c| self.cfg.async_closures.contains(&c)) { self.cfg.node } else { node };
                self.err(ErrorKind::MoveOutOfBorrow, at, None);
            }
            return;
        }
        if self.repeats && p.local == Local(1) && matches!(p.proj.first(), Some(Proj::Field(..))) {
            let at = if self.cfg.closure.is_some_and(|c| self.cfg.async_closures.contains(&c)) { self.cfg.node } else { node };
            self.err(ErrorKind::MoveOutOfBorrow, at, None);
            return;
        }
        if let Some(v) = sub {
            for q in v {
                for &r in &self.paths[q].below.clone() {
                    st.moved.set(r, true);
                    st.sites.insert((r, node));
                }
            }
        } else if stop == Stop::No {
            for &q in &self.paths[path].below.clone() {
                st.moved.set(q, true);
                st.sites.insert((q, node));
            }
        }
    }

    /// What errors about the moved path `m` are told apart by: where it was
    /// moved (the set of places, as rustc has it).
    fn site_key(&self, st: &State, m: usize) -> usize {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let mut any = false;
        for (q, n) in st.sites.range((m, NodeId(0))..(m + 1, NodeId(0))) {
            (q, n).hash(&mut h);
            any = true;
        }
        if any { (h.finish() as usize) | 1 } else { m }
    }

    fn assign(&mut self, dest: &Place, node: NodeId, st: &mut State) {
        let Some((path, stop)) = self.locate(dest) else { return };
        if stop != Stop::No {
            // Through a reference: it must be there, and nothing changes.
            self.check_use(path, node, st);
            return;
        }
        // A part of what is moved or not there cannot be assigned.
        let mut up = self.paths[path].parent;
        while let Some(a) = up {
            if st.moved.get(a) {
                let mut m = a;
                let mut u = self.paths[a].parent;
                while let Some(x) = u {
                    if st.moved.get(x) {
                        m = x;
                    }
                    u = self.paths[x].parent;
                }
                self.key = self.site_key(st, m);
                self.err(ErrorKind::AssignToPartOfMoved, node, Some(dest.local));
                break;
            }
            if st.uninit.get(a) {
                self.err(ErrorKind::PartlyInitialized, node, Some(dest.local));
                break;
            }
            up = self.paths[a].parent;
        }
        // A variable that is not `mut` is assigned once.
        if dest.proj.is_empty() {
            let d = &self.cfg.locals[dest.local.0 as usize];
            if matches!(d.kind, LocalKind::Var | LocalKind::Arg) && !d.mutable && st.init.get(path) {
                self.err(ErrorKind::AssignTwice, node, None);
            }
        }
        for &q in &self.paths[path].below.clone() {
            st.sites.retain(|(p, _)| *p != q);
            st.uninit.set(q, false);
            st.moved.set(q, false);
            st.init.set(q, true);
        }
    }
}

/// Where each block is in a reverse post-order from the entry, the targets of a
/// branch visited in order.
fn reverse_post_order(cfg: &Cfg) -> Vec<u32> {
    let n = cfg.blocks.len();
    let mut seen = vec![false; n];
    let mut post = Vec::new();
    // (block, next successor to visit)
    let mut stack: Vec<(usize, Vec<Block>, usize)> = Vec::new();
    seen[0] = true;
    let succ = |b: usize| cfg.blocks[b].term.as_ref().map(|t| t.0.successors()).unwrap_or_default();
    stack.push((0, succ(0), 0));
    while let Some((b, ss, i)) = stack.pop() {
        if i < ss.len() {
            let next = ss[i].0 as usize;
            stack.push((b, ss, i + 1));
            if !std::mem::replace(&mut seen[next], true) {
                stack.push((next, succ(next), 0));
            }
        } else {
            post.push(b);
        }
    }
    let mut out = vec![u32::MAX; n];
    for (k, b) in post.iter().rev().enumerate() {
        out[*b] = k as u32;
    }
    out
}
