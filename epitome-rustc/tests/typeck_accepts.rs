//! Programs type checking must find no error in (`tests/typeck_accepts/`,
//! each one rustc takes). With rust-src.

use std::process::Command;

#[test]
fn programs_are_taken() {
    if epitome_rustc::sysroot::rust_src().is_none() {
        eprintln!("no rust-src: skipped");
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/typeck_accepts");
    let mut programs: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    programs.sort();
    assert!(!programs.is_empty());
    // (At once: each compiles std, and there are many.)
    let failed: String = std::thread::scope(|scope| {
        let runs: Vec<_> = programs
            .iter()
            .map(|p| scope.spawn(move || Command::new(env!("CARGO_BIN_EXE_epitome-rustc")).args(["--std", "--typeck"]).arg(p).output().unwrap()))
            .collect();
        runs.into_iter()
            .map(|r| r.join().unwrap())
            .filter(|out| !out.status.success())
            .map(|out| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
            .collect()
    });
    assert!(failed.is_empty(), "{failed}");
}
