//! An AMD GPU wave: a description, its generated executors, and state.
//!
//! One wave of the scalar machine: SGPRs, SCC, VCC, EXEC, M0 and the program
//! counter. Vector instructions come with the vector phases.

use epitome_codegen::{enc::Env, mir, target::{Kind, Target}};

use crate::{
    cpu::Stop,
    error::Error,
    memory::Memory,
    rt::{Flow, Ops, Wave, WaveExec},
};

pub struct Gpu {
    pub target: Target,
    pub wave: Wave,
    pub mem: Memory,
    lookup: fn(usize) -> Option<WaveExec>,
    pub retired: u64,
    /// Decoded instructions by address, once `cache_decoding` is on.
    cache: Option<std::collections::HashMap<u64, Decoded, std::hash::BuildHasherDefault<crate::memory::PageHasher>>>,
}

/// An instruction decoded once: its executor, operand values and length.
struct Decoded {
    exec: WaveExec,
    vals: Vec<i64>,
    len: usize,
}

impl Gpu {
    /// `lookup` and `signature` are the generated ones for `target`.
    pub fn new(target: Target, lookup: fn(usize) -> Option<WaveExec>, signature: u64) -> Gpu {
        assert_eq!(crate::generate::signature(&target), signature, "the executors are for a different description");
        Gpu { target, wave: Wave::default(), mem: Memory::new(), lookup, retired: 0, cache: None }
    }

    /// As the CPU's: an entry with an executor wins over one without.
    fn decode(&self, bytes: &[u8]) -> Option<(usize, Env, usize)> {
        let t = &self.target;
        for (i, alt) in t.decode_candidates(bytes) {
            let ins = &t.instrs[i];
            if !ins.decode || ins.slot.is_some() || (self.lookup)(i).is_none() {
                continue;
            }
            let Some((env, len)) = ins.decode_alt(bytes, alt) else { continue };
            let conds_ok = ins
                .operands
                .iter()
                .all(|o| o.kind != Kind::Cond || t.conds.iter().any(|c| c.value == env[&o.name]));
            if conds_ok {
                return Some((i, env, len));
            }
        }
        mir::decode(t, bytes)
    }

    /// Remembers what each address decodes to, so a loop is decoded once: for a run whose
    /// code is not written to (a kernel). Call `flush_decoded` after writing code.
    pub fn cache_decoding(&mut self, on: bool) {
        self.cache = on.then(Default::default);
    }

    /// Forgets decoded instructions (the code changed).
    pub fn flush_decoded(&mut self) {
        if let Some(c) = &mut self.cache {
            c.clear();
        }
    }

    pub fn step(&mut self) -> Result<(), Error> {
        let pc = self.wave.pc;
        if let Some(c) = &self.cache {
            if let Some(d) = c.get(&pc) {
                match (d.exec)(&mut self.wave, &mut self.mem, &Ops { pc, v: &d.vals })? {
                    Flow::Next => self.wave.pc = pc.wrapping_add(d.len as u64),
                    Flow::Jump(a) => self.wave.pc = a,
                }
                self.retired += 1;
                return Ok(());
            }
        }
        let mut bytes = [0u8; 16];
        let n = self.mem.read_some(pc, &mut bytes);
        let Some((i, env, len)) = self.decode(&bytes[..n]) else { return Err(Error::Undecodable { pc }) };
        let ins = &self.target.instrs[i];
        let Some(exec) = (self.lookup)(i) else {
            return Err(Error::Unsupported {
                instr: ins.name.clone(),
                what: if ins.asm_only { "an instruction with no body".into() } else { "its body".into() },
            });
        };
        let vals: Vec<i64> = ins.operands.iter().map(|o| env.get(&o.name).copied().unwrap_or(0)).collect();
        if let Some(c) = &mut self.cache {
            c.insert(pc, Decoded { exec, vals: vals.clone(), len });
        }
        match exec(&mut self.wave, &mut self.mem, &Ops { pc, v: &vals })? {
            Flow::Next => self.wave.pc = pc.wrapping_add(len as u64),
            Flow::Jump(a) => self.wave.pc = a,
        }
        self.retired += 1;
        Ok(())
    }

    /// Starts a wave of `lanes` lanes (at most 64) as a dispatch does: EXEC has those
    /// lanes on, v0 holds each lane's id (the work-item's x), and the kernel argument
    /// segment's address is in s[4:5].
    pub fn launch(&mut self, lanes: usize, kernarg: u64) {
        assert!((1..=64).contains(&lanes));
        self.wave.exec = if lanes == 64 { u64::MAX } else { (1u64 << lanes) - 1 };
        for lane in 0..64 {
            self.wave.vset(0, lane, lane as u32);
        }
        self.wave.sgpr[4] = kernarg as u32;
        self.wave.sgpr[5] = (kernarg >> 32) as u32;
    }

    /// Runs until the program counter is `stop_at`, the wave halts (`s_endpgm`), or
    /// `budget` instructions have been executed.
    pub fn run(&mut self, stop_at: Option<u64>, budget: u64) -> Result<Stop, Error> {
        for _ in 0..budget {
            if Some(self.wave.pc) == stop_at || self.wave.halted {
                return Ok(Stop::Reached);
            }
            self.step()?;
        }
        Ok(if Some(self.wave.pc) == stop_at || self.wave.halted { Stop::Reached } else { Stop::Budget })
    }
}
