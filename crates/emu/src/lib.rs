//! Emulating CPUs and GPUs from their machine descriptions.
//!
//! A machine description (`crates/codegen/targets/*`) already says three things
//! about each instruction: its encoding, its assembly text, and its meaning
//! as the body of an LLVM IR function (`%r = add i64 %n, %m`; `ret i64 %r`).
//! The assembler and disassembler read the first two. This crate reads the
//! third, so that one description gives a target's assembler, its
//! disassembler, its code generator and its emulator, and they cannot
//! disagree about what an instruction does.
//!
//! An emulator step is:
//!
//! 1. fetch bytes at the program counter;
//! 2. decode them with the disassembler's decoder (`epitome_codegen::mir::decode`),
//!    which gives the instruction and its operand values;
//! 3. bind the operands to the parameters of the instruction's body, reading
//!    registers and taking immediates and label offsets as they are;
//! 4. interpret the body ([`interp`]): arithmetic, comparisons, loads and
//!    stores against [`Memory`], and the terminator (`ret` falls through;
//!    `indirectbr` is a taken branch);
//! 5. write the returned value to the result register and move the program
//!    counter.
//!
//! What a description leaves out, the emulator cannot do: an instruction
//! with no body (`asm_only`), or one whose body calls an intrinsic the
//! interpreter lacks, stops the run with [`Error::Unsupported`], rather than
//! guessing.
//!
//! [`cpu::Cpu`] is the scalar machine, first for RV64, whose description is
//! the simplest. GPUs (`crates/codegen/targets/gfx1151`) come after, as a wave of
//! lanes sharing a program counter under an execution mask, built on the same
//! interpreter with its values widened to lanes; see `DESIGN.md`.

pub mod cpu;
pub mod error;
pub mod generate;
pub mod generated;
pub mod gpu;
pub mod memory;
pub mod mfma;
pub mod valu;
pub mod valu64;
pub mod rt;

pub use cpu::{Cpu, Stop};
pub use error::Error;
pub use gpu::Gpu;
pub use memory::Memory;
