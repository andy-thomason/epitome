//! The frame of an `async` body: which of its locals live in the future.
//!
//! A body is lowered with every local in a stack slot of the `poll`
//! function (and the function's drop flags too). Only what is live across
//! a suspension (an `.await` or a `yield`) has to be kept in the future, so
//! this works out, over the finished function, which slots those are and
//! where in the frame each goes:
//!
//! - A slot live (written, and to be read again) at one suspension only is
//!   in the storage of that state, which the storage of the other states
//!   overlaps.
//! - A slot live across several is in the prefix, which all states share.
//! - What is never live across one stays a stack slot.
//!
//! A slot whose address is held across a suspension (a borrowed local, or
//! one whose address was passed to a call that may keep it) is live
//! wherever the holder is; where the address is stored somewhere that is
//! not a slot, it is live across every suspension.
//!
//! A drop flag whose value is known where control suspends is replaced by
//! that value first (and the branches on it folded), as drop elaboration
//! does, so the value it guards is not kept just because a drop of it is
//! written after the suspension.
//!
//! Where the analysis is unsure the slot is kept.

use crate::hash::FastMap;
use epitome_ir::module::{Attr, BinOp, BlockId, CastOp, ConstKind, Function, GepFlags, ICmpPred, InstId, LocalDef, LocalId, Module, Op, Value};
use epitome_ir::types::Type;

/// A stack slot of an `async` body, made while lowering it.
pub(crate) struct Slot {
    /// Its address: the `alloca`.
    pub addr: Value,
    pub size: u64,
    pub align: u64,
    /// A drop flag (a byte).
    pub flag: bool,
}

/// A call argument the callee cannot write through (a private attribute, removed again).
pub(crate) const READONLY: &[u8] = b"epitome.readonly";

fn is_ro(a: &epitome_ir::module::CallArg) -> bool {
    a.attrs.iter().any(|x| matches!(x, Attr::Str { key, .. } if key.as_slice() == READONLY))
}

/// What the frame needs.
pub(crate) struct Plan {
    pub size: u64,
    pub align: u64,
}

/// A suspension: its state, the block that returns (suspends), the block that resumes.
pub(crate) type Susp = (i64, BlockId, BlockId);

// ---- bit sets ----

fn has(s: &[u64], i: usize) -> bool {
    s[i / 64] >> (i % 64) & 1 == 1
}

fn add(s: &mut [u64], i: usize) -> bool {
    let m = 1u64 << (i % 64);
    let w = &mut s[i / 64];
    let new = *w & m == 0;
    *w |= m;
    new
}

fn or(d: &mut [u64], s: &[u64]) -> bool {
    let mut ch = false;
    for (x, y) in d.iter_mut().zip(s) {
        let n = *x | *y;
        ch |= n != *x;
        *x = n;
    }
    ch
}

fn members(s: &[u64]) -> Vec<usize> {
    let mut v = Vec::new();
    for (k, &w) in s.iter().enumerate() {
        let mut w = w;
        while w != 0 {
            let b = w.trailing_zeros() as usize;
            v.push(k * 64 + b);
            w &= w - 1;
        }
    }
    v
}

// ---- the control flow ----

/// The flow of control as the future runs it: a suspension is followed by
/// the block that resumes it (the way back in, through the dispatch, is not
/// an edge).
struct Graph {
    succ: Vec<Vec<usize>>,
    pred: Vec<Vec<usize>>,
    /// The blocks control can reach, in layout order.
    order: Vec<usize>,
}

fn graph(f: &Function, suspends: &[Susp], enter: BlockId) -> Graph {
    let nb = f.blocks.len();
    let resumes: Vec<BlockId> = suspends.iter().map(|s| s.2).collect();
    let mut succ = vec![Vec::new(); nb];
    for &b in &f.layout {
        let mut v: Vec<usize> = f.successors(b).iter().map(|x| x.index()).collect();
        if b == enter {
            v.retain(|x| !resumes.iter().any(|r| r.index() == *x));
        }
        for &(_, sb, rb) in suspends {
            if sb == b {
                v.push(rb.index());
            }
        }
        v.sort_unstable();
        v.dedup();
        succ[b.index()] = v;
    }
    let mut seen = vec![false; nb];
    let mut stack = vec![f.entry().index()];
    seen[f.entry().index()] = true;
    while let Some(b) = stack.pop() {
        for &s in &succ[b] {
            if !seen[s] {
                seen[s] = true;
                stack.push(s);
            }
        }
    }
    let order: Vec<usize> = f.layout.iter().map(|b| b.index()).filter(|&b| seen[b]).collect();
    let mut pred = vec![Vec::new(); nb];
    for &b in &order {
        for &s in &succ[b] {
            pred[s].push(b);
        }
    }
    Graph { succ, pred, order }
}

