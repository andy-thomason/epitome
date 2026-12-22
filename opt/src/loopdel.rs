//! Loops that do nothing are deleted.
//!
//! A loop whose instructions are all pure (they write nothing and cannot
//! trap), that defines no value used outside it, and that is sure to end,
//! has no effect: it is removed, and the block before it goes straight to
//! its exit. `a == b` of two slices of `()`, `usize::MAX` long each, is such
//! a loop (it compares nothing, `usize::MAX` times): left in, the program
//! takes minutes to run, where LLVM's loop deletion gives the answer at once.
//!
//! The loop must end. That is known for a *counted* loop: one block that
//! tests at the bottom (`rotate` makes that of a loop), whose header has a
//! counter `i = phi [start, preheader], [i.next, latch]` with
//! `i.next = add i, 1` (or `-1`), and whose branch to leave the loop tests
//! that `i` or `i.next` is `==` a value that does not change in the loop
//! (or, to stay, `!=`): a counter that steps by one and wraps reaches any
//! bound. Other loops are left alone.
//!
//! The loop must have one exit block, left only by its
//! latch's branch.

use epitome_ir::module::*;

use crate::ctx::Shared;
use crate::loops::{self, Loop};

#[derive(Default)]
pub struct Stats {
    pub deleted: usize,
}

pub fn run(sh: &Shared, f: &mut Function) -> Stats {
    let mut stats = Stats::default();
    if !f.has_body {
        return stats;
    }
    // Deleting a loop changes the blocks, so the loops are found again.
    loop {
        let preds = f.predecessors();
        let mut done = false;
        for l in loops::find(f) {
            if let Some((pre, exit)) = deletable(sh, f, &l, &preds) {
                let name = f.block_name(l.header).map(|n| format!("%{n}")).unwrap_or_else(|| "a loop".into());
                if !epitome_ir::chop::allow(|| format!("loopdel: delete the loop at {name}")) {
                    return stats;
                }
                delete(f, &l, pre, exit);
                stats.deleted += 1;
                done = true;
                break;
            }
        }
        if !done {
            return stats;
        }
    }
}

fn invariant(f: &Function, l: &Loop, v: Value) -> bool {
    match v {
        Value::Const(_) => true,
        Value::Local(x) => match f.locals[x.index()].def {
            LocalDef::Param(_) => true,
            LocalDef::Inst(d) => !l.blocks.iter().any(|b| f.blocks[b.index()].insts.contains(&d)),
            _ => false,
        },
        Value::Metadata(_) => false,
    }
}

fn def_inst(f: &Function, v: Value) -> Option<InstId> {
    match v {
        Value::Local(x) => match f.locals[x.index()].def {
            LocalDef::Inst(d) => Some(d),
            _ => None,
        },
        _ => None,
    }
}

fn is_one(sh: &Shared, v: Value) -> bool {
    let Value::Const(c) = v else { return false };
    let Some(k) = crate::combine::eval::int_const(sh.consts(), sh.types(), c) else { return false };
    let bits = k.bits.min(64);
    let mask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
    k.value & mask == 1 || k.value & mask == mask
}

