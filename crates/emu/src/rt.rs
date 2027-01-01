//! What generated executors run against: the register state, the shape of an
//! executor, and the small integer helpers they call.

use crate::{error::Error, memory::Memory};

/// What an instruction did to the program counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    /// On to the next instruction.
    Next,
    /// A taken branch to this address.
    Jump(u64),
}

/// A decoded instruction's operands, in the order of its description's
/// operand list (the result `d` first, if it has one), and where it is.
pub struct Ops<'a> {
    pub pc: u64,
    pub v: &'a [i64],
}

/// A generated executor.
pub type Exec = fn(&mut State, &mut Memory, &Ops) -> Result<Flow, Error>;

/// Registers by physical number (`Machine::phys`), each 64 bits. Where the
/// stack pointer shares the zero register's number (AArch64's 31), its value
/// is in that slot.
#[derive(Clone)]
pub struct State {
    pub pc: u64,
    pub regs: [u64; 256],
    zero: Option<usize>,
}

impl State {
    pub fn new(zero: Option<u8>) -> State {
        State { pc: 0, regs: [0; 256], zero: zero.map(usize::from) }
    }

    /// A register of a class without the stack pointer in the zero register's
    /// number: that number reads as zero.
    #[inline]
    pub fn get(&self, r: usize) -> u64 {
        if Some(r) == self.zero { 0 } else { self.regs[r] }
    }

    /// As `get`, and a write to the zero register is dropped.
    #[inline]
    pub fn set(&mut self, r: usize, v: u64) {
        if Some(r) != self.zero {
            self.regs[r] = v;
        }
    }
    // (A class whose number is the stack pointer reads and writes `regs[r]`
    // directly: the stack pointer is kept in the zero register's slot.)
}

/// The physical register for number `k` of a file of `size` from `base`.
#[inline]
pub fn phys(base: u8, size: u8, k: i64) -> usize {
    base as usize + k.clamp(0, size as i64 - 1) as usize
}

/// `v` as a `bits`-bit unsigned value.
#[inline]
pub fn mask(v: u64, bits: u32) -> u64 {
    if bits >= 64 { v } else { v & ((1u64 << bits) - 1) }
}

/// The `bits`-bit value `v` sign-extended to 64 bits.
#[inline]
pub fn sext(v: u64, bits: u32) -> u64 {
    if bits >= 64 {
        v
    } else {
        let sh = 64 - bits;
        (((v << sh) as i64) >> sh) as u64
    }
}

// ---------------------------------------------------------------------------
// An AMD GPU wave (gfx950: wave64)

/// A generated executor of a wave's instruction.
pub type WaveExec = fn(&mut Wave, &mut Memory, &Ops) -> Result<Flow, Error>;

/// The scalar state of one wave. `pc` is the address of the instruction being
/// executed; a body that writes the program counter makes the next one that.
#[derive(Clone)]
pub struct Wave {
    pub pc: u64,
    /// SGPRs 0 to 101, then FLAT_SCRATCH_LO/HI, XNACK_MASK_LO/HI (102 to 105).
    pub sgpr: [u32; 128],
    pub vcc: u64,
    pub exec: u64,
    pub m0: u32,
    pub scc: bool,
    /// The vector registers: 256 of them, a 32-bit value for each of the 64 lanes.
    pub vgpr: Vec<[u32; 64]>,
    /// The accumulation registers a0 to a255 (the matrix instructions' `a` operands).
    pub agpr: Vec<[u32; 64]>,
    /// `s_endpgm` has run.
    pub halted: bool,
    next_pc: Option<u64>,
}

impl Default for Wave {
    fn default() -> Wave {
        Wave {
            pc: 0,
            sgpr: [0; 128],
            vcc: 0,
            exec: u64::MAX,
            m0: 0,
            scc: false,
            vgpr: vec![[0; 64]; 256],
            agpr: vec![[0; 64]; 256],
            halted: false,
            next_pc: None,
        }
    }
}

impl Wave {
    /// What an instruction did to the program counter (and forget it).
    pub fn flow(&mut self) -> Flow {
        match self.next_pc.take() {
            Some(a) => Flow::Jump(a),
            None => Flow::Next,
        }
    }

