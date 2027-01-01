//! Frames: laying out stack slots, saving registers, and tidying branches.
//!
//! The frame, from `sp` up: locals and spill slots, then the callee-saved
//! registers the function uses, then the caller's frame pointer and the
//! return address, where `x29` points. Its size is a multiple of 16.
//!
//! A function that makes no calls keeps its return address in `x30` and
//! needs no frame record; with no slots and no saved registers either, it
//! has no frame at all.
//!
//! Where a slot, or an argument a call puts on the stack, is aligned to more
//! than the stack pointer is (a `__m256` whose address is taken, Rust's
//! `repr(align(64))`), `sp` is rounded down after the saves, and the
//! caller's frame is addressed from the frame pointer, which keeps where
//! the saves are (`realigns`; where the return address is on the stack, as
//! x86's is). And a frame of a page or more, in a function that asks for it
//! (`"probe-stack"`), is made a page at a time, each touched (`grow`).
//!
//! A function with slots of scalable values (SVE's, a vector length each,
//! whatever the machine's is) has them between the rest and the saves; see
//! `scalable_frame`.

use crate::mir::*;
use crate::target::Target;
use crate::unwind::Cfi;

/// Ends the error of a frame that needed a scratch register when the
/// allocator had given them all to values (it does when nothing spills):
/// the function is allocated again with them kept free.
pub const NEEDS_SCRATCH: &str = " (the scratch registers were allocated)";

/// How far apart function attributes ask for the pages of a frame to be
/// touched: `"probe-stack"`, a page or `"stack-probe-size"`.
pub fn probe_of(m: &epitome_ir::module::Module, attrs: &[epitome_ir::module::Attr]) -> Option<i64> {
    let get = |key: &str| crate::features::string_attr(m, attrs, key);
    get("probe-stack")?;
    let size = get("stack-probe-size").and_then(|s| s.parse::<i64>().ok()).unwrap_or(4096);
    Some((size / 16 * 16).max(16))
}

/// Is `sp` rounded down on entry to `f`: does its frame want more than the
/// convention's alignment (`MFunc::align`), and can the description do it
/// (role `frame.andi`)?
pub fn realigns(t: &Target, f: &MFunc) -> bool {
    f.abi.ra_on_stack && f.align > f.abi.stack_align && t.role("frame.andi").is_some()
}

/// `sp` moved down by `amount`, the CFA being `cfa` above it after that,
/// or, if `None`, addressed from another register; with each `probe` bytes
/// of it touched, from the top. A few are done one by one; more are a loop,
/// which has to be a block of its own: returned, with where in `out` it
/// goes.
fn grow(
    t: &Target,
    f: &MFunc,
    out: &mut Vec<MInst>,
    amount: i64,
    cfa: Option<i64>,
) -> Result<Option<(usize, Vec<MInst>)>, String> {
    let sp = t.machine.sp;
    let r = |n: u8| MOp::Reg(Reg::P(n));
    let cfi = |c: Cfi| MInst { op: Opcode::Cfi(c), ..MInst::new(0, vec![]) };
    let mut left = amount;
    let mut looped = None;
    if let (Some(page), Some(touch)) = (f.probe, t.role("frame.touch"))
        && amount >= page
    {
        let touch = || MInst::new(touch, vec![r(sp), MOp::Imm(0)]);
        let n = amount / page;
        if n <= 4 {
            for _ in 0..n {
                adjust(t, out, sp, sp, -page, &f.abi.scratch)?;
                left -= page;
                out.extend(cfa.map(|c| cfi(Cfi::DefCfaOffset(c - left))));
                out.push(touch());
            }
        } else {
            // The last page's bottom in a scratch register, and sp moved
            // down to it a page at a time.
            let end = *f.abi.scratch.first().ok_or("no scratch register for stack probes")?;
            adjust(t, out, end, sp, -(n * page), &f.abi.scratch)?;
            left -= n * page;
            out.extend(cfa.map(|c| cfi(Cfi::DefCfa(end, c - left))));
            let mut body = Vec::new();
            adjust(t, &mut body, sp, sp, -page, &f.abi.scratch)?;
            body.push(touch());
            body.push(MInst::new(t.by_role("frame.cmp"), vec![r(sp), r(end)]));
            let ne = t.conds.iter().find(|c| c.name == "cc.ne").ok_or("no condition cc.ne for stack probes")?.value;
            body.push(MInst::new(t.by_role("frame.jcc"), vec![MOp::Imm(ne), MOp::Label(1)]));
            looped = Some((out.len(), body));
            out.extend(cfa.map(|c| cfi(Cfi::DefCfa(sp, c - left))));
        }
    }
    if left > 0 {
        adjust(t, out, sp, sp, -left, &f.abi.scratch)?;
        out.extend(cfa.map(|c| cfi(Cfi::DefCfaOffset(c))));
    }
    Ok(looped)
}

