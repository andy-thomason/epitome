//! The `run-pass` tests of rustc's `tests/ui/async-await` and
//! `tests/ui/coroutine` (a checkout given by `EPITOME_RUST`), built and run
//! by rustc and by `epitome-rustc --std`: what they print and their exit
//! status must be the same.
//!
//! These are the tests for lowering `async` functions and blocks, `async`
//! closures and coroutines. None passes before they are lowered:
//! `tests/async_run_pass_todo.txt` lists the ones that do not, with why, as
//! the UI suites' lists do. The test fails if one not on the list fails, or
//! one on it passes (`EPITOME_UI_BLESS=1` rewrites the list).
//!
//! A test is left out (and not listed) if it has `revisions`, needs another
//! crate (`aux-build`, `aux-crate`, `proc-macro`), takes flags
//! (`compile-flags`, `run-flags`, `exec-env`), is `ignore`d, `only` for
//! another machine, `needs` something this host lacks, or rustc cannot build
//! it. The tests run side by side, `EPITOME_UI_JOBS` at a time (default 4).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const DIRS: [&str; 2] = ["async-await", "coroutine"];

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "auxiliary") {
                collect(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// `//@ key: value` and `//@ key` lines at the top of a test.
fn directives(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.strip_prefix("//@"))
        .map(|l| {
            let l = l.trim();
            match l.split_once([':', ' ']) {
                Some((k, v)) => (k.trim().to_string(), v.trim().to_string()),
                None => (l.to_string(), String::new()),
            }
        })
        .collect()
}

/// The edition a test asks for, or why it is left out.
fn plan(text: &str) -> Result<String, &'static str> {
    let mut edition = "2015".to_string();
    let mut run_pass = false;
    for (k, v) in directives(text) {
        match k.as_str() {
            "run-pass" => run_pass = true,
            "edition" => edition = v,
            "revisions" => return Err("revisions"),
            "aux-build" | "aux-crate" | "proc-macro" => return Err("another crate"),
            "compile-flags" | "run-flags" | "exec-env" | "rustc-env" | "unset-exec-env" => return Err("flags"),
            "no-prefer-dynamic" | "build-aux-docs" => {}
            // What describes this host (x86-64 Linux, 64-bit, `gnu`).
            k if k.starts_with("ignore-") || k.starts_with("only-") || k.starts_with("needs-") => {
                let host = ["x86_64", "linux", "unix", "64bit", "gnu", "pointer-width-64"];
                let what = k.split_once('-').map_or("", |x| x.1);
                if k.starts_with("ignore-") && host.contains(&what) {
                    return Err("ignored here");
                }
                if k.starts_with("only-") && !host.contains(&what) {
                    return Err("for another machine");
                }
                if k.starts_with("needs-") && !["unwind", "threads", "target-std"].contains(&what) {
                    return Err("needs something not here");
                }
            }
            "ignore-test" | "ignore" => return Err("ignored"),
            _ => {}
        }
    }
    if run_pass { Ok(edition) } else { Err("not run-pass") }
}

fn run(exe: &Path) -> (String, Option<i32>) {
    let out = Command::new("timeout").arg("10").arg(exe).output().expect("timeout runs");
    (String::from_utf8_lossy(&out.stdout).into_owned(), out.status.code())
}

