//! Tests from the clauses of the C23 working draft (WG14 N3088).
//!
//! Each program under `cases/<clause>/` is one or two checks of what that
//! clause says. A header of `//` lines says what it is:
//!
//! ```text
//! // clause: 6.5.3.2
//! // expect: run        run, and exit with 0 (the exit code is the line of the
//! //                    first failed check); or `error`: a constraint
//! //                    violation, which must be rejected with a diagnostic
//! // gcc: yes           gcc -std=c2x agrees (checked by `gcc_agrees`), or
//! //                    `no: why` where gcc 13 lacks the feature
//! ```
//!
//! `epitome-cc` is run on each. What it does not do yet is listed in
//! `known-failures.txt`, one case per line with the reason: a case that
//! fails and is not listed fails the test, and so does a listed one that
//! now passes (so the list is the conformance gap, and only shrinks). Every
//! clause of 5 and 6 has a case or a reason in `waivers.txt`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("spec-c23");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The `epitome-cc` binary, built if need be, next to this test's own.
fn epitome_cc() -> PathBuf {
    static BUILT: std::sync::Once = std::sync::Once::new();
    let exe = std::env::current_exe().unwrap();
    let dir = exe.parent().unwrap().parent().unwrap().to_path_buf();
    BUILT.call_once(|| {
        let ok = Command::new(env!("CARGO"))
            .args(["build", "-q", "-p", "epitome-cc"])
            .current_dir(root())
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "could not build epitome-cc");
    });
    dir.join("epitome-cc")
}

#[derive(Clone, Debug, PartialEq)]
enum Expect {
    Run,
    Error,
}

#[derive(Clone, Debug)]
struct Case {
    /// Relative to `cases/`, as `6.5.3.2/01-address.c`.
    name: String,
    path: PathBuf,
    clause: String,
    expect: Expect,
    /// `Some(why)` where gcc 13 cannot check it.
    gcc: Option<String>,
}

fn header(src: &str, key: &str) -> Option<String> {
    src.lines()
        .take_while(|l| l.starts_with("//"))
        .find_map(|l| l.strip_prefix(&format!("// {key}:")).map(|v| v.trim().to_string()))
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let top = root().join("cases");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&top).unwrap().map(|e| e.unwrap().path()).collect();
    dirs.sort();
    for dir in dirs.into_iter().filter(|d| d.is_dir()) {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
        files.sort();
        for path in files.into_iter().filter(|p| p.extension().is_some_and(|e| e == "c")) {
            let src = std::fs::read_to_string(&path).unwrap();
            let name = format!("{}/{}", dir.file_name().unwrap().to_string_lossy(), path.file_name().unwrap().to_string_lossy());
            let clause = header(&src, "clause").unwrap_or_else(|| panic!("{name}: no `// clause:` line"));
            assert_eq!(dir.file_name().unwrap().to_string_lossy(), clause, "{name}: filed under the wrong clause");
            let expect = match header(&src, "expect").unwrap_or_else(|| panic!("{name}: no `// expect:` line")).as_str() {
                "run" => Expect::Run,
                "error" => Expect::Error,
                other => panic!("{name}: expect {other}"),
            };
            let gcc = match header(&src, "gcc").unwrap_or_else(|| panic!("{name}: no `// gcc:` line")).as_str() {
                "yes" => None,
                other => Some(other.strip_prefix("no").unwrap_or(other).trim_start_matches(':').trim().to_string()),
            };
            out.push(Case { name, path, clause, expect, gcc });
        }
    }
    out
}

/// Lines of `file` as `key<TAB>value`, comments and blanks left out.
fn table(file: &str) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(root().join(file)).unwrap_or_default();
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (k, v) = l.split_once('\t').unwrap_or((l, ""));
            (k.trim().to_string(), v.trim().to_string())
        })
        .collect()
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Pass,
    /// What went wrong.
    Fail(String),
}

