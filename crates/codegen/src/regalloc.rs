//! Register allocation: linear scan over live ranges.
//!
//! Instruction `n` reads its operands at position `2n` and writes its
//! results at `2n + 1`, so a value last read by an instruction can share a
//! register with the value it writes. Liveness is worked out per block,
//! and each virtual register gets one segment per block it is live in,
//! from where it becomes live to where it dies or the block ends.
//!
//! Physical registers have fixed stretches where they are taken: an
//! argument from its copy to the call, a result from the call to its copy,
//! and every caller-saved register at each call. Values live across a call
//! therefore end up in callee-saved registers. Copies give hints, so that a
//! copy's two sides often share a register and the copy disappears.
//! Before that, copies into values nothing reads go, and the two sides of
//! a copy whose live ranges never meet, or meet holding the same value
//! (neither written where the other is live), are made one value
//! (coalescing); where the allocation then spills, the one without
//! coalescing is made too, and the smaller kept.
//!
//! Lists of registers (`st2 {z3.s, z4.s}`) are placed before anything
//! else: selection copies each member into a value of its own, the list's
//! values take consecutive registers together, and the copies' hints draw
//! the values copied into them back to those registers (a value may share
//! a register with its own copies there). A result is also
//! drawn, more weakly, to an operand whose value ends where it starts,
//! for two-address shapes.
//!
//! When no register is free, a value may take one from values that are
//! cheaper to spill: those whose uses are sparser over their ranges (their
//! weight, uses and definitions over length, is less; a quarter of that
//! for a constant or address, made again at each use if spilled), which
//! then try again (each is moved so at most once). Otherwise the value goes to a
//! stack slot and is stored after each definition, so that memory always
//! has it. Its range is then split by blocks: a register free for all of
//! its stretch in a block may hold it there, chosen where the reads it
//! saves (weighted by loop depth) outweigh the loads entering those
//! blocks take (`split_by_blocks`). In the rest of its blocks it is
//! loaded into a scratch register (`x16`, `x17`, `x15`) before each use,
//! or once for a run of uses where a register is free between them; or,
//! where the instruction has a form that reads that operand from memory
//! (x86's `addq 8(%rsp), %rax`, `Target::folds`), read from its slot.

use std::collections::{HashMap, HashSet};

use crate::mir::*;
use crate::target::Target;

/// The registers an instruction reads and writes, including implicit ones.
fn regs_of(t: &Target, inst: &MInst) -> (Vec<Reg>, Vec<Reg>) {
    let (d, u) = inst.defs_uses(t);
    let reg = |k: usize| match inst.ops[k] {
        MOp::Reg(r) => Some(r),
        _ => None,
    };
    let mut defs: Vec<Reg> = d.into_iter().filter_map(reg).collect();
    let mut uses: Vec<Reg> = u.into_iter().filter_map(reg).collect();
    defs.extend(inst.imp_defs.iter().map(|&r| Reg::P(r)));
    uses.extend(inst.imp_uses.iter().map(|&r| Reg::P(r)));
    // The zero register and the stack pointer are not allocated.
    let fixed = |r: &Reg| *r == Reg::P(t.machine.sp) || t.machine.zero.is_some_and(|z| *r == Reg::P(z));
    defs.retain(|r| !fixed(r));
    uses.retain(|r| !fixed(r));
    (defs, uses)
}

type Interval = (u32, u32);

/// Where a physical register is taken: closed intervals, kept as their
/// union, disjoint and by start, so that whether an interval meets any of
/// them is one lookup (the last one starting at or before its end).
#[derive(Default, Clone)]
struct Busy(std::collections::BTreeMap<u32, u32>);

impl Busy {
    fn meets(&self, (a, b): Interval) -> bool {
        self.0.range(..=b).next_back().is_some_and(|(_, &e)| e >= a)
    }

    fn add(&mut self, (mut a, mut b): Interval) {
        while let Some((&s, &e)) = self.0.range(..=b).next_back() {
            if e < a {
                break;
            }
            self.0.remove(&s);
            a = a.min(s);
            b = b.max(e);
        }
        self.0.insert(a, b);
    }

    /// Takes away a value's intervals, added when they met nothing already
    /// there. They may meet each other (an empty block's segment shares its
    /// position with the next block's), so it is their union that is one
    /// entry each.
    fn remove(&mut self, segs: &[Interval]) {
        let mut k = 0;
        while k < segs.len() {
            let (a, mut b) = segs[k];
            k += 1;
            while k < segs.len() && segs[k].0 <= b {
                b = b.max(segs[k].1);
                k += 1;
            }
            let e = self.0.remove(&a);
            debug_assert_eq!(e, Some(b), "an interval merged with another value's cannot be taken away");
        }
    }
}

/// Allocates registers. Spill code needs scratch registers (`scratch`,
/// `fp-scratch`), and so do frames too big for an instruction's offsets;
/// a function that needs neither may use them like any others. So the
/// first attempt, for a small frame, allocates the scratch registers too,
/// and is kept if nothing spills: the function then has no scratch
/// registers, and anything after that would need one says so. Otherwise
/// the allocation is made again with them kept free.
pub fn allocate(t: &Target, f: &mut MFunc) -> Result<(), String> {
    let slots: u64 = f.slots.iter().map(|s| s.size + s.align).sum();
    let small = !f.dynamic_stack && slots + f.out_size.max(0) as u64 + 512 < 4000;
    allocate_as(t, f, small)
}

/// Each block's `term_start` must be where its terminator starts: inside
/// the block, with no branch (no instruction naming a block) before it.
/// Spill code for a block's way out goes there (`split_by_blocks`'s loads
/// before the terminator); a pass that adds or removes instructions before
/// it without moving it would put that code after a jump, where it never
/// runs.
fn check_term_starts(f: &MFunc) -> Result<(), String> {
    for (bi, b) in f.blocks.iter().enumerate() {
        let early = b.insts[..b.term_start.min(b.insts.len())]
            .iter()
            .any(|i| matches!(i.op, Opcode::Instr(_)) && i.ops.iter().any(|o| matches!(o, MOp::Label(_))));
        if b.term_start > b.insts.len() || early {
            return Err(format!("{}: block {bi}'s terminator is not where the block says it starts", f.name));
        }
    }
    Ok(())
}

/// Allocates registers keeping the scratch registers free: for a frame
/// that turned out to need one (`frame::NEEDS_SCRATCH`).
pub fn allocate_keeping_scratch(t: &Target, f: &mut MFunc) -> Result<(), String> {
    allocate_as(t, f, false)
}

fn allocate_as(t: &Target, f: &mut MFunc, try_scratch: bool) -> Result<(), String> {
    check_term_starts(f)?;
    let before = f.clone();
    if try_scratch && !(f.abi.scratch.is_empty() && f.abi.fp_scratch.is_empty()) {
        let kept = f.abi.clone();
        f.abi.scratch.clear();
        f.abi.fp_scratch.clear();
        if allocate_with(t, f, true, true)? {
            return Ok(());
        }
        f.abi = kept;
    }
    let slots = f.slots.len();
    allocate_with(t, f, false, true)?;
    // Coalesced values live longer, so where registers ran out, the
    // allocation without coalescing may do better: the one of fewer
    // instructions is kept.
    if f.slots.len() > slots {
        let mut other = before;
        allocate_with(t, &mut other, false, false)?;
        let size = |f: &MFunc| f.blocks.iter().map(|b| b.insts.len()).sum::<usize>();
        if size(&other) < size(f) {
            *f = other;
        }
    }
    Ok(())
}

