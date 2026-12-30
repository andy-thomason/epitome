//! From an IR module to an object file or an executable.

use epitome_ir::module::Module;
use std::path::Path;

/// Optimise `m` (unless `opt` is false), compile it for x86-64 Linux and write
/// the object file; then, unless `object_only`, link it with `cc` into `out`.
pub fn build(m: &mut Module, out: &Path, opt: bool, object_only: bool, libs: &[String]) -> Result<(), String> {
    if opt {
        epitome_opt::pipeline::run(m, &epitome_opt::pipeline::Options { level: epitome_opt::inline::OptLevel::O2, ..Default::default() });
    }
    let t = epitome_codegen::target::Target::x86_64();
    let compiled = epitome_codegen::compile(&t, m, &epitome_codegen::Options::default())?;
    let object = compiled.object_file(&t)?;
    let obj_path = if object_only { out.to_path_buf() } else { out.with_extension("o") };
    std::fs::write(&obj_path, object).map_err(|e| format!("{}: {e}", obj_path.display()))?;
    if object_only {
        return Ok(());
    }
    let mut cc = std::process::Command::new("cc");
    cc.arg(&obj_path).arg("-o").arg(out);
    for l in libs {
        cc.arg(l);
    }
    // libm: the code generator calls `floorf`, `fma` and their kin where the machine has no instruction.
    cc.arg("-lm");
    let status = cc.status();
    let _ = std::fs::remove_file(&obj_path);
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("linking with cc failed: {s}")),
        Err(e) => Err(format!("cannot run cc: {e}")),
    }
}
