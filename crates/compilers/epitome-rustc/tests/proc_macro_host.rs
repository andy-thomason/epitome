//! Builds `tests/proc_macro/hello.rs` with Epitome itself, against
//! Epitome's own `proc_macro` crate (`proc_macro/proc_macro.rs`), into a
//! host executable, and expands `tests/proc_macro/use_hello.rs` with it.
//! The expansion must be the one the toolchain's proc-macro server gives
//! (`tests/proc_macro_server.rs`). Skipped without rust-src.

use epitome_rustc::cfg::CfgSet;
use epitome_rustc::lexer::Edition;
use epitome_rustc::pretty::pretty;
use epitome_rustc::proc_macro::{ProcMacroKind, host_source, scan_macros};
use epitome_rustc::session::{CrateRoot, Options, Session};
use std::path::Path;
use std::process::Command;

#[test]
fn scans_macros() {
    let src = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/proc_macro/hello.rs")).unwrap();
    let found: Vec<(String, String, ProcMacroKind)> =
        scan_macros(&src).into_iter().map(|m| (m.name, m.func, m.kind)).collect();
    assert_eq!(
        found,
        vec![
            ("Hello".into(), "hello".into(), ProcMacroKind::Derive),
            ("echo".into(), "echo".into(), ProcMacroKind::FuncLike),
            ("twice".into(), "twice".into(), ProcMacroKind::Attr),
            ("show".into(), "show".into(), ProcMacroKind::FuncLike),
        ]
    );
}

