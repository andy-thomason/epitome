use std::fmt;

/// Why a run stopped without finishing an instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// No instruction of the description has these bytes at this address.
    Undecodable { pc: u64 },
    /// A read of memory nothing was ever written to.
    Fault { addr: u64 },
    /// The instruction's body does something the interpreter does not
    /// implement: the instruction's name and what.
    Unsupported { instr: String, what: String },
    /// An integer division by zero, which the body does not define.
    DivideByZero { instr: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Undecodable { pc } => write!(f, "no instruction at {pc:#x}"),
            Error::Fault { addr } => write!(f, "read of unmapped memory at {addr:#x}"),
            Error::Unsupported { instr, what } => write!(f, "{instr}: {what} is not emulated"),
            Error::DivideByZero { instr } => write!(f, "{instr}: division by zero"),
        }
    }
}

impl std::error::Error for Error {}