/// Allocates registers, coalescing copies first if `coalescing`; with
/// `bail` set, gives up (`false`) instead of spilling.
fn allocate_with(t: &Target, f: &mut MFunc, bail: bool, coalescing: bool) -> Result<bool, String> {
    record_copy_classes(f);
    dead_copies(t, f);
    let m = &t.machine;
    let abi = f.abi.clone();
    let caller_saved = abi.caller_saved();
    let callee_saved = abi.callee_saved();
    let fp_caller_saved = abi.fp_caller_saved();
    let fp_callee_saved = abi.fp_callee_saved();
    let allocatable = |r: u8| {
        caller_saved.contains(&r)
            || callee_saved.contains(&r)
            || fp_caller_saved.contains(&r)
            || fp_callee_saved.contains(&r)
    };
    let nv = f.vclass.len();
    let classes = f.vclass.clone();
    // A value wider than the registers a function preserves (a vector, of
    // which only the low 64 bits of AArch64's v8-v15 survive a call) cannot
    // be kept in one across a call.
    let too_wide = |v: VReg| {
        let c = m.def(classes[v as usize]);
        m.save_class(c.file).is_none_or(|s| c.bits > m.def(s).bits)
    };
    // Positions.
    let mut block_range: Vec<Interval> = Vec::new();
    let mut n = 0u32;
    for b in &f.blocks {
        let start = 2 * n;
        n += b.insts.len() as u32;
        let end = if b.insts.is_empty() { start } else { 2 * n - 1 };
        block_range.push((start, end));
    }

    // Liveness of virtual registers.
    let nb = f.blocks.len();
    let mut gen_: Vec<HashSet<VReg>> = vec![HashSet::new(); nb];
    let mut kill: Vec<HashSet<VReg>> = vec![HashSet::new(); nb];
    for (bi, b) in f.blocks.iter().enumerate() {
        for inst in &b.insts {
            let (defs, uses) = regs_of(t, inst);
            for r in uses {
                if let Reg::V(v) = r
                    && !kill[bi].contains(&v)
                {
                    gen_[bi].insert(v);
                }
            }
            for r in defs {
                if let Reg::V(v) = r {
                    kill[bi].insert(v);
                }
            }
        }
    }
    let mut live_in: Vec<HashSet<VReg>> = vec![HashSet::new(); nb];
    let mut live_out: Vec<HashSet<VReg>> = vec![HashSet::new(); nb];
    let mut changed = true;
    while changed {
        changed = false;
        for bi in (0..nb).rev() {
            let mut out: HashSet<VReg> = HashSet::new();
            for &s in &f.blocks[bi].succs {
                out.extend(live_in[s].iter().copied());
            }
            let mut inn: HashSet<VReg> = gen_[bi].clone();
            inn.extend(out.iter().filter(|v| !kill[bi].contains(v)).copied());
            if inn.len() != live_in[bi].len() || out.len() != live_out[bi].len() {
                changed = true;
            }
            live_in[bi] = inn;
            live_out[bi] = out;
        }
    }

    // Segments, fixed stretches, hints and calls.
    let mut segs: Vec<Vec<Interval>> = vec![Vec::new(); nv];
    let mut fixed: HashMap<u8, Vec<Interval>> = HashMap::new();
    let mut hints: Vec<Vec<Reg>> = vec![Vec::new(); nv];
    // Each value's uses and definitions, for its weight, and where it is
    // written.
    let mut occ: Vec<u32> = vec![0; nv];
    let mut defpos: Vec<Vec<u32>> = vec![Vec::new(); nv];
    let mut calls: Vec<u32> = Vec::new();
    let mut idx = 0u32;
    for (bi, b) in f.blocks.iter().enumerate() {
        let (bs, be) = block_range[bi];
        let mut local: HashMap<VReg, Interval> = HashMap::new();
        let widen = |local: &mut HashMap<VReg, Interval>, v: VReg, p: u32| {
            local.entry(v).and_modify(|e| e.1 = e.1.max(p)).or_insert((p, p));
        };
        for &v in &live_in[bi] {
            widen(&mut local, v, bs);
        }
        let mut open: HashMap<u8, u32> = HashMap::new();
        for inst in &b.insts {
            let (defs, uses) = regs_of(t, inst);
            let (up, dp) = (2 * idx, 2 * idx + 1);
            // Inline assembly's early-clobber results are written while its
            // operands are still being read.
            let early: Vec<Reg> = match inst.op {
                Opcode::Asm { id, .. } => f.asms[id as usize]
                    .early
                    .iter()
                    .enumerate()
                    .filter(|e| *e.1)
                    .filter_map(|(k, _)| if let MOp::Reg(r) = inst.ops[k] { Some(r) } else { None })
                    .collect(),
                _ => vec![],
            };
            for r in &uses {
                match *r {
                    Reg::V(v) => {
                        occ[v as usize] += 1;
                        widen(&mut local, v, up)
                    }
                    Reg::P(p) if allocatable(p) => {
                        let s = open.remove(&p).unwrap_or(bs);
                        fixed.entry(p).or_default().push((s, up));
                    }
                    _ => {}
                }
            }
            for r in &defs {
                let dp = if early.contains(r) { up } else { dp };
                match *r {
                    Reg::V(v) => {
                        occ[v as usize] += 1;
                        defpos[v as usize].push(dp);
                        widen(&mut local, v, dp)
                    }
                    Reg::P(p) if allocatable(p) => {
                        if let Some(s) = open.insert(p, dp) {
                            fixed.entry(p).or_default().push((s, s));
                        }
                    }
                    _ => {}
                }
            }
            if inst.is_call(t) {
                calls.push(dp);
            }
            if inst.op == Opcode::Copy
                && let (MOp::Reg(a), MOp::Reg(c)) = (&inst.ops[0], &inst.ops[1])
            {
                if let Reg::V(v) = a {
                    hints[*v as usize].push(*c);
                }
                if let Reg::V(v) = c {
                    hints[*v as usize].push(*a);
                }
            }
            idx += 1;
        }
        for (p, s) in open {
            fixed.entry(p).or_default().push((s, s));
        }
        for &v in &live_out[bi] {
            widen(&mut local, v, be);
        }
        for (v, s) in local {
            segs[v as usize].push(s);
        }
    }

    // Lists of registers (`{zt1}, {zt1:+1}`, `target.rs`): each
    // instruction's members, `(value, place after the head)`, with the
    // instruction and its head operand. Selection gave each member a value
    // of its own, copied from the one it lists; these are placed first,
    // together, and the values copied into them are drawn to their
    // registers by the copies' hints, so that most copies go.
    let mut lists: Vec<(Vec<(VReg, u8)>, usize, usize)> = Vec::new();
    for b in &f.blocks {
        for inst in &b.insts {
            let Opcode::Instr(k) = inst.op else { continue };
            let ins = &t.instrs[k];
            let mut heads: Vec<usize> = ins.operands.iter().filter_map(|o| o.list.map(|l| l.0)).collect();
            heads.dedup();
            for h in heads {
                let mut members = Vec::new();
                for (j, o) in ins.operands.iter().enumerate() {
                    let off = if j == h {
                        0
                    } else {
                        match o.list {
                            Some((x, off)) if x == h => off,
                            _ => continue,
                        }
                    };
                    match inst.ops.get(j) {
                        Some(MOp::Reg(Reg::V(v))) => members.push((*v, off)),
                        _ => return Err(format!("{}: a list of registers whose members are not values", f.name)),
                    }
                }
                members.sort_by_key(|m| m.1);
                lists.push((members, k, h));
            }
        }
    }
    let in_list: HashSet<VReg> = lists.iter().flat_map(|l| l.0.iter().map(|m| m.0)).collect();
    // Two-address shapes: a result is drawn to the register of an operand
    // whose value ends where the result starts (the instruction is its
    // last read), so that the instruction reads and writes one register,
    // as a two-address form of it would. Weaker than a copy's hint.
    for s in &mut segs {
        s.sort();
    }
    let mut weak: Vec<Vec<VReg>> = vec![Vec::new(); nv];
    {
        let ends_at = |v: VReg, p: u32| {
            let s = &segs[v as usize];
            let k = s.partition_point(|x| x.0 <= p);
            k > 0 && s[k - 1].1 == p
        };
        let mut idx = 0u32;
        for b in &f.blocks {
            for inst in &b.insts {
                if let Opcode::Instr(k) = inst.op
                    && t.instrs[k].has_result
                    && let Some(MOp::Reg(Reg::V(d))) = inst.ops.first()
                {
                    for (j, o) in t.instrs[k].operands.iter().enumerate().skip(1) {
                        if !o.tied
                            && let Some(MOp::Reg(Reg::V(u))) = inst.ops.get(j)
                            && u != d
                            && classes[*u as usize] == classes[*d as usize]
                            && ends_at(*u, 2 * idx)
                        {
                            weak[*d as usize].push(*u);
                            weak[*u as usize].push(*d);
                        }
                    }
                }
                idx += 1;
            }
        }
    }

    if coalescing {
        coalesce(f, &mut segs, &mut hints, &mut occ, &in_list, &mut weak, &mut defpos);
    }
    // Each list member's value copied into it (after coalescing, which
    // renames them): a value may share a register with its own copies, as
    // nothing writes it between them and the instruction.
    let mut copy_of: HashMap<VReg, VReg> = HashMap::new();
    for b in &f.blocks {
        for inst in &b.insts {
            if let (Opcode::Copy, [MOp::Reg(Reg::V(d)), MOp::Reg(Reg::V(s))]) = (inst.op, &inst.ops[..])
                && in_list.contains(d)
            {
                copy_of.insert(*d, *s);
            }
        }
    }

    // Linear scan.
    for s in &mut segs {
        s.sort();
    }
    let mut order: Vec<VReg> =
        (0..nv as VReg).filter(|&v| !segs[v as usize].is_empty() && !in_list.contains(&v)).collect();
    order.sort_by_key(|&v| (segs[v as usize][0].0, v));
    let mut taken: HashMap<u8, Busy> = HashMap::new();
    // The fixed stretches alone (which no value can be moved out of), and
    // which value holds each stretch of a register.
    let mut fixed_busy: HashMap<u8, Busy> = HashMap::new();
    for (p, list) in fixed {
        let busy = taken.entry(p).or_default();
        let fb = fixed_busy.entry(p).or_default();
        for s in list {
            busy.add(s);
            fb.add(s);
        }
    }
    let mut owners: HashMap<u8, std::collections::BTreeMap<u32, (u32, VReg)>> = HashMap::new();
    // Values made by one instruction from nothing but immediates and
    // symbols (a constant, an address), which reads no register, memory or
    // flags and changes nothing else: if spilled, they are made again
    // before each use instead (rematerialisation).
    let pure: HashMap<VReg, MInst> = {
        let mut defs_of: HashMap<VReg, Vec<&MInst>> = HashMap::new();
        for b in &f.blocks {
            for inst in &b.insts {
                let (defs, _) = regs_of(t, inst);
                for r in defs {
                    if let Reg::V(v) = r {
                        defs_of.entry(v).or_default().push(inst);
                    }
                }
            }
        }
        defs_of
            .into_iter()
            .filter_map(|(v, ds)| {
                let [d] = &ds[..] else { return None };
                let Opcode::Instr(k) = d.op else { return None };
                let ins = &t.instrs[k];
                // (Nor one that reads the flags: x86's setcc, whose only
                // operand is its condition.)
                let pure = !ins.memory
                    && !ins.operands.iter().any(|o| o.kind == crate::target::Kind::Cond)
                    && ins.sets.is_none()
                    && !ins.clobbers_flags
                    && ins.clobbers.is_empty()
                    && !ins.second_result
                    && d.imp_defs.is_empty()
                    && d.imp_uses.is_empty()
                    && !d.barrier
                    && d.ops.first() == Some(&MOp::Reg(Reg::V(v)))
                    && d.ops[1..].iter().all(|o| matches!(o, MOp::Imm(_) | MOp::Sym(_)));
                pure.then(|| (v, (*d).clone()))
            })
            .collect()
    };
    // (One made again where it is used costs an instruction a use if
    // spilled, not a load and a store: it is lighter.)
    let weight = |v: VReg| -> f64 {
        let len: u32 = segs[v as usize].iter().map(|s| s.1 - s.0 + 1).sum();
        let w = f64::from(occ[v as usize]) / f64::from(len + 1);
        if pure.contains_key(&v) { w / 4.0 } else { w }
    };
    let mut assigned: Vec<Option<u8>> = vec![None; nv];
    let mut spilled: Vec<VReg> = Vec::new();
    let mut moved: HashSet<VReg> = HashSet::new();
    let mut work: std::collections::VecDeque<VReg> = order.into_iter().collect();
    // Each value: is a call strictly inside one of its segments (calls are
    // in order)?
    let across: Vec<bool> = segs
        .iter()
        .map(|mine| {
            mine.iter().any(|s| {
                let k = calls.partition_point(|&c| c <= s.0);
                k < calls.len() && calls[k] < s.1
            })
        })
        .collect();
    // Lists first: each list's first register, where its members are all
    // free (they live from their copies to the instruction) and the
    // instruction can encode it, the one that most members' copied
    // values are already drawn to (a register they arrive in, an
    // argument's), less the values live across the list that are drawn
    // to its registers and would have to move, then one that need not be
    // saved. Members are not moved
    // again for others. The values copied into them, placed later, are
    // drawn to these registers by the copies' hints: a value whose range
    // ends in a list goes back along it to where the list wants it.
    // Values drawn to a register by a copy of it (an argument, a result,
    // a call's).
    let pinned: Vec<(VReg, u8)> = (0..nv as VReg)
        .filter(|v| !in_list.contains(v))
        .flat_map(|v| hints[v as usize].iter().filter_map(move |h| if let Reg::P(p) = h { Some((v, *p)) } else { None }))
        .collect();
    let meet = |a: &[Interval], b: &[Interval]| a.iter().any(|&x| b.iter().any(|&y| x.0 <= y.1 && y.0 <= x.1));
    for (members, k, head) in &lists {
        let class = classes[members[0].0 as usize];
        let size = m.def(class).names.len() as i64;
        // The registers each member's copied value is drawn to.
        let drawn = |v: VReg| -> Vec<u8> {
            let mut out = Vec::new();
            for h in &hints[v as usize] {
                if let Reg::V(x) = h {
                    for hh in &hints[*x as usize] {
                        match hh {
                            Reg::P(p) => out.push(*p),
                            Reg::V(y) => out.extend(assigned[*y as usize]),
                        }
                    }
                }
            }
            out
        };
        let saved = |p: u8| callee_saved.contains(&p) || fp_callee_saved.contains(&p);
        let mut best: Option<((i64, usize, i64), Vec<u8>)> = None;
        for n in 0..size {
            if !t.instrs[*k].list_starts(*head, n) {
                continue;
            }
            let regs: Option<Vec<u8>> = members
                .iter()
                .map(|&(v, off)| {
                    let p = m.phys(class, (n + i64::from(off)).rem_euclid(size));
                    let free = taken.get(&p).is_none_or(|b| segs[v as usize].iter().all(|&s| !b.meets(s)));
                    (allocatable(p) && m.in_class(class, p) && free).then_some(p)
                })
                .collect();
            let Some(regs) = regs else { continue };
            let hits = members.iter().zip(&regs).filter(|((v, _), p)| drawn(*v).contains(p)).count() as i64;
            let moves = members
                .iter()
                .zip(&regs)
                .filter(|((v, _), p)| {
                    pinned.iter().any(|&(w, q)| q == **p && meet(&segs[w as usize], &segs[*v as usize]))
                })
                .count() as i64;
            let unsaved = regs.iter().filter(|&&p| !saved(p)).count();
            let key = (hits - moves, unsaved, -n);
            if best.as_ref().is_none_or(|b| key > b.0) {
                best = Some((key, regs));
            }
        }
        let Some((_, regs)) = best else {
            return Err(format!("{}: no consecutive registers are free for a list of {}", f.name, members.len()));
        };
        for (&(v, _), &p) in members.iter().zip(&regs) {
            assigned[v as usize] = Some(p);
            moved.insert(v);
            let busy = taken.entry(p).or_default();
            let os = owners.entry(p).or_default();
            for &s in &segs[v as usize] {
                busy.add(s);
                os.insert(s.0, (s.1, v));
            }
        }
    }
    while let Some(v) = work.pop_front() {
        let mine = &segs[v as usize];
        let across_call = across[v as usize];
        // A value copied to or from one that lives across a call (a loop's
        // phi and its next value, with a call in the loop) tries the
        // callee-saved registers first too, so that both may share one.
        let partner_across = hints[v as usize].iter().any(|h| matches!(h, Reg::V(x) if across[*x as usize]));
        // Registers of values joined to this one by copies, nearest first.
        let mut cands: Vec<u8> = Vec::new();
        let mut seen: HashSet<VReg> = HashSet::from([v]);
        let mut frontier: Vec<VReg> = vec![v];
        for _ in 0..4 {
            let mut next = Vec::new();
            for &w in &frontier {
                for h in &hints[w as usize] {
                    match h {
                        Reg::P(p) if allocatable(*p) => cands.push(*p),
                        Reg::V(x) => {
                            if let Some(p) = assigned[*x as usize] {
                                cands.push(p);
                            }
                            if seen.insert(*x) {
                                next.push(*x);
                            }
                        }
                        _ => {}
                    }
                }
            }
            frontier = next;
        }
        // Then registers of values it would make a two-address shape with.
        for &w in &weak[v as usize] {
            if w != v
                && let Some(p) = assigned[w as usize]
            {
                cands.push(p);
            }
        }
        let no_saved: Vec<u8> = Vec::new();
        let wide = too_wide(v);
        if wide && across_call {
            cands.clear();
        }
        let (callee, fp_callee) = if wide { (&no_saved, &no_saved) } else { (&callee_saved, &fp_callee_saved) };
        let caller = caller_saved.iter().chain(&fp_caller_saved);
        let callee = callee.iter().chain(fp_callee);
        if across_call || partner_across {
            cands.extend(callee.chain(caller).copied());
        } else {
            cands.extend(caller.chain(callee).copied());
        }
        // Only registers of the value's own class.
        let class = classes[v as usize];
        cands.retain(|&p| m.in_class(class, p));
        // Free, or taken where it meets only list members copied from this
        // value (which then shares their register, and is not moved for
        // others, as its stretches are merged with theirs).
        let shared = |p: u8| {
            !fixed_busy.get(&p).is_some_and(|fb| mine.iter().any(|&m| fb.meets(m)))
                && owners.get(&p).is_some_and(|os| {
                    mine.iter().all(|&(a, b)| {
                        os.range(..=b).rev().take_while(|(_, (e, _))| *e >= a).all(|(_, (_, o))| copy_of.get(o) == Some(&v))
                    })
                })
        };
        let mut sharing = false;
        let free = cands.iter().copied().find(|&p| {
            if taken.get(&p).is_none_or(|busy| mine.iter().all(|&m| !busy.meets(m))) {
                return true;
            }
            sharing = shared(p);
            sharing
        });
        // Else a register whose values in the way are all lighter (and
        // movable), the lightest in all.
        let free = free.map(|p| (p, Vec::new())).or_else(|| {
            let w = weight(v);
            let mut best: Option<(u8, Vec<VReg>, f64)> = None;
            'regs: for &p in &cands {
                if fixed_busy.get(&p).is_some_and(|fb| mine.iter().any(|&m| fb.meets(m))) {
                    continue;
                }
                // The values in the way, in the order met. A register is
                // given up at the first that cannot move (already moved
                // once, or no lighter): a long value would otherwise list
                // every value along it, on every register.
                let mut away: Vec<VReg> = Vec::new();
                let mut met: HashSet<VReg> = HashSet::new();
                let mut cost = 0.0;
                if let Some(os) = owners.get(&p) {
                    for &(a, b) in mine {
                        for (_, &(e, o)) in os.range(..=b).rev() {
                            if e < a {
                                break;
                            }
                            if met.insert(o) {
                                if moved.contains(&o) || weight(o) >= w {
                                    continue 'regs;
                                }
                                away.push(o);
                                cost += weight(o);
                            }
                        }
                    }
                }
                if best.as_ref().is_none_or(|b| cost < b.2) {
                    best = Some((p, away, cost));
                }
            }
            best.map(|(p, away, _)| (p, away))
        });
        match free {
            Some((p, away)) => {
                if !away.is_empty() {
                    // A value's segments met nothing on the register when
                    // they were added (neither fixed stretches nor other
                    // values), so they are still entries of their own, and
                    // taking them away is a lookup each, not a rebuild of
                    // the register's whole map.
                    let os = owners.entry(p).or_default();
                    let busy = taken.entry(p).or_default();
                    for &o in &away {
                        for &s in &segs[o as usize] {
                            os.remove(&s.0);
                        }
                        busy.remove(&segs[o as usize]);
                    }
                    for o in away {
                        assigned[o as usize] = None;
                        moved.insert(o);
                        work.push_back(o);
                    }
                }
                assigned[v as usize] = Some(p);
                let busy = taken.entry(p).or_default();
                let os = owners.entry(p).or_default();
                for &(mut a, mut b) in mine {
                    // (Sharing: the copies' stretches become this value's,
                    // so that a register's owners stay disjoint, which the
                    // searches of them rely on.)
                    if sharing {
                        let over: Vec<(u32, u32)> = os
                            .range(..=b)
                            .rev()
                            .take_while(|(_, (e, _))| *e >= a)
                            .map(|(&x, &(e, _))| (x, e))
                            .collect();
                        for (x, e) in over {
                            os.remove(&x);
                            a = a.min(x);
                            b = b.max(e);
                        }
                    }
                    busy.add((a, b));
                    os.insert(a, (b, v));
                }
                if sharing {
                    moved.insert(v);
                }
            }
            None => spilled.push(v),
        }
    }
    if bail && !spilled.is_empty() {
        return Ok(false);
    }
    // Each list's members follow its head.
    for (members, k, _) in &lists {
        let class = classes[members[0].0 as usize];
        let size = m.def(class).names.len() as i64;
        let first = assigned[members[0].0 as usize].and_then(|p| m.field(class, p));
        let right = first.is_some_and(|n| {
            members.iter().all(|&(v, off)| assigned[v as usize] == Some(m.phys(class, (n + i64::from(off)).rem_euclid(size))))
        });
        if !right {
            return Err(format!("{}: a list of registers for {} is not consecutive", f.name, t.instrs[*k].name));
        }
    }

    // A spilled value is held in a register through stretches of a block
    // where one is free: its appearances in the block, in order, grouped
    // as far as a register stays free from a group's first to its last
    // (caller-saved ones between calls, callee-saved ones across them).
    // In a group of two or more, it is loaded once (if read before it is
    // written) and read from the register; it is stored after each
    // definition, as everywhere, so memory always has it.
    // A spilled value made by one instruction from nothing but immediates
    // and symbols (a constant, an address), which reads no register,
    // memory or flags and changes nothing else, is made again before each use
    // instead: no slot, no store, no loads. (Rematerialisation; each is an
    // elective change, autochop.)
    let remat: HashMap<VReg, MInst> = spilled
        .iter()
        .filter_map(|&v| {
            let d = pure.get(&v)?;
            epitome_ir::chop::allow(|| format!("{}: make v{v} again where it is used", f.name)).then(|| (v, d.clone()))
        })
        .collect();
    let spilled_set: HashSet<VReg> = spilled.iter().copied().filter(|v| !remat.contains_key(v)).collect();
    // A machine without a stack has nowhere to spill to.
    if !spilled_set.is_empty() && t.machine.lacks("stack") {
        let fname = f.name.trim_start_matches('@');
        return Err(format!(
            "@{fname}: does not fit: {} values live at once do not fit in its registers, and the machine has no stack",
            spilled_set.len()
        ));
    }
    // Splitting by blocks: a spilled value is held in a register through
    // the blocks where one is free for all of its stretch there, chosen
    // where its uses there (weighted by loop depth) outnumber the loads
    // that entering them takes (`split_by_blocks`).
    let cands_of = |v: VReg| -> Vec<u8> {
        let class = classes[v as usize];
        let wide = too_wide(v);
        caller_saved
            .iter()
            .chain(&fp_caller_saved)
            .chain(callee_saved.iter().chain(&fp_callee_saved).filter(|_| !wide))
            .copied()
            .filter(|&p| m.in_class(class, p))
            .collect()
    };
    let saved = |p: u8| callee_saved.contains(&p) || fp_callee_saved.contains(&p);
    let mut by_weight: Vec<VReg> = spilled_set.iter().copied().collect();
    by_weight.sort_by(|a, b| weight(*b).total_cmp(&weight(*a)).then(a.cmp(b)));
    let split = split_by_blocks(t, f, &by_weight, &segs, &block_range, &mut taken, &cands_of, &saved);
    let mut local: HashMap<(VReg, usize), Vec<(u32, u32, u8)>> = HashMap::new();
    for (&(v, bi), &(iv, p)) in &split.held {
        local.insert((v, bi), vec![(iv.0, iv.1, p)]);
    }
    {
        let mut idx = 0u32;
        for (bi, b) in f.blocks.iter().enumerate() {
            // Each spilled value's positions in the block, in order.
            let mut seen: HashMap<VReg, Vec<u32>> = HashMap::new();
            for inst in &b.insts {
                let (defs, uses) = regs_of(t, inst);
                for (r, p) in uses.iter().map(|r| (r, 2 * idx)).chain(defs.iter().map(|r| (r, 2 * idx + 1))) {
                    if let Reg::V(v) = r
                        && spilled_set.contains(v)
                    {
                        let ps = seen.entry(*v).or_default();
                        if ps.last() != Some(&p) {
                            ps.push(p);
                        }
                    }
                }
                idx += 1;
            }
            let mut vs: Vec<(VReg, Vec<u32>)> =
                seen.into_iter().filter(|(v, ps)| ps.len() > 1 && !split.held.contains_key(&(*v, bi))).collect();
            vs.sort_by_key(|(v, ps)| (ps[0], *v));
            for (v, ps) in vs {
                let class = classes[v as usize];
                let wide = too_wide(v);
                let cands: Vec<u8> = caller_saved
                    .iter()
                    .chain(&fp_caller_saved)
                    .chain(callee_saved.iter().chain(&fp_callee_saved).filter(|_| !wide))
                    .copied()
                    .filter(|&p| m.in_class(class, p))
                    .collect();
                let free = |taken: &HashMap<u8, Busy>, p: u8, iv: Interval| taken.get(&p).is_none_or(|b| !b.meets(iv));
                let mut a = 0;
                while a + 1 < ps.len() {
                    // The furthest appearance a register stays free to.
                    let mut best: Option<(usize, u8)> = None;
                    for z in a + 1..ps.len() {
                        let iv = (ps[a], ps[z]);
                        match best
                            .map(|b| b.1)
                            .filter(|&p| free(&taken, p, iv))
                            .or_else(|| cands.iter().copied().find(|&p| free(&taken, p, iv)))
                        {
                            Some(p) => best = Some((z, p)),
                            None => break,
                        }
                    }
                    let Some((z, p)) = best else {
                        a += 1;
                        continue;
                    };
                    if epitome_ir::chop::allow(|| format!("{}: hold a spilled value in a register in a block", f.name))
                    {
                        taken.entry(p).or_default().add((ps[a], ps[z]));
                        local.entry((v, bi)).or_default().push((ps[a], ps[z], p));
                    }
                    a = z + 1;
                }
            }
        }
    }
    // The group of a spilled value's appearance at a position, if any.
    let group_at = |v: VReg, bi: usize, pos: u32| -> Option<(u32, u8)> {
        local.get(&(v, bi))?.iter().find(|g| g.0 <= pos && pos <= g.1).map(|g| (g.0, g.2))
    };

    // Spill slots, and loads and stores around each use and definition.
    let mut slot_of: HashMap<VReg, usize> = HashMap::new();
    for &v in spilled.iter().filter(|v| !remat.contains_key(v)) {
        let def = m.def(f.vclass[v as usize]);
        // (A scalable value's: a vector length, as frame.rs lays it out; a
        // predicate's size, 2, says its offset is in eighths of one.)
        let scalable = matches!(def.holds, Some(crate::machine::Holds::Scalable | crate::machine::Holds::Predicate));
        let size = if scalable { def.bits as u64 / 8 } else { (def.bits as u64 / 8).max(8) };
        f.slots.push(Slot { size, align: size, offset: 0, scalable });
        slot_of.insert(v, f.slots.len() - 1);
    }
    // Spill code: a value is spilled as its file's registers are saved
    // (load.x, load.d), or, if wider, by its own class's (load.q), as the
    // description names them by role (those a machine lacks are needed only
    // if values of that kind are spilled).
    let spill_of = |c: crate::target::Class| -> Option<(usize, usize)> {
        let d = m.def(c);
        let as_class = match m.save_class(d.file) {
            Some(s) if m.def(s).bits >= d.bits => s,
            _ => c,
        };
        let n = &m.def(as_class).name;
        t.role(&format!("load.{n}")).zip(t.role(&format!("store.{n}")))
    };
    let vclass = f.vclass.clone();
    let fname = f.name.clone();
    // Each file's scratch registers, for spill code.
    let pool_of = |file: usize| -> Vec<u8> {
        abi.scratch.iter().chain(&abi.fp_scratch).copied().filter(|&r| m.file_of(r) == file).collect()
    };
    // Each instruction's number, as the positions above count them.
    let mut pos = 0u32;
    // (Each slot's alignment, for reads folded into instructions.)
    let slot_align: Vec<u64> = f.slots.iter().map(|s| s.align).collect();
    let f_slots_align = |k: usize| slot_align[k];
    for (bi, b) in f.blocks.iter_mut().enumerate() {
        let old = std::mem::take(&mut b.insts);
        let mut new = Vec::with_capacity(old.len());
        // Values held in a register, and the group whose register holds
        // them now: those held through the block that arrive in it (loaded
        // on the way in, or already there in the block before).
        let mut loaded: HashMap<VReg, u32> = HashMap::new();
        let (bs, _) = block_range[bi];
        for (&(v, b), &(iv, _)) in &split.held {
            if b == bi && iv.0 == bs {
                loaded.insert(v, iv.0);
            }
        }
        let load = |v: VReg, p: u8| -> Result<MInst, String> {
            let (ld, _) = spill_of(vclass[v as usize])
                .ok_or_else(|| format!("{fname}: no instructions load and store a {} register to spill it", m.def(vclass[v as usize]).name))?;
            Ok(MInst::new(ld, vec![MOp::Reg(Reg::P(p)), MOp::Reg(Reg::P(t.machine.sp)), MOp::Frame(slot_of[&v], 0)]))
        };
        for &(v, p) in split.at_start.get(&bi).into_iter().flatten() {
            new.push(load(v, p)?);
        }
        let (term_start, old_len) = (b.term_start, old.len());
        for (k, mut inst) in old.into_iter().enumerate() {
            if k == term_start {
                for &(v, p) in split.at_end.get(&bi).into_iter().flatten() {
                    new.push(load(v, p)?);
                }
            }
            let here = pos;
            pos += 1;
            let held = |r: Reg| matches!(r, Reg::V(v) if group_at(v, bi, 2 * here).or(group_at(v, bi, 2 * here + 1)).is_some());
            // The definition of a value made again where it is used goes.
            if let Some(MOp::Reg(Reg::V(v))) = inst.ops.first()
                && remat.get(v).is_some_and(|d| d.op == inst.op && d.ops == inst.ops)
            {
                continue;
            }
            // A copy of a value made again where it is used makes it in
            // the copy's register.
            if inst.op == Opcode::Copy
                && let [MOp::Reg(d), MOp::Reg(Reg::V(v))] = inst.ops[..]
                && let Some(again) = remat.get(&v)
                && let Some(p) = match d {
                    Reg::P(p) => Some(p),
                    Reg::V(w) if !slot_of.contains_key(&w) && !remat.contains_key(&w) => assigned[w as usize],
                    Reg::V(_) => None,
                }
                && m.in_class(vclass[v as usize], p)
                && m.zero != Some(p)
            {
                let mut again = again.clone();
                again.ops[0] = MOp::Reg(Reg::P(p));
                new.push(again);
                continue;
            }
            // A copy between a spilled value and one in a register is the
            // spill code alone: the register loaded or stored directly.
            if inst.op == Opcode::Copy
                && let [MOp::Reg(d), MOp::Reg(s)] = inst.ops[..]
                && !held(d)
                && !held(s)
            {
                let slot = |r: Reg| match r {
                    Reg::V(v) => slot_of.get(&v).copied(),
                    Reg::P(_) => None,
                };
                let phys = |r: Reg| match r {
                    Reg::P(p) => Some(p),
                    Reg::V(v) if !slot_of.contains_key(&v) => assigned[v as usize],
                    Reg::V(_) => None,
                };
                let direct = match (slot(d), slot(s), d, s) {
                    (Some(sl), None, Reg::V(v), _) => phys(s).map(|p| (sl, v, p, false)),
                    (None, Some(sl), _, Reg::V(v)) => phys(d).map(|p| (sl, v, p, true)),
                    _ => None,
                };
                if let Some((sl, v, p, load)) = direct
                    && m.in_class(vclass[v as usize], p)
                    && !(load && m.zero == Some(p))
                    && let Some((ld, st)) = spill_of(vclass[v as usize])
                {
                    let op = if load { ld } else { st };
                    new.push(MInst::new(
                        op,
                        vec![MOp::Reg(Reg::P(p)), MOp::Reg(Reg::P(t.machine.sp)), MOp::Frame(sl, 0)],
                    ));
                    continue;
                }
            }
            // A spilled value read once by an instruction with a form that
            // reads that operand from memory: that form, reading the slot
            // (x86's `addq 8(%rsp), %rax`), where a reload would go.
            if let Opcode::Instr(k) = inst.op {
                for fo in t.folds(k) {
                    let Some(&MOp::Reg(Reg::V(v))) = inst.ops.get(fo.operand) else { continue };
                    let Some(&slot) = slot_of.get(&v) else { continue };
                    if held(Reg::V(v))
                        || f_slots_align(slot) < fo.align
                        || inst.ops.iter().filter(|o| **o == MOp::Reg(Reg::V(v))).count() != 1
                        || inst.ops.len() + 2 != fo.ops.len() + 1
                        || !epitome_ir::chop::allow(|| format!("{fname}: read a spilled value from its slot"))
                    {
                        continue;
                    }
                    let ops = fo
                        .ops
                        .iter()
                        .map(|o| match *o {
                            crate::target::FoldOp::From(i) => inst.ops[i].clone(),
                            crate::target::FoldOp::Base => MOp::Reg(Reg::P(t.machine.sp)),
                            crate::target::FoldOp::Offset => MOp::Frame(slot, 0),
                        })
                        .collect();
                    inst = MInst { op: Opcode::Instr(fo.mem), ops, ..inst };
                    break;
                }
            }
            let (defs, uses) = regs_of(t, &inst);
            let mut scratch: HashMap<VReg, u8> = HashMap::new();
            let mut next: HashMap<usize, usize> = HashMap::new();
            let mut after = Vec::new();
            // Operands read first, then results: a result whose scratch
            // registers have run out can share one an operand used, since
            // operands are read before results are written (but not one
            // that is both, such as a written-back base).
            let both: Vec<Reg> = uses.iter().filter(|r| defs.contains(r)).copied().collect();
            for r in uses.iter().chain(defs.iter()) {
                if let Reg::V(v) = r
                    && (slot_of.contains_key(v) || remat.contains_key(v))
                    && !scratch.contains_key(v)
                {
                    let slot = slot_of.get(v).copied().unwrap_or(0);
                    let class = vclass[*v as usize];
                    let at = if uses.contains(r) { 2 * here } else { 2 * here + 1 };
                    if let Some((g, p)) = group_at(*v, bi, at) {
                        let (ld, st) = spill_of(class).ok_or_else(|| {
                            format!(
                                "{fname}: no instructions load and store a {} register to spill it",
                                m.def(class).name
                            )
                        })?;
                        scratch.insert(*v, p);
                        if uses.contains(r) && loaded.get(v) != Some(&g) {
                            new.push(MInst::new(
                                ld,
                                vec![MOp::Reg(Reg::P(p)), MOp::Reg(Reg::P(t.machine.sp)), MOp::Frame(slot, 0)],
                            ));
                        }
                        if defs.contains(r) {
                            after.push(MInst::new(
                                st,
                                vec![MOp::Reg(Reg::P(p)), MOp::Reg(Reg::P(t.machine.sp)), MOp::Frame(slot, 0)],
                            ));
                        }
                        loaded.insert(*v, g);
                        continue;
                    }
                    // (Of the value's class: a governing predicate's p0-p7,
                    // not the whole file's scratch registers.)
                    let pool = pool_of(m.def(class).file);
                    let k = next.entry(m.def(class).file).or_default();
                    let s = match pool.iter().skip(*k).position(|&s| m.in_class(class, s)) {
                        Some(x) => {
                            let s = pool[*k + x];
                            *k += x + 1;
                            s
                        }
                        None if !uses.contains(r) => *pool
                            .iter()
                            .find(|&&s| !both.iter().any(|b| matches!(b, Reg::V(w) if scratch.get(w) == Some(&s))))
                            .ok_or_else(|| format!("{fname}: more spilled operands than scratch registers"))?,
                        None => return Err(format!("{fname}: more spilled operands than scratch registers")),
                    };
                    scratch.insert(*v, s);
                    if let Some(d) = remat.get(v) {
                        if uses.contains(r) {
                            let mut again = d.clone();
                            again.ops[0] = MOp::Reg(Reg::P(s));
                            new.push(again);
                        }
                        continue;
                    }
                    let (ld, st) = spill_of(class).ok_or_else(|| {
                        format!("{fname}: no instructions load and store a {} register to spill it", m.def(class).name)
                    })?;
                    if uses.contains(r) {
                        new.push(MInst::new(
                            ld,
                            vec![MOp::Reg(Reg::P(s)), MOp::Reg(Reg::P(t.machine.sp)), MOp::Frame(slot, 0)],
                        ));
                    }
                    if defs.contains(r) {
                        after.push(MInst::new(
                            st,
                            vec![MOp::Reg(Reg::P(s)), MOp::Reg(Reg::P(t.machine.sp)), MOp::Frame(slot, 0)],
                        ));
                    }
                }
            }
            for op in &mut inst.ops {
                if let MOp::Reg(Reg::V(v)) = op {
                    let class = vclass[*v as usize];
                    *op = MOp::Reg(Reg::P(match scratch.get(v) {
                        Some(&s) => s,
                        None => match assigned[*v as usize] {
                            Some(p) => p,
                            // A result nothing reads: the zero register
                            // takes it, or a scratch register of its file
                            // that spill code is not using.
                            None if m.zero_in(class) => m.zero.unwrap(),
                            None => {
                                let pool = pool_of(m.def(class).file);
                                *pool.iter().rev().find(|r| !scratch.values().any(|s| s == *r)).ok_or_else(|| {
                                    format!("{fname}: no register for an unused {} result", m.def(class).name)
                                })?
                            }
                        },
                    }));
                }
            }
            new.push(inst);
            new.extend(after);
        }
        if term_start >= old_len {
            for &(v, p) in split.at_end.get(&bi).into_iter().flatten() {
                new.push(load(v, p)?);
            }
        }
        b.insts = new;
    }
    let spill_ops: Vec<(usize, usize)> =
        (0..m.classes.len()).filter_map(|c| spill_of(crate::target::Class(c as u8))).collect();
    let slots: HashSet<usize> = slot_of.values().copied().collect();
    for b in &mut f.blocks {
        reused_reloads(t, &mut b.insts, &slots, &spill_ops, &fname);
    }
    redundant_copies(t, f);
    lower_copies(t, f).map(|_| true)
}