/// The preheader and the exit of loop `l`, if it does nothing and ends.
fn deletable(sh: &Shared, f: &Function, l: &Loop, preds: &[Vec<BlockId>]) -> Option<(Vec<BlockId>, BlockId)> {
    let [latch] = l.latches[..] else { return None };
    let pre: Vec<BlockId> = preds[l.header.index()].iter().copied().filter(|p| !l.contains(*p)).collect();
    if pre.is_empty() {
        return None;
    }
    let [exit] = l.exits(f)[..] else { return None };
    // Left only by the latch's branch.
    for &b in &l.blocks {
        if b != latch && f.successors(b).iter().any(|s| !l.contains(*s)) {
            return None;
        }
    }
    // Nothing in it has an effect.
    for &b in &l.blocks {
        for &i in &f.blocks[b.index()].insts {
            let op = &f.insts[i.index()].op;
            let ok = op.is_phi() || matches!(op, Op::Br(_) | Op::CondBr { .. }) || crate::licm::safe_to_speculate(sh, op);
            if !ok {
                return None;
            }
        }
    }
    // Nothing it defines is used outside it.
    let in_loop = |i: InstId| l.blocks.iter().any(|b| f.blocks[b.index()].insts.contains(&i));
    for &b in &f.layout {
        if l.contains(b) {
            continue;
        }
        for &i in &f.blocks[b.index()].insts {
            let mut used = false;
            f.insts[i.index()].op.for_each_value(|v| {
                if let Value::Local(x) = v
                    && let LocalDef::Inst(d) = f.locals[x.index()].def
                    && in_loop(d)
                {
                    used = true;
                }
            });
            if used {
                return None;
            }
        }
    }
    // It ends: a counter that steps by one, tested against what does not change.
    let branch = f.terminator(latch)?;
    let Op::CondBr { cond, then_dest, else_dest } = f.insts[branch.index()].op else { return None };
    let stay_on_true = if then_dest == l.header && else_dest == exit {
        true
    } else if else_dest == l.header && then_dest == exit {
        false
    } else {
        return None;
    };
    let cmp = def_inst(f, cond)?;
    let Op::ICmp { pred, lhs, rhs, .. } = f.insts[cmp.index()].op else { return None };
    // Staying on `!=` or leaving on `==`.
    let stays_while_not_equal = match (pred, stay_on_true) {
        (ICmpPred::Ne, true) | (ICmpPred::Eq, false) => true,
        _ => false,
    };
    if !stays_while_not_equal {
        return None;
    }
    for &p in f.blocks[l.header.index()].insts.iter().take_while(|&&i| f.insts[i.index()].op.is_phi()) {
        let Op::Phi { incoming, .. } = &f.insts[p.index()].op else { continue };
        let Some(next) = incoming.iter().find(|(_, b)| *b == latch).map(|(v, _)| *v) else { continue };
        let Some(n) = def_inst(f, next) else { continue };
        let me = f.result(p);
        let Op::Binary { op: BinOp::Add, lhs: a, rhs: b, .. } = f.insts[n.index()].op else { continue };
        let step = if a == me {
            b
        } else if b == me {
            a
        } else {
            continue;
        };
        if !is_one(sh, step) {
            continue;
        }
        let counter = |v: Value| v == me || v == next;
        if (counter(lhs) && invariant(f, l, rhs)) || (counter(rhs) && invariant(f, l, lhs)) {
            // The exit's phis take their value from the latch: a preheader that
            // also reaches the exit by another way (a guard that skips the
            // loop) would give one block two values, which only the loop's
            // having run could choose between.
            for &i in f.blocks[exit.index()].insts.iter().take_while(|&&i| f.insts[i.index()].op.is_phi()) {
                let Op::Phi { incoming, .. } = &f.insts[i.index()].op else { continue };
                let from_loop = incoming.iter().find(|(_, b)| *b == latch).map(|(v, _)| *v);
                if incoming.iter().any(|(v, b)| pre.contains(b) && Some(*v) != from_loop) {
                    return None;
                }
            }
            return Some((pre, exit));
        }
    }
    None
}

/// Makes the preheader branch to the exit, and drops the loop.
fn delete(f: &mut Function, l: &Loop, pre: Vec<BlockId>, exit: BlockId) {
    let latch = l.latches[0];
    // The exit's phis took their values from the latch: now from the preheader.
    let phis: Vec<InstId> = f.blocks[exit.index()].insts.iter().copied().take_while(|&i| f.insts[i.index()].op.is_phi()).collect();
    for p in phis {
        if let Op::Phi { incoming, .. } = &mut f.insts[p.index()].op {
            let mut out = Vec::new();
            for &(v, from) in incoming.iter() {
                if from == latch {
                    out.extend(pre.iter().map(|&b| (v, b)));
                } else {
                    out.push((v, from));
                }
            }
            *incoming = out;
        }
    }
    for &b in &pre {
        let t = f.terminator(b).expect("a block ends in a terminator");
        f.insts[t.index()].op.for_each_successor_mut(|s| {
            if *s == l.header {
                *s = exit;
            }
        });
    }
    crate::cleanup::remove_unreachable(f);
}
