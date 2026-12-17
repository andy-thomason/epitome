//! Procedural macros run inside the compiler (`jit.rs`).

use epitome_rustc::jit::JitHost;
use epitome_rustc::lexer::lex;
use epitome_rustc::proc_macro::{from_wire, to_wire};
use std::path::Path;

#[test]
fn a_macro_runs_in_this_process() {
    if rustc_src_missing() {
        return;
    }
    let host = JitHost::build(Path::new("tests/proc_macro/hello.rs"), "hello", "2024").unwrap();
    assert!(host.macros.iter().any(|m| m.name == "echo"));
    let src = "1 + 2";
    let tokens = lex(src).unwrap();
    let out = host.expand("echo", &to_wire(&[], 1), &to_wire(&tokens, 1)).unwrap();
    let wire = from_wire(&out).unwrap();
    assert_eq!(wire.text.split_whitespace().collect::<Vec<_>>().join(" "), "1 + 2");
}

fn rustc_src_missing() -> bool {
    if epitome_rustc::sysroot::rust_src().is_none() {
        eprintln!("skipped: no rust-src");
        return true;
    }
    false
}

#[test]
fn a_panicking_macro_is_an_error_not_a_crash() {
    if rustc_src_missing() {
        return;
    }
    let host = JitHost::build(Path::new("tests/proc_macro/noisy.rs"), "noisy", "2024").unwrap();
    let body = to_wire(&lex("1 + 2").unwrap(), 1);
    let err = host.expand("boom", &to_wire(&[], 1), &body).unwrap_err();
    assert!(err.contains("panicked"), "{err}");
    // The compiler is still here, and so is the host: the next macro runs.
    let out = host.expand("shout", &to_wire(&[], 1), &body).unwrap();
    assert!(from_wire(&out).unwrap().text.contains("1 + 2"));
    // And from several threads at once.
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..5 {
                    let out = host.expand("marker", &to_wire(&[], 1), &body).unwrap();
                    assert_eq!(from_wire(&out).unwrap().text, "\"\u{1}\"");
                }
            });
        }
    });
}

/// Runs the compiler on `use_hello.rs` with `extra` options, its temporary
/// files in `tmp`.
fn compile_use_hello(tmp: &Path, extra: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .env("TMPDIR", tmp)
        .args(["--edition", "2021"])
        .args(extra)
        .args(["--extern", "hello=tests/proc_macro/hello.rs", "tests/proc_macro/use_hello.rs"])
        .output()
        .unwrap()
}

#[test]
fn the_compiler_loads_the_macros_and_starts_no_process() {
    if rustc_src_missing() {
        return;
    }
    let tmp = std::env::temp_dir().join(format!("epitome-jit-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    for _ in 0..2 {
        let out = compile_use_hello(&tmp, &[]);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    let dirs: Vec<_> = std::fs::read_dir(tmp.join("epitome-hosts")).unwrap().flatten().collect();
    assert_eq!(dirs.len(), 1);
    // The compiled host is kept to load; no executable was made to run.
    assert!(dirs[0].path().join("host.obj").exists());
    assert!(!dirs[0].path().join("host").exists());
    // The old way, a host executable for each call, is `--proc-macro-exe`.
    let out = compile_use_hello(&tmp, &["--proc-macro-exe"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::read_dir(tmp.join("epitome-hosts")).unwrap().flatten().any(|d| d.path().join("host").exists()));
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn code_that_cannot_be_compiled_is_a_macro_error() {
    if rustc_src_missing() {
        return;
    }
    // `Literal::c_string`, which `proc_macro_api` tests call, is not in our
    // `proc_macro` crate yet: a macro that reaches a function with a trap
    // for a body fails; the compiler does not.
    let host = JitHost::build(Path::new("tests/proc_macro/trap.rs"), "trap", "2024").unwrap();
    let body = to_wire(&lex("1").unwrap(), 1);
    let err = host.expand("reach", &to_wire(&[], 1), &body).unwrap_err();
    assert!(err.contains("cannot compile"), "{err}");
    let out = host.expand("fine", &to_wire(&[], 1), &body).unwrap();
    assert_eq!(from_wire(&out).unwrap().text.trim(), "1");
}