/// Each block's expected frequency: 8 to the power of how many loops it is
/// in (natural loops, of back edges to a block that dominates their
/// source), at most 8^5.
pub(crate) fn block_freqs(f: &MFunc) -> Vec<f64> {
    let n = f.blocks.len();
    let idom = crate::peephole::dominators(f);
    let dominates = |h: usize, mut b: usize| loop {
        if b == h {
            return true;
        }
        if b == 0 || idom[b] == b {
            return false;
        }
        b = idom[b];
    };
    let mut preds = vec![Vec::new(); n];
    for (b, blk) in f.blocks.iter().enumerate() {
        for &s in &blk.succs {
            if s < n {
                preds[s].push(b);
            }
        }
    }
    // Each header's loop: the blocks that reach a back edge's source
    // without passing the header.
    let mut body: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (b, blk) in f.blocks.iter().enumerate() {
        for &h in &blk.succs {
            if h < n && dominates(h, b) {
                let set = body.entry(h).or_insert_with(|| HashSet::from([h]));
                let mut stack = vec![b];
                while let Some(x) = stack.pop() {
                    if set.insert(x) {
                        stack.extend(preds[x].iter().copied());
                    }
                }
            }
        }
    }
    let mut depth = vec![0u32; n];
    for set in body.values() {
        for &b in set {
            depth[b] += 1;
        }
    }
    depth.into_iter().map(|d| 8f64.powi(d.min(5) as i32)).collect()
}

