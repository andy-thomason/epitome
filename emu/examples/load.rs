//! Loads a description directory and runs the description's own checks.
use epitome_codegen::{check, target::Target};

fn main() {
    let dir = std::env::args().nth(1).expect("a description directory");
    let t = match Target::load_path(&dir) {
        Ok(t) => t,
        Err(e) => {
            println!("does not load: {e}");
            std::process::exit(1);
        }
    };
    let with_body = t.instrs.iter().filter(|i| !i.asm_only).count();
    println!("{} instructions, {} with a body", t.instrs.len(), with_body);
    let report = check::check(&t);
    for s in &report.sections {
        println!("{}: {} errors", s.name, s.errors.len());
        for e in s.errors.iter().take(5) {
            println!("    {e}");
        }
    }
}