pub fn lower(t: &Target, f: &mut MFunc) -> Result<(), String> {
    let (fp_reg, lr_reg) = (f.abi.fp, f.abi.lr);
    let mut callee_saved = f.abi.callee_saved();
    callee_saved.extend(f.abi.fp_callee_saved());
    // Callee-saved registers written anywhere.
    let mut saved: Vec<u8> = Vec::new();
    for b in &f.blocks {
        for inst in &b.insts {
            let (defs, _) = inst.defs_uses(t);
            let written =
                defs.iter().filter_map(|&k| if let MOp::Reg(Reg::P(r)) = inst.ops[k] { Some(r) } else { None });
            // And those inline assembly and instructions clobber (a call's
            // clobbers are the caller-saved registers, so add nothing).
            let clobbered = inst.imp_defs.clone();
            for r in written.chain(clobbered) {
                if callee_saved.contains(&r) && !saved.contains(&r) {
                    saved.push(r);
                }
            }
        }
    }
    // Where sp moves, the frame is addressed from the base register, which
    // is saved like the others.
    let base = if f.dynamic_stack {
        let b = f.abi.base.ok_or_else(|| format!("{}: sp moves, and the convention names no base register", f.name))?;
        if !saved.contains(&b) {
            saved.push(b);
        }
        Some(b)
    } else {
        None
    };
    saved.sort();
    if f.slots.iter().any(|s| s.scalable) {
        drop_lifetimes(f);
        return scalable_frame(t, f, saved, base);
    }
    // (No slot is aligned to more than sp is: a spill slot's alignment is
    // only its size.)
    let realign = realigns(t, f).then_some(f.align);
    if f.abi.ra_on_stack {
        let most = realign.unwrap_or(f.abi.stack_align) as u64;
        f.slots.iter_mut().for_each(|s| s.align = s.align.min(most));
    }
    // Arguments for calls go at the bottom, where the callee finds them;
    // then the slots (`place_slots`).
    let mut off = place_slots(t, f, f.out_size);
    drop_lifetimes(f);
    off = (off + 7) / 8 * 8;
    let save_at: Vec<(u8, i64)> = saved.iter().enumerate().map(|(k, &r)| (r, off + 8 * k as i64)).collect();
    off += 8 * saved.len() as i64;
    let calls = f.blocks.iter().any(|b| b.insts.iter().any(|i| i.is_call(t)));
    // With the return address on the stack (x86), the call pushed it: no
    // record, and the frame keeps sp aligned below its 8 bytes.
    let ra = f.abi.ra_on_stack;
    let record = if calls && !ra { 16 } else { 0 };
    let align = f.abi.stack_align;
    let size = if !ra {
        (off + record + align - 1) / align * align
    } else if off == 0 && !calls {
        0
    } else {
        (off + 8 + align - 1) / align * align - 8
    };
    let fp_at = size - 16;
    f.frame_size = size;
    // Where the CFA (sp on entry, before the call pushed the return
    // address) is from sp after the frame is made.
    let cfa = size + if ra { 8 } else { 0 };

    // Frame offsets become immediates. Where one is more than the
    // instruction's immediate holds (RISC-V's reach 2047 bytes), the
    // address is made in a scratch register the instruction does not use:
    // the offset, added to the base; the instruction then uses offset 0.
    let far = f.abi.far_scratch;
    for b in &mut f.blocks {
        let mut old = std::mem::take(&mut b.insts);
        for j in 0..old.len() {
            let mut inst = std::mem::replace(&mut old[j], MInst::new(0, vec![]));
            let mut at = None;
            let mut incoming = false;
            for (k, op) in inst.ops.iter_mut().enumerate() {
                match op {
                    MOp::Frame(s, o) => {
                        *op = MOp::Imm(f.slots[*s].offset + *o);
                        at = Some(k);
                    }
                    // (From the frame pointer, if sp was rounded down: the
                    // caller's, then the return address, are between.)
                    MOp::Incoming(o) => {
                        *op = MOp::Imm(if realign.is_some() { 16 + *o } else { cfa + *o });
                        at = Some(k);
                        incoming = true;
                    }
                    MOp::OutArea => *op = MOp::Imm(f.out_size),
                    _ => {}
                }
            }
            let base = if incoming && realign.is_some() { Some(fp_reg) } else { base };
            if let (Some(k), Some(b)) = (at, base)
                && k > 0
                && inst.ops[k - 1] == MOp::Reg(Reg::P(t.machine.sp))
            {
                inst.ops[k - 1] = MOp::Reg(Reg::P(b));
            }
            if let (Some(k), Opcode::Instr(i)) = (at, inst.op)
                && k > 0
                && let MOp::Imm(off) = inst.ops[k]
                && let MOp::Reg(Reg::P(base)) = inst.ops[k - 1]
            {
                let values: Vec<Option<i64>> =
                    inst.ops.iter().map(|o| if let MOp::Imm(v) = o { Some(*v) } else { None }).collect();
                if !t.fits_cached(i, values) {
                    // A spill scratch register free here, else the
                    // convention's far-scratch register.
                    let tmp = free_scratch(t, &f.abi.scratch, &inst, &old[j + 1..]).or(far).ok_or_else(|| {
                        format!(
                            "{}: a frame offset of {off}, no scratch register free, and the convention names no far-scratch register{NEEDS_SCRATCH}",
                            f.name
                        )
                    })?;
                    // (An add that may take sp, where plain "add" cannot.)
                    let add = t
                        .role("far-add")
                        .or_else(|| t.role("add"))
                        .ok_or("no \"add\" instruction for a far frame offset")?;
                    constant(t, &mut b.insts, tmp, off)?;
                    b.insts.push(MInst::new(
                        add,
                        vec![MOp::Reg(Reg::P(tmp)), MOp::Reg(Reg::P(base)), MOp::Reg(Reg::P(tmp))],
                    ));
                    inst.ops[k - 1] = MOp::Reg(Reg::P(tmp));
                    inst.ops[k] = MOp::Imm(0);
                }
            }
            b.insts.push(inst);
        }
    }

    // Where the return address is on the stack (x86) and the description
    // pushes and pops the saved registers (roles push.<class> and
    // pop.<class>), they are pushed in order, just below it, and popped in
    // the reverse order, and the rest of the frame made by one adjustment
    // of sp: a byte or two each, where a store or load at an offset takes
    // five or more. (The frame's size is the same: the saves are its top.)
    let push = |r: u8| t.role(&format!("push.{}", t.machine.save_name(r)));
    let pop = |r: u8| t.role(&format!("pop.{}", t.machine.save_name(r)));
    let pushing = ra && !saved.is_empty() && saved.iter().all(|&r| push(r).is_some() && pop(r).is_some());
    let cfi = |c: Cfi| MInst { op: Opcode::Cfi(c), ..MInst::new(0, vec![]) };
    let sp = t.machine.sp;
    // Eight bytes of frame below the return address and the pushes (x86's
    // alignment of sp for calls) are made by pushing a register, whatever
    // it holds, and unmade by popping one dead where the function leaves:
    // a byte or two each, where moving sp takes four (as llc does).
    let eight = ra && push(f.abi.result).is_some() && pop(f.abi.result).is_some();
    let mut pop_at = None;
    // Where the prologue has a loop to touch the frame's pages.
    let mut looped = None;
    let (prologue, mut epilogue) = if let Some(align) = realign {
        // The frame pointer, which keeps where it was pushed; the other
        // saves below it; then the slots, and sp rounded down.
        let with = |role: Option<usize>, r: u8| {
            role.map(|i| MInst::new(i, vec![MOp::Reg(Reg::P(r))]))
                .ok_or_else(|| format!("{}: no instruction pushes a saved register of an aligned frame", f.name))
        };
        let addi = t.by_role("addi");
        let reg = |r: u8| MOp::Reg(Reg::P(r));
        let mut prologue = vec![with(push(fp_reg), fp_reg)?, cfi(Cfi::DefCfaOffset(16)), cfi(Cfi::Offset(fp_reg, -16))];
        prologue.push(MInst::new(addi, vec![reg(fp_reg), reg(sp), MOp::Imm(0)]));
        prologue.push(cfi(Cfi::DefCfa(fp_reg, 16)));
        for (k, &r) in saved.iter().enumerate() {
            prologue.push(with(push(r), r)?);
            prologue.push(cfi(Cfi::Offset(r, -24 - 8 * k as i64)));
        }
        let rest = (save_at.first().map_or(off, |s| s.1) + 15) / 16 * 16;
        looped = grow(t, f, &mut prologue, rest, None)?;
        prologue.push(MInst::new(t.by_role("frame.andi"), vec![reg(sp), reg(sp), MOp::Imm(-align)]));
        // (Rounding may take it past another page.)
        if let (Some(page), Some(touch)) = (f.probe, t.role("frame.touch"))
            && rest % page + align >= page
        {
            prologue.push(MInst::new(touch, vec![reg(sp), MOp::Imm(0)]));
        }
        if let Some(b) = base {
            prologue.push(MInst::new(addi, vec![reg(b), reg(sp), MOp::Imm(0)]));
        }
        let mut epilogue = Vec::new();
        adjust(t, &mut epilogue, sp, fp_reg, -8 * saved.len() as i64, &f.abi.scratch)?;
        for &r in saved.iter().rev().chain(&[fp_reg]) {
            epilogue.push(with(pop(r), r)?);
        }
        (prologue, epilogue)
    } else if pushing {
        let n = saved.len() as i64;
        let rest = size - 8 * n;
        let mut prologue = Vec::new();
        for (k, &r) in saved.iter().enumerate() {
            let k = k as i64;
            prologue.push(MInst::new(push(r).unwrap(), vec![MOp::Reg(Reg::P(r))]));
            prologue.push(cfi(Cfi::DefCfaOffset(8 + 8 * (k + 1))));
            prologue.push(cfi(Cfi::Offset(r, -16 - 8 * k)));
        }
        if rest == 8 && eight {
            prologue.push(MInst::new(push(f.abi.result).unwrap(), vec![MOp::Reg(Reg::P(f.abi.result))]));
            prologue.push(cfi(Cfi::DefCfaOffset(cfa)));
        } else if rest > 0 {
            looped = grow(t, f, &mut prologue, rest, Some(cfa))?;
        }
        let mut epilogue = Vec::new();
        if let Some(b) = base {
            let addi = t.by_role("addi");
            prologue.push(MInst::new(addi, vec![MOp::Reg(Reg::P(b)), MOp::Reg(Reg::P(sp)), MOp::Imm(0)]));
            prologue.push(cfi(Cfi::DefCfa(b, cfa)));
            epilogue.push(MInst::new(addi, vec![MOp::Reg(Reg::P(sp)), MOp::Reg(Reg::P(b)), MOp::Imm(0)]));
        }
        if rest == 8 && eight {
            pop_at = Some(epilogue.len());
            epilogue.push(MInst::new(pop(f.abi.result).unwrap(), vec![MOp::Reg(Reg::P(f.abi.result))]));
        } else if rest > 0 {
            adjust(t, &mut epilogue, sp, sp, rest, &f.abi.scratch)?;
        }
        for &r in saved.iter().rev() {
            epilogue.push(MInst::new(pop(r).unwrap(), vec![MOp::Reg(Reg::P(r))]));
        }
        (prologue, epilogue)
    } else {
        // Registers saved and restored two at a time where they can be: two of
        // the same file at neighbouring slots, at an offset a pair reaches.
        let mut slots: Vec<(u8, i64)> = Vec::new();
        if calls && !ra {
            slots.push((fp_reg, fp_at));
            slots.push((lr_reg, fp_at + 8));
        }
        slots.extend(save_at.iter().copied());
        // Where the saves are too far from sp for a store's offset (RISC-V's
        // reach 2047 bytes, AArch64's pairs 504), the frame is made in two
        // steps: the part above the lowest save first, with the saves near sp,
        // then the rest.
        let reaches = |slots: &[(u8, i64)]| {
            slots.iter().all(|&(reg, at)| {
                let role = format!("store.{}", t.machine.save_name(reg));
                t.role(&role).is_some_and(|i| t.instrs[i].fits(&[None, None, Some(at)]))
            })
        };
        // And where pairs would not reach them, with enough saves that pairs
        // save more than the second step costs.
        let pairs_reach = |slots: &[(u8, i64)]| {
            slots.iter().all(|&(reg, at)| {
                let role = format!("store.pair.{}", t.machine.save_name(reg));
                t.role(&role).is_none_or(|i| t.instrs[i].fits(&[None, None, None, Some(at)]))
            })
        };
        let low = if reaches(&slots) && (slots.len() < 4 || pairs_reach(&slots)) {
            0
        } else {
            slots.iter().map(|s| s.1).min().unwrap_or(0) / align * align
        };
        let near: Vec<(u8, i64)> = slots.iter().map(|&(reg, at)| (reg, at - low)).collect();
        let (saves, restores) = save_restore(t, &near);
        // The unwind rules (unwind.rs) go after what they describe: where the
        // CFA (sp on entry) is after each move of sp, and where each register
        // was saved, from the CFA.
        let mut prologue = Vec::new();
        let extra = cfa - size;
        let by_push = eight && size == 8 && slots.is_empty() && base.is_none();
        if by_push {
            prologue.push(MInst::new(push(f.abi.result).unwrap(), vec![MOp::Reg(Reg::P(f.abi.result))]));
            prologue.push(cfi(Cfi::DefCfaOffset(cfa)));
        } else if size - low > 0 {
            looped = grow(t, f, &mut prologue, size - low, Some(size - low + extra))?;
        }
        prologue.extend(saves);
        prologue.extend(slots.iter().map(|&(reg, at)| cfi(Cfi::Offset(reg, at - cfa))));
        if calls && !ra {
            adjust(t, &mut prologue, fp_reg, sp, fp_at - low, &f.abi.scratch)?;
        }
        if low > 0 {
            adjust(t, &mut prologue, sp, sp, -low, &f.abi.scratch)?;
            prologue.push(cfi(Cfi::DefCfaOffset(cfa)));
        }
        let mut epilogue = Vec::new();
        if let Some(b) = base {
            let addi = t.by_role("addi");
            prologue.push(MInst::new(addi, vec![MOp::Reg(Reg::P(b)), MOp::Reg(Reg::P(sp)), MOp::Imm(0)]));
            prologue.push(cfi(Cfi::DefCfa(b, cfa)));
            epilogue.push(MInst::new(addi, vec![MOp::Reg(Reg::P(sp)), MOp::Reg(Reg::P(b)), MOp::Imm(0)]));
        }
        if low > 0 {
            adjust(t, &mut epilogue, sp, sp, low, &f.abi.scratch)?;
        }
        epilogue.extend(restores);
        if by_push {
            pop_at = Some(epilogue.len());
            epilogue.push(MInst::new(pop(f.abi.result).unwrap(), vec![MOp::Reg(Reg::P(f.abi.result))]));
        } else if size - low > 0 {
            adjust(t, &mut epilogue, sp, sp, size - low, &f.abi.scratch)?;
        }
        (prologue, epilogue)
    };
    // The pop's register, for each way out: one the call may change that
    // the return or tail call does not read (a return's results, a tail
    // call's arguments and target), else sp moved back.
    let mut unpop = Vec::new();
    if let Some(k) = pop_at {
        adjust(t, &mut unpop, sp, sp, 8, &f.abi.scratch)?;
        epilogue[k].ops.clear();
    }
    let pop_for = |inst: &MInst| -> Vec<MInst> {
        let Some(k) = pop_at else { return epilogue.clone() };
        let names = |r: u8| inst.ops.contains(&MOp::Reg(Reg::P(r))) || inst.imp_uses.contains(&r);
        // (A tail call's callee may read more than the call names, as al
        // for a variadic one: there, none of the arguments or the result.)
        let ret = matches!(inst.op, Opcode::Instr(i) if t.has_role(i, "ret"));
        let unread = |r: u8| ret || !(f.abi.args.contains(&r) || r == f.abi.result);
        let mut out = epilogue.clone();
        match f.abi.clobbers.iter().copied().find(|&r| !names(r) && unread(r) && pop(r).is_some()) {
            Some(r) => {
                out[k] = MInst::new(pop(r).unwrap(), vec![MOp::Reg(Reg::P(r))]);
            }
            None => {
                out.splice(k..k + 1, unpop.iter().cloned());
            }
        }
        out
    };

    // Before each return, and each tail call (whose callee returns to this
    // function's caller).
    let leaves = |inst: &MInst| matches!(inst.op, Opcode::Instr(k) if t.has_role(k, "ret") || t.has_role(k, "tailcall") || t.has_role(k, "tailcallr"));
    for b in &mut f.blocks {
        let old = std::mem::take(&mut b.insts);
        for inst in old {
            if leaves(&inst) {
                b.insts.extend(pop_for(&inst));
            }
            b.insts.push(inst);
        }
    }
    // A loop in the prologue: what is before it is the entry block, and it
    // is one of its own, before what was the entry.
    let mut prologue = prologue;
    if let Some((at, body)) = looped {
        for b in &mut f.blocks {
            b.succs.iter_mut().for_each(|s| *s += 2);
            for op in b.insts.iter_mut().flat_map(|i| &mut i.ops) {
                if let MOp::Label(x) = op {
                    *x += 2;
                }
            }
        }
        let before: Vec<MInst> = prologue.drain(..at).collect();
        let block = |insts: Vec<MInst>, succs: Vec<usize>| MBlock {
            label: String::new(),
            term_start: insts.len(),
            insts,
            succs,
            cold: false,
        };
        f.blocks.splice(0..0, [block(before, vec![1]), block(body, vec![1, 2])]);
        f.blocks[2].insts.splice(0..0, prologue);
    } else {
        f.blocks[0].insts.splice(0..0, prologue);
    }
    tidy_branches(t, f);
    Ok(())
}

