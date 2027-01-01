//! `epitome-rustc --batch LIST...`: see the options in `main.rs`. The parent
//! splits the tests among child processes (this program again, as
//! `--batch-child`), each of which loads `std` once for its share; a child
//! that crashes or hangs is run again in halves until the test at fault is
//! found.

use epitome_rustc::batch::{BatchOptions, Want, run_files};
use epitome_rustc::lexer::Edition;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::Mutex;

/// Whether `args` ask for a batch (or are a batch child).
pub fn wanted(args: &[String]) -> bool {
    args.iter().any(|a| a == "--batch" || a == "--batch-child")
}

pub fn main(args: Vec<String>) -> ExitCode {
    let (mut typeck, mut borrowck, mut verbose, mut expect, mut check_pass) = (false, false, false, false, false);
    let mut check_pass_typeck = false;
    // (rustc's tests are 2015 unless they say otherwise.)
    let mut edition = Edition::E2015;
    let mut jobs: Option<usize> = None;
    let mut timeout = 60u64;
    let mut child: Option<(String, String)> = None;
    let mut inputs: Vec<String> = Vec::new();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--batch" | "--std" => {}
            "--typeck" => typeck = true,
            "--borrowck" => borrowck = true,
            "--check-pass" => check_pass = true,
            // The check-pass tests, for what type checking reports (`Want::PassTypeck`).
            "--check-pass-typeck" => check_pass_typeck = true,
            "--verbose" | "-v" => verbose = true,
            "--expect" => expect = true,
            "--edition" => edition = it.next().and_then(|e| Edition::parse(&e)).unwrap_or(edition),
            // The new trait solver is asked beside the old one, its disagreements logged (`solve::diff`).
            "--solver-diff" => {
                if let Some(f) = it.next() {
                    // (Before any thread: the children inherit it.)
                    unsafe { std::env::set_var("EPITOME_SOLVER_DIFF", f) };
                }
            }
            "--jobs" => jobs = it.next().and_then(|n| n.parse().ok()),
            "--timeout" => timeout = it.next().and_then(|n| n.parse().ok()).unwrap_or(timeout),
            "--batch-child" => {
                let (list, out) = (it.next().unwrap_or_default(), it.next().unwrap_or_default());
                child = Some((list, out));
            }
            _ if a.starts_with("--edition=") => edition = Edition::parse(&a["--edition=".len()..]).unwrap_or(edition),
            _ if a.starts_with("--") => {
                eprintln!("error: unknown option {a} with --batch");
                return ExitCode::FAILURE;
            }
            _ => inputs.push(a),
        }
    }
    let want = if check_pass_typeck { Want::PassTypeck } else if check_pass { Want::Pass } else if borrowck && !typeck { Want::Borrowck } else { Want::Typeck };
    let o = BatchOptions { want, borrowck: borrowck && typeck, edition, expect, verbose };
    let library = std::env::var_os("EPITOME_RUST_LIBRARY")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("EPITOME_RUST").map(|r| PathBuf::from(r).join("library")).filter(|l| l.join("std/src/lib.rs").exists()))
        .or_else(epitome_rustc::sysroot::rust_src);
    let Some(library) = library else {
        eprintln!("error: no rust-src: `rustup component add rust-src` (or set EPITOME_RUST)");
        return ExitCode::FAILURE;
    };
    if let Some((list, out)) = child {
        let specs: Vec<String> = std::fs::read_to_string(list).unwrap_or_default().lines().map(str::to_string).collect();
        // A compiler's stack: deep expressions recurse deeply.
        let lines = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(move || run_files(&library, &specs, &o))
            .unwrap()
            .join()
            .unwrap();
        // One record a line: a result's own lines are joined with U+001F.
        let text: String = lines.iter().map(|l| l.replace('\n', "\x1f") + "\n").collect();
        std::fs::write(out, text).unwrap();
        epitome_rustc::solve::diff::finish();
        return ExitCode::SUCCESS;
    }
    // The list: files of paths, `-` for stdin, or test files themselves.
    let mut specs: Vec<String> = Vec::new();
    for i in inputs {
        let is_test = i.split('#').next().is_some_and(|p| p.ends_with(".rs"));
        let text = if i == "-" {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut s);
            s
        } else if is_test {
            specs.push(i);
            continue;
        } else {
            match std::fs::read_to_string(&i) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: cannot read {i}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        };
        specs.extend(text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_string));
    }
    if specs.is_empty() {
        eprintln!("usage: epitome-rustc --batch LIST|FILE.rs... [--std] [--typeck|--borrowck|--check-pass|--check-pass-typeck] [--edition N] [--expect] [--verbose] [--jobs N]");
        return ExitCode::FAILURE;
    }
    let jobs = jobs.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get() / 4)).max(1);
    let exe = std::env::current_exe().unwrap();
    let flags = child_flags(&o, want);
    // Contiguous shares, one per job, side by side; results in order.
    let share = specs.len().div_ceil(jobs);
    let chunks: Vec<&[String]> = specs.chunks(share.max(1)).collect();
    let results: Mutex<Vec<Vec<String>>> = Mutex::new(vec![Vec::new(); chunks.len()]);
    std::thread::scope(|s| {
        for (k, chunk) in chunks.iter().enumerate() {
            let (results, exe, flags) = (&results, &exe, &flags);
            s.spawn(move || {
                let mut out = Vec::new();
                run_isolated(exe, flags, chunk, timeout, &mut out, &format!("{}_{k}", std::process::id()));
                results.lock().unwrap()[k] = out;
            });
        }
    });
    let mut failed = false;
    for line in results.into_inner().unwrap().into_iter().flatten() {
        let text = line.replace('\x1f', "\n");
        failed |= text.contains(": CRASH") || text.contains(": TIMEOUT");
        println!("{text}");
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// The flags a child gets.
fn child_flags(o: &BatchOptions, want: Want) -> Vec<String> {
    let mut f = Vec::new();
    f.push(match want { Want::Pass => "--check-pass", Want::PassTypeck => "--check-pass-typeck", Want::Borrowck => "--borrowck", _ => "--typeck" }.into());
    if o.borrowck {
        f.push("--borrowck".into());
    }
    if o.expect {
        f.push("--expect".into());
    }
    if o.verbose {
        f.push("--verbose".into());
    }
    f.push(format!("--edition={}", match o.edition {
        Edition::E2015 => "2015",
        Edition::E2018 => "2018",
        Edition::E2021 => "2021",
        Edition::E2024 => "2024",
    }));
    f
}

/// Runs `specs` in a child; if it fails, in halves, until the one at fault
/// is found (`CRASH` or `TIMEOUT`).
fn run_isolated(exe: &std::path::Path, flags: &[String], specs: &[String], timeout: u64, out: &mut Vec<String>, tag: &str) {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir();
    let (list, results) = (dir.join(format!("epitome_batch_{tag}_{n}.list")), dir.join(format!("epitome_batch_{tag}_{n}.results")));
    std::fs::write(&list, specs.join("\n")).unwrap();
    let _ = std::fs::remove_file(&results);
    let mut child = Command::new(exe)
        .arg("--batch-child")
        .arg(&list)
        .arg(&results)
        .args(flags)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut stderr, &mut s);
        s
    });
    let limit = std::time::Duration::from_secs(timeout) + std::time::Duration::from_millis(200) * specs.len() as u32;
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
    let text = std::fs::read_to_string(&results).unwrap_or_default();
    let _ = (std::fs::remove_file(&list), std::fs::remove_file(&results));
    if status.is_some_and(|s| s.success()) && !text.is_empty() {
        out.extend(text.lines().map(str::to_string));
        return;
    }
    if specs.len() == 1 {
        let why = match status {
            None => "TIMEOUT".to_string(),
            Some(_) if stderr.contains("overflowed its stack") => "CRASH (stack overflow)".to_string(),
            Some(s) => {
                let mut it = stderr.lines().skip_while(|l| !l.contains("panicked at"));
                let at = it.next().and_then(|l| l.split("panicked at ").nth(1)).unwrap_or("").trim_end_matches(':');
                let at = at.rsplit('/').next().unwrap_or(at);
                match it.next() {
                    Some(m) => format!("CRASH (panic: {m} at {at})"),
                    None => format!("CRASH ({s})"),
                }
            }
        };
        out.push(format!("{}: {why}", specs[0]));
        return;
    }
    let (a, b) = specs.split_at(specs.len() / 2);
    run_isolated(exe, flags, a, timeout, out, tag);
    run_isolated(exe, flags, b, timeout, out, tag);
}
