//! rustc's `check-pass` UI tests: programs rustc accepts, so they must
//! parse, expand, resolve and type check here without errors.
//!
//! The same machinery measures the borrow checker (`borrowck_expected_errors
//! _are_found`, `tests/ui_borrowck_todo.txt`): the tests that expect errors,
//! all of them borrow-checking ones (`epitome_rustc::borrowck::CODES`), whose
//! `.stderr` says which (code and line). Each must type check, and
//! `Session::borrowck` must give those errors and no others.
//!
//! Type checking is measured the same way (`typeck_expected_errors_are
//! _found`, `tests/ui_typeck_todo.txt`): the tests whose expected errors
//! all have a code of `epitome_rustc::typeck::CODES` must get exactly those
//! from `Session::typeck_diagnostics`. A test where type checking stopped
//! at something Epitome cannot check yet (an error with no code) is listed
//! as `cannot check`.
//!
//! Set `EPITOME_RUST` to a checkout of rust-lang/rust with `tests/ui`,
//! `tests/auxiliary` and `library` (a sparse checkout of those is
//! enough), at the commit named
//! in `tests/ui_check_pass_todo.txt`; without it the test is skipped. The
//! tests chosen are loaded, a few hundred at a time, as crates of one
//! session beside `core`, `alloc` and `std` from the checkout's `library`.
//! Each test crate has its own configuration (`--cfg`) and may use only
//! those three, so that tests cannot see each other. Each session runs in
//! a child process, so that a test that crashes or hangs the compiler is
//! found (by halving) and fails on its own.
//!
//! Proc-macro crates are built by Epitome itself, against its own
//! `proc_macro` crate, and loaded into the test's process
//! (`docs/proc-macros.md`). `EPITOME_UI_HOSTS=exe` builds executables to
//! run instead, and `EPITOME_UI_HOSTS=server` has rustc build them and the
//! toolchain's proc-macro server run them (the lists of what fails are for
//! the default).
//!
//! Batches run side by side, a quarter as many at once as there are
//! hardware threads (`EPITOME_UI_JOBS` says otherwise).
//!
//! A test's auxiliary crates (`//@ aux-build`, `//@ aux-crate`,
//! `//@ add-minicore`) are crates of the session too, by their names; a
//! batch never has two different crates of one name. Lang items are the
//! session's, so a test that defines them, or whose auxiliary crates do
//! (`minicore`), runs in a session of its own.
//!
//! Proc-macro crates (`//@ proc-macro`, or an auxiliary crate of that
//! type) are built by rustc, run as a program, and expanded through the
//! toolchain's proc-macro server; `proc_macro` itself is loaded for the
//! tests that name it.
//!
//! Flags that change the configuration (`--target`, `-C panic=abort`,
//! `-Zsanitizer=...`) are given to `rustc --print cfg`, and the test's
//! crates get what it prints: so tests for other targets run too.
//!
//! Each revision of a test with `//@ revisions` is a test of its own,
//! `path#rev`, compiled with `--cfg rev` and the directives for it
//! (`//@[rev] ...`) as well as the file's.
//!
//! `tests/ui_check_pass_todo.txt` is the work left: every `check-pass`
//! test that does not pass yet, with why. Those that fail say at which
//! stage and the first error; those left out say what they need that the
//! runner cannot give yet (`--extern`, `--test`).
//! Tests for other hosts (`ignore-*`, `only-*`) are not listed. The list
//! is for one rust-lang/rust commit and one host, named on its first line;
//! on another, only what borrow checking rejects is compared (a test that
//! builds and that it rejects fails the test anywhere).
//!
//! The test fails if a test not on the list fails, one on it now crashes
//! the compiler (where its reason was not a crash), or one on it passes:
//! `EPITOME_UI_BLESS=1` writes the list again, so a change that fixes
//! tests takes them off in the same commit. `EPITOME_UI_FILTER=substring`
//! runs only the tests whose path has it in (`EPITOME_UI_FILTER=/ui/fmt/`);
//! `a|b|c` is any of several, and `@file` the paths (or parts of them) listed in a file, a line each.

use epitome_rustc::batch::{
    Aux, Checked, Selected, Stage, Test, Want, check, exe_hosts, expected_errors, expected_variances,
    STD, jit_host, select, session_for, use_hosts, year,
};
use epitome_rustc::session::{CrateRoot, Options, Session};
use epitome_rustc::cfg::CfgSet;
use epitome_rustc::lexer::Edition;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};