// ---- what the module says about instructions ----

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ck {
    Other,
    /// `memcpy`, `memmove`: destination, source, length.
    Copy,
    /// `memset`: destination, byte, length.
    Set,
    /// Does not touch the slots.
    Ignore,
}

struct Info {
    ck: Vec<Ck>,
    /// The length a `Copy` or `Set` has, if known.
    len: Vec<Option<u64>>,
    /// The bytes a `store` writes, if known.
    ssize: Vec<Option<u64>>,
}

fn scalar_size(m: &Module, ty: epitome_ir::types::TypeId, ptr_bytes: u64) -> Option<u64> {
    match m.types.get(ty) {
        Type::Int(b) => Some((*b as u64).div_ceil(8)),
        Type::Ptr(_) => Some(ptr_bytes),
        Type::Float => Some(4),
        Type::Double => Some(8),
        Type::Half | Type::BFloat => Some(2),
        _ => None,
    }
}

fn value_ty(m: &Module, f: &Function, v: &Value) -> Option<epitome_ir::types::TypeId> {
    match v {
        Value::Local(l) => Some(f.locals[l.index()].ty),
        Value::Const(c) => Some(m.consts.get(*c).ty),
        Value::Metadata(_) => None,
    }
}

fn const_u64(m: &Module, v: &Value) -> Option<u64> {
    match v {
        Value::Const(c) => match &m.consts.get(*c).kind {
            ConstKind::Int(a) => a.to_i64().map(|x| x as u64),
            _ => None,
        },
        _ => None,
    }
}

fn info(m: &Module, f: &Function, ptr_bytes: u64) -> Info {
    let n = f.insts.len();
    let mut info = Info { ck: vec![Ck::Other; n], len: vec![None; n], ssize: vec![None; n] };
    for (i, inst) in f.insts.iter().enumerate() {
        match &inst.op {
            Op::Store { value, .. } => {
                info.ssize[i] = value_ty(m, f, value).and_then(|t| scalar_size(m, t, ptr_bytes));
            }
            Op::Call(c) | Op::Invoke { call: c, .. } => {
                let name = match &c.callee {
                    Value::Const(k) => match &m.consts.get(*k).kind {
                        ConstKind::Global(g) => m.globals[g.index()].name.clone(),
                        _ => None,
                    },
                    _ => None,
                };
                let name = name.unwrap_or_default();
                let ck = if name.starts_with("llvm.memcpy") || name.starts_with("llvm.memmove") {
                    Ck::Copy
                } else if name.starts_with("llvm.memset") {
                    Ck::Set
                } else if name.starts_with("llvm.lifetime") || name.starts_with("llvm.dbg") || name.starts_with("llvm.assume") || name.starts_with("llvm.donothing") {
                    Ck::Ignore
                } else {
                    Ck::Other
                };
                info.ck[i] = ck;
                if matches!(ck, Ck::Copy | Ck::Set) && c.args.len() >= 3 {
                    info.len[i] = const_u64(m, &c.args[2].value);
                }
            }
            _ => {}
        }
    }
    info
}

// ---- which slots an address may be of ----

struct Taint {
    w: usize,
    /// Per local: the slots whose address its value may hold.
    loc: Vec<u64>,
    /// Per slot: the slots whose address its contents may hold.
    holds: Vec<u64>,
    /// Per slot: its address is stored somewhere that is not a slot.
    esc: Vec<bool>,
    zero: Vec<u64>,
}

impl Taint {
    fn of(&self, v: &Value) -> Vec<u64> {
        match v {
            Value::Local(l) => self.loc[l.index() * self.w..][..self.w].to_vec(),
            _ => self.zero.clone(),
        }
    }
    fn add_loc(&mut self, l: usize, t: &[u64]) -> bool {
        or(&mut self.loc[l * self.w..][..self.w], t)
    }
    fn add_holds(&mut self, s: usize, t: &[u64]) -> bool {
        or(&mut self.holds[s * self.w..][..self.w], t)
    }
    fn held(&self, s: usize) -> Vec<u64> {
        self.holds[s * self.w..][..self.w].to_vec()
    }
}

fn slot_map(slots: &[Slot]) -> FastMap<u32, usize> {
    let mut m = FastMap::default();
    for (i, s) in slots.iter().enumerate() {
        if let Value::Local(l) = s.addr {
            m.insert(l.0, i);
        }
    }
    m
}