/// Where spilled values are held in registers through whole blocks, and
/// the loads that put them there (`split_by_blocks`).
#[derive(Default)]
struct Split {
    /// (value, block): its stretch in the block, and the register holding
    /// it there.
    held: HashMap<(VReg, usize), (Interval, u8)>,
    /// Loads at the start of a block, and before its terminator.
    at_start: HashMap<usize, Vec<(VReg, u8)>>,
    at_end: HashMap<usize, Vec<(VReg, u8)>>,
}

/// Splitting a spilled value's live range by blocks. Memory always has a
/// spilled value (it is stored after each definition), so a register may
/// hold it through any set of blocks where the register is free for all
/// of its stretch: leaving them needs nothing, and entering them a load,
/// on the edge (at the start of a block of one predecessor, or before
/// the terminator of a block of one successor; a value cannot enter by an
/// edge that is neither). For each value, heaviest first, and register,
/// the blocks are chosen where its reads (weighted by the blocks'
/// frequencies) outweigh the loads entering them: starting from the
/// blocks that read it, each block is in where that pays, given its
/// neighbours, until nothing changes (a few rounds), and then blocks that
/// could not be entered are taken out. The register that saves most is
/// taken, and then the rest of the value's blocks may take another, up to
/// three. (A greedy allocator's region splitting, by blocks.)
#[allow(clippy::too_many_arguments)]
fn split_by_blocks(
    t: &Target,
    f: &MFunc,
    values: &[VReg],
    segs: &[Vec<Interval>],
    block_range: &[Interval],
    taken: &mut HashMap<u8, Busy>,
    cands_of: &dyn Fn(VReg) -> Vec<u8>,
    saved: &dyn Fn(u8) -> bool,
) -> Split {
    let mut out = Split::default();
    if values.is_empty() || !epitome_ir::chop::allow(|| format!("{}: split spilled values by blocks", f.name)) {
        return out;
    }
    let nb = f.blocks.len();
    let freq = block_freqs(f);
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); nb];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); nb];
    for (b, blk) in f.blocks.iter().enumerate() {
        for &s in &blk.succs {
            if s < nb && !succs[b].contains(&s) {
                succs[b].push(s);
                preds[s].push(b);
            }
        }
    }
    let empty: Vec<bool> = f.blocks.iter().map(|b| b.insts.is_empty()).collect();
    // The non-empty block a position is in.
    let block_at = |pos: u32| -> Option<usize> {
        let k = block_range.partition_point(|r| r.0 <= pos);
        (0..k).rev().find(|&b| !empty[b] && block_range[b].0 <= pos && pos <= block_range[b].1)
    };
    // Each value's reads per block, and the blocks where it is written
    // at or after the terminator's start.
    let want: HashSet<VReg> = values.iter().copied().collect();
    let mut reads: HashMap<(VReg, usize), u32> = HashMap::new();
    let mut late: HashSet<(VReg, usize)> = HashSet::new();
    for (bi, b) in f.blocks.iter().enumerate() {
        for (k, inst) in b.insts.iter().enumerate() {
            let (defs, uses) = regs_of(t, inst);
            let mut seen: Vec<VReg> = Vec::new();
            for r in uses {
                if let Reg::V(v) = r
                    && want.contains(&v)
                    && !seen.contains(&v)
                {
                    seen.push(v);
                    *reads.entry((v, bi)).or_default() += 1;
                }
            }
            if k >= b.term_start {
                for r in defs {
                    if let Reg::V(v) = r {
                        late.insert((v, bi));
                    }
                }
            }
        }
    }
    // Where a load before a block's terminator goes.
    let end_of = |p: usize| -> Interval {
        let (bs, be) = block_range[p];
        let ts = f.blocks[p].term_start.min(f.blocks[p].insts.len()) as u32;
        ((bs + 2 * ts).min(be), be)
    };
    for &v in values {
        // Its stretch in each block, as one interval.
        let mut hull: HashMap<usize, Interval> = HashMap::new();
        for &(a, b) in &segs[v as usize] {
            let Some(bi) = block_at(a) else { continue };
            let e = hull.entry(bi).or_insert((a, b));
            e.0 = e.0.min(a);
            e.1 = e.1.max(b);
        }
        let mut blocks: Vec<usize> = hull.keys().copied().collect();
        blocks.sort();
        let reads_in = |b: usize| f64::from(reads.get(&(v, b)).copied().unwrap_or(0));
        if !blocks.iter().any(|&b| reads_in(b) > 0.0) {
            continue;
        }
        let live_in = |b: usize| hull.get(&b).is_some_and(|iv| iv.0 == block_range[b].0);
        let edge = |p: usize, b: usize| freq[p].min(freq[b]);
        let mut state: HashMap<usize, u8> = HashMap::new();
        for _ in 0..3 {
            let mut best: Option<(f64, u8, HashSet<usize>)> = None;
            for r in cands_of(v) {
                let busy = taken.get(&r);
                let free = |iv: Interval| busy.is_none_or(|b| !b.meets(iv));
                // Where a load on the edge p -> b can go: at b's start
                // (true) or before p's terminator (false).
                let place = |p: usize, b: usize| -> Option<bool> {
                    if preds[b].len() == 1 {
                        Some(true)
                    } else if succs[p].len() == 1 && !empty[p] && !late.contains(&(v, p)) && free(end_of(p)) {
                        Some(false)
                    } else {
                        None
                    }
                };
                let elig: Vec<usize> =
                    blocks.iter().copied().filter(|b| !state.contains_key(b) && free(hull[b])).collect();
                let mut inr: HashSet<usize> = elig.iter().copied().filter(|&b| reads_in(b) > 0.0).collect();
                if inr.is_empty() {
                    continue;
                }
                const NEVER: f64 = 1e12;
                for _ in 0..6 {
                    let mut changed = false;
                    for &b in &elig {
                        let mut score = freq[b] * reads_in(b);
                        if live_in(b) {
                            for &p in &preds[b] {
                                if p != b && !inr.contains(&p) {
                                    score -= place(p, b).map_or(NEVER, |_| edge(p, b));
                                }
                            }
                        }
                        for &s in &succs[b] {
                            if s != b && inr.contains(&s) && live_in(s) {
                                score += place(b, s).map_or(NEVER, |_| edge(b, s));
                            }
                        }
                        if (score > 0.0) != inr.contains(&b) {
                            if score > 0.0 {
                                inr.insert(b);
                            } else {
                                inr.remove(&b);
                            }
                            changed = true;
                        }
                    }
                    if !changed {
                        break;
                    }
                }
                // Blocks that cannot be entered are taken out.
                loop {
                    let bad: Vec<usize> = inr
                        .iter()
                        .copied()
                        .filter(|&b| {
                            live_in(b) && preds[b].iter().any(|&p| p != b && !inr.contains(&p) && place(p, b).is_none())
                        })
                        .collect();
                    if bad.is_empty() {
                        break;
                    }
                    for b in bad {
                        inr.remove(&b);
                    }
                }
                let mut gain: f64 = inr.iter().map(|&b| freq[b] * reads_in(b)).sum();
                for &b in &inr {
                    if live_in(b) {
                        gain -= preds[b].iter().filter(|&&p| p != b && !inr.contains(&p)).map(|&p| edge(p, b)).sum::<f64>();
                    }
                }
                // (A callee-saved register nothing else uses is saved and
                // restored.)
                if saved(r) && busy.is_none_or(|b| b.0.is_empty()) {
                    gain -= 2.0;
                }
                if gain > 0.0 && best.as_ref().is_none_or(|b| gain > b.0) {
                    best = Some((gain, r, inr));
                }
            }
            let Some((_, r, inr)) = best else { break };
            let mut ends: Vec<usize> = Vec::new();
            for &b in &inr {
                if live_in(b) {
                    for &p in &preds[b] {
                        if p == b || inr.contains(&p) {
                            continue;
                        }
                        if preds[b].len() == 1 {
                            out.at_start.entry(b).or_default().push((v, r));
                        } else {
                            ends.push(p);
                        }
                    }
                }
            }
            let busy = taken.entry(r).or_default();
            for &b in &inr {
                state.insert(b, r);
                busy.add(hull[&b]);
                out.held.insert((v, b), (hull[&b], r));
            }
            for p in ends {
                busy.add(end_of(p));
                out.at_end.entry(p).or_default().push((v, r));
            }
        }
    }
    out
}