/// The frame of a function with slots of scalable values, from `sp` up:
/// arguments for calls and the other slots (`fixed` bytes); the scalable
/// slots, a vector length each (`n` of them); then the saves and the frame
/// record (`top` bytes), where `x29` points. Its size is not known until
/// it runs, so the CFA is `x29`'s, once it is set, and incoming arguments
/// are addressed from it; sp is moved by vector lengths with `addvl`
/// (role `addvl`). A scalable slot is addressed in vector lengths, from
/// `sp + fixed` (made in a scratch register where `fixed` is not 0): `ldr
/// z0, [x16, #k, mul vl]`.
fn scalable_frame(t: &Target, f: &mut MFunc, saved: Vec<u8>, base: Option<u8>) -> Result<(), String> {
    if base.is_some() || f.abi.ra_on_stack {
        return Err(format!("{}: slots of scalable values in a frame whose sp moves are not supported yet", f.name));
    }
    let (fp_reg, lr_reg, sp) = (f.abi.fp, f.abi.lr, t.machine.sp);
    let addvl = t.role("addvl").ok_or("no instruction has role addvl")?;
    // The other slots, as `lower` lays them out; the scalable ones numbered.
    let mut off: i64 = f.out_size;
    let mut n = 0i64;
    let mut order: Vec<usize> = (0..f.slots.len()).collect();
    order.sort_by_key(|&k| (f.slots[k].size, k));
    for k in order {
        let s = &mut f.slots[k];
        if s.scalable {
            s.offset = n;
            n += 1;
            continue;
        }
        let a = s.align as i64;
        off = (off + a - 1) / a * a;
        s.offset = off;
        off += s.size as i64;
    }
    let align = f.abi.stack_align;
    let fixed = (off + align - 1) / align * align;
    let top = (8 * saved.len() as i64 + 16 + align - 1) / align * align;
    let fp_at = top - 16;
    f.frame_size = top + fixed;
    // Frame offsets: in bytes from sp, in vector lengths from sp + fixed,
    // and from x29 (where the CFA is 16 above).
    for b in &mut f.blocks {
        let mut old = std::mem::take(&mut b.insts);
        for j in 0..old.len() {
            let mut inst = std::mem::replace(&mut old[j], MInst::new(0, vec![]));
            let mut lengths = false;
            let mut incoming = None;
            for (k, op) in inst.ops.iter_mut().enumerate() {
                match op {
                    MOp::Frame(s, o) if f.slots[*s].scalable => {
                        // (In the units the slot's loads take: vector
                        // lengths, or a predicate's eighths of one.)
                        let unit = (16 / f.slots[*s].size.max(1)) as i64;
                        *op = MOp::Imm(f.slots[*s].offset * unit + *o);
                        lengths = k > 0;
                    }
                    MOp::Frame(s, o) => *op = MOp::Imm(f.slots[*s].offset + *o),
                    MOp::Incoming(o) => {
                        *op = MOp::Imm(16 + *o);
                        incoming = Some(k);
                    }
                    MOp::OutArea => *op = MOp::Imm(f.out_size),
                    _ => {}
                }
            }
            if let Some(k) = incoming
                && k > 0
                && inst.ops[k - 1] == MOp::Reg(Reg::P(sp))
            {
                inst.ops[k - 1] = MOp::Reg(Reg::P(fp_reg));
            }
            if lengths && fixed > 0 {
                let k = inst
                    .ops
                    .iter()
                    .position(|o| *o == MOp::Reg(Reg::P(sp)))
                    .ok_or_else(|| format!("{}: a scalable slot addressed from other than sp", f.name))?;
                let tmp = free_scratch(t, &f.abi.scratch, &inst, &old[j + 1..])
                    .or(f.abi.far_scratch)
                    .ok_or_else(|| format!("{}: no scratch register for a scalable slot{NEEDS_SCRATCH}", f.name))?;
                adjust(t, &mut b.insts, tmp, sp, fixed, &f.abi.scratch)?;
                inst.ops[k] = MOp::Reg(Reg::P(tmp));
            }
            b.insts.push(inst);
        }
    }
    let cfi = |c: Cfi| MInst { op: Opcode::Cfi(c), ..MInst::new(0, vec![]) };
    let mut slots = vec![(fp_reg, fp_at), (lr_reg, fp_at + 8)];
    slots.extend(saved.iter().enumerate().map(|(k, &r)| (r, 8 * k as i64)));
    let (saves, restores) = save_restore(t, &slots);
    // By vector lengths, as many at a time as addvl's immediate holds.
    let by_lengths = |out: &mut Vec<MInst>, mut v: i64| {
        while v != 0 {
            let step = v.clamp(-32, 31);
            out.push(MInst::new(addvl, vec![MOp::Reg(Reg::P(sp)), MOp::Reg(Reg::P(sp)), MOp::Imm(step)]));
            v -= step;
        }
    };
    let mut prologue = Vec::new();
    adjust(t, &mut prologue, sp, sp, -top, &f.abi.scratch)?;
    prologue.push(cfi(Cfi::DefCfaOffset(top)));
    prologue.extend(saves);
    prologue.extend(slots.iter().map(|&(reg, at)| cfi(Cfi::Offset(reg, at - top))));
    adjust(t, &mut prologue, fp_reg, sp, fp_at, &f.abi.scratch)?;
    prologue.push(cfi(Cfi::DefCfa(fp_reg, 16)));
    by_lengths(&mut prologue, -n);
    if fixed > 0 {
        adjust(t, &mut prologue, sp, sp, -fixed, &f.abi.scratch)?;
    }
    let mut epilogue = Vec::new();
    adjust(t, &mut epilogue, sp, fp_reg, -fp_at, &f.abi.scratch)?;
    epilogue.extend(restores);
    adjust(t, &mut epilogue, sp, sp, top, &f.abi.scratch)?;
    let leaves = |inst: &MInst| matches!(inst.op, Opcode::Instr(k) if t.has_role(k, "ret") || t.has_role(k, "tailcall") || t.has_role(k, "tailcallr"));
    for b in &mut f.blocks {
        let old = std::mem::take(&mut b.insts);
        for inst in old {
            if leaves(&inst) {
                b.insts.extend(epilogue.iter().cloned());
            }
            b.insts.push(inst);
        }
    }
    f.blocks[0].insts.splice(0..0, prologue);
    tidy_branches(t, f);
    Ok(())
}

