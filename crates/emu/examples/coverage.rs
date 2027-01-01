//! How much of each target's description says what its instructions do.
use epitome_codegen::target::Target;
use epitome_ir::module::{GlobalKind, Op};

fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../codegen/targets/");
    let targets: Vec<(&str, Target)> = vec![
        ("riscv64", Target::riscv64()),
        ("aarch64", Target::aarch64()),
        ("x86_64", Target::x86_64()),
        ("gfx1151", Target::load_path(&format!("{root}gfx1151")).unwrap()),
        ("r600", Target::load_path(&format!("{root}r600")).unwrap()),
    ];
    println!("{:<9} {:>7} {:>9} {:>9} {:>9}", "target", "instrs", "asm_only", "no-op", "has-sem");
    for (name, t) in &targets {
        let (mut asm_only, mut empty, mut sem) = (0, 0, 0);
        for ins in &t.instrs {
            if ins.asm_only {
                asm_only += 1;
                continue;
            }
            let GlobalKind::Function(f) = &t.module.globals[ins.func.index()].kind else { continue };
            let real = f.insts.iter().any(|i| !matches!(i.op, Op::Ret(_) | Op::Br(_) | Op::Unreachable));
            if real { sem += 1 } else { empty += 1 }
        }
        println!("{:<9} {:>7} {:>9} {:>9} {:>9}", name, t.instrs.len(), asm_only, empty, sem);
    }
}