#[test]
fn host_built_by_epitome_expands_like_the_server() {
    if epitome_rustc::sysroot::rust_src().is_none() {
        return;
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = manifest.join("tests/proc_macro");
    let out = std::env::temp_dir().join(format!("epitome-rustc-host-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();

    // The host's `main`, made from the macros the crate defines.
    let src = std::fs::read_to_string(dir.join("hello.rs")).unwrap();
    let host_rs = out.join("host.rs");
    std::fs::write(&host_rs, host_source("hello", &scan_macros(&src), "2024")).unwrap();

    // Epitome builds proc_macro, the macro crate and the host's main.
    let exe = out.join("hello-host");
    let status = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .current_dir(manifest)
        .args(["--std", "--edition", "2024"])
        .arg(manifest.join("proc_macro/proc_macro.rs"))
        .arg(dir.join("hello.rs"))
        .arg(&host_rs)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(status.success(), "building the host failed");

    let session = Session::new(Options {
        threads: 2,
        cfg: Some(CfgSet::host()),
        proc_macro_hosts: vec![exe.clone()],
        ..Default::default()
    });
    let root = CrateRoot::new("use_hello", dir.join("use_hello.rs")).edition(Edition::E2021).proc_macro("hello", &exe);
    let mut crates = session.parse_crates(vec![root]);
    let stats = session.expand(&mut crates);
    let errors: Vec<String> = crates[0].errors.iter().map(|e| e.render_in(&session.sources)).collect();
    assert!(errors.is_empty(), "{}", errors.join(""));
    assert_eq!(stats.expanded, 6);
    let text = pretty(&crates[0].files[0].ast);
    for want in [
        "impl Hello for Point {",
        "impl ::core::clone::Clone for Point {",
        "impl Hello for Shape {",
        "(1 + 2) * 3",
        "pub fn __again_once() -> u32",
        r##"pub const SHOWN: &str = "a => b'x' + r#\"q\"#";"##,
    ] {
        assert!(text.contains(want), "no `{want}` in:\n{text}");
    }
    assert!(!text.contains("windows_only"));
    let _ = std::fs::remove_dir_all(out);
}

/// Builds `tests/proc_macro/noisy.rs` into a host, in `out`.
fn build_noisy(out: &Path) -> Option<std::path::PathBuf> {
    epitome_rustc::sysroot::rust_src()?;
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = manifest.join("tests/proc_macro");
    std::fs::create_dir_all(out).unwrap();
    let src = std::fs::read_to_string(dir.join("noisy.rs")).unwrap();
    let host_rs = out.join("host.rs");
    std::fs::write(&host_rs, host_source("noisy", &scan_macros(&src), "2024")).unwrap();
    let exe = out.join("noisy-host");
    let status = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .current_dir(manifest)
        .args(["--std", "--edition", "2024"])
        .arg(manifest.join("proc_macro/proc_macro.rs"))
        .arg(dir.join("noisy.rs"))
        .arg(&host_rs)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(status.success(), "building the host failed");
    Some(exe)
}

/// What a macro prints reaches our stdout and stderr as it runs, a result
/// that holds the old marker character survives, and a macro that prints
/// and then panics still shows what it printed, and is an error.
#[test]
fn host_shares_stdout_and_keeps_the_result_apart() {
    let out = std::env::temp_dir().join(format!("epitome-rustc-noisy-{}", std::process::id()));
    let Some(exe) = build_noisy(&out) else { return };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/proc_macro");
    let run = |file: &str| {
        Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
            .arg("--extern-host")
            .arg(format!("noisy={}", exe.display()))
            .args(["--edition", "2021", "--pretty"])
            .arg(dir.join(file))
            .output()
            .unwrap()
    };
    let ok = run("use_noisy.rs");
    let stdout = String::from_utf8_lossy(&ok.stdout);
    let stderr = String::from_utf8_lossy(&ok.stderr);
    assert!(ok.status.success(), "{stderr}");
    assert!(stdout.contains("SHOUT \"a\""), "{stdout}");
    assert!(stderr.contains("SHOUT-ERR"), "{stderr}");
    assert!(stdout.contains("const B: &str = \"\u{1}\""), "{stdout:?}");

    let bad = run("use_boom.rs");
    let stdout = String::from_utf8_lossy(&bad.stdout);
    let stderr = String::from_utf8_lossy(&bad.stderr);
    assert!(!bad.status.success());
    assert!(stdout.contains("BOOM 1 + 2"), "{stdout}");
    assert!(stderr.contains("boom"), "{stderr}");
    let _ = std::fs::remove_dir_all(out);
}

/// The compiler builds the host itself: `--extern hello=hello.rs` takes the
/// macro crate's source, and `--crate-type proc-macro` writes a host.
#[test]
fn compiler_builds_the_host() {
    if epitome_rustc::sysroot::rust_src().is_none() {
        return;
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = manifest.join("tests/proc_macro");
    let run = |args: &[&std::ffi::OsStr]| {
        Command::new(env!("CARGO_BIN_EXE_epitome-rustc")).current_dir(manifest).args(args).output().unwrap()
    };
    let hello = dir.join("hello.rs");
    let uses = dir.join("use_hello.rs");
    let out = run(&[
        "--edition".as_ref(),
        "2021".as_ref(),
        "--crate-edition".as_ref(),
        "hello=2024".as_ref(),
        "--extern".as_ref(),
        format!("hello={}", hello.display()).as_ref(),
        uses.as_os_str(),
        "--pretty".as_ref(),
    ]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    for want in ["impl Hello for Point {", "impl Hello for Shape {", "(1 + 2) * 3", "pub fn __again_once() -> u32"] {
        assert!(text.contains(want), "no `{want}` in:\n{text}");
    }

    let host = std::env::temp_dir().join(format!("epitome-rustc-crate-type-{}", std::process::id()));
    let out = run(&["--crate-type".as_ref(), "proc-macro".as_ref(), hello.as_os_str(), "-o".as_ref(), host.as_os_str()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let list = Command::new(&host).arg("--list").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&list.stdout), "Hello\tCustomDerive\necho\tFuncLike\ntwice\tAttr\nshow\tFuncLike\n");
    let _ = std::fs::remove_file(host);

    // A file that defines no proc macros is an error, not an empty host.
    let out = run(&["--extern".as_ref(), format!("x={}", uses.display()).as_ref(), uses.as_os_str()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("defines no procedural macros"));
}

/// A token a macro hands back is the user's own token: an error in it is
/// at its place in the user's file, not in the macro's output.
#[test]
fn tokens_keep_their_places() {
    if epitome_rustc::sysroot::rust_src().is_none() {
        return;
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = manifest.join("tests/proc_macro");
    let out = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .current_dir(manifest)
        .args(["--edition", "2021", "--crate-edition", "hello=2024", "--extern"])
        .arg(format!("hello={}", dir.join("hello.rs").display()))
        .arg(dir.join("use_span.rs"))
        .arg("--typeck")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    // `missing_name` is on line 2, column 22 of the file.
    assert!(text.contains("use_span.rs:2:22: error[E0425]"), "{text}");
}
