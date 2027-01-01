use epitome_codegen::target::Target;
fn main() {
    let t = Target::x86_64();
    let pat = std::env::args().nth(1).unwrap();
    for ins in t.instrs.iter().filter(|i| !i.asm_only && i.name.to_lowercase().contains(&pat.to_lowercase())).take(25) {
        println!("{:<22} decode={} asm={:?}", ins.name, ins.decode, ins.asm);
    }
}