/// The reason a test that builds fails because borrow checking finds errors.
const REJECTS: &str = "borrowck rejects it";


/// How many tests a child process takes at a time.
const BATCH: usize = 250;

/// The most tests a session takes by default: what one holds, in memory.
const BATCH_MAX: usize = 4000;

/// Tests to a batch: `EPITOME_UI_BATCH_SIZE` (all in one process: a very
/// large number), else each job's share of the `total` (one session, one
/// load of the standard library, for each), from `BATCH` to `BATCH_MAX`.
fn batch_size(total: usize) -> usize {
    std::env::var("EPITOME_UI_BATCH_SIZE").ok().and_then(|n| n.parse().ok()).unwrap_or_else(|| total.div_ceil(jobs()).clamp(BATCH, BATCH_MAX))
}

/// Builds the proc-macro crate at `path` with Epitome: into a host executable
/// (its cache keeps one built before), or compiled and loaded here, where it
/// is known by its source's path.
fn build_host(path: &Path, name: &str, edition: Edition, libs: &[(String, PathBuf, Edition)]) -> Option<PathBuf> {
    // A few at a time, however many threads (of however many suites) ask: a
    // build is a compile of the macro crate and the library it uses, and
    // all of them at once ran the machine out of memory.
    static GATE: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());
    struct Open;
    impl Drop for Open {
        fn drop(&mut self) {
            *GATE.0.lock().unwrap() -= 1;
            GATE.1.notify_one();
        }
    }
    {
        let mut running = GATE.0.lock().unwrap();
        while *running >= (jobs() / 2).max(1) {
            running = GATE.1.wait(running).unwrap();
        }
        *running += 1;
    }
    let _open = Open;
    if exe_hosts() {
        let compiler = Path::new(env!("CARGO_BIN_EXE_epitome-rustc"));
        return epitome_rustc::proc_macro::build_host(compiler, path, name, year(edition), Some(Path::new(env!("CARGO_MANIFEST_DIR")))).ok();
    }
    jit_host(path, name, edition, libs)
}