/// Why `epitome-rustc` does not do what rustc does on this test, if so.
fn check(test: &Path, edition: &str, dir: &Path, name: &str) -> Result<Option<String>, &'static str> {
    let rc = dir.join(format!("{name}.rustc"));
    let built = Command::new("rustc")
        .env("RUSTC_BOOTSTRAP", "1")
        .args(["--edition", edition, "-A", "warnings", "-o"])
        .arg(&rc)
        .arg(test)
        .output()
        .unwrap();
    if !built.status.success() {
        return Err("rustc cannot build it");
    }
    let want = run(&rc);
    let ep = dir.join(format!("{name}.ep"));
    let out = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .args(["--std", "--edition", edition, "-o"])
        .arg(&ep)
        .arg(test)
        .output()
        .unwrap();
    if !out.status.success() || !ep.exists() {
        let text = String::from_utf8_lossy(&out.stderr);
        // The first error, without where it is.
        let first = text.lines().find(|l| l.starts_with("error")).unwrap_or("error");
        let first = first.split(": ").skip(1).collect::<Vec<_>>().join(": ");
        let first: String = first.chars().filter(|c| !c.is_ascii_digit()).take(110).collect();
        return Ok(Some(format!("no build: {first}")));
    }
    let got = run(&ep);
    if got.1 != want.1 {
        return Ok(Some(format!("exit status {:?}, not {:?}", got.1, want.1)));
    }
    if got.0 != want.0 {
        return Ok(Some("output differs".to_string()));
    }
    Ok(None)
}

#[test]
fn async_run_pass_tests_run_as_rustcs_do() {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        eprintln!("not x86-64 Linux: skipped");
        return;
    }
    let Some(rust) = std::env::var_os("EPITOME_RUST").map(PathBuf::from) else {
        eprintln!("EPITOME_RUST not set: skipped");
        return;
    };
    let ui = rust.join("tests/ui");
    let mut files = Vec::new();
    for d in DIRS {
        collect(&ui.join(d), &mut files);
    }
    files.sort();
    let dir = std::env::temp_dir().join(format!("epitome-async-run-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let jobs = std::env::var("EPITOME_UI_JOBS").ok().and_then(|n| n.parse().ok()).unwrap_or(4usize);
    let next = AtomicUsize::new(0);
    // Every test that does not pass yet, with why.
    let todo: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    let ran = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(p) = files.get(i) else { break };
                    let text = std::fs::read_to_string(p).unwrap_or_default();
                    let Ok(edition) = plan(&text) else { continue };
                    let rel = p.strip_prefix(&ui).unwrap().to_string_lossy().into_owned();
                    let name = format!("t{i}");
                    match check(p, &edition, &dir, &name) {
                        Err(_) => {}
                        Ok(None) => {
                            ran.fetch_add(1, Ordering::Relaxed);
                        }
                        Ok(Some(why)) => {
                            ran.fetch_add(1, Ordering::Relaxed);
                            todo.lock().unwrap().insert(rel, why);
                        }
                    }
                }
            });
        }
    });
    let todo = todo.into_inner().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let list_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/async_run_pass_todo.txt");
    let ran = ran.load(Ordering::Relaxed);
    eprintln!("{} async run-pass tests compared with rustc: {} pass, {} do not", ran, ran - todo.len(), todo.len());
    let render = |m: &BTreeMap<String, String>| {
        let mut s = format!("# rust-lang tests/ui/{{{}}} run-pass tests that do not run as rustc's do ({ran} compared)\n", DIRS.join(","));
        for (k, v) in m {
            s.push_str(&format!("{k}: {v}\n"));
        }
        s
    };
    if std::env::var_os("EPITOME_UI_BLESS").is_some() {
        std::fs::write(&list_path, render(&todo)).unwrap();
        return;
    }
    let listed: BTreeMap<String, String> = std::fs::read_to_string(&list_path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(": ").map(|(k, v)| (k.to_string(), v.to_string())))
        .collect();
    let new: Vec<String> = todo.iter().filter(|(k, _)| !listed.contains_key(*k)).map(|(k, v)| format!("{k}: {v}")).collect();
    let fixed: Vec<&String> = listed.keys().filter(|k| !todo.contains_key(*k)).collect();
    let mut problems = String::new();
    if !new.is_empty() {
        problems += &format!("{} tests that passed now fail:\n{}\n", new.len(), new.join("\n"));
    }
    if !fixed.is_empty() {
        problems += &format!("{} tests pass now (EPITOME_UI_BLESS=1 takes them off the list):\n{}\n", fixed.len(), fixed.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    }
    assert!(problems.is_empty(), "{problems}");
}