/// The stores that save registers at their offsets from `sp`, and the loads
/// that restore them: `stp` and `ldp` for two of the same register file at
/// neighbouring slots, if a pair's offset can hold it; else `str` and
/// `ldr`.
fn save_restore(t: &Target, slots: &[(u8, i64)]) -> (Vec<MInst>, Vec<MInst>) {
    let r = |n: u8| MOp::Reg(Reg::P(n));
    let file = |reg: u8| t.machine.save_name(reg);
    let (mut saves, mut restores) = (Vec::new(), Vec::new());
    let mut k = 0;
    while k < slots.len() {
        let (a, at) = slots[k];
        if let Some(&(b, bt)) = slots.get(k + 1)
            && file(a) == file(b)
            && bt == at + 8
        {
            let pair = t.role(&format!("store.pair.{}", file(a))).zip(t.role(&format!("load.pair.{}", file(a))));
            if let Some((stp, ldp)) = pair
                && t.instrs[stp].fits(&[None, None, None, Some(at)])
            {
                saves.push(MInst::new(stp, vec![r(a), r(b), r(t.machine.sp), MOp::Imm(at)]));
                restores.push(MInst::new(ldp, vec![r(a), r(b), r(t.machine.sp), MOp::Imm(at)]));
                k += 2;
                continue;
            }
        }
        let st = t.by_role(&format!("store.{}", file(a)));
        let ld = t.by_role(&format!("load.{}", file(a)));
        saves.push(MInst::new(st, vec![r(a), r(t.machine.sp), MOp::Imm(at)]));
        restores.push(MInst::new(ld, vec![r(a), r(t.machine.sp), MOp::Imm(at)]));
        k += 1;
    }
    (saves, restores)
}

