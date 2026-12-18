//! Each program in `tests/run/` is compiled by `epitome-rustc` (with
//! `core` from rust-src, through Epitome's optimiser and code generator,
//! and without the optimiser) and by rustc, and run: the outputs and exit
//! statuses must be the same, and so must what they write to stderr (a
//! panic's message and place), but for the thread's id and the note about
//! `RUST_BACKTRACE`, and a backtrace's frames (`std` from rust-src is built
//! without symbolization: its frames are addresses).
//!
//! A program without `#![no_std]` uses `std` (with `--std`, `std` from
//! rust-src). The others are `#![no_std]` with a C `main`, and write through
//! libc's `putchar` (those with `extern crate alloc;` get `alloc` from
//! rust-src as well); `floats.rs` uses `#![feature(f16)]`, which
//! `RUSTC_BOOTSTRAP=1` lets rustc take. rustc links them against libc
//! and libm, with a stub for `rust_eh_personality`, which the precompiled
//! `core` refers to although nothing unwinds. Only on x86-64 Linux, with rust-src and `cc`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn sysroot() -> Option<PathBuf> {
    let out = Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
    Some(PathBuf::from(String::from_utf8(out.stdout).ok()?.trim()))
}

/// Runs `exe` for at most ten seconds: its output, exit status and
/// stderr (see `stderr`).
fn run(exe: &Path) -> (String, Option<i32>, String) {
    let out = Command::new("timeout").arg("10").arg(exe).output().expect("timeout runs");
    (String::from_utf8_lossy(&out.stdout).into_owned(), out.status.code(), stderr(&String::from_utf8_lossy(&out.stderr)))
}

/// `text` without a thread's id (`thread 'main' (1234) panicked`) or the
/// note about `RUST_BACKTRACE`.
fn stderr(text: &str) -> String {
    let mut out = String::new();
    // (A backtrace's frames are the machine's and the toolchain's own: its
    // lines, `   3: 0x...` and `        at file:line`, are left out.)
    let frame = |l: &str| {
        let t = l.trim_start();
        t.starts_with("at ") && l.starts_with("  ") || t.split_once(':').is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) && l.starts_with(' ')
    };
    for line in text
        .lines()
        .filter(|l| !l.starts_with("note: run with `RUST_BACKTRACE") && !l.starts_with("note: Some details are omitted") && !frame(l))
    {
        let mut rest = line;
        while let Some(i) = rest.find(" (") {
            out.push_str(&rest[..i + 2]);
            rest = &rest[i + 2..];
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            if digits > 0 && rest[digits..].starts_with(')') {
                out.push('N');
                rest = &rest[digits..];
            }
        }
        out.push_str(rest);
        out.push('\n');
    }
    out
}

#[test]
fn programs_match_rustc() {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        eprintln!("not x86-64 Linux: skipped");
        return;
    }
    let Some(root) = sysroot() else {
        eprintln!("no rustc: skipped");
        return;
    };
    let core = root.join("lib/rustlib/src/rust/library/core/src/lib.rs");
    if !core.exists() {
        eprintln!("no rust-src: skipped");
        return;
    }
    let dir = std::env::temp_dir().join(format!("epitome-rustc-run-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stub = dir.join("eh.c");
    std::fs::write(&stub, "void rust_eh_personality(void) {}\n").unwrap();
    let eh = dir.join("eh.o");
    assert!(Command::new("cc").arg("-c").arg(&stub).arg("-o").arg(&eh).status().unwrap().success(), "cc failed");

    let programs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/run");
    let mut programs: Vec<PathBuf> =
        std::fs::read_dir(&programs_dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect();
    programs.sort();
    assert!(programs.len() >= 5, "programs: {programs:?}");
    // The programs side by side: each is built three times and run.
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let check = |p: &Path| {
        let mut failed = Vec::new();
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        let rc = dir.join(format!("{name}.rustc"));
        let text = std::fs::read_to_string(p).unwrap();
        // A program without `#![no_std]` uses `std`: rustc's own, and
        // `--std` (rust-src's) for epitome-rustc.
        let with_std = !text.contains("#![no_std]");
        // `RUSTC_BOOTSTRAP` lets this stable rustc take the features a
        // program uses (`f16`).
        let mut rustc = Command::new("rustc");
        rustc.env("RUSTC_BOOTSTRAP", "1").args(["--edition", "2024"]);
        // `std` programs unwind, as epitome-rustc's do; a `#![no_std]` one
        // has no way to (no `eh_personality`).
        if !with_std {
            rustc.args(["-C", "panic=abort"]);
            rustc.args(["-C", "link-arg=-lc", "-C", "link-arg=-lm"]).arg(format!("-Clink-arg={}", eh.display()));
        }
        let built = rustc.arg(p).arg("-o").arg(&rc).output().unwrap();
        assert!(built.status.success(), "rustc failed on {name}:\n{}", String::from_utf8_lossy(&built.stderr));
        let want = run(&rc);
        for opt in [true, false] {
            let ep = dir.join(format!("{name}.{}", if opt { "ep" } else { "ep0" }));
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"));
            if !opt {
                cmd.arg("-O0");
            }
            cmd.arg("-o").arg(&ep);
            if with_std {
                cmd.arg("--std");
            } else {
                cmd.arg(&core);
                // `alloc` too, for a program that uses it.
                if text.contains("extern crate alloc;") {
                    cmd.arg(core.ancestors().nth(3).unwrap().join("alloc/src/lib.rs"));
                }
            }
            let built = cmd.arg(p).output().unwrap();
            if !built.status.success() {
                failed.push(format!("{name} (optimised: {opt}): not built:\n{}", String::from_utf8_lossy(&built.stderr)));
                continue;
            }
            let got = run(&ep);
            if got != want {
                failed.push(format!("{name} (optimised: {opt}): got {got:?}\nrustc's gives {want:?}"));
            }
        }
        failed
    };
    let jobs = std::thread::available_parallelism().map_or(1, |n| n.get() / 4).max(1);
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while let Some(p) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let found = check(p);
                    failures.lock().unwrap().extend(found);
                }
            });
        }
    });
    let mut failed = failures.into_inner().unwrap();
    failed.sort();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}