/// Coalescing: the two sides of a copy between virtual registers of one
/// class become one register, so the copy copies a register to itself and
/// goes, and allocation places one value where it would have placed two,
/// perhaps apart. They may be merged where their live ranges never meet
/// (the source's last read the copy, the destination first written
/// there), or where they meet but hold the same value wherever they do:
/// neither is written where the other is live, except by the copy itself
/// (a chain of copies of one value, an aggregate's parts taken apart and
/// put together again). Each merge is an elective change (autochop).
#[allow(clippy::too_many_arguments)]
fn coalesce(
    f: &mut MFunc,
    segs: &mut [Vec<Interval>],
    hints: &mut [Vec<Reg>],
    occ: &mut [u32],
    in_list: &HashSet<VReg>,
    weak: &mut [Vec<VReg>],
    defpos: &mut [Vec<u32>],
) {
    let n = segs.len();
    let mut parent: Vec<VReg> = (0..n as VReg).collect();
    fn root(parent: &mut [VReg], mut v: VReg) -> VReg {
        while parent[v as usize] != v {
            parent[v as usize] = parent[parent[v as usize] as usize];
            v = parent[v as usize];
        }
        v
    }
    // Whether two sorted lists of closed intervals meet.
    let meet = |a: &[Interval], b: &[Interval]| {
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            if a[i].1 < b[j].0 {
                i += 1;
            } else if b[j].1 < a[i].0 {
                j += 1;
            } else {
                return true;
            }
        }
        false
    };
    // Whether a position is in a sorted list of disjoint intervals.
    let within = |a: &[Interval], p: u32| {
        let k = a.partition_point(|x| x.0 <= p);
        k > 0 && a[k - 1].1 >= p
    };
    let name = f.name.clone();
    let mut merged = false;
    let mut idx = 0u32;
    for b in &f.blocks {
        for inst in &b.insts {
            let here = idx;
            idx += 1;
            let (Opcode::Copy, [MOp::Reg(Reg::V(d)), MOp::Reg(Reg::V(s))]) = (inst.op, &inst.ops[..]) else { continue };
            let (d, s) = (root(&mut parent, *d), root(&mut parent, *s));
            let copy = 2 * here + 1;
            // (Not a list's member: placed with the others, for one
            // instruction only.)
            if d == s
                || in_list.contains(&d)
                || in_list.contains(&s)
                || f.vclass[d as usize] != f.vclass[s as usize]
                || segs[d as usize].is_empty()
                || segs[s as usize].is_empty()
            {
                continue;
            }
            let apart = !meet(&segs[d as usize], &segs[s as usize]);
            let same = || {
                let (sd, ss) = (&segs[d as usize], &segs[s as usize]);
                defpos[d as usize].iter().all(|&p| p == copy || !within(ss, p))
                    && defpos[s as usize].iter().all(|&p| p == copy || !within(sd, p))
            };
            if !(apart || same()) || !epitome_ir::chop::allow(|| format!("{name}: coalesce the copy v{d} = v{s}")) {
                continue;
            }
            // The two lists, as one of disjoint intervals.
            let mut all = std::mem::take(&mut segs[s as usize]);
            all.extend(segs[d as usize].iter().copied());
            all.sort();
            let mut joined: Vec<Interval> = Vec::with_capacity(all.len());
            for iv in all {
                match joined.last_mut() {
                    Some(last) if iv.0 <= last.1 => last.1 = last.1.max(iv.1),
                    _ => joined.push(iv),
                }
            }
            segs[d as usize] = joined;
            let hs = std::mem::take(&mut hints[s as usize]);
            hints[d as usize].extend(hs);
            let ws = std::mem::take(&mut weak[s as usize]);
            weak[d as usize].extend(ws);
            occ[d as usize] += occ[s as usize];
            // (The copy now writes the value with itself.)
            let ds = std::mem::take(&mut defpos[s as usize]);
            defpos[d as usize].extend(ds);
            defpos[d as usize].retain(|&p| p != copy);
            parent[s as usize] = d;
            merged = true;
        }
    }
    if !merged {
        return;
    }
    let roots: Vec<VReg> = (0..n as VReg).map(|v| root(&mut parent, v)).collect();
    for b in &mut f.blocks {
        for inst in &mut b.insts {
            for op in &mut inst.ops {
                if let MOp::Reg(Reg::V(v)) = op {
                    *v = roots[*v as usize];
                }
            }
        }
    }
    for h in hints.iter_mut() {
        for r in h.iter_mut() {
            if let Reg::V(v) = r {
                *v = roots[*v as usize];
            }
        }
    }
    for w in weak.iter_mut() {
        for v in w.iter_mut() {
            *v = roots[*v as usize];
        }
    }
}