/// `dst = src + amount`, for a frame's sizes: one add (or subtract) of an
/// immediate if the description has one that holds it; else, where it has
/// a shifted one (`addi12`, AArch64's `add #imm, lsl #12`), that for the
/// high part and the plain one for the rest, the split being where the
/// shifted one's smallest step is; else the amount made in a scratch
/// register and added.
fn adjust(t: &Target, out: &mut Vec<MInst>, dst: u8, src: u8, amount: i64, scratch: &[u8]) -> Result<(), String> {
    let r = |n: u8| MOp::Reg(Reg::P(n));
    let fits = |role: &str, v: i64| t.role(role).filter(|&i| t.instrs[i].fits(&[None, None, Some(v)]));
    // sp moved by itself, in a frame (where the flags are dead): by the
    // description's own instructions for that, where it has them (x86's
    // subq and addq, shorter than leaq).
    if dst == src {
        let own = if amount < 0 { fits("frame.subi", -amount) } else { fits("frame.addi", amount) };
        if let Some(i) = own {
            out.push(MInst::new(i, vec![r(dst), r(src), MOp::Imm(amount.abs())]));
            return Ok(());
        }
    }
    if let Some(i) = fits("addi", amount) {
        out.push(MInst::new(i, vec![r(dst), r(src), MOp::Imm(amount)]));
        return Ok(());
    }
    if amount < 0
        && let Some(i) = fits("subi", -amount)
    {
        out.push(MInst::new(i, vec![r(dst), r(src), MOp::Imm(-amount)]));
        return Ok(());
    }
    let (op, op12) = if amount < 0 { (t.role("subi"), t.role("subi12")) } else { (t.role("addi"), t.role("addi12")) };
    let a = amount.abs();
    let fit = |i: usize, v: i64| t.instrs[i].fits(&[None, None, Some(v)]);
    // The shifted add's step: the least power of two it holds.
    let split = op.zip(op12).and_then(|(op, op12)| {
        let step = (0..40).map(|k| 1i64 << k).find(|&s| fit(op12, s))?;
        let (high, low) = (a & !(step - 1), a & (step - 1));
        (fit(op12, high) || high == 0).then_some(()).filter(|_| fit(op, low) || low == 0).map(|_| (op, op12, high, low))
    });
    let Some((op, op12, pages, rest)) = split else {
        // Else the amount, made in a scratch register, added.
        let scratch =
            *scratch.first().ok_or_else(|| format!("no scratch register for a large frame{NEEDS_SCRATCH}"))?;
        constant(t, out, scratch, amount)?;
        let add = t.role("add").ok_or("no \"add\" instruction for a large frame")?;
        out.push(MInst::new(add, vec![r(dst), r(src), r(scratch)]));
        return Ok(());
    };
    let mut from = src;
    if pages != 0 {
        out.push(MInst::new(op12, vec![r(dst), r(from), MOp::Imm(pages)]));
        from = dst;
    }
    if rest != 0 || pages == 0 {
        out.push(MInst::new(op, vec![r(dst), r(from), MOp::Imm(rest)]));
    }
    Ok(())
}