    /// A scalar source (AMD's table of scalar operands, codes 0 to 255) as 32
    /// bits. `kind` is 0 for unsigned, 1 for signed: how an inline integer
    /// extends, which matters only to `ssrc64`.
    pub fn ssrc32(&self, field: u32, _kind: u32) -> u32 {
        match field {
            0..=105 => self.sgpr[field as usize],
            106 => self.vcc as u32,
            107 => (self.vcc >> 32) as u32,
            124 => self.m0,
            126 => self.exec as u32,
            127 => (self.exec >> 32) as u32,
            128 => 0,
            129..=192 => field - 128,
            193..=208 => (-((field - 192) as i32)) as u32,
            240 => 0.5f32.to_bits(),
            241 => (-0.5f32).to_bits(),
            242 => 1.0f32.to_bits(),
            243 => (-1.0f32).to_bits(),
            244 => 2.0f32.to_bits(),
            245 => (-2.0f32).to_bits(),
            246 => 4.0f32.to_bits(),
            247 => (-4.0f32).to_bits(),
            248 => (1.0f32 / (2.0 * std::f32::consts::PI)).to_bits(),
            251 => (self.vcc == 0) as u32,
            252 => (self.exec == 0) as u32,
            253 => self.scc as u32,
            _ => 0,
        }
    }

    /// As `ssrc32`, 64 bits: a register pair, VCC, EXEC, or a constant extended.
    pub fn ssrc64(&self, field: u32, kind: u32) -> u64 {
        match field {
            0..=104 => self.sgpr[field as usize] as u64 | (self.sgpr[field as usize + 1] as u64) << 32,
            106 => self.vcc,
            126 => self.exec,
            129..=192 => (field - 128) as u64,
            // Inline integers extend as signed numbers; floats are doubles.
            193..=208 => (-((field - 192) as i64)) as u64,
            240 => 0.5f64.to_bits(),
            241 => (-0.5f64).to_bits(),
            242 => 1.0f64.to_bits(),
            243 => (-1.0f64).to_bits(),
            244 => 2.0f64.to_bits(),
            245 => (-2.0f64).to_bits(),
            246 => 4.0f64.to_bits(),
            247 => (-4.0f64).to_bits(),
            248 => (1.0f64 / (2.0 * std::f64::consts::PI)).to_bits(),
            251..=253 => self.ssrc32(field, kind) as u64,
            _ => self.ssrc32(field, kind) as u64,
        }
    }

    pub fn sdst32(&mut self, field: u32, v: u32) {
        match field {
            0..=105 => self.sgpr[field as usize] = v,
            106 => self.vcc = self.vcc & !0xffff_ffff | v as u64,
            107 => self.vcc = self.vcc & 0xffff_ffff | (v as u64) << 32,
            124 => self.m0 = v,
            126 => self.exec = self.exec & !0xffff_ffff | v as u64,
            127 => self.exec = self.exec & 0xffff_ffff | (v as u64) << 32,
            _ => {}
        }
    }

    pub fn sdst64(&mut self, field: u32, v: u64) {
        match field {
            0..=104 => {
                self.sgpr[field as usize] = v as u32;
                self.sgpr[field as usize + 1] = (v >> 32) as u32;
            }
            106 => self.vcc = v,
            126 => self.exec = v,
            _ => {}
        }
    }

    /// A VGPR's value in a lane.
    pub fn vget(&self, v: u32, lane: usize) -> u32 {
        self.vgpr[(v & 255) as usize][lane]
    }

    pub fn vset(&mut self, v: u32, lane: usize, x: u32) {
        self.vgpr[(v & 255) as usize][lane] = x;
    }

    /// A pair of VGPRs, low first, as 64 bits.
    pub fn vget64(&self, v: u32, lane: usize) -> u64 {
        self.vget(v, lane) as u64 | (self.vget(v + 1, lane) as u64) << 32
    }

    pub fn vset64(&mut self, v: u32, lane: usize, x: u64) {
        self.vset(v, lane, x as u32);
        self.vset(v + 1, lane, (x >> 32) as u32);
    }

    /// A vector instruction's source field in a lane: codes 0 to 255 are the scalar
    /// operands (the same in every lane), 256 to 511 the VGPRs v0 to v255.
    pub fn vsrc32(&self, field: u32, lane: usize, kind: u32) -> u32 {
        match field {
            0..=255 => self.ssrc32(field, kind),
            256..=511 => self.vget(field - 256, lane),
            _ => 0,
        }
    }

    pub fn vsrc64(&self, field: u32, lane: usize, kind: u32) -> u64 {
        match field {
            0..=255 => self.ssrc64(field, kind),
            256..=510 => self.vget64(field - 256, lane),
            _ => 0,
        }
    }

    /// 0 SCC, 1 PC, 2 EXEC, 3 VCC, 4 M0, 5 halt.
    pub fn sreg(&self, id: u32) -> u64 {
        match id {
            0 => self.scc as u64,
            1 => self.pc,
            2 => self.exec,
            3 => self.vcc,
            _ => self.m0 as u64,
        }
    }

    pub fn setsreg(&mut self, id: u32, v: u64) {
        match id {
            0 => self.scc = v & 1 != 0,
            1 => self.next_pc = Some(v),
            2 => self.exec = v,
            3 => self.vcc = v,
            5 => self.halted = v & 1 != 0,
            _ => self.m0 = v as u32,
        }
    }
}
