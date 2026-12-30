//! Epitome's `proc_macro` against rustc's. `proc_macro_api/api.rs` is a
//! macro crate that exercises the whole of the library and reports what it
//! saw as a string; `program.rs` prints the report. The same two files are built
//! by rustc (with its own `proc_macro`) and by epitome-rustc (with Epitome's,
//! loaded into the compiler), and the programs must print the same. So must
//! what the compilers say of a macro that fails or panics, in its message.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("epitome-pm-api-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn rustc() -> Command {
    let mut c = Command::new("rustc");
    c.env("RUSTC_BOOTSTRAP", "1").env("EPITOME_PM_API_TEST", "x").args(["--edition", "2021"]);
    c
}

fn epitome() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"));
    c.env("EPITOME_PM_API_TEST", "x").args(["--std", "--edition", "2021"]);
    c
}

fn run(exe: &Path) -> String {
    let out = Command::new(exe).output().unwrap();
    assert!(out.status.success(), "{} failed: {}", exe.display(), String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn have_toolchain() -> bool {
    Command::new("rustc").arg("--version").output().is_ok_and(|o| o.status.success())
}

/// A line of the report, for a failure to name: the first two reports differ at.
fn first_difference(a: &str, b: &str) -> String {
    for (n, (x, y)) in a.lines().zip(b.lines()).enumerate() {
        if x != y {
            return format!("line {}:\n  rustc:   {x}\n  epitome: {y}", n + 1);
        }
    }
    format!("one report is longer: {} lines against {}", a.lines().count(), b.lines().count())
}

#[test]
fn reports_match_rustc() {
    if !have_toolchain() {
        eprintln!("no rustc: skipped");
        return;
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/proc_macro_api");
    let work = dir();

    // rustc: the macro crate, then the program.
    let lib = work.join("libapi.so");
    let built = rustc().args(["--crate-type", "proc-macro", "--crate-name", "api"]).arg(src.join("api.rs")).arg("-o").arg(&lib).output().unwrap();
    assert!(built.status.success(), "rustc failed on api.rs:\n{}", String::from_utf8_lossy(&built.stderr));
    let want_exe = work.join("main.rustc");
    let built = rustc().arg("--extern").arg(format!("api={}", lib.display())).arg(src.join("program.rs")).arg("-o").arg(&want_exe).output().unwrap();
    assert!(built.status.success(), "rustc failed on program.rs:\n{}", String::from_utf8_lossy(&built.stderr));
    let want = run(&want_exe);

    // epitome-rustc: the same files, the macro run inside the compiler.
    let got_exe = work.join("main.ep");
    let built = epitome().arg("--extern").arg(format!("api={}", src.join("api.rs").display())).arg("-o").arg(&got_exe).arg(src.join("program.rs")).output().unwrap();
    assert!(built.status.success(), "epitome-rustc failed on program.rs:\n{}", String::from_utf8_lossy(&built.stderr));
    let got = run(&got_exe);

    assert!(want.contains("== quote"), "rustc's report is incomplete:\n{want}");
    if got != want {
        let (w, g): (Vec<&str>, Vec<&str>) = (want.lines().collect(), got.lines().collect());
        let mut diffs = String::new();
        for i in 0..w.len().max(g.len()) {
            let (a, b) = (w.get(i).copied().unwrap_or("<missing>"), g.get(i).copied().unwrap_or("<missing>"));
            if a != b {
                diffs.push_str(&format!("line {}:\n  rustc:   {a}\n  epitome: {b}\n", i + 1));
            }
        }
        std::fs::write(dir().join("report.rustc"), &want).unwrap();
        std::fs::write(dir().join("report.epitome"), &got).unwrap();
        panic!("the reports differ ({} vs {} lines; both in {}):\n{diffs}", w.len(), g.len(), dir().display());
    }
}

/// What a compiler says of a program: whether it was built, and its messages.
fn compile_fails(compiler: &str, src: &Path, api: &Path, program: &str) -> Output {
    let file = dir().join(format!("{compiler}-{}.rs", program.len()));
    std::fs::write(&file, program).unwrap();
    let exe = file.with_extension("out");
    if compiler == "rustc" {
        let lib = dir().join("libapi.so");
        let _ = src;
        rustc().arg("--extern").arg(format!("api={}", lib.display())).arg(&file).arg("-o").arg(&exe).output().unwrap()
    } else {
        epitome().arg("--extern").arg(format!("api={}", api.display())).arg("-o").arg(&exe).arg(&file).output().unwrap()
    }
}

#[test]
fn errors_and_panics_fail_the_build() {
    if !have_toolchain() {
        eprintln!("no rustc: skipped");
        return;
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/proc_macro_api");
    let api = src.join("api.rs");
    let work = dir();
    // (libapi.so is made by the other test, or here.)
    let lib = work.join("libapi.so");
    if !lib.exists() {
        let built = rustc().args(["--crate-type", "proc-macro", "--crate-name", "api"]).arg(&api).arg("-o").arg(&lib).output().unwrap();
        assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    }
    for (program, message) in [
        ("fn main() { api::fail!(here); }", "api test failure: this macro always fails"),
        ("fn main() { api::explode!(); }", "api test explosion"),
    ] {
        for compiler in ["rustc", "epitome"] {
            let out = compile_fails(compiler, &src, &api, program);
            let text = String::from_utf8_lossy(&out.stderr);
            assert!(!out.status.success(), "{compiler} built `{program}`");
            assert!(text.contains(message), "{compiler} on `{program}` did not say `{message}`:\n{text}");
        }
    }
}