/// Integer `v` in register `reg`, for frame sizes: by one of the
/// description's constant instructions if it holds it, else a chunk at a
/// time where it has move-wide instructions (AArch64's `movz`, `movk`),
/// else by one for the high part and an add-immediate (`"addi"`) for the
/// low 12 bits.
fn constant(t: &Target, out: &mut Vec<MInst>, reg: u8, v: i64) -> Result<(), String> {
    let r = |n: u8| MOp::Reg(Reg::P(n));
    let wide = |ci: &usize| t.instrs[*ci].operands[0].bits == 64;
    // (Whether an instruction holds a value is cached: frames with many far
    // slots ask it for each access.)
    if let Some(&ci) = t.constants.iter().filter(|ci| wide(ci)).find(|&&ci| t.fits_cached(ci, vec![None, Some(v)])) {
        out.push(MInst::new(ci, vec![r(reg), MOp::Imm(v)]));
        return Ok(());
    }
    if let Some((movz, movk, chunk)) = crate::isel::move_wide_of(t, true) {
        let mask = (1u64 << chunk) - 1;
        let chunks: Vec<(i64, i64)> = (0..64u32.div_ceil(chunk))
            .map(|k| ((((v as u64) >> (chunk * k)) & mask) as i64, (chunk * k) as i64))
            .filter(|&(c, _)| c != 0)
            .collect();
        let Some((first, rest)) = chunks.split_first() else {
            return Err(format!("no way to make the frame size {v}"));
        };
        out.push(MInst::new(movz, vec![r(reg), MOp::Imm(first.0), MOp::Imm(first.1)]));
        for &(c, sh) in rest {
            out.push(MInst::new(movk, vec![r(reg), r(reg), MOp::Imm(c), MOp::Imm(sh)]));
        }
        return Ok(());
    }
    let add = t.role("addi").ok_or("no \"addi\" instruction")?;
    let lo = (v << 52) >> 52;
    let hi = v - lo;
    let ci = t
        .constants
        .iter()
        .copied()
        .filter(|ci| wide(ci))
        .find(|&ci| t.fits_cached(ci, vec![None, Some(hi)]))
        .ok_or_else(|| format!("no way to make the frame size {v}"))?;
    if !t.instrs[add].fits(&[None, None, Some(lo)]) {
        return Err(format!("no way to make the frame size {v}"));
    }
    out.push(MInst::new(ci, vec![r(reg), MOp::Imm(hi)]));
    out.push(MInst::new(add, vec![r(reg), r(reg), MOp::Imm(lo)]));
    Ok(())
}

/// A block holding only `b X` is skipped: branches to it go to `X`. Blocks
/// no longer reached are removed, and branches to the next block dropped.
fn tidy_branches(t: &Target, f: &mut MFunc) {
    let b_op = Opcode::Instr(t.by_role("jump"));
    let ends_flow = |t: &Target, b: &MBlock| {
        b.insts.last().is_some_and(|i| match i.op {
            Opcode::Instr(k) => {
                i.noreturn
                    || t.has_role(k, "jump")
                    || t.has_role(k, "ret")
                    || t.has_role(k, "trap")
                    || t.has_role(k, "tailcall")
                    || t.has_role(k, "tailcallr")
            }
            _ => false,
        })
    };
    // Skip blocks that only branch.
    let n = f.blocks.len();
    let mut forward: Vec<usize> = (0..n).collect();
    for (i, b) in f.blocks.iter().enumerate() {
        if let [only] = b.insts.as_slice()
            && only.op == b_op
            && let MOp::Label(x) = only.ops[0]
            && x != i
        {
            forward[i] = x;
        }
    }
    let resolve = |mut i: usize| {
        for _ in 0..n {
            if forward[i] == i {
                break;
            }
            i = forward[i];
        }
        i
    };
    for b in &mut f.blocks {
        for inst in &mut b.insts {
            for op in &mut inst.ops {
                if let MOp::Label(x) = op {
                    *x = resolve(*x);
                }
            }
        }
    }
    // Remove blocks nothing reaches.
    let mut reached = vec![false; n];
    reached[0] = true;
    for i in 0..n {
        for inst in &f.blocks[i].insts {
            for op in &inst.ops {
                if let MOp::Label(x) = op {
                    reached[*x] = true;
                }
            }
        }
        if i + 1 < n && !ends_flow(t, &f.blocks[i]) {
            reached[i + 1] = true;
        }
    }
    let mut new_index = vec![0usize; n];
    let mut k = 0;
    for i in 0..n {
        new_index[i] = k;
        if reached[i] {
            k += 1;
        }
    }
    let old = std::mem::take(&mut f.blocks);
    for (i, mut b) in old.into_iter().enumerate() {
        if !reached[i] {
            continue;
        }
        for inst in &mut b.insts {
            for op in &mut inst.ops {
                if let MOp::Label(x) = op {
                    *x = new_index[*x];
                }
            }
        }
        b.succs = b.succs.iter().map(|&s| new_index[s]).collect();
        f.blocks.push(b);
    }
    // A branch to the next block is a fall-through.
    let nb = f.blocks.len();
    for i in 0..nb {
        let drop = f.blocks[i].insts.last().is_some_and(|last| last.op == b_op && last.ops[0] == MOp::Label(i + 1));
        if drop {
            f.blocks[i].insts.pop();
        }
    }
}

/// A scratch register that `inst` does not name and that nothing after it
/// in the block reads before writing. Scratch registers hold values only
/// within a spill sequence, never from one block to the next.
fn free_scratch(t: &Target, scratch: &[u8], inst: &MInst, rest: &[MInst]) -> Option<u8> {
    let names = |i: &MInst, r: u8| i.ops.iter().any(|o| *o == MOp::Reg(Reg::P(r)));
    scratch.iter().copied().find(|&r| {
        if names(inst, r) || inst.imp_uses.contains(&r) {
            return false;
        }
        for next in rest {
            let (defs, uses) = next.defs_uses(t);
            let is = |k: &usize| next.ops[*k] == MOp::Reg(Reg::P(r));
            if uses.iter().any(is) || next.imp_uses.contains(&r) {
                return false;
            }
            if defs.iter().any(is) || next.imp_defs.contains(&r) {
                return true;
            }
        }
        true
    })
}

