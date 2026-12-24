//! The same flow for AArch64 and x86-64: assemble, run on the generated
//! emulator, read registers by class name.

use epitome_codegen::{abi::Syntax, assembler::Assembler, object::SectionKind, target::Class};
use epitome_emu::{Cpu, Stop, generated};

const BASE: u64 = 0x1000;

fn load(mut cpu: Cpu, text: &str) -> (Cpu, u64) {
    let asm = Assembler::new(&cpu.target).assemble(text, Some(Syntax::Elf)).expect("assembles");
    let code = &asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).expect("code").data;
    cpu.mem.write_bytes(BASE, code);
    cpu.state.pc = BASE;
    cpu.state.regs[cpu.target.machine.sp as usize] = 0x8000;
    (cpu, BASE + code.len() as u64)
}

fn reg(cpu: &Cpu, class: &str, n: i64) -> u64 {
    let i = cpu.target.machine.classes.iter().position(|c| c.name == class).unwrap_or_else(|| {
        panic!("no class {class}: {:?}", cpu.target.machine.classes.iter().map(|c| &c.name).collect::<Vec<_>>())
    });
    cpu.state.regs[cpu.target.machine.phys(Class(i as u8), n) as usize]
}

#[test]
fn aarch64_arithmetic_loop_and_zero_register() {
    let (mut cpu, end) = load(
        generated::aarch64::cpu(),
        "mov x0, #5\nadd x1, x0, #3\nsub x2, x1, x0\nmov x4, xzr\nmov x5, sp\nmov x3, #10\nloop:\nsub x3, x3, #1\ncbnz x3, loop\n",
    );
    assert_eq!(cpu.run(Some(end), 1000).unwrap(), Stop::Reached);
    assert_eq!(reg(&cpu, "x", 1), 8);
    assert_eq!(reg(&cpu, "x", 2), 3);
    assert_eq!(reg(&cpu, "x", 4), 0, "xzr reads zero");
    assert_eq!(reg(&cpu, "x", 5), 0x8000, "sp reads the stack pointer");
    assert_eq!(reg(&cpu, "x", 3), 0);
}

#[test]
fn x86_64_moves_and_adds() {
    let (mut cpu, end) = load(generated::x86_64::cpu(), "movq $5, %rax\naddq $3, %rax\nmovq %rax, %rbx\nsubq $1, %rbx\n");
    assert_eq!(cpu.run(Some(end), 100).unwrap(), Stop::Reached);
    assert_eq!(reg(&cpu, "r64", 0), 8, "rax");
    assert_eq!(reg(&cpu, "r64", 3), 7, "rbx");
}