fn taint(f: &Function, info: &Info, slots: &[Slot], g: &Graph) -> Taint {
    let ns = slots.len();
    let w = ns.div_ceil(64).max(1);
    let mut t = Taint { w, loc: vec![0; f.locals.len() * w], holds: vec![0; ns * w], esc: vec![false; ns], zero: vec![0; w] };
    for (s, sl) in slots.iter().enumerate() {
        if let Value::Local(l) = sl.addr {
            add(&mut t.loc[l.index() * w..][..w], s);
        }
    }
    loop {
        let mut ch = false;
        for &b in &g.order {
            for &i in &f.blocks[b].insts {
                let inst = &f.insts[i.index()];
                let res = inst.result.map(|l| l.index());
                match &inst.op {
                    Op::Alloca { .. } => {}
                    Op::Load { ptr, .. } => {
                        if let Some(r) = res {
                            for s in members(&t.of(ptr)) {
                                let h = t.held(s);
                                ch |= t.add_loc(r, &h);
                            }
                        }
                    }
                    Op::Store { value, ptr, .. } => {
                        let (v, p) = (t.of(value), t.of(ptr));
                        if p.iter().all(|&x| x == 0) {
                            for s in members(&v) {
                                if !t.esc[s] {
                                    t.esc[s] = true;
                                    ch = true;
                                }
                            }
                        } else {
                            for s in members(&p) {
                                ch |= t.add_holds(s, &v);
                            }
                        }
                    }
                    Op::Call(c) | Op::Invoke { call: c, .. } => match info.ck[i.index()] {
                        Ck::Copy if c.args.len() >= 2 => {
                            let (d, s) = (t.of(&c.args[0].value), t.of(&c.args[1].value));
                            let mut contents = vec![0u64; w];
                            for x in members(&s) {
                                or(&mut contents, &t.held(x));
                            }
                            if d.iter().all(|&x| x == 0) {
                                for x in members(&contents) {
                                    if !t.esc[x] {
                                        t.esc[x] = true;
                                        ch = true;
                                    }
                                }
                            } else {
                                for x in members(&d) {
                                    ch |= t.add_holds(x, &contents);
                                }
                            }
                        }
                        Ck::Copy | Ck::Set | Ck::Ignore => {}
                        Ck::Other => {
                            let mut all = vec![0u64; w];
                            let mut writable = vec![0u64; w];
                            for a in &c.args {
                                let v = t.of(&a.value);
                                or(&mut all, &v);
                                if !is_ro(a) {
                                    or(&mut writable, &v);
                                }
                            }
                            or(&mut all, &t.of(&c.callee));
                            if let Some(r) = res {
                                ch |= t.add_loc(r, &all);
                            }
                            for s in members(&writable) {
                                // (A slot holding its own address needs nothing more of it.)
                                let mut others = all.clone();
                                others[s / 64] &= !(1u64 << (s % 64));
                                ch |= t.add_holds(s, &others);
                            }
                        }
                    },
                    Op::Ret(Some(v)) => {
                        for s in members(&t.of(v)) {
                            if !t.esc[s] {
                                t.esc[s] = true;
                                ch = true;
                            }
                        }
                    }
                    op => {
                        if let Some(r) = res {
                            let mut all = vec![0u64; w];
                            op.for_each_value(|v| {
                                or(&mut all, &t.of(v));
                            });
                            ch |= t.add_loc(r, &all);
                        }
                    }
                }
            }
        }
        if !ch {
            break;
        }
    }
    t
}

// ---- reads, writes and kills ----

#[derive(Default)]
struct Ev {
    reads: Vec<usize>,
    writes: Vec<usize>,
    /// Written as a whole.
    kills: Vec<usize>,
    /// A copy of one slot, whole, to another (destination, source): free if they share a place.
    copy: Option<(usize, usize)>,
}

fn exact(v: &Value, size: Option<u64>, slots: &[Slot], map: &FastMap<u32, usize>) -> Option<usize> {
    let Value::Local(l) = v else { return None };
    let s = *map.get(&l.0)?;
    (size? >= slots[s].size).then_some(s)
}

