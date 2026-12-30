//! From an IR module to an object file, and from object files to an executable.

use epitome_ir::module::Module;
use std::path::{Path, PathBuf};

/// Optimise `m` (unless `opt` is false), compile it for x86-64 Linux and write the object file `out`.
pub fn compile(m: &mut Module, out: &Path, opt: bool) -> Result<(), String> {
    if opt {
        epitome_opt::pipeline::run(m, &epitome_opt::pipeline::Options { level: epitome_opt::inline::OptLevel::O2, ..Default::default() });
    }
    let t = epitome_codegen::target::Target::x86_64();
    let compiled = epitome_codegen::compile(&t, m, &epitome_codegen::Options::default())?;
    let object = compiled.object_file(&t)?;
    std::fs::write(out, object).map_err(|e| format!("{}: {e}", out.display()))
}

/// Link object files (and libraries) into the executable `out` with `cc`.
pub fn link(objects: &[PathBuf], out: &Path, args: &[String]) -> Result<(), String> {
    let mut cc = std::process::Command::new("cc");
    cc.args(objects).arg("-o").arg(out);
    cc.args(args);
    // libm: the code generator calls `floorf`, `fma` and their kin where the machine has no instruction.
    cc.arg("-lm");
    match cc.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("linking with cc failed: {s}")),
        Err(e) => Err(format!("cannot run cc: {e}")),
    }
}
