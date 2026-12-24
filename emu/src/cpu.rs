//! A processor: a description, its generated executors, and state.

use epitome_codegen::{enc::Env, mir, target::{Kind, Target}};

use crate::{
    error::Error,
    memory::Memory,
    rt::{Exec, Flow, Ops, State},
};

/// Why [`Cpu::run`] returned without an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The program counter reached the address to stop at.
    Reached,
    /// The step budget was used.
    Budget,
}

pub struct Cpu {
    pub target: Target,
    pub state: State,
    pub mem: Memory,
    lookup: fn(usize) -> Option<Exec>,
    /// Instructions with an executor that the description's decoder does not
    /// read (x86's selection entries: the disassembler reads XED's, which have
    /// no bodies), tried by their own encodings.
    own_decode: Vec<usize>,
    /// Instructions executed.
    pub retired: u64,
}

impl Cpu {
    /// `lookup` and `zero` are the generated ones for `target`.
    pub fn new(target: Target, lookup: fn(usize) -> Option<Exec>, zero: Option<u8>, signature: u64) -> Cpu {
        assert_eq!(crate::generate::signature(&target), signature, "the executors are for a different description");
        let own_decode = (0..target.instrs.len()).filter(|&i| !target.instrs[i].decode && lookup(i).is_some()).collect();
        Cpu { target, state: State::new(zero), mem: Memory::new(), lookup, own_decode, retired: 0 }
    }

    /// The instruction at the start of `bytes`. Where several of the
    /// description's instructions have these bits (an entry written for
    /// assembly only beside the one with a body), the one with an executor
    /// wins; failing that, the decoder's first.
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
        // Then the executable entries the decoder skips, by their own encodings.
        for &i in &self.own_decode {
            let ins = &t.instrs[i];
            let alts = ins.enc.parsed().map_or(0, |e| e.alts.len());
            for alt in 0..alts {
                if let Some((env, len)) = ins.decode_alt(bytes, alt) {
                    return Some((i, env, len));
                }
            }
        }
        mir::decode(t, bytes)
    }

    /// Decodes and executes the instruction at the program counter.
    pub fn step(&mut self) -> Result<(), Error> {
        let pc = self.state.pc;
        let mut bytes = [0u8; 16];
        let n = self.mem.read_some(pc, &mut bytes);
        let Some((i, env, len)) = self.decode(&bytes[..n]) else {
            return Err(Error::Undecodable { pc });
        };
        let ins = &self.target.instrs[i];
        let Some(exec) = (self.lookup)(i) else {
            return Err(Error::Unsupported {
                instr: ins.name.clone(),
                what: if ins.asm_only { "an instruction with no body".into() } else { "its body".into() },
            });
        };
        let vals: Vec<i64> = ins
            .operands
            .iter()
            .map(|o| env.get(&o.name).or_else(|| env.get("d")).copied().unwrap_or(0))
            .collect();
        match exec(&mut self.state, &mut self.mem, &Ops { pc, v: &vals })? {
            Flow::Next => self.state.pc = pc.wrapping_add(len as u64),
            Flow::Jump(a) => self.state.pc = a,
        }
        self.retired += 1;
        Ok(())
    }

    /// Runs until the program counter is `stop_at` or `budget` instructions
    /// have been executed.
    pub fn run(&mut self, stop_at: Option<u64>, budget: u64) -> Result<Stop, Error> {
        for _ in 0..budget {
            if Some(self.state.pc) == stop_at {
                return Ok(Stop::Reached);
            }
            self.step()?;
        }
        Ok(if Some(self.state.pc) == stop_at { Stop::Reached } else { Stop::Budget })
    }
}