/// Builds the proc-macro crate at `path` with rustc (once each), for its
/// server to load; or, with `EPITOME_UI_HOSTS=1`, with Epitome, into a host.
fn build_proc_macro(path: &Path, name: &str, edition: Edition, libs: &[(String, PathBuf, Edition)]) -> Result<PathBuf, &'static str> {
    // Each crate once, however many threads ask for it at the same time
    // (the others wait for its builder), and different crates side by side.
    type Cell = std::sync::Arc<std::sync::OnceLock<Option<PathBuf>>>;
    static BUILT: std::sync::Mutex<BTreeMap<(PathBuf, &'static str), Cell>> = std::sync::Mutex::new(BTreeMap::new());
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let cell: Cell = BUILT.lock().unwrap().entry((path.to_path_buf(), year(edition))).or_default().clone();
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    cell
        .get_or_init(|| {
            let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ui_proc_macros/{n}"));
            std::fs::create_dir_all(&dir).ok()?;
            if use_hosts() {
                return build_host(path, name, edition, libs);
            }
            let lib = dir.join(format!("lib{name}.{}", std::env::consts::DLL_EXTENSION));
            let ok = Command::new("rustc")
                .args(["--crate-type", "proc-macro", "--edition", year(edition), "--crate-name", name, "-o"])
                .arg(&lib)
                .arg(path)
                .env("RUSTC_BOOTSTRAP", "1")
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            ok.then_some(lib)
        })
        .clone()
        .ok_or(if use_hosts() { "proc-macro crates Epitome cannot build" } else { "proc-macro crates rustc cannot build" })
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            // Auxiliary crates are not tests, and a test's modules are
            // loaded through it.
            if p.file_name().is_some_and(|n| n != "auxiliary") {
                collect(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Runs `tests` in one session: for each, `None` if it passed, or why not.
/// The tests' auxiliary crates are loaded once each, by name (the batch
/// has no two different crates of one name).
fn run(library: &Path, tests: &[&Test], want: Want) -> Vec<Option<String>> {
    let session = session_for(tests);
    let Checked { session, crates, r, tcx, res, first, expanded, parse_errors, diagnostics, dumped, aux_index } = check(&session, library, tests, want);
    // How far rustc goes: `-Zunpretty=expanded` stops after expansion,
    // `-Zunpretty=hir` after name resolution (see `Stage`).
    let verdict = |k: usize, stage: Stage| {
        if stage == Stage::Parse {
            return parse_errors[k].clone();
        }
        let c = &crates[k];
        // (Of a test of type errors, errors with a code found before type
        // checking are among what is compared.)
        let compared = |e: &epitome_rustc::source::Error| matches!(want, Want::Typeck | Want::PassTypeck) && k >= first && e.kind.code().is_some();
        if let Some(e) = c.errors.iter().find(|e| !compared(e)) {
            // `file:line:col: error: message`: the message, then where.
            let line = e.render_in(&session.sources).lines().next().unwrap_or("").to_string();
            return Some(match line.split_once(": error: ") {
                Some((at, message)) => format!("error: {message} ({})", at.rsplit('/').next().unwrap_or(at)),
                None => line,
            });
        }
        if let Some(m) = expanded.unresolved_by_crate.get(&k) {
            return Some(format!("macro not found: {}!", m.keys().next().unwrap()));
        }
        if stage == Stage::Expand {
            return None;
        }
        // (Of a test of type errors, names that do not resolve are among
        // what is compared.)
        let names_reported = matches!(want, Want::Typeck | Want::PassTypeck) && k >= first;
        if !names_reported && let Some(i) = r.failed_import_lines_of(k as u32).first() {
            return Some(format!("import not resolved: {i}"));
        }
        let s = r.crate_stats(&crates, k);
        if !names_reported && s.unresolved > 0 {
            return Some(format!("path not resolved: {}", s.unresolved_names[0].0));
        }
        if stage == Stage::Resolve {
            return None;
        }
        let t = &res.crate_stats[k];
        if t.clean_bodies < t.bodies {
            let why = t.reasons.first().map_or("a type left unknown".to_string(), |w| w.0.to_string());
            return Some(format!("type check: {why}"));
        }
        None
    };
    tests
        .iter()
        .enumerate()
        .map(|(i, t)| {
            // An auxiliary crate that fails fails the test.
            let stage = match want {
                Want::Borrowck => Stage::Check,
                // What type checking finds is compared below.
                Want::Variance | Want::Typeck => Stage::Resolve,
                Want::Pass | Want::PassTypeck => Stage::of(&t.cfg),
            };
            // A program rustc accepts: type checking reports nothing (whatever else fails is
            // the business of `check_pass_tests_are_accepted`).
            if want == Want::PassTypeck {
                if stage != Stage::Check {
                    return None;
                }
                let mut found: Vec<(String, usize)> =
                    diagnostics.iter().filter(|d| d.krate as usize == first + i).map(|d| (d.code.to_string(), d.line)).collect();
                found.sort();
                if found.is_empty() {
                    return None;
                }
                return Some(format!("unexpected {}", found.iter().map(|(c, l)| format!("{c}@{l}")).collect::<Vec<_>>().join(" ")));
            }
            for a in &t.aux {
                if let Some(why) = verdict(aux_index[a.name.as_str()], Stage::Check) {
                    return Some(format!("auxiliary crate `{}`: {why}", a.name));
                }
            }
            let v = verdict(first + i, stage);
            if want == Want::Pass {
                // The borrow checker never rejects what rustc accepts (if it
                // goes as far, which a test that only prints does not).
                if v.is_none() && stage == Stage::Check {
                    // Every region of a signature is read.
                    let me = (first + i) as u32;
                    for (j, def) in r.defs.iter().enumerate() {
                        if def.krate != me {
                            continue;
                        }
                        if let Some(f) = epitome_rustc::regions::sig::fn_regions(&crates, &r, &tcx, epitome_rustc::resolve::DefId(j as u32)) {
                            let mut regs = Vec::new();
                            f.output.regions(&mut regs);
                            f.inputs.iter().for_each(|t| t.regions(&mut regs));
                            if regs.contains(&epitome_rustc::regions::sig::Region::Unknown) {
                                return Some(format!("regions: `{}` has a lifetime left out: {}", r.def_path(epitome_rustc::resolve::DefId(j as u32)), f.show(&r, &tcx)));
                            }
                        }
                    }
                    let found: Vec<String> =
                        diagnostics.iter().filter(|d| d.krate as usize == first + i).map(|d| format!("{}@{}", d.code, d.line)).collect();
                    if !found.is_empty() {
                        return Some(format!("{REJECTS} ({})", found.join(" ")));
                    }
                }
                return v;
            }
            // A test of the borrow checker must get to it.
            if let Some(why) = v {
                let before = if want == Want::Typeck { "type check" } else { "borrowck" };
                return Some(format!("before {before}: {why}"));
            }
            // A test of type checking is compared only where it can check:
            // an error with no code is something Epitome cannot do yet.
            if want == Want::Typeck
                && let Some((why, _)) = res.crate_stats[first + i].reasons.iter().find(|(w, _)| w.code().is_none())
            {
                return Some(format!("cannot check: {why}"));
            }
            let rev = t.rel.split_once('#').map(|x| x.1);
            if want == Want::Variance {
                let mut expected = expected_variances(&t.path, rev).unwrap_or_default();
                let mut got: Vec<(usize, String)> =
                    dumped.iter().filter(|d| d.krate as usize == first + i).map(|d| (d.line, d.text.clone())).collect();
                expected.sort();
                got.sort();
                if expected == got {
                    return None;
                }
                let show = |v: &[(usize, String)]| v.iter().map(|(l, t)| format!("{l}:{t}")).collect::<Vec<_>>().join(" ");
                return Some(format!("wrong variances (expected {}; got {})", show(&expected), show(&got)));
            }
            let mut expected = expected_errors(&t.path, rev, want.codes()).unwrap_or_default();
            let mut got: Vec<(String, usize)> =
                diagnostics.iter().filter(|d| d.krate as usize == first + i).map(|d| (d.code.to_string(), d.line)).collect();
            expected.sort();
            got.sort();
            // `EPITOME_UI_SHOW=file` appends what each test expected and got (children say nothing on stderr).
            if let Some(f) = std::env::var_os("EPITOME_UI_SHOW") {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) {
                    let _ = writeln!(f, "{}: expected {expected:?}; got {got:?}", t.path.display());
                }
            }
            if expected == got {
                return None;
            }
            // Type-checking errors are matched by set of codes, not by line or count, unless
            // `EPITOME_UI_STRICT_LINES` is set: the right error at another line (the
            // span is placed on a different expression), or an error rustc repeats
            // (`-Zdeduplicate-diagnostics=no`) that Epitome reports once, is not what
            // is being chased.
            if want == Want::Typeck && std::env::var_os("EPITOME_UI_STRICT_LINES").is_none() {
                let codes = |v: &[(String, usize)]| {
                    let mut c: Vec<String> = v.iter().map(|x| x.0.clone()).collect();
                    c.sort();
                    c.dedup();
                    c
                };
                if codes(&expected) == codes(&got) {
                    return None;
                }
            }
            // Each side's errors the other lacks.
            let (mut missing, mut extra) = (expected.clone(), got.clone());
            missing.retain(|e| { let k = got.iter().position(|g| g == e); if let Some(k) = k { got.remove(k); false } else { true } });
            let mut left = expected.clone();
            extra.retain(|g| { let k = left.iter().position(|e| e == g); if let Some(k) = k { left.remove(k); false } else { true } });
            let show = |v: &[(String, usize)]| v.iter().map(|(c, l)| format!("{c}@{l}")).collect::<Vec<_>>().join(" ");
            Some(if extra.is_empty() {
                format!("no diagnostics (missing {})", show(&missing))
            } else {
                format!("wrong diagnostics (missing {}; extra {})", show(&missing), show(&extra))
            })
        })
        .collect()
}

/// Runs `tests` in a child process (this test again, with the tests in
/// `EPITOME_UI_BATCH`), so that a test that crashes the compiler (a panic,
/// a stack overflow) or makes it hang cannot take the others with it.
/// When the child fails, the tests are split in two and run again, until
/// the test that fails is found.
fn run_isolated(library: &Path, tests: &[&Test], out: &mut Vec<Option<String>>, want: Want) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    // (Names of this child's own: others run beside it.)
    static CHILDREN: AtomicUsize = AtomicUsize::new(0);
    let n = CHILDREN.fetch_add(1, Ordering::Relaxed);
    let (batch, results) = (dir.join(format!("ui_{}_{n}.batch", want.name())), dir.join(format!("ui_{}_{n}.results", want.name())));
    let mut list = String::new();
    for t in tests {
        let line = |kind: &str, name: &str, e: Edition, path: &Path, cfg: &[String], deps: &[String]| {
            format!("{kind}\t{name}\t{}\t{}\t{}\t{}\n", year(e), path.display(), cfg.join("\x1f"), deps.join("\x1f"))
        };
        // A proc-macro crate (`M name lib`) belongs to the line before.
        let macros =
            |pm: &[(String, PathBuf)]| pm.iter().map(|(n, l)| format!("M\t{n}\t{}\n", l.display())).collect::<String>();
        list += &line("T", &t.rel, t.edition, &t.path, &t.cfg, &t.deps);
        list += &macros(&t.pm);
        for a in &t.aux {
            list += &line("A", &a.name, a.edition, &a.path, &a.cfg, &a.deps);
            list += &macros(&a.pm);
        }
    }
    std::fs::write(&batch, list).unwrap();
    let slot = Slot::take();
    let _ = std::fs::remove_file(&results);
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["check_pass_tests_are_accepted", "--exact", "--nocapture"])
        .env("EPITOME_UI_BATCH", &batch)
        .env("EPITOME_UI_WANT", want.name())
        .env("EPITOME_UI_RESULTS", &results)
        .env("EPITOME_RUST_LIBRARY", library)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // Read stderr as it comes, so that the child never blocks on it.
    let mut stderr = child.stderr.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut stderr, &mut s);
        s
    });
    let limit = std::time::Duration::from_secs(60) + std::time::Duration::from_millis(200) * tests.len() as u32;
    let started = std::time::Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break Some(s);
        }
        if started.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let stderr = reader.join().unwrap();
    let lines = std::fs::read_to_string(&results).unwrap_or_default();
    drop(slot);
    let _ = (std::fs::remove_file(&batch), std::fs::remove_file(&results));
    if status.is_some_and(|s| s.success()) && lines.lines().count() == tests.len() {
        out.extend(lines.lines().map(|l| l.strip_prefix("fail\t").map(str::to_string)));
        return;
    }
    if tests.len() == 1 {
        let why = match status {
            None => "timed out".to_string(),
            Some(_) if stderr.contains("overflowed its stack") => "crash: stack overflow".to_string(),
            Some(s) => {
                // `thread '...' panicked at file:line:col:` and the message.
                let mut it = stderr.lines().skip_while(|l| !l.contains("panicked at"));
                let at = it.next().and_then(|l| l.split("panicked at ").nth(1)).unwrap_or("").trim_end_matches(':');
                let at = at.rsplit('/').next().unwrap_or(at);
                match it.next() {
                    Some(message) => format!("crash: panic: {message} ({at})"),
                    None => format!("crash: {s}"),
                }
            }
        };
        out.push(Some(why));
        return;
    }
    let (a, b) = tests.split_at(tests.len() / 2);
    run_isolated(library, a, out, want);
    run_isolated(library, b, out, want);
}

