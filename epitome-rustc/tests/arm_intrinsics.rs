//! AArch64 NEON, crypto and CRC intrinsics, lowered by `lower/target_arm.rs`.
//!
//! `tests/arm/*.rs` are compiled with `EPITOME_TEST_ARCH=aarch64`, which makes
//! the library think it is built for AArch64 (so `core::arch::aarch64` is
//! used) while the code is still generated for this machine. The output is
//! compared with `*.expected`, which a real AArch64 build of the program
//! printed (rustc for `aarch64-unknown-linux-musl`, run under
//! `qemu-aarch64 -cpu max`), so the lanes are checked against the
//! architecture, not against this compiler's idea of it.

use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn neon_matches_aarch64() {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        eprintln!("not x86-64 Linux: skipped");
        return;
    }
    let Ok(out) = Command::new("rustc").args(["--print", "sysroot"]).output() else {
        eprintln!("no rustc: skipped");
        return;
    };
    let root = PathBuf::from(String::from_utf8(out.stdout).unwrap().trim());
    let core = root.join("lib/rustlib/src/rust/library/core/src/lib.rs");
    if !core.exists() {
        eprintln!("no rust-src: skipped");
        return;
    }
    let dir = std::env::temp_dir().join(format!("epitome-rustc-arm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/arm");
    let sources: Vec<PathBuf> = std::fs::read_dir(&programs)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    assert!(!sources.is_empty(), "no programs in {programs:?}");
    // Each program, optimised and not, in a thread of its own.
    let failures: Vec<String> = std::thread::scope(|scope| {
        let mut jobs = Vec::new();
        for p in &sources {
            for opt in [true, false] {
                let (dir, core) = (&dir, &core);
                jobs.push(scope.spawn(move || check(p, opt, dir, core)));
            }
        }
        jobs.into_iter().filter_map(|j| j.join().unwrap()).collect()
    });
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Builds and runs `p`, and says how its output differs from what it should be.
fn check(p: &Path, opt: bool, dir: &Path, core: &Path) -> Option<String> {
    let name = p.file_stem().unwrap().to_string_lossy().into_owned();
    let want = std::fs::read_to_string(p.with_extension("expected")).unwrap();
    let exe = dir.join(format!("{name}.{}", if opt { "ep" } else { "ep0" }));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"));
    cmd.env("EPITOME_TEST_ARCH", "aarch64");
    if !opt {
        cmd.arg("-O0");
    }
    let built = cmd.arg("-o").arg(&exe).arg(core).arg(p).output().unwrap();
    if !built.status.success() {
        return Some(format!("{name} (optimised: {opt}): not built:\n{}", String::from_utf8_lossy(&built.stderr)));
    }
    let ran = Command::new("timeout").arg("10").arg(&exe).output().unwrap();
    let got = String::from_utf8_lossy(&ran.stdout).into_owned();
    if got == want {
        return None;
    }
    let line = got.lines().zip(want.lines()).position(|(a, b)| a != b).unwrap_or(got.lines().count().min(want.lines().count()));
    Some(format!("{name} (optimised: {opt}): line {} differs:\n got  {:?}\n want {:?}", line + 1, got.lines().nth(line), want.lines().nth(line)))
}