/// Reloads of a spill slot into a register that already holds it, from an
/// earlier load or store of the slot in the block with nothing written to
/// either since: removed (an elective change, autochop). Scratch registers
/// held this way are read later in the block, which frame lowering sees
/// when it looks for a free one.
fn reused_reloads(t: &Target, insts: &mut Vec<MInst>, slots: &HashSet<usize>, ops: &[(usize, usize)], name: &str) {
    let sp = Reg::P(t.machine.sp);
    // (register, slot, whether a load) of a spill load or store.
    let access = |i: &MInst| match (i.op, &i.ops[..]) {
        (Opcode::Instr(k), [MOp::Reg(r @ Reg::P(_)), MOp::Reg(base), MOp::Frame(slot, 0)])
            if *base == sp && slots.contains(slot) =>
        {
            ops.iter().find_map(|&(ld, st)| {
                if k == ld {
                    Some((*r, *slot, true))
                } else if k == st {
                    Some((*r, *slot, false))
                } else {
                    None
                }
            })
        }
        _ => None,
    };
    let mut holds: HashMap<Reg, usize> = HashMap::new();
    let mut keep = Vec::with_capacity(insts.len());
    for inst in std::mem::take(insts) {
        match access(&inst) {
            Some((r, slot, true)) => {
                if holds.get(&r) == Some(&slot)
                    && epitome_ir::chop::allow(|| format!("{name}: reuse a reload of a spill slot"))
                {
                    continue;
                }
                holds.insert(r, slot);
            }
            Some((r, slot, false)) => {
                holds.retain(|_, s| *s != slot);
                holds.insert(r, slot);
            }
            None if matches!(inst.op, Opcode::Asm { .. }) => holds.clear(),
            None => {
                let (defs, _) = regs_of(t, &inst);
                holds.retain(|r, _| !defs.contains(r));
            }
        }
        keep.push(inst);
    }
    *insts = keep;
}