/// How many children run at once (`EPITOME_UI_JOBS`): each is a session
/// that holds the standard library, and uses several threads itself.
fn jobs() -> usize {
    let set = std::env::var("EPITOME_UI_JOBS").ok().and_then(|n| n.parse().ok());
    set.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get() / 4)).max(1)
}

/// One of the `jobs()` places for a running child, shared by the tests of
/// this process.
struct Slot;

static RUNNING: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

impl Slot {
    fn take() -> Slot {
        let mut n = RUNNING.0.lock().unwrap();
        while *n >= jobs() {
            n = RUNNING.1.wait(n).unwrap();
        }
        *n += 1;
        Slot
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        *RUNNING.0.lock().unwrap() -= 1;
        RUNNING.1.notify_one();
    }
}

/// The tests (by index) in batches whose auxiliary crates do not clash.
fn batches(tests: &[Test]) -> Vec<Vec<usize>> {
    let cap = batch_size(tests.iter().filter(|t| !t.alone).count());
    let batches = epitome_rustc::batch::batches(tests, cap);
    eprintln!("{} tests in {} sessions ({} alone)", tests.len(), batches.len(), tests.iter().filter(|t| t.alone).count());
    batches
}

/// In a child process: runs the tests `EPITOME_UI_BATCH` lists and writes
/// a line for each to `EPITOME_UI_RESULTS`, `ok` or `fail\twhy`.
fn child(batch: &Path) {
    let library = PathBuf::from(std::env::var_os("EPITOME_RUST_LIBRARY").unwrap());
    let results = PathBuf::from(std::env::var_os("EPITOME_UI_RESULTS").unwrap());
    let mut tests: Vec<Test> = Vec::new();
    for l in std::fs::read_to_string(batch).unwrap().lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f[0] == "M" {
            let t = tests.last_mut().unwrap();
            let pm = (f[1].to_string(), PathBuf::from(f[2]));
            match t.aux.last_mut() {
                Some(a) => a.pm.push(pm),
                None => t.pm.push(pm),
            }
            continue;
        }
        let list = |x: &str| x.split('\x1f').filter(|c| !c.is_empty()).map(str::to_string).collect::<Vec<_>>();
        let (name, edition, path) = (f[1].to_string(), Edition::parse(f[2]).unwrap(), PathBuf::from(f[3]));
        if f[0] == "T" {
            let (cfg, deps) = (list(f[4]), list(f[5]));
            tests.push(Test { rel: name, path, edition, cfg, deps, aux: Vec::new(), pm: Vec::new(), alone: false });
        } else {
            let a = Aux { name, path, edition, cfg: list(f[4]), deps: list(f[5]), pm: Vec::new(), lang: false };
            tests.last_mut().unwrap().aux.push(a);
        }
    }
    // A compiler's stack: deep expressions recurse deeply.
    let verdicts = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(move || run(&library, &tests.iter().collect::<Vec<_>>(), Want::from_env()))
        .unwrap()
        .join()
        .unwrap();
    let text: String = verdicts
        .iter()
        .map(|v| match v {
            None => "ok\n".to_string(),
            Some(why) => format!("fail\t{}\n", why.replace('\n', " ")),
        })
        .collect();
    std::fs::write(results, text).unwrap();
}