/// Runs `cmd` for at most `limit`; its exit code and stderr.
fn run(mut cmd: Command, limit: Duration) -> (Option<i32>, String) {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            let mut err = String::new();
            if let Some(mut e) = child.stderr.take() {
                use std::io::Read;
                let _ = e.read_to_string(&mut err);
            }
            return (status.code(), err);
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return (None, "timed out".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Compiles with `compiler` (epitome-cc or gcc), and runs the program if
/// the case expects that; whether it did what the case says.
fn check(c: &Case, gcc: bool, epitome: &Path) -> Outcome {
    let exe = scratch().join(format!("{}.{}", c.name.replace('/', "_"), if gcc { "gcc" } else { "ours" }));
    let cmd = if gcc {
        let mut g = Command::new("gcc");
        g.args(["-std=c2x", "-pedantic-errors", "-o"]).arg(&exe).arg(&c.path).arg("-lm");
        g
    } else {
        let mut e = Command::new(epitome);
        e.arg("-std=c23").arg("-o").arg(&exe).arg(&c.path);
        e
    };
    let (code, err) = run(cmd, Duration::from_secs(60));
    if err.contains("panicked") || err.contains("overflowed its stack") || code.is_none() || code.is_some_and(|c| c > 100) {
        return Outcome::Fail(format!("the compiler crashed: {}", err.lines().next().unwrap_or("")));
    }
    let compiled = code == Some(0);
    match (&c.expect, compiled) {
        (Expect::Error, true) => return Outcome::Fail("accepted a program the clause says is an error".into()),
        (Expect::Error, false) => return Outcome::Pass,
        (Expect::Run, false) => return Outcome::Fail(format!("did not compile: {}", err.lines().next().unwrap_or(""))),
        (Expect::Run, true) => {}
    }
    let (code, err) = run(Command::new(&exe), Duration::from_secs(10));
    let _ = std::fs::remove_file(&exe);
    match code {
        Some(0) => Outcome::Pass,
        Some(n) => Outcome::Fail(format!("check failed at line {n}")),
        None => Outcome::Fail(format!("did not finish: {err}")),
    }
}

fn check_all(cases: &[Case], gcc: bool) -> Vec<(Case, Outcome)> {
    let epitome = if gcc { PathBuf::new() } else { epitome_cc() };
    let next = Mutex::new(0usize);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get().min(6)) {
            s.spawn(|| {
                loop {
                    let k = {
                        let mut n = next.lock().unwrap();
                        *n += 1;
                        *n - 1
                    };
                    let Some(c) = cases.get(k) else { break };
                    let o = check(c, gcc, &epitome);
                    results.lock().unwrap().push((k, c.clone(), o));
                }
            });
        }
    });
    let mut r = results.into_inner().unwrap();
    r.sort_by_key(|(k, _, _)| *k);
    r.into_iter().map(|(_, c, o)| (c, o)).collect()
}

#[test]
fn every_clause_has_a_case_or_a_reason() {
    let clauses = table("clauses.txt");
    let waived = table("waivers.txt");
    let have: BTreeSet<String> = cases().into_iter().map(|c| c.clause).collect();
    let missing: Vec<&String> = clauses.keys().filter(|k| !have.contains(*k) && !waived.contains_key(*k)).collect();
    assert!(missing.is_empty(), "clauses with no case in cases/ and no line in waivers.txt: {missing:?}");
    let stale: Vec<&String> = waived.keys().filter(|k| have.contains(*k) || !clauses.contains_key(*k)).collect();
    assert!(stale.is_empty(), "waivers for clauses that have cases or do not exist: {stale:?}");
    let unknown: Vec<&String> = have.iter().filter(|k| !clauses.contains_key(*k)).collect();
    assert!(unknown.is_empty(), "cases for clauses that are not in clauses.txt: {unknown:?}");
}

/// epitome-cc on every case: as `known-failures.txt` says.
#[test]
fn epitome_cc_as_listed() {
    let known = table("known-failures.txt");
    let all = cases();
    let results = check_all(&all, false);
    let (mut unexpected, mut fixed, mut failing) = (Vec::new(), Vec::new(), 0);
    for (c, o) in &results {
        match (o, known.get(&c.name)) {
            (Outcome::Pass, None) => {}
            (Outcome::Pass, Some(_)) => fixed.push(c.name.clone()),
            (Outcome::Fail(why), None) => unexpected.push(format!("{}: {why}", c.name)),
            (Outcome::Fail(_), Some(_)) => failing += 1,
        }
    }
    let names: BTreeSet<&String> = all.iter().map(|c| &c.name).collect();
    let stale: Vec<&String> = known.keys().filter(|k| !names.contains(k)).collect();
    eprintln!("spec c23: {} cases, {} pass, {} listed as not yet done", all.len(), all.len() - failing - unexpected.len(), failing);
    let mut problems = Vec::new();
    if !unexpected.is_empty() {
        problems.push(format!("cases that fail and are not in known-failures.txt:\n{}", unexpected.join("\n")));
    }
    if !fixed.is_empty() {
        problems.push(format!("cases that now pass: take them out of known-failures.txt:\n{}", fixed.join("\n")));
    }
    if !stale.is_empty() {
        problems.push(format!("known-failures.txt names cases that do not exist: {stale:?}"));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

/// The cases are right: gcc (13, -std=c2x) does what each says, where it
/// can. Needs gcc; `cargo test -p epitome-spec-c23 -- --ignored gcc_agrees`.
#[test]
#[ignore = "needs gcc"]
fn gcc_agrees() {
    let all: Vec<Case> = cases().into_iter().filter(|c| c.gcc.is_none()).collect();
    let results = check_all(&all, true);
    let bad: Vec<String> = results
        .iter()
        .filter_map(|(c, o)| match o {
            Outcome::Fail(why) => Some(format!("{}: {why}", c.name)),
            Outcome::Pass => None,
        })
        .collect();
    eprintln!("gcc: {} cases checked", all.len());
    assert!(bad.is_empty(), "gcc disagrees with:\n{}", bad.join("\n"));
}