fn events(f: &Function, t: &Taint, info: &Info, slots: &[Slot], map: &FastMap<u32, usize>, i: InstId) -> Ev {
    let mut e = Ev::default();
    let inst = &f.insts[i.index()];
    match &inst.op {
        Op::Load { ptr, .. } => e.reads = members(&t.of(ptr)),
        Op::Store { volatile, atomic, ptr, .. } => {
            e.writes = members(&t.of(ptr));
            if !volatile && atomic.is_none() {
                e.kills.extend(exact(ptr, info.ssize[i.index()], slots, map));
            }
        }
        Op::AtomicRmw { ptr, .. } | Op::CmpXchg { ptr, .. } => {
            e.reads = members(&t.of(ptr));
            e.writes = e.reads.clone();
        }
        Op::Call(c) | Op::Invoke { call: c, .. } => match info.ck[i.index()] {
            Ck::Copy if c.args.len() >= 2 => {
                e.reads = members(&t.of(&c.args[1].value));
                e.writes = members(&t.of(&c.args[0].value));
                e.kills.extend(exact(&c.args[0].value, info.len[i.index()], slots, map));
                if let (Some(d), Some(sr)) = (exact(&c.args[0].value, info.len[i.index()], slots, map), exact(&c.args[1].value, info.len[i.index()], slots, map))
                    && d != sr
                    && slots[d].size == slots[sr].size
                    && info.len[i.index()] == Some(slots[d].size)
                {
                    e.copy = Some((d, sr));
                }
            }
            Ck::Set if !c.args.is_empty() => {
                e.writes = members(&t.of(&c.args[0].value));
                e.kills.extend(exact(&c.args[0].value, info.len[i.index()], slots, map));
            }
            Ck::Ignore | Ck::Copy | Ck::Set => {}
            Ck::Other => {
                for a in &c.args {
                    let m = members(&t.of(&a.value));
                    if m.is_empty() {
                        continue;
                    }
                    let sret = a.attrs.iter().any(|x| matches!(x, Attr::Type { name, .. } if name == "sret"));
                    if !is_ro(a) {
                        e.writes.extend(&m);
                    }
                    if sret {
                        // (Written whole, on return.)
                        e.kills.extend(exact(&a.value, Some(u64::MAX), slots, map));
                    } else {
                        e.reads.extend(&m);
                    }
                }
            }
        },
        _ => {}
    }
    e
}

// ---- known drop flags ----

const BOT: i32 = i32::MIN;
const TOP: i32 = i32::MAX;

fn join(a: i32, b: i32) -> i32 {
    if a == BOT {
        b
    } else if b == BOT || a == b {
        a
    } else {
        TOP
    }
}

fn cint(m: &Module, v: &Value) -> Option<(u32, u64)> {
    let Value::Const(c) = v else { return None };
    let k = m.consts.get(*c);
    match &k.kind {
        ConstKind::Int(a) if a.bits() <= 64 => Some((a.bits(), a.low_u64())),
        _ => None,
    }
}

fn mask(bits: u32, v: u64) -> u64 {
    if bits >= 64 { v } else { v & ((1u64 << bits) - 1) }
}

fn sext(bits: u32, v: u64) -> i64 {
    if bits >= 64 { v as i64 } else { ((v << (64 - bits)) as i64) >> (64 - bits) }
}