#[test]
fn check_pass_tests_are_accepted() {
    if let Some(batch) = std::env::var_os("EPITOME_UI_BATCH") {
        return child(Path::new(&batch));
    }
    drive(Want::Pass);
}

/// `core`, `alloc` and `std` are accepted by the borrow checker.
#[test]
fn borrowck_accepts_the_standard_library() {
    let Some(rust) = std::env::var_os("EPITOME_RUST").map(PathBuf::from) else {
        eprintln!("EPITOME_RUST not set: skipped");
        return;
    };
    let library = rust.join("library");
    let session = Session::new(Options { cfg: Some(CfgSet::host()), ..Default::default() });
    let roots: Vec<CrateRoot> = STD[..3]
        .iter()
        .map(|n| CrateRoot::new(*n, library.join(n).join("src/lib.rs")).edition(Edition::E2024))
        .collect();
    let mut crates = session.parse_crates(roots);
    session.expand(&mut crates);
    let r = session.resolve(&crates);
    let tcx = session.collect_types(&crates, &r);
    let res = session.typeck(&crates, &r, &tcx);
    let found = session.borrowck(&crates, &r, &tcx, &res, &[0, 1, 2]);
    let shown: Vec<String> = found.iter().take(20).map(|d| d.to_string()).collect();
    assert!(found.is_empty(), "{} errors in the standard library, such as:\n{}", found.len(), shown.join("\n"));
}

