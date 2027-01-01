//! DistilBERT on the emulated MI355X (`crates/distilbert-gpu/`): built by `epitome-rustc` (host code for
//! this machine, kernels as gfx950 `asm!`) and run against Hugging Face's reference outputs.
//!
//! Needs the model (`model.safetensors` and `vocab.txt`, about 260 MB: `DISTILBERT_DIR` names the
//! directory) and `rustc` with rust-src; skipped without them. Builds in about two minutes and
//! runs the twelve reference sentences in about fifteen seconds.

use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn distilbert_runs_on_the_emulated_gpu() {
    let Ok(model_dir) = std::env::var("DISTILBERT_DIR") else {
        eprintln!("skipped: DISTILBERT_DIR is not set");
        return;
    };
    let Ok(out) = Command::new("rustc").args(["--print", "sysroot"]).output() else {
        eprintln!("no rustc: skipped");
        return;
    };
    let root = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    if !root.join("lib/rustlib/src/rust/library/core/src/lib.rs").exists() {
        eprintln!("no rust-src: skipped");
        return;
    }
    let compiler = PathBuf::from(env!("CARGO_BIN_EXE_epitome-rustc"));
    let lib_dir = compiler.parent().unwrap().to_path_buf();
    if !lib_dir.join("libepitome_emu_launch.so").exists() && !lib_dir.join("libepitome_emu_launch.dylib").exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut build = Command::new(cargo);
        build.args(["build", "-p", "epitome-emu-launch"]);
        if lib_dir.file_name().is_some_and(|n| n == "release") {
            build.arg("--release");
        }
        assert!(build.status().expect("cargo runs").success(), "building epitome-emu-launch");
    }
    // (`crates/`, which has both programs.)
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let program = crates.join("distilbert-gpu/main.rs");
    let exe = std::env::temp_dir().join(format!("distilbert-gpu-{}", std::process::id()));
    let built = Command::new(&compiler)
        .current_dir(crates)
        .env("EPITOME_EMU_LIB_DIR", &lib_dir)
        .args(["--std", "--edition", "2024", "-o"])
        .arg(&exe)
        .arg(&program)
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let run = Command::new(&exe).arg(&model_dir).arg("--check").arg(crates.join("distilbert/golden.json")).output().unwrap();
    let text = String::from_utf8_lossy(&run.stdout);
    let _ = std::fs::remove_file(&exe);
    assert!(run.status.success() && text.contains("all 12 cases agree"), "{text}\n{}", String::from_utf8_lossy(&run.stderr));
}