/// Copies that change nothing, once registers are physical. In a block,
/// each register a copy wrote holds its source's value (in the copy's
/// class) until either is written: a copy from such a register copies
/// from its source instead, and a copy between registers holding the same
/// value goes. Then a copy whose register is written again in the block
/// before anything reads it goes, as does a constant's. And a copy of a
/// constant made in one instruction makes it again in place, so the first
/// often goes. (Phi copies, sequenced through spare registers, and copies
/// around calls and landing pads make all of these.)
/// Each change is an elective one (autochop). Returns how many copies went.
fn redundant_copies(t: &Target, f: &mut MFunc) -> usize {
    let name = f.name.clone();
    let regs = |i: &MInst| match (i.op, &i.ops[..]) {
        (Opcode::Copy, [MOp::Reg(d @ Reg::P(_)), MOp::Reg(s @ Reg::P(_))]) => Some((*d, *s)),
        _ => None,
    };
    // A constant made in one instruction from immediates alone (`mov x0,
    // #1`): its register.
    let konst = |i: &MInst| match (i.op, i.ops.first()) {
        (Opcode::Instr(k), Some(MOp::Reg(d @ Reg::P(_))))
            if t.constants.contains(&k)
                && t.instrs[k].sets.is_none()
                && i.imp_defs.is_empty()
                && i.ops[1..].iter().all(|o| matches!(o, MOp::Imm(_))) =>
        {
            Some(*d)
        }
        _ => None,
    };
    let m = &t.machine;
    let saved: Vec<u8> = f.abi.callee_saved().iter().chain(f.abi.fp_callee_saved().iter()).copied().collect();
    let mut removed = 0;
    for b in &mut f.blocks {
        // Register -> the register whose value it holds, and the class.
        let mut of: HashMap<Reg, (Reg, Option<crate::target::Class>)> = HashMap::new();
        // Register -> the instruction that made the constant it holds.
        let mut made: HashMap<Reg, MInst> = HashMap::new();
        let mut keep = Vec::with_capacity(b.insts.len());
        for mut inst in std::mem::take(&mut b.insts) {
            // A copy of a constant is the constant made again in place.
            if let Some((Reg::P(d), Reg::P(s))) = regs(&inst)
                && m.file_of(d) == m.file_of(s)
                && let Some(k) = made.get(&Reg::P(s))
                && epitome_ir::chop::allow(|| format!("{name}: make a copied constant in place"))
            {
                let mut k = k.clone();
                k.ops[0] = MOp::Reg(Reg::P(d));
                inst = k;
            }
            if let Some((d, s)) = regs(&inst) {
                let src = match of.get(&s) {
                    Some(&(r, c)) if c == inst.class => r,
                    _ => s,
                };
                let holds = |r: Reg| r == src || of.get(&r).is_some_and(|&(x, c)| x == src && c == inst.class);
                if holds(d)
                    && epitome_ir::chop::allow(|| format!("{name}: remove a copy of registers already the same"))
                {
                    removed += 1;
                    continue;
                }
                if src != s && epitome_ir::chop::allow(|| format!("{name}: copy from the copy's source")) {
                    inst.ops[1] = MOp::Reg(src);
                }
            }
            if matches!(inst.op, Opcode::Asm { .. }) {
                of.clear();
            }
            let (defs, _) = regs_of(t, &inst);
            of.retain(|r, (x, _)| !defs.contains(r) && !defs.contains(x));
            made.retain(|r, _| !defs.contains(r));
            if let Some((d, s)) = regs(&inst)
                && d != s
            {
                of.insert(d, (s, inst.class));
            }
            if let Some(d) = konst(&inst) {
                made.insert(d, inst.clone());
            }
            keep.push(inst);
        }
        let mut dead = vec![false; keep.len()];
        for k in 0..keep.len() {
            let d = match (regs(&keep[k]), konst(&keep[k])) {
                (Some((d, s)), _) if d != s => d,
                (None, Some(d)) => d,
                _ => continue,
            };
            for later in &keep[k + 1..] {
                let (defs, uses) = regs_of(t, later);
                if uses.contains(&d) || matches!(later.op, Opcode::Asm { .. }) {
                    break;
                }
                if defs.contains(&d) {
                    dead[k] = epitome_ir::chop::allow(|| {
                        format!("{name}: remove a copy or constant written over before it is read")
                    });
                    break;
                }
            }
        }
        // In a block that ends the function, a callee-saved register written
        // and not read again is dead: the epilogue puts the caller's value
        // back (a constant whose copies were made in place leaves one, and
        // the frame would save the register for nothing).
        if b.succs.is_empty() {
            for k in 0..keep.len() {
                let d = match (regs(&keep[k]), konst(&keep[k])) {
                    (Some((d, s)), _) if d != s => d,
                    (None, Some(d)) => d,
                    _ => continue,
                };
                let Reg::P(p) = d else { continue };
                if dead[k] || !saved.contains(&p) {
                    continue;
                }
                let read = keep[k + 1..].iter().any(|later| {
                    let (_, uses) = regs_of(t, later);
                    uses.contains(&d) || matches!(later.op, Opcode::Asm { .. })
                });
                dead[k] = !read && epitome_ir::chop::allow(|| format!("{name}: remove a callee-saved write nothing reads"));
            }
        }
        removed += dead.iter().filter(|&&x| x).count();
        let mut k = 0;
        keep.retain(|_| {
            k += 1;
            !dead[k - 1]
        });
        b.insts = keep;
    }
    removed
}