/// Replaces the loads of drop flags whose value is known there with it and
/// folds what then has a known value, branches on it too. Whether it did.
fn fold_flags(m: &mut Module, f: &mut Function, slots: &[Slot], suspends: &[Susp], enter: BlockId) -> bool {
    let g = graph(f, suspends, enter);
    // The flags used only by loads and stores of constants.
    let mut cand: FastMap<u32, usize> = FastMap::default();
    let mut ids: Vec<u32> = Vec::new();
    for sl in slots {
        if sl.flag
            && let Value::Local(l) = sl.addr
        {
            cand.insert(l.0, ids.len());
            ids.push(l.0);
        }
    }
    if ids.is_empty() {
        return false;
    }
    let mut total = vec![0usize; ids.len()];
    let mut ok = vec![0usize; ids.len()];
    for &b in &f.layout {
        for &i in &f.blocks[b.index()].insts {
            let op = &f.insts[i.index()].op;
            op.for_each_value(|v| {
                if let Value::Local(l) = v
                    && let Some(&k) = cand.get(&l.0)
                {
                    total[k] += 1;
                }
            });
            match op {
                Op::Load { ptr: Value::Local(l), volatile: false, atomic: None, .. } => {
                    if let Some(&k) = cand.get(&l.0) {
                        ok[k] += 1;
                    }
                }
                Op::Store { ptr: Value::Local(l), value, volatile: false, atomic: None, .. } => {
                    if let Some(&k) = cand.get(&l.0)
                        && cint(m, value).is_some()
                    {
                        ok[k] += 1;
                    }
                }
                _ => {}
            }
        }
    }
    let alive: Vec<bool> = (0..ids.len()).map(|k| total[k] == ok[k]).collect();
    if !alive.iter().any(|&a| a) {
        return false;
    }
    let nc = ids.len();
    let nb = f.blocks.len();
    let mut inn: Vec<Vec<i32>> = vec![vec![BOT; nc]; nb];
    inn[f.entry().index()] = vec![TOP; nc];
    // (The transfer of a block, as the value of each flag after it.)
    let step = |m: &Module, f: &Function, b: usize, st: &mut Vec<i32>, mut on_load: Option<&mut Vec<(LocalId, i32)>>| {
        for &i in &f.blocks[b].insts {
            match &f.insts[i.index()].op {
                Op::Store { ptr: Value::Local(l), value, .. } => {
                    if let Some(&k) = cand.get(&l.0) {
                        st[k] = match cint(m, value) {
                            Some((bits, v)) => {
                                let x = sext(bits, v);
                                if (-1000..=1000).contains(&x) { x as i32 } else { TOP }
                            }
                            None => TOP,
                        };
                    }
                }
                Op::Load { ptr: Value::Local(l), .. } => {
                    if let Some(&k) = cand.get(&l.0)
                        && let Some(out) = on_load.as_deref_mut()
                        && let Some(r) = f.insts[i.index()].result
                    {
                        out.push((r, st[k]));
                    }
                }
                _ => {}
            }
        }
    };
    let mut changed = true;
    let mut rounds = 0;
    while changed && rounds < 64 {
        changed = false;
        rounds += 1;
        for &b in &g.order {
            let mut st = if b == f.entry().index() { vec![TOP; nc] } else { vec![BOT; nc] };
            for &p in &g.pred[b] {
                let mut o = inn[p].clone();
                step(m, f, p, &mut o, None);
                for k in 0..nc {
                    st[k] = join(st[k], o[k]);
                }
            }
            if st != inn[b] {
                inn[b] = st;
                changed = true;
            }
        }
    }
    let mut rep: FastMap<u32, Value> = FastMap::default();
    for &b in &g.order {
        let mut st = inn[b].clone();
        let mut loads = Vec::new();
        step(m, f, b, &mut st, Some(&mut loads));
        for (r, v) in loads {
            if v != BOT && v != TOP {
                let ty = f.locals[r.index()].ty;
                if matches!(m.types.get(ty), Type::Int(_)) {
                    let c = m.const_int(ty, v as i64);
                    rep.insert(r.0, c);
                }
            }
        }
    }
    let mut any = !rep.is_empty();
    if rep.is_empty() {
        return false;
    }
    // (The loads are no longer wanted.)
    let gone: Vec<u32> = rep.keys().copied().collect();
    for b in f.layout.clone() {
        let insts = &f.insts;
        f.blocks[b.index()].insts.retain(|i| !insts[i.index()].result.is_some_and(|r| gone.contains(&r.0)));
    }
    // Fold what is known, to a fixed point.
    for _ in 0..16 {
        apply(f, &rep);
        let mut new: FastMap<u32, Value> = FastMap::default();
        let order: Vec<BlockId> = f.layout.clone();
        for &b in &order {
            let list = f.blocks[b.index()].insts.clone();
            for &i in &list {
                let Some(r) = f.insts[i.index()].result else { continue };
                if rep.contains_key(&r.0) {
                    continue;
                }
                let rty = f.locals[r.index()].ty;
                let rbits = match m.types.get(rty) {
                    Type::Int(b) if *b <= 64 => *b,
                    _ => 0,
                };
                let folded: Option<Value> = match &f.insts[i.index()].op {
                    Op::ICmp { pred, lhs, rhs, .. } => match (cint(m, lhs), cint(m, rhs)) {
                        (Some((bits, a)), Some((_, c))) => {
                            let (ua, uc, sa, sc) = (mask(bits, a), mask(bits, c), sext(bits, a), sext(bits, c));
                            let t = match pred {
                                ICmpPred::Eq => ua == uc,
                                ICmpPred::Ne => ua != uc,
                                ICmpPred::Ugt => ua > uc,
                                ICmpPred::Uge => ua >= uc,
                                ICmpPred::Ult => ua < uc,
                                ICmpPred::Ule => ua <= uc,
                                ICmpPred::Sgt => sa > sc,
                                ICmpPred::Sge => sa >= sc,
                                ICmpPred::Slt => sa < sc,
                                ICmpPred::Sle => sa <= sc,
                            };
                            (rbits == 1).then(|| m.const_int(rty, t as i64))
                        }
                        _ => None,
                    },
                    Op::Cast { op, value, .. } if rbits > 0 => match (op, cint(m, value)) {
                        (CastOp::Trunc | CastOp::ZExt, Some((bits, v))) => Some(m.const_int(rty, mask(bits, v) as i64)),
                        (CastOp::SExt, Some((bits, v))) => Some(m.const_int(rty, sext(bits, v))),
                        _ => None,
                    },
                    Op::Binary { op, lhs, rhs, .. } if rbits > 0 => match (cint(m, lhs), cint(m, rhs)) {
                        (Some((bits, a)), Some((_, c))) => {
                            let v = match op {
                                BinOp::And => Some(a & c),
                                BinOp::Or => Some(a | c),
                                BinOp::Xor => Some(a ^ c),
                                BinOp::Add => Some(a.wrapping_add(c)),
                                BinOp::Sub => Some(a.wrapping_sub(c)),
                                _ => None,
                            };
                            v.map(|v| m.const_int(rty, mask(bits, v) as i64))
                        }
                        _ => None,
                    },
                    Op::Select { cond, then_value, else_value, .. } => cint(m, cond).map(|(_, c)| if c & 1 == 1 { *then_value } else { *else_value }),
                    Op::Freeze(v) => cint(m, v).map(|_| *v),
                    _ => None,
                };
                if let Some(v) = folded {
                    new.insert(r.0, v);
                }
            }
        }
        // The branches on constants.
        for &b in &order {
            let Some(t) = f.terminator(b) else { continue };
            if let Op::CondBr { cond, then_dest, else_dest } = f.insts[t.index()].op.clone()
                && let Some((_, c)) = cint(m, &cond)
            {
                let (to, other) = if c & 1 == 1 { (then_dest, else_dest) } else { (else_dest, then_dest) };
                f.insts[t.index()].op = Op::Br(to);
                any = true;
                if to != other {
                    let list = f.blocks[other.index()].insts.clone();
                    for i in list {
                        if let Op::Phi { incoming, .. } = &mut f.insts[i.index()].op {
                            incoming.retain(|(_, p)| *p != b);
                        } else {
                            break;
                        }
                    }
                }
            }
        }
        if new.is_empty() {
            break;
        }
        rep = new;
    }
    any
}