/// The tests that print variances: each prints rustc's.
#[test]
fn variances_match_rustc() {
    drive(Want::Variance);
}

/// The tests that expect borrow-checking errors: each gets exactly those.
#[test]
fn borrowck_expected_errors_are_found() {
    drive(Want::Borrowck);
}

/// The tests that expect type-checking errors (`epitome_rustc::typeck::
/// CODES`): each gets exactly those (`tests/ui_typeck_todo.txt`).
#[test]
fn typeck_expected_errors_are_found() {
    drive(Want::Typeck);
}

/// Valid programs stay valid for type checking: every `check-pass` test
/// (the tests of `check_pass_tests_are_accepted`) gets no error from
/// `Session::typeck_diagnostics` and the checks beside it. What it reports
/// now (false positives) is listed in `tests/ui_typeck_pass_todo.txt`; the
/// list may only shrink: `EPITOME_UI_BLESS=1` takes off what is fixed and
/// rewords lines, but refuses a test that was not on it.
#[test]
fn check_pass_programs_typeck_clean() {
    drive(Want::PassTypeck);
}

fn drive(want: Want) {
    let Some(rust) = std::env::var_os("EPITOME_RUST").map(PathBuf::from) else {
        eprintln!("EPITOME_RUST not set: skipped");
        return;
    };
    let (ui, library) = (rust.join("tests/ui"), rust.join("library"));
    assert!(ui.is_dir() && library.is_dir(), "{} needs tests/ui and library", rust.display());
    let list_name = match want {
        Want::Pass => "tests/ui_check_pass_todo.txt",
        Want::Borrowck => "tests/ui_borrowck_todo.txt",
        Want::Variance => "tests/ui_variance_todo.txt",
        Want::Typeck => "tests/ui_typeck_todo.txt",
        Want::PassTypeck => "tests/ui_typeck_pass_todo.txt",
    };
    let list_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(list_name);
    let list = std::fs::read_to_string(&list_path).unwrap_or_default();
    let pinned = list.lines().next().and_then(|l| l.strip_prefix("# rust-lang/rust ")).unwrap_or("").to_string();
    let head = Command::new("git").arg("-C").arg(&rust).args(["rev-parse", "HEAD"]).output().ok();
    let head = head.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    // What is ignored, and the configuration, depend on the host.
    let head = format!("{head} on {}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let bless = std::env::var_os("EPITOME_UI_BLESS").is_some();
    let filter = std::env::var("EPITOME_UI_FILTER").unwrap_or_default();
    let alternatives: Vec<String> = match filter.strip_prefix('@') {
        Some(file) => std::fs::read_to_string(file).unwrap().lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect(),
        None => filter.split('|').map(str::to_string).collect(),
    };
    let keep = |p: &str| alternatives.iter().any(|a| p.contains(a.as_str()));

    let mut files = Vec::new();
    collect(&ui, &mut files);
    files.sort();
    let mut tests = Vec::new();
    // Every test that does not pass yet, with why: left out, or failed.
    let mut todo: BTreeMap<String, String> = BTreeMap::new();
    let mut left_out: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ignored = 0;
    // The files side by side (a file with a proc-macro crate builds it
    // here, which is most of the time of a run whose cache is cold), the
    // results taken in the files' order.
    let wanted: Vec<&PathBuf> = files.iter().filter(|f| keep(&f.to_string_lossy())).collect();
    let selected: Vec<Vec<(String, Selected)>> = {
        let next = AtomicUsize::new(0);
        let slots: Mutex<Vec<Option<Vec<(String, Selected)>>>> = Mutex::new((0..wanted.len()).map(|_| None).collect());
        // (Each file with a proc-macro crate builds its host here, at most
        // a gigabyte each: not a thread per core of a large machine.)
        let threads = std::env::var("EPITOME_UI_SELECT_THREADS")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()).min(12));
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&f) = wanted.get(i) else { break };
                        let found = select(&ui, f, want, false, Edition::E2015, &build_proc_macro);
                        slots.lock().unwrap()[i] = Some(found);
                    }
                });
            }
        });
        slots.into_inner().unwrap().into_iter().map(Option::unwrap).collect()
    };
    for found in selected {
        for (name, what) in found {
            match what {
                Selected::Run(t) => tests.push(t),
                Selected::Ignored => ignored += 1,
                Selected::LeftOut(why) => {
                    *left_out.entry(why).or_default() += 1;
                    // (The tests `check_pass_tests_are_accepted` leaves out are not listed twice.)
                    if want != Want::PassTypeck {
                        todo.insert(name, format!("left out: {why}"));
                    }
                }
            }
        }
    }
    let t = std::time::Instant::now();
    let batches = batches(&tests);
    // The batches side by side: each in a child of its own (see `Slot`).
    let next = AtomicUsize::new(0);
    let found = Mutex::new(vec![None; tests.len()]);
    std::thread::scope(|scope| {
        for _ in 0..jobs().min(batches.len()) {
            scope.spawn(|| {
                while let Some(batch) = batches.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let of: Vec<&Test> = batch.iter().map(|&i| &tests[i]).collect();
                    let mut out = Vec::new();
                    run_isolated(&library, &of, &mut out, want);
                    let mut found = found.lock().unwrap();
                    for (&i, v) in batch.iter().zip(out) {
                        found[i] = v;
                    }
                }
            });
        }
    });
    let verdicts = found.into_inner().unwrap();
    let elapsed = t.elapsed();

    let mut by_reason: BTreeMap<String, usize> = BTreeMap::new();
    for (t, v) in tests.iter().zip(&verdicts) {
        if let Some(why) = v {
            todo.insert(t.rel.clone(), why.clone());
            // The stage and its first words, to group alike failures.
            let key: String = why.split(" (").next().unwrap().split_whitespace().take(6).collect::<Vec<_>>().join(" ");
            *by_reason.entry(key).or_default() += 1;
        }
    }
    let failed = verdicts.iter().filter(|v| v.is_some()).count();
    eprintln!(
        "{} {} tests: {} pass, {failed} fail, {} left out ({ignored} not for this host), in {:.1} s",
        tests.len() + todo.len() - failed,
        want.name(),
        tests.len() - failed,
        todo.len() - failed,
        elapsed.as_secs_f64(),
    );
    eprintln!("left out: {left_out:?}");
    let mut reasons: Vec<_> = by_reason.into_iter().collect();
    reasons.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (why, n) in reasons.iter().take(30) {
        eprintln!("  {n:6} {why}");
    }

    if bless {
        assert!(filter.is_empty(), "EPITOME_UI_BLESS writes the whole list: unset EPITOME_UI_FILTER");
        if want == Want::PassTypeck && !list.is_empty() {
            // Only removing or rewording: a new false positive is a regression to fix.
            let was: std::collections::HashSet<&str> = list.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(": ")).map(|x| x.0).collect();
            let new: Vec<String> = todo.iter().filter(|(p, _)| !was.contains(p.as_str())).map(|(p, why)| format!("  {p}: {why}")).collect();
            assert!(new.is_empty(), "{} valid programs now get errors from type checking (fix them; bless does not add):\n{}", new.len(), new.join("\n"));
        }
        let mut out = format!(
            "# rust-lang/rust {head}\n\
             # The {} UI tests that do not pass yet, and why (tests/ui_check_pass.rs).\n",
            want.name()
        );
        for (p, why) in &todo {
            out.push_str(&format!("{p}: {why}\n"));
        }
        std::fs::write(&list_path, out).unwrap();
        eprintln!("wrote {}", list_path.display());
        return;
    }
    if pinned != head {
        // Which tests are ignored, and some reasons, depend on the host and
        // the checkout; what borrow checking rejects does not. A program that
        // builds and that it rejects is the one thing it must never do.
        let listed_rejects: Vec<&str> = list
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once(": "))
            .filter(|(_, why)| why.starts_with(REJECTS))
            .map(|(p, _)| p)
            .collect();
        let new_rejects: Vec<String> = todo
            .iter()
            .filter(|(p, why)| why.starts_with(REJECTS) && !listed_rejects.contains(&p.as_str()))
            .map(|(p, why)| format!("  {p}: {why}"))
            .collect();
        eprintln!("the list is for rust-lang/rust {pinned:?}, the checkout is {head:?}: only what borrow checking rejects is compared");
        assert!(new_rejects.is_empty(), "{} tests that build are rejected by borrow checking:\n{}", new_rejects.len(), new_rejects.join("\n"));
        return;
    }
    // Only the paths are compared: a test may fail for a new reason.
    let listed: BTreeMap<&str, &str> = list
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split_once(": ").unwrap_or((l, "")))
        .filter(|(p, _)| keep(&ui.join(p).to_string_lossy()))
        .collect();
    // Failing for a new reason is no change, but a crash (a panic, a stack
    // overflow, a hang) where there was none is.
    let crash = |why: &str| why.starts_with("crash") || why == "timed out";
    let now_fail: Vec<String> = todo
        .iter()
        .filter(|(p, why)| listed.get(p.as_str()).is_none_or(|was| crash(why) && !crash(was)))
        .map(|(p, why)| format!("  {p}: {why}"))
        .collect();
    let now_pass: Vec<&str> = listed.keys().copied().filter(|p| !todo.contains_key(*p)).collect();
    let mut problems = String::new();
    if !now_fail.is_empty() {
        problems += &format!("{} tests that passed now fail, or now crash:\n{}\n", now_fail.len(), now_fail.join("\n"));
    }
    if !now_pass.is_empty() {
        problems += &format!(
            "{} tests pass now (EPITOME_UI_BLESS=1 takes them off the list):\n  {}\n",
            now_pass.len(),
            now_pass.join("\n  ")
        );
    }
    assert!(problems.is_empty(), "{problems}");
}