/// Turns copies into moves, dropping those between the same register:
/// within a file, by the copy of the class (or of a wider one of its file:
/// AArch64 copies 64-bit vectors as d registers); between files, by the
/// instruction with role `move.<to>.<from>` (`move.d.x`, `fmov d0, x1`).
fn lower_copies(t: &Target, f: &mut MFunc) -> Result<(), String> {
    let m = &t.machine;
    for b in &mut f.blocks {
        let old = std::mem::take(&mut b.insts);
        for inst in old {
            if inst.op != Opcode::Copy {
                b.insts.push(inst);
                continue;
            }
            let (MOp::Reg(Reg::P(d)), MOp::Reg(Reg::P(s))) = (&inst.ops[0], &inst.ops[1]) else {
                b.insts.push(inst);
                continue;
            };
            if d == s {
                continue;
            }
            let (fd, fs) = (m.file_of(*d), m.file_of(*s));
            let class = inst.class.or_else(|| m.save_class(fd)).ok_or("a copy of no class")?;
            let bits = m.def(class).bits;
            // (Its own class's, first: a scalable vector's is not the
            // copy of the fixed vector of its least size, which clears
            // the lanes above.)
            let scalable = |c: crate::target::Class| {
                matches!(m.def(c).holds, Some(crate::machine::Holds::Scalable | crate::machine::Holds::Predicate))
            };
            let op = if let Some(&i) = t.copies.get(&class).filter(|_| fd == fs) {
                i
            } else if fd == fs {
                let mut within: Vec<(u32, usize)> = t
                    .copies
                    .iter()
                    .filter(|(c, _)| m.def(**c).file == fd && !m.def(**c).sp && m.def(**c).bits >= bits)
                    .filter(|(c, _)| scalable(**c) == scalable(class))
                    .map(|(c, &i)| (m.def(*c).bits, i))
                    .collect();
                within.sort();
                within
                    .first()
                    .map(|w| w.1)
                    .ok_or_else(|| format!("{}: no \"copy\" instruction for {} registers", f.name, m.files[fd].name))?
            } else {
                let name = |file: usize| m.scalar_in(file, bits).map(|c| m.def(c).name.clone());
                let (Some(to), Some(from)) = (name(fd), name(fs)) else {
                    return Err(format!("{}: no {bits}-bit class to copy between register files", f.name));
                };
                t.role(&format!("move.{to}.{from}"))
                    .ok_or_else(|| format!("{}: no instruction has role move.{to}.{from}", f.name))?
            };
            b.insts.push(MInst::new(op, vec![MOp::Reg(Reg::P(*d)), MOp::Reg(Reg::P(*s))]));
        }
    }
    Ok(())
}

/// What an allocation left, for `--stats`: loads and stores of spill slots
/// (those from `first_slot` on, which the allocator made), register moves,
/// and the spill loads and stores weighted by their blocks' frequencies.
pub fn count(t: &Target, f: &MFunc, first_slot: usize) -> (u64, u64, u64, u64) {
    let freq = block_freqs(f);
    // Spill loads and stores by their roles (`load.x`, `store.x`), and
    // moves between files (`move.d.x`) as well as copies within one.
    let role = |k: usize, prefix: &str| t.instrs[k].role.as_deref().is_some_and(|r| r.split(',').any(|x| x.starts_with(prefix)));
    let copies: HashSet<usize> = t.copies.values().copied().collect();
    let (mut loads, mut stores, mut moves, mut weighted) = (0, 0, 0, 0.0);
    for (bi, inst) in f.blocks.iter().enumerate().flat_map(|(bi, b)| b.insts.iter().map(move |i| (bi, i))) {
        let Opcode::Instr(k) = inst.op else { continue };
        if let [MOp::Reg(_), MOp::Reg(_), MOp::Frame(s, 0)] = inst.ops[..]
            && s >= first_slot
        {
            let (ld, st) = (role(k, "load."), role(k, "store."));
            loads += ld as u64;
            stores += st as u64;
            if ld || st {
                weighted += freq[bi];
            }
        } else if (copies.contains(&k) || role(k, "move."))
            && let [MOp::Reg(_), MOp::Reg(_)] = inst.ops[..]
        {
            moves += 1;
        }
    }
    (loads, stores, moves, weighted as u64)
}

/// Copies into virtual registers that nothing reads go (phis no one uses,
/// a landing pad's selector, parts of aggregates left unread), and then
/// copies those read, until none is left. Each is an elective change
/// (autochop).
fn dead_copies(t: &Target, f: &mut MFunc) {
    let mut reads: HashMap<VReg, u32> = HashMap::new();
    for inst in f.blocks.iter().flat_map(|b| &b.insts) {
        for r in regs_of(t, inst).1 {
            if let Reg::V(v) = r {
                *reads.entry(v).or_default() += 1;
            }
        }
    }
    let name = f.name.clone();
    loop {
        let mut gone = false;
        for b in &mut f.blocks {
            let mut k = 0;
            while k < b.insts.len() {
                let inst = &b.insts[k];
                if let (Opcode::Copy, [MOp::Reg(Reg::V(d)), MOp::Reg(src)]) = (inst.op, &inst.ops[..])
                    && !reads.contains_key(d)
                    && epitome_ir::chop::allow(|| format!("{name}: remove a copy nothing reads"))
                {
                    if let Reg::V(s) = src
                        && let Some(n) = reads.get_mut(s)
                    {
                        *n -= 1;
                        if *n == 0 {
                            reads.remove(s);
                        }
                    }
                    b.insts.remove(k);
                    if k < b.term_start {
                        b.term_start -= 1;
                    }
                    gone = true;
                    continue;
                }
                k += 1;
            }
        }
        if !gone {
            break;
        }
    }
}

/// Records each copy's class before allocation, while its virtual
/// registers still say.
fn record_copy_classes(f: &mut MFunc) {
    let vclass = f.vclass.clone();
    for b in &mut f.blocks {
        for inst in &mut b.insts {
            if inst.op != Opcode::Copy {
                continue;
            }
            let c = |o: &MOp| match o {
                MOp::Reg(Reg::V(v)) => Some(vclass[*v as usize]),
                _ => None,
            };
            inst.class = c(&inst.ops[0]).or(c(&inst.ops[1]));
        }
    }
}