/// Replaces the uses of the locals in `rep`.
fn apply(f: &mut Function, rep: &FastMap<u32, Value>) {
    for inst in f.insts.iter_mut() {
        inst.op.for_each_value_mut(|v| {
            if let Value::Local(l) = v
                && let Some(n) = rep.get(&l.0)
            {
                *v = *n;
            }
        });
    }
}

// ---- the allocation ----

/// Finds the slots live across a suspension, and puts them in the frame
/// (the address of `lp`, plus an offset) in place of their stack slots.
/// `start` is where the first poll begins.
#[allow(clippy::too_many_arguments)]
pub(crate) fn allocate(m: &mut Module, f: &mut Function, slots: &[Slot], suspends: &[Susp], enter: BlockId, start: BlockId, lp: Value, ptr_bytes: u64) -> Result<Plan, String> {
    let r = allocate_slots(m, f, slots, suspends, enter, start, lp, ptr_bytes);
    for inst in f.insts.iter_mut() {
        if let Some(c) = inst.op.call_mut() {
            for a in &mut c.args {
                a.attrs.retain(|x| !matches!(x, Attr::Str { key, .. } if key.as_slice() == READONLY));
            }
        }
    }
    r
}

#[allow(clippy::too_many_arguments)]
fn allocate_slots(m: &mut Module, f: &mut Function, slots: &[Slot], suspends: &[Susp], enter: BlockId, start: BlockId, lp: Value, ptr_bytes: u64) -> Result<Plan, String> {
    for _ in 0..4 {
        if !fold_flags(m, f, slots, suspends, enter) {
            break;
        }
    }
    let ns = slots.len();
    let nk = suspends.len();
    if ns == 0 || nk == 0 {
        return Ok(Plan { size: 0, align: 1 });
    }
    let g = graph(f, suspends, enter);
    let inf = info(m, f, ptr_bytes);
    let tn = taint(f, &inf, slots, &g);
    let map = slot_map(slots);
    let w = tn.w;
    let nb = f.blocks.len();
    // What each slot's contents lead to (the slots whose address it holds, and theirs).
    let mut reach: Vec<Vec<u64>> = (0..ns).map(|s| tn.held(s)).collect();
    loop {
        let mut ch = false;
        for s in 0..ns {
            for h in members(&reach[s].clone()) {
                if h < ns && h != s {
                    let r = reach[h].clone();
                    ch |= or(&mut reach[s], &r);
                }
            }
        }
        if !ch {
            break;
        }
    }
    // The events of each instruction, and per block: read before written
    // whole, written whole, written at all.
    let mut evs: Vec<Option<Ev>> = (0..f.insts.len()).map(|_| None).collect();
    let mut gen_ = vec![vec![0u64; w]; nb];
    let mut kill = vec![vec![0u64; w]; nb];
    let mut wr = vec![vec![0u64; w]; nb];
    for &b in &g.order {
        for &i in &f.blocks[b].insts {
            let mut e = events(f, &tn, &inf, slots, &map, i);
            // (A callee may follow what an address it is given leads to.)
            if matches!(f.insts[i.index()].op, Op::Call(_) | Op::Invoke { .. }) && inf.ck[i.index()] == Ck::Other {
                let mut more = vec![0u64; w];
                for &s in &e.reads {
                    or(&mut more, &reach[s]);
                }
                for s in members(&more) {
                    if s < ns && !e.reads.contains(&s) {
                        e.reads.push(s);
                    }
                }
            }
            for &s in &e.reads {
                if !has(&kill[b], s) {
                    add(&mut gen_[b], s);
                }
            }
            for &s in &e.kills {
                add(&mut kill[b], s);
                add(&mut wr[b], s);
            }
            for &s in &e.writes {
                add(&mut wr[b], s);
            }
            evs[i.index()] = Some(e);
        }
    }
    // Live: read later before written whole. Backwards.
    let mut live_in = vec![vec![0u64; w]; nb];
    loop {
        let mut ch = false;
        for &b in g.order.iter().rev() {
            let mut out = vec![0u64; w];
            for &s in &g.succ[b] {
                or(&mut out, &live_in[s]);
            }
            let mut n = vec![0u64; w];
            for k in 0..w {
                n[k] = gen_[b][k] | (out[k] & !kill[b][k]);
            }
            if n != live_in[b] {
                live_in[b] = n;
                ch = true;
            }
        }
        if !ch {
            break;
        }
    }
    // Written (maybe) before. Forwards.
    let mut init_in = vec![vec![0u64; w]; nb];
    let mut init_out = vec![vec![0u64; w]; nb];
    loop {
        let mut ch = false;
        for &b in &g.order {
            let mut n = vec![0u64; w];
            for &p in &g.pred[b] {
                or(&mut n, &init_out[p]);
            }
            init_in[b] = n.clone();
            or(&mut n, &wr[b]);
            if n != init_out[b] {
                init_out[b] = n;
                ch = true;
            }
        }
        if !ch {
            break;
        }
    }
    // The suspensions each slot is live across.
    let kw = nk.div_ceil(64).max(1);
    let mut across = vec![vec![0u64; kw]; ns];
    let mut pinned = vec![false; ns];
    for (k, &(_, sb, rb)) in suspends.iter().enumerate() {
        if !g.order.contains(&sb.index()) {
            continue;
        }
        let live = &live_in[rb.index()];
        let init = &init_out[sb.index()];
        for s in members(live) {
            if s >= ns {
                continue;
            }
            if has(init, s) {
                add(&mut across[s], k);
            } else if slots[s].flag {
                // Read before it is set: the zero the frame starts as.
                pinned[s] = true;
            }
        }
    }
    for s in members(&live_in[start.index()]) {
        if s < ns && slots[s].flag {
            pinned[s] = true;
        }
    }
    // (Where an address is kept that is not in a slot, anything may be using it.)
    let everywhere: Vec<bool> = (0..ns).map(|s| tn.esc[s] || pinned[s]).collect();
    let in_frame: Vec<bool> = (0..ns).map(|s| everywhere[s] || across[s].iter().any(|&x| x != 0)).collect();
    // Which slots are live (and set) together anywhere: they must not share room.
    let mut conflict = vec![vec![0u64; w]; ns];
    for &b in &g.order {
        let list = &f.blocks[b].insts;
        // init after each instruction
        let mut init_after: Vec<Vec<u64>> = Vec::with_capacity(list.len());
        let mut cur = init_in[b].clone();
        for &i in list {
            if let Some(e) = &evs[i.index()] {
                for &s in e.writes.iter().chain(&e.kills) {
                    add(&mut cur, s);
                }
            }
            init_after.push(cur.clone());
        }
        let mut live = vec![0u64; w];
        for &s in &g.succ[b] {
            or(&mut live, &live_in[s]);
        }
        for (n, &i) in list.iter().enumerate().rev() {
            let empty = Ev::default();
            let e = evs[i.index()].as_ref().unwrap_or(&empty);
            let init_b = if n == 0 { &init_in[b] } else { &init_after[n - 1] };
            let init_a = &init_after[n];
            let mut u = vec![0u64; w];
            for k in 0..w {
                u[k] = live[k] & init_a[k];
            }
            let mut before = live.clone();
            for &s in &e.kills {
                before[s / 64] &= !(1u64 << (s % 64));
            }
            for &s in &e.reads {
                add(&mut before, s);
            }
            for k in 0..w {
                u[k] |= before[k] & init_b[k];
            }
            for &s in e.reads.iter().chain(&e.writes).chain(&e.kills) {
                add(&mut u, s);
            }
            let mut cliques = Vec::new();
            if let Some((d, sr)) = e.copy {
                // (The two of a copy may share a place, unless the source is wanted after.)
                let wanted_after = has(&live, sr) && has(init_a, sr);
                u[d / 64] &= !(1u64 << (d % 64));
                u[sr / 64] &= !(1u64 << (sr % 64));
                let (mut ud, mut us) = (u.clone(), u.clone());
                add(&mut ud, d);
                add(&mut us, sr);
                if wanted_after {
                    add(&mut ud, sr);
                }
                cliques.push(ud);
                cliques.push(us);
            } else {
                cliques.push(u);
            }
            for u in cliques {
                let ms = members(&u);
                if ms.len() > 1 {
                    for &s in &ms {
                        if s < ns {
                            or(&mut conflict[s], &u);
                        }
                    }
                }
            }
            live = before;
        }
    }
    if std::env::var_os("EPITOME_FRAME_DEBUG").is_some() {
        for s in 0..ns {
            eprintln!("slot {s}: size {} align {} flag {} esc {} pinned {} across {:?} conflicts {:?}", slots[s].size, slots[s].align, slots[s].flag, tn.esc[s], pinned[s], members(&across[s]), members(&conflict[s]));
        }
    }
    // The places: the biggest first, each at the lowest place clear of
    // the slots it conflicts with that have one.
    let round = |x: u64, a: u64| x.div_ceil(a) * a;
    let mut order: Vec<usize> = (0..ns).filter(|&s| in_frame[s]).collect();
    order.sort_by_key(|&s| (std::cmp::Reverse(everywhere[s]), std::cmp::Reverse(slots[s].align), std::cmp::Reverse(slots[s].size), s));
    let mut place: Vec<Option<u64>> = vec![None; ns];
    // The copies of a whole slot to another: they share a place if they can.
    let mut copies: Vec<(InstId, usize, usize)> = Vec::new();
    for &b in &g.order {
        for &i in &f.blocks[b].insts {
            if let Some(e) = &evs[i.index()]
                && let Some((d, sr)) = e.copy
            {
                copies.push((i, d, sr));
            }
        }
    }
    let mut align = 1u64;
    let mut end = 0u64;
    for &s in &order {
        let a = slots[s].align;
        // The slots in the way.
        let hard = |t: usize| everywhere[s] || everywhere[t] || has(&conflict[s], t) || has(&conflict[t], s);
        let partners: Vec<usize> = copies.iter().filter_map(|&(_, d, sr)| if d == s { Some(sr) } else if sr == s { Some(d) } else { None }).collect();
        // The place of a copy's other end, if nothing else is in the way there.
        let mut shared = None;
        for &t in &partners {
            if let Some(off) = place[t]
                && slots[t].size == slots[s].size
                && off % a == 0
                && !hard(t)
                && !order.iter().any(|&u| u != t && place[u].is_some_and(|o| hard(u) && o < off + slots[s].size && off < o + slots[u].size))
            {
                shared = Some(off);
                break;
            }
        }
        let mut taken: Vec<(u64, u64)> = Vec::new();
        for &t in &order {
            if let Some(off) = place[t]
                && (hard(t) || partners.contains(&t))
            {
                taken.push((off, off + slots[t].size));
            }
        }
        taken.sort_unstable();
        let mut at = 0u64;
        for (lo, hi) in taken {
            if round(at, a) + slots[s].size <= lo {
                break;
            }
            at = at.max(hi);
        }
        let at = shared.unwrap_or(round(at, a));
        place[s] = Some(at);
        end = end.max(at + slots[s].size);
        align = align.max(a);
    }
    if align > 16 {
        return Err("an `async` body with a value aligned to more than 16".into());
    }
    if order.is_empty() {
        return Ok(Plan { size: 0, align: 1 });
    }
    // The slots in the frame become addresses in it, made in the dispatch.
    let i8t = m.types.int(8);
    let i64t = m.types.int(64);
    let ptr = m.types.ptr(0);
    let mut moved: Vec<InstId> = Vec::new();
    for &s in &order {
        let off = place[s].unwrap();
        let Value::Local(l) = slots[s].addr else { continue };
        let LocalDef::Inst(d) = f.locals[l.index()].def else { continue };
        let k = m.const_int(i64t, off as i64);
        f.insts[d.index()].op = Op::Gep { flags: GepFlags::default(), source_ty: i8t, ptr: lp, indices: Box::new([k]) };
        f.locals[l.index()].ty = ptr;
        moved.push(d);
    }
    // (A copy to the place it is from is no copy.)
    let free: Vec<InstId> = copies.iter().filter(|&&(_, d, sr)| in_frame[d] && in_frame[sr] && place[d] == place[sr]).map(|c| c.0).collect();
    for b in f.layout.clone() {
        if b != enter {
            f.blocks[b.index()].insts.retain(|i| !moved.contains(i) && !free.contains(i));
        }
    }
    let list = &mut f.blocks[enter.index()].insts;
    let at = list.len().saturating_sub(1);
    for (n, i) in moved.iter().enumerate() {
        list.insert(at + n, *i);
    }
    Ok(Plan { size: round(end, align), align })
}
