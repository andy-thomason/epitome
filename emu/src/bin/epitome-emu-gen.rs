//! Writes `src/generated/<target>.rs` for each target, and says how much of
//! each description it could translate.
//!
//!     cargo run --release -p epitome-emu --bin epitome-emu-gen

use std::fmt::Write;

use epitome_codegen::target::Target;
use epitome_emu::generate::{Flavor, generate};

fn main() {
    let emu = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let targets = emu.join("../codegen/targets");
    let out = emu.join("src/generated");
    let list: Vec<(&str, Target, Option<&str>)> = vec![
        ("riscv64", Target::riscv64(), Some("riscv64")),
        ("aarch64", Target::aarch64(), Some("aarch64")),
        ("x86_64", Target::x86_64(), Some("x86_64")),
        ("gfx1151", Target::load_path(targets.join("gfx1151").to_str().unwrap()).unwrap(), None),
        ("gfx950", Target::load_path(&std::env::var("GFX950_DIR").unwrap_or(targets.join("gfx950").to_str().unwrap().to_string())).unwrap(), None),
        ("r600", Target::load_path(targets.join("r600").to_str().unwrap()).unwrap(), None),
    ];
    let mut modrs = String::from("//! Executors generated from the machine descriptions (`epitome-emu-gen`).\n\n");
    for (name, t, ctor) in &list {
        let flavor = if *name == "gfx950" { Flavor::Gfx } else { Flavor::Cpu };
        let (src, r) = generate(name, t, *ctor, flavor);
        std::fs::write(out.join(format!("{name}.rs")), src).unwrap();
        let _ = writeln!(modrs, "pub mod {name};");
        println!("{name}: {} of {} instructions generated ({} assembly-only)", r.generated, r.total, r.asm_only);
        let mut why: Vec<_> = r.skipped.iter().collect();
        why.sort_by(|a, b| b.1.cmp(a.1));
        for (reason, n) in why.iter().take(10) {
            println!("    {n:>6}  skipped: {reason}");
        }
    }
    std::fs::write(out.join("mod.rs"), modrs).unwrap();
}