/// Removes the lifetime markers (`Opcode::Lifetime`).
fn drop_lifetimes(f: &mut MFunc) {
    for b in &mut f.blocks {
        b.insts.retain(|i| !matches!(i.op, Opcode::Lifetime(_)));
    }
}

/// How a slot's memory is known to be in use.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Use {
    /// Not at all: nothing reads or writes it.
    None,
    /// Between its lifetime markers (from a start, until an end).
    Markers,
    /// Where it may be read before it is next written whole: every access
    /// is a load or store of it at sp plus an offset (its address is not
    /// taken), as for spill slots.
    Live,
    /// Everywhere.
    All,
}

/// A slot access of an instruction: (slot, writes the whole slot).
/// `Err(slot)` where the slot's address is taken (or an operand names it
/// any other way).
fn accesses(t: &Target, f: &MFunc, inst: &MInst) -> Vec<Result<(usize, bool), usize>> {
    let sp = MOp::Reg(Reg::P(t.machine.sp));
    let mut out = Vec::new();
    for (k, op) in inst.ops.iter().enumerate() {
        let MOp::Frame(s, o) = *op else { continue };
        let access = match inst.op {
            Opcode::Instr(i) => {
                let d = &t.instrs[i];
                match d.base_offset {
                    Some((b, off)) if off == k && d.memory && !d.address_of && inst.ops.get(b) == Some(&sp) => {
                        Some(o == 0 && d.store_bytes >= f.slots[s].size)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        out.push(access.map(|whole| (s, whole)).ok_or(s));
    }
    out
}

/// Lays the slots out from `start`, returning where they end. Slots in use
/// at no point in common share memory: those with lifetime markers are in
/// use between them; those only loaded and stored (spill slots, locals
/// whose address is never taken), where a load may read what is there;
/// the rest, everywhere. They are put into groups, largest first, each
/// into the first group it can share with; and the groups are laid out by
/// their accesses per byte (weighted by loop depth), most first, so that
/// the busiest are nearest sp (on x86, within a byte's displacement).
fn place_slots(t: &Target, f: &mut MFunc, start: i64) -> i64 {
    let n = f.slots.len();
    let words = n.div_ceil(64);
    let freq = crate::regalloc::block_freqs(f);
    let mut how = vec![Use::None; n];
    let mut weight = vec![0f64; n];
    let mut started_at_entry = vec![false; n];
    let mut has_start = vec![false; n];
    for (bi, b) in f.blocks.iter().enumerate() {
        for inst in &b.insts {
            if let Opcode::Lifetime(st) = inst.op {
                if let Some(&MOp::Frame(s, _)) = inst.ops.first() {
                    has_start[s] |= st;
                    if how[s] == Use::None {
                        how[s] = Use::Markers;
                    }
                }
                continue;
            }
            for a in accesses(t, f, inst) {
                let s = match a {
                    Ok((s, _)) => s,
                    Err(s) => s,
                };
                weight[s] += freq[bi];
            }
        }
    }
    // Marked slots stay so; the others are Live unless their address is
    // taken, and None if nothing touches them.
    let mut touched = vec![false; n];
    let mut escapes = vec![false; n];
    for b in &f.blocks {
        for inst in &b.insts {
            if matches!(inst.op, Opcode::Lifetime(_)) {
                continue;
            }
            for a in accesses(t, f, inst) {
                match a {
                    Ok((s, _)) => touched[s] = true,
                    Err(s) => {
                        touched[s] = true;
                        escapes[s] = true;
                    }
                }
            }
        }
    }
    for s in 0..n {
        how[s] = match how[s] {
            _ if !touched[s] => Use::None,
            Use::Markers => Use::Markers,
            _ if escapes[s] => Use::All,
            _ => Use::Live,
        };
        // A slot with ends and no start is in use from the entry.
        started_at_entry[s] = how[s] == Use::Markers && !has_start[s];
    }
    if f.slots.iter().any(|s| s.scalable) {
        how.iter_mut().for_each(|h| *h = Use::All);
    }
    let shared: Vec<usize> = (0..n).filter(|&s| matches!(how[s], Use::Markers | Use::Live)).collect();
    let mut conflict = vec![vec![0u64; words]; n];
    if shared.len() > 1 {
        conflicts(t, f, &how, &started_at_entry, &mut conflict);
    }

    // Groups: largest first, each slot into the first it can join.
    let mut groups: Vec<(Vec<usize>, Vec<u64>)> = Vec::new();
    let mut order = shared.clone();
    order.sort_by(|&a, &b| f.slots[b].size.cmp(&f.slots[a].size).then(weight[b].total_cmp(&weight[a])).then(a.cmp(&b)));
    for s in order {
        let free = |m: &Vec<u64>| m.iter().zip(&conflict[s]).all(|(x, y)| x & y == 0);
        match groups.iter_mut().find(|g| free(&g.1)) {
            Some(g) => {
                g.0.push(s);
                g.1[s / 64] |= 1 << (s % 64);
            }
            None => {
                let mut m = vec![0u64; words];
                m[s / 64] |= 1 << (s % 64);
                groups.push((vec![s], m));
            }
        }
    }
    let mut units: Vec<Vec<usize>> = groups.into_iter().map(|g| g.0).collect();
    units.extend((0..n).filter(|&s| how[s] == Use::All).map(|s| vec![s]));
    let size = |u: &Vec<usize>| u.iter().map(|&s| f.slots[s].size).max().unwrap_or(0);
    let align = |u: &Vec<usize>| u.iter().map(|&s| f.slots[s].align).max().unwrap_or(1).max(1);
    let heat = |u: &Vec<usize>| u.iter().map(|&s| weight[s]).sum::<f64>() / size(u).max(1) as f64;
    let mut keyed: Vec<(f64, u64, usize, u64, Vec<usize>)> =
        units.into_iter().map(|u| (heat(&u), size(&u), u[0], align(&u), u)).collect();
    keyed.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut off = start;
    for (_, sz, _, a, u) in &keyed {
        let a = *a as i64;
        off = (off + a - 1) / a * a;
        for &s in u {
            f.slots[s].offset = off;
        }
        off += *sz as i64;
    }
    // Slots nothing touches: anywhere.
    for s in 0..n {
        if how[s] == Use::None {
            f.slots[s].offset = start;
        }
    }
    off
}

/// Which of the slots that may share (`Use::Markers` and `Use::Live`) are
/// in use at a point in common: `conflict[a]` has bit b set, and the other
/// way round. A slot is in use at an instruction where it is in use before
/// or after it, or the instruction accesses it; two conflict where both
/// are, which is first seen where one of them comes into use (or at the
/// start of a block).
fn conflicts(t: &Target, f: &MFunc, how: &[Use], started_at_entry: &[bool], conflict: &mut [Vec<u64>]) {
    let n = how.len();
    let words = n.div_ceil(64);
    let nb = f.blocks.len();
    let set = |m: &mut Vec<u64>, s: usize| m[s / 64] |= 1 << (s % 64);
    let clear = |m: &mut Vec<u64>, s: usize| m[s / 64] &= !(1 << (s % 64));
    let or = |m: &mut Vec<u64>, o: &[u64]| m.iter_mut().zip(o).for_each(|(x, y)| *x |= y);
    let mut preds = vec![Vec::new(); nb];
    for (b, blk) in f.blocks.iter().enumerate() {
        for &s in &blk.succs {
            if s < nb {
                preds[s].push(b);
            }
        }
    }
    // Each instruction's effect: markers (slot, start), accesses (slot,
    // whole write) of Live slots.
    let marker = |inst: &MInst| match (inst.op, inst.ops.first()) {
        (Opcode::Lifetime(st), Some(&MOp::Frame(s, _))) if how[s] == Use::Markers => Some((s, st)),
        _ => None,
    };
    let live_access = |inst: &MInst| -> Vec<(usize, bool)> {
        if matches!(inst.op, Opcode::Lifetime(_)) {
            return vec![];
        }
        accesses(t, f, inst).into_iter().filter_map(|a| a.ok()).filter(|&(s, _)| how[s] == Use::Live).collect()
    };
    // Started (Markers), forwards: in = the union of the predecessors' out.
    let mut entry_state = vec![0u64; words];
    for s in 0..n {
        if started_at_entry[s] {
            set(&mut entry_state, s);
        }
    }
    // Those in use from the entry conflict with each other.
    let mut marked = vec![0u64; words];
    for s in 0..n {
        if how[s] == Use::Markers {
            set(&mut marked, s);
        }
        if started_at_entry[s] {
            or(&mut conflict[s], &entry_state);
        }
    }
    let mut st_in = vec![vec![0u64; words]; nb];
    let mut st_out = vec![vec![0u64; words]; nb];
    let mut changed = true;
    while changed {
        changed = false;
        for b in 0..nb {
            let mut cur = if b == 0 { entry_state.clone() } else { vec![0u64; words] };
            for &p in &preds[b] {
                or(&mut cur, &st_out[p]);
            }
            st_in[b] = cur.clone();
            for inst in &f.blocks[b].insts {
                if let Some((s, st)) = marker(inst) {
                    if st { set(&mut cur, s) } else { clear(&mut cur, s) }
                }
            }
            if cur != st_out[b] {
                st_out[b] = cur;
                changed = true;
            }
        }
    }
    // Live (loads and stores), backwards. A call may unwind to a landing
    // pad, which is a successor of its block: what the successors read is
    // in use at each call of a block (where the function has landing pads).
    let eh = f.eh.is_some();
    let step_back = |cur: &mut Vec<u64>, inst: &MInst, succ_in: &[u64]| {
        let acc = live_access(inst);
        for &(s, whole) in &acc {
            if whole {
                clear(cur, s);
            }
        }
        for &(s, whole) in &acc {
            if !whole {
                set(cur, s);
            }
        }
        if eh && inst.is_call(t) {
            or(cur, succ_in);
        }
    };
    let mut lv_in = vec![vec![0u64; words]; nb];
    let succ_union = |lv_in: &Vec<Vec<u64>>, b: usize| {
        let mut m = vec![0u64; words];
        for &s in &f.blocks[b].succs {
            if s < nb {
                or(&mut m, &lv_in[s]);
            }
        }
        m
    };
    let mut changed = true;
    while changed {
        changed = false;
        for b in (0..nb).rev() {
            let out = succ_union(&lv_in, b);
            let mut cur = out.clone();
            for inst in f.blocks[b].insts.iter().rev() {
                step_back(&mut cur, inst, &out);
            }
            if cur != lv_in[b] {
                lv_in[b] = cur;
                changed = true;
            }
        }
    }
    // Each block, forwards: what is in use at each instruction.
    for b in 0..nb {
        let insts = &f.blocks[b].insts;
        let out = succ_union(&lv_in, b);
        // Live after each instruction.
        let mut after = vec![Vec::new(); insts.len()];
        let mut cur = out.clone();
        for (k, inst) in insts.iter().enumerate().rev() {
            after[k] = cur.clone();
            step_back(&mut cur, inst, &out);
        }
        let mut live_before = cur;
        let mut started = st_in[b].clone();
        let mut prev: Option<Vec<u64>> = None;
        for (k, inst) in insts.iter().enumerate() {
            let mut occ = started.clone();
            if let Some((s, st)) = marker(inst) {
                // Two marked slots conflict where one starts while the
                // other may be in use: if both are on some path, the
                // later start sees the earlier.
                if st {
                    for w in 0..words {
                        let mut o = started[w];
                        while o != 0 {
                            let y = w * 64 + o.trailing_zeros() as usize;
                            o &= o - 1;
                            set(&mut conflict[y], s);
                            set(&mut conflict[s], y);
                        }
                    }
                    set(&mut started, s);
                } else {
                    clear(&mut started, s);
                }
                or(&mut occ, &started);
            }
            or(&mut occ, &live_before);
            or(&mut occ, &after[k]);
            // (And what it accesses, in use or not.)
            if !matches!(inst.op, Opcode::Lifetime(_)) {
                for a in accesses(t, f, inst) {
                    let (Ok((s, _)) | Err(s)) = a;
                    if matches!(how[s], Use::Markers | Use::Live) {
                        set(&mut occ, s);
                    }
                }
            }
            // Those coming into use here, with the rest in use (two
            // marked slots are taken care of above: the union of paths
            // where blocks meet, as where landing pads meet to resume,
            // would have them all in use at once).
            for w in 0..words {
                let mut new = occ[w] & !prev.as_ref().map_or(0, |p| p[w]);
                while new != 0 {
                    let s = w * 64 + new.trailing_zeros() as usize;
                    new &= new - 1;
                    let others = |x: usize| if how[s] == Use::Markers { occ[x] & !marked[x] } else { occ[x] };
                    for x in 0..words {
                        let o = others(x);
                        conflict[s][x] |= o;
                        let mut o = o;
                        while o != 0 {
                            let y = x * 64 + o.trailing_zeros() as usize;
                            o &= o - 1;
                            set(&mut conflict[y], s);
                        }
                    }
                }
            }
            live_before = after[k].clone();
            prev = Some(occ);
        }
    }
    for s in 0..n {
        clear(&mut conflict[s], s);
    }
}
