//! Assemble RV64 with Epitome's assembler, run it on the emulator generated
//! from the same description, and check the registers.

use epitome_codegen::{abi::Syntax, assembler::Assembler, object::SectionKind};
use epitome_emu::{Cpu, Stop, generated::riscv64};

const BASE: u64 = 0x1000;

/// Assembles `text` and loads its code at BASE; x2 (sp) points at the top of a stack.
fn load(text: &str) -> (Cpu, u64) {
    let mut cpu = riscv64::cpu();
    let asm = Assembler::new(&cpu.target).assemble(text, Some(Syntax::Elf)).expect("assembles");
    let code = &asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).expect("code").data;
    cpu.mem.write_bytes(BASE, code);
    cpu.state.pc = BASE;
    let sp = cpu.target.machine.sp as usize;
    cpu.state.regs[sp] = 0x8000;
    (cpu, BASE + code.len() as u64)
}

fn x(cpu: &Cpu, n: usize) -> u64 {
    cpu.state.regs[cpu.target.machine.phys(cpu.target.instrs[0].operands.iter().find_map(|o| match o.kind {
        epitome_codegen::target::Kind::Reg(c) if cpu.target.machine.def(c).name == "x" => Some(c),
        _ => None,
    }).unwrap(), n as i64) as usize]
}

#[test]
fn arithmetic_and_zero_register() {
    let (mut cpu, end) = load("addi a0, zero, 5\naddi a1, zero, -3\nadd a2, a0, a1\nsub a3, a1, a0\naddi zero, a0, 1\nsll a4, a0, a0\n");
    assert_eq!(cpu.run(Some(end), 100).unwrap(), Stop::Reached);
    assert_eq!(x(&cpu, 10), 5);
    assert_eq!(x(&cpu, 11) as i64, -3);
    assert_eq!(x(&cpu, 12), 2, "a2 = a0 + a1");
    assert_eq!(x(&cpu, 13) as i64, -8, "a3 = a1 - a0");
    assert_eq!(x(&cpu, 0), 0, "writes to zero are dropped");
    assert_eq!(x(&cpu, 14), 5 << 5, "a4 = a0 << a0");
}

#[test]
fn word_results_sign_extend() {
    // 0x7fffffff + 1 as 32 bits is 0x80000000, which RV64 sign-extends.
    let (mut cpu, end) = load("lui a0, 0x80000\naddiw a0, a0, -1\naddiw a1, a0, 1\n");
    cpu.run(Some(end), 100).unwrap();
    assert_eq!(x(&cpu, 11), 0xffff_ffff_8000_0000);
}

#[test]
fn loop_sums_one_to_ten() {
    let (mut cpu, end) = load("addi a0, zero, 0\naddi a1, zero, 10\nloop:\nadd a0, a0, a1\naddi a1, a1, -1\nbne a1, zero, loop\n");
    assert_eq!(cpu.run(Some(end), 1000).unwrap(), Stop::Reached);
    assert_eq!(x(&cpu, 10), 55);
    assert_eq!(cpu.retired, 2 + 3 * 10);
}

#[test]
fn memory_round_trip() {
    let (mut cpu, end) = load("addi a0, zero, 1234\nsd a0, -8(sp)\nld a1, -8(sp)\nsb a0, -16(sp)\nlbu a2, -16(sp)\n");
    cpu.run(Some(end), 100).unwrap();
    assert_eq!(x(&cpu, 11), 1234);
    assert_eq!(x(&cpu, 12), 1234 & 0xff);
}

#[test]
fn unsupported_instruction_is_reported_not_guessed() {
    // An atomic add (AtomicRmw) is not translated yet.
    let (mut cpu, _) = load("amoadd.d a0, a1, (a2)\n");
    let e = cpu.step().unwrap_err();
    assert!(matches!(e, epitome_emu::Error::Unsupported { .. }), "{e}");
}
