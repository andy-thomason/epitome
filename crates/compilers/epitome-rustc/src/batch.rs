//! Type checking (and borrow checking) many test files in one session: the
//! machinery of `tests/ui_check_pass.rs` and of `epitome-rustc --batch`.
//!
//! A [`Test`] is a file with its `//@` directives read (edition, `--cfg`,
//! revisions, auxiliary crates); [`check`] loads `core`, `alloc` and `std`
//! once and every test (and auxiliary crate) as a crate of one session, and
//! gives the diagnostics of each. Tests see only the standard crates and
//! their own auxiliary crates.

use crate::cfg::CfgSet;
use crate::error::Code;
use crate::lexer::Edition;
use crate::session::{CrateRoot, Options, Session};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Builds a proc-macro crate (path, name, edition) and gives the library to
/// load it from.
/// Builds a proc-macro crate (path, name, edition) that may use the
/// library crates given (name, path, edition).
pub type PmBuilder<'a> = &'a dyn Fn(&Path, &str, Edition, &[(String, PathBuf, Edition)]) -> Result<PathBuf, &'static str>;

/// A test to run: its path under `tests/ui` (with `#revision` for one
/// revision of a test with several), the edition it asks for, the
/// options it sets with `--cfg` (`name` or `name="value"`; and
/// `rustc:flag` for a flag that changes the configuration, such as
/// `--target` or `-C panic=abort`), and its
/// auxiliary crates: those it uses itself (`deps`) and all those they
/// need (`aux`).
pub struct Test {
    pub rel: String,
    pub path: PathBuf,
    pub edition: Edition,
    pub cfg: Vec<String>,
    pub deps: Vec<String>,
    pub aux: Vec<Aux>,
    /// The proc-macro crates it uses: names and libraries built by rustc.
    pub pm: Vec<(String, PathBuf)>,
    /// It or one of its auxiliary crates defines lang items, which are
    /// the whole session's: it runs in a session of its own.
    pub alone: bool,
}

/// An auxiliary crate (`//@ aux-build`, `//@ aux-crate`): its name, file,
/// edition, `--cfg` options and the auxiliary crates it uses.
#[derive(Clone, PartialEq)]
pub struct Aux {
    pub name: String,
    pub path: PathBuf,
    pub edition: Edition,
    pub cfg: Vec<String>,
    pub deps: Vec<String>,
    /// The proc-macro crates it uses.
    pub pm: Vec<(String, PathBuf)>,
    /// It defines lang items (`#![no_core]` crates such as `minicore`).
    pub lang: bool,
}


/// What the tests are for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Want {
    /// `check-pass`: accepted.
    Pass,
    /// Tests that expect borrow-checking errors: found exactly.
    Borrowck,
    /// Tests that expect type-checking errors: the same set of codes (the lines and
    /// the number of repeats too when `EPITOME_UI_STRICT_LINES` is set).
    Typeck,
    /// Tests with `#[rustc_dump_variances]`: the variances printed are
    /// rustc's.
    Variance,
    /// `check-pass` tests again (the same selection as `Pass`), but for what
    /// type checking reports (the diagnostics of `Typeck`): none may be.
    PassTypeck,
}

impl Want {
    pub fn from_env() -> Want {
        match std::env::var("EPITOME_UI_WANT").as_deref() {
            Ok("borrowck") => Want::Borrowck,
            Ok("variance") => Want::Variance,
            Ok("typeck") => Want::Typeck,
            Ok("check-pass-typeck") => Want::PassTypeck,
            _ => Want::Pass,
        }
    }

    /// The error codes of the tests it is for.
    pub fn codes(self) -> &'static [Code] {
        match self {
            Want::Borrowck => crate::borrowck::CODES,
            Want::Typeck => crate::typeck::CODES,
            Want::Pass | Want::Variance | Want::PassTypeck => &[],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Want::Pass => "check-pass",
            Want::Borrowck => "borrowck",
            Want::Variance => "variance",
            Want::Typeck => "typeck",
            Want::PassTypeck => "check-pass-typeck",
        }
    }
}

/// The variances a test expects, from its `.stderr`: each as (line, text),
/// for `error: ['a: +, T: o]` lines. `None` if it prints none.
pub fn expected_variances(path: &Path, rev: Option<&str>) -> Option<Vec<(usize, String)>> {
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let stderr = match rev {
        Some(r) => path.with_file_name(format!("{stem}.{r}.stderr")),
        None => path.with_extension("stderr"),
    };
    // (A test with a `.stderr` for each pointer width has this one's.)
    let stderr = if stderr.exists() { stderr } else { path.with_file_name(format!("{stem}.64bit.stderr")) };
    let text = std::fs::read_to_string(stderr).ok()?;
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("error: ") {
            pending = (rest.starts_with('[') && rest.ends_with(']')).then(|| rest.to_string());
        } else if let Some(at) = line.trim_start().strip_prefix("--> ")
            && let Some(t) = pending.take()
        {
            let mut f = at.rsplitn(3, ':');
            let (_col, line_no) = (f.next()?, f.next()?);
            out.push((line_no.parse().ok()?, t));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The errors a test expects, from its `.stderr` (the revision's, if it has
/// one): each as (error code, line). `None` unless it expects errors and
/// all of them have one of `codes` and are in the test's own file.
pub fn expected_errors(path: &Path, rev: Option<&str>, codes: &[Code]) -> Option<Vec<(String, usize)>> {
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let name = path.file_name()?.to_string_lossy().into_owned();
    let stderr = match rev {
        Some(r) => path.with_file_name(format!("{stem}.{r}.stderr")),
        None => path.with_extension("stderr"),
    };
    let text = std::fs::read_to_string(stderr).ok()?;
    let mut out = Vec::new();
    // The code of the error whose `-->` line is next.
    let mut pending: Option<String> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("error[") {
            pending = Some(rest.split(']').next()?.to_string());
        } else if line.starts_with("error") {
            // An error with no code: not a borrow-checking one, except the
            // closing count.
            if !line.starts_with("error: aborting due to") && !line.starts_with("error: could not compile") {
                return None;
            }
            pending = None;
        } else if line.starts_with("warning") {
            pending = None;
        } else if let Some(at) = line.trim_start().strip_prefix("--> ")
            && let Some(code) = pending.take()
        {
            // `$DIR/name.rs:LINE:COL`: in this test's own file.
            let mut f = at.rsplitn(3, ':');
            let (_col, line_no, file) = (f.next()?, f.next()?, f.next()?);
            if file.rsplit('/').next()? != name {
                return None;
            }
            out.push((code, line_no.parse().ok()?));
        }
    }
    (!out.is_empty() && out.iter().all(|(c, _)| Code::parse(c).is_some_and(|c| codes.contains(&c)))).then_some(out)
}


pub const STD: [&str; 4] = ["core", "alloc", "std", "proc_macro"];

/// Prints how long each stage of a child takes and how many cores it kept
/// busy (`EPITOME_UI_PROFILE=file`, appended to): the process's CPU time over wall time.
pub struct Profile {
    on: bool,
    wall: std::time::Instant,
    cpu: f64,
}

impl Profile {
    pub fn new() -> Profile {
        Profile { on: std::env::var_os("EPITOME_UI_PROFILE").is_some(), wall: std::time::Instant::now(), cpu: cpu_seconds() }
    }

    pub fn lap(&mut self, stage: &str) {
        if !self.on {
            return;
        }
        let (w, c) = (self.wall.elapsed().as_secs_f64(), cpu_seconds());
        let busy = if w > 0.0 { (c - self.cpu) / w } else { 0.0 };
        let line = format!("{stage:<14} {w:8.2} s  {:8.2} cpu s  {busy:5.1} cores busy\n", c - self.cpu);
        if let Some(path) = std::env::var_os("EPITOME_UI_PROFILE") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = f.write_all(line.as_bytes());
            }
        }
        self.wall = std::time::Instant::now();
        self.cpu = c;
    }
}

/// This process's user and system CPU time (all threads), in seconds.
pub fn cpu_seconds() -> f64 {
    let Ok(text) = std::fs::read_to_string("/proc/self/stat") else { return 0.0 };
    // After the `(name)`: fields 14 and 15 of the line are user and system ticks.
    let rest = text.rsplit_once(')').map_or("", |(_, r)| r);
    let f: Vec<&str> = rest.split_whitespace().collect();
    let ticks = |i: usize| f.get(i).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    (ticks(11) + ticks(12)) / 100.0
}

pub fn year(e: Edition) -> &'static str {
    match e {
        Edition::E2015 => "2015",
        Edition::E2018 => "2018",
        Edition::E2021 => "2021",
        Edition::E2024 => "2024",
    }
}

/// What a `check-pass` test (or one revision of one) needs.
pub enum Selected {
    /// Not run on this host (`ignore-*`, `only-*`): neither run nor listed.
    Ignored,
    LeftOut(&'static str),
    Run(Test),
}

/// The modes compiletest knows; a test is in one.
pub const MODES: [&str; 6] = ["check-pass", "build-pass", "run-pass", "check-fail", "build-fail", "run-fail"];

/// The `check-pass` tests of a file, by name (the path, or `path#rev` for
/// each revision), with what each needs. A directive `//@[a,b] name`
/// applies to revisions `a` and `b` only; each revision is compiled with
/// `--cfg rev` as well as its own flags.
pub fn select(ui: &Path, path: &Path, want: Want, all_modes: bool, edition: Edition, build: PmBuilder) -> Vec<(String, Selected)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    // Each directive: the revisions it is for (all if `None`), its name
    // and its value.
    let mut directives: Vec<(Option<Vec<&str>>, &str, &str)> = Vec::new();
    for line in text.lines() {
        let Some(d) = line.trim_start().strip_prefix("//@") else { continue };
        let mut d = d.trim();
        let mut revs = None;
        if let Some(rest) = d.strip_prefix('[') {
            let Some((r, rest)) = rest.split_once(']') else { continue };
            revs = Some(r.split(',').map(str::trim).collect());
            d = rest.trim();
        }
        let (name, value) = match d.split_once(':') {
            Some((n, v)) => (n.trim(), v.trim()),
            None => (d, ""),
        };
        directives.push((revs, name, value));
    }
    let rel = path.strip_prefix(ui).unwrap_or(path).to_string_lossy().into_owned();
    let revisions: Vec<&str> = directives
        .iter()
        .filter(|d| d.0.is_none() && d.1 == "revisions")
        .flat_map(|d| d.2.split([' ', ',']).filter(|r| !r.is_empty()))
        .collect();
    if revisions.is_empty() {
        let all: Vec<(&str, &str)> = directives.iter().map(|d| (d.1, d.2)).collect();
        return select_one(path, rel, &all, None, want, all_modes, edition, build).into_iter().collect();
    }
    revisions
        .iter()
        .filter_map(|&rev| {
            // The file's directives, then the revision's (which come
            // after, so that its mode wins).
            let mut mine: Vec<(&str, &str)> = directives.iter().filter(|d| d.0.is_none()).map(|d| (d.1, d.2)).collect();
            mine.extend(
                directives.iter().filter(|d| d.0.as_ref().is_some_and(|r| r.contains(&rev))).map(|d| (d.1, d.2)),
            );
            select_one(path, format!("{rel}#{rev}"), &mine, Some(rev), want, all_modes, edition, build)
        })
        .collect()
}

/// What one test (or revision) whose directives are `directives` needs;
/// `None` if it is not a `check-pass` test.
pub fn select_one(path: &Path, name: String, directives: &[(&str, &str)], rev: Option<&str>, want: Want, all_modes: bool, default_edition: Edition, build: PmBuilder) -> Option<(String, Selected)> {
    let mode = directives.iter().rev().find(|d| MODES.contains(&d.0)).map(|d| d.0);
    if !all_modes { match want {
        Want::Pass | Want::PassTypeck => {
            if mode != Some("check-pass") {
                return None;
            }
        }
        // No mode is a test of errors; so are `check-fail` and `build-fail`.
        Want::Borrowck | Want::Typeck => {
            if !matches!(mode, None | Some("check-fail") | Some("build-fail")) || expected_errors(path, rev, want.codes()).is_none() {
                return None;
            }
        }
        Want::Variance => {
            if expected_variances(path, rev).is_none() || !std::fs::read_to_string(path).is_ok_and(|t| t.contains("rustc_dump_variances")) {
                return None;
            }
        }
    }
    }
    let mut ignored = false;
    // The first reason the test cannot run here.
    let mut left_out: Option<&'static str> = None;
    let mut edition = default_edition;
    let mut cfg: Vec<String> = rev.map(str::to_string).into_iter().collect();
    // Auxiliary crates, as (name, file).
    // Auxiliary crates: name, file, and whether `//@ proc-macro` made it one.
    let mut aux_files: Vec<(String, String, bool)> = Vec::new();
    // Crates given `--extern noprelude:name`: not in the extern prelude.
    let mut noprelude: Vec<String> = Vec::new();
    for &(name, value) in directives {
        match name {
            "aux-build" | "aux-crate" | "proc-macro" => match aux_spec(name, value) {
                Some((n, f)) => {
                    if name == "aux-crate"
                        && let Some((opts, _)) = value.split_once('=')
                        && opts.split([':', ',']).any(|o| o.trim() == "noprelude")
                    {
                        noprelude.push(n.clone());
                    }
                    // `#![crate_name = "Vec"]` names an `aux-build` crate.
                    let n = match name {
                        "aux-build" => crate_name_attr(&path.parent().unwrap().join("auxiliary").join(&f)).unwrap_or(n),
                        _ => n,
                    };
                    aux_files.push((n, f, name == "proc-macro"))
                }
                None => _ = left_out.get_or_insert("auxiliary crates"),
            },
            // `tests/auxiliary/minicore.rs`, a `core` of lang items.
            "add-minicore" => {
                let tests = path.ancestors().find(|a| a.file_name().is_some_and(|n| n == "ui")).and_then(Path::parent);
                let minicore = tests.map(|t| t.join("auxiliary/minicore.rs"));
                aux_files.push(("minicore".into(), minicore.map_or(String::new(), |m| m.display().to_string()), false));
            }
            "aux-bin" | "aux-codegen-backend" => _ = left_out.get_or_insert("auxiliary binaries"),
            "edition" => {
                // `2021`, or a range `2018..` / `2015..2021`: its start;
                // `future`, the latest.
                let start: String = value.chars().take_while(char::is_ascii_digit).collect();
                match Edition::parse(&start) {
                    Some(e) => edition = e,
                    None if value == "future" => edition = Edition::E2024,
                    None => _ = left_out.get_or_insert("edition"),
                }
            }
            "compile-flags" => {
                let mut flags = value.split_whitespace();
                while let Some(f) = flags.next() {
                    // `--flag value` or `--flag=value`.
                    let mut arg = |prefix: &str| {
                        let v = f.strip_prefix(prefix)?;
                        Some(
                            if v.is_empty() { flags.next().unwrap_or("") } else { v.trim_start_matches('=') }
                                .to_string(),
                        )
                    };
                    if let Some(e) = arg("--edition") {
                        match Edition::parse(&e) {
                            Some(e) => edition = e,
                            None => _ = left_out.get_or_insert("edition"),
                        }
                    } else if let Some(c) = arg("--cfg") {
                        cfg.push(c.trim_matches('\'').to_string());
                    } else if f == "--test" {
                        // The test harness's `main` is not looked at here.
                        cfg.push("test".into());
                    } else if let Some(e) = arg("--extern") {
                        // A test's auxiliary crates are its deps already;
                        // a name without a crate is not looked for.
                        let _ = e;
                    } else if let Some(a) = arg("-Zcrate-attr") {
                        // `#![feature(..)]`, `#![crate_type = ".."]` change
                        // nothing here; `#![cfg(..)]` could remove the crate.
                        if a.contains("cfg(") {
                            left_out.get_or_insert("flags that change the crate");
                        }
                    } else if let Some(t) = arg("--target") {
                        if t.ends_with(".json") {
                            left_out.get_or_insert("a target rustc does not know");
                        }
                        cfg.push(format!("rustc:--target={t}"));
                    } else if f == "-O" {
                        cfg.push("rustc:-O".into());
                    } else if let Some(c) = arg("-C") {
                        cfg.push(format!("rustc:-C{c}"));
                    } else if let Some(z) = arg("-Z") {
                        cfg.push(format!("rustc:-Z{z}"));
                    } else if f.starts_with("--crate-type")
                        && (f.contains("proc-macro") || flags.clone().next() == Some("proc-macro"))
                    {
                        left_out.get_or_insert("proc-macro crate");
                    }
                }
            }
            // Enzyme (`-Zautodiff`) is not in a rustc built without it.
            "needs-enzyme" => ignored = true,
            _ => {
                if let Some(x) = name.strip_prefix("ignore-") {
                    ignored |= x == "test" || host_is(x);
                } else if let Some(x) = name.strip_prefix("only-") {
                    ignored |= !host_is(x);
                }
            }
        }
    }
    // Flags that change the configuration (`--target`, `-C`, `-Z`) are
    // given to `rustc --print cfg`. If rustc does not take them, the test
    // is left out if one names a target, and the host's configuration is
    // used if not.
    // `known-bug`: rustc only requires that the test fails; its `.stderr`
    // records a bug, not what a correct compiler says.
    if !all_modes && matches!(want, Want::Typeck | Want::Borrowck) && directives.iter().any(|d| d.0 == "known-bug") {
        ignored = true;
    }
    if cfg.iter().any(|c| c.starts_with("rustc:")) && rustc_cfg(&cfg).is_none() {
        if cfg.iter().any(|c| c.starts_with("rustc:--target=")) {
            left_out.get_or_insert("a target rustc does not know");
        }
        // A sanitizer this host does not have (`needs-sanitizer-leak`).
        if cfg.iter().any(|c| c.starts_with("rustc:-Zsanitizer")) {
            ignored = true;
        }
        cfg.retain(|c| !c.starts_with("rustc:"));
    }
    // (`--extern name` as well puts it back.)
    for &(name, value) in directives {
        if name == "compile-flags" {
            let words: Vec<&str> = value.split_whitespace().collect();
            for w in words.windows(2).filter(|w| w[0] == "--extern") {
                let n = w[1].split('=').next().unwrap_or("").rsplit(':').next().unwrap_or("");
                if !w[1].split('=').next().is_some_and(|o| o.contains("noprelude")) {
                    noprelude.retain(|x| x != n);
                }
            }
        }
    }
    let aux_dir = path.parent().unwrap().join("auxiliary");
    let mut aux = Vec::new();
    let mut pm = Vec::new();
    if left_out.is_none() {
        match aux_crates(&aux_dir, &aux_files, &base_cfg(rev, &cfg), &mut aux, 0, build) {
            Ok(p) => pm = p,
            Err(why) => left_out = Some(why),
        }
    }
    let what = if ignored {
        Selected::Ignored
    } else if let Some(why) = left_out {
        Selected::LeftOut(why)
    } else {
        let deps =
            aux_files.into_iter().filter(|a| !pm.iter().any(|p: &(String, PathBuf)| p.0 == a.0) && !noprelude.contains(&a.0)).map(|a| a.0).collect();
        let lang = std::fs::read_to_string(path).is_ok_and(|t| defines_lang_items(&t));
        let alone = lang || aux.iter().any(|a| a.lang);
        Selected::Run(Test { rel: name.clone(), path: path.to_path_buf(), edition, cfg, deps, aux, pm, alone })
    };
    Some((name, what))
}

/// Whether a crate's source defines lang items.
pub fn defines_lang_items(text: &str) -> bool {
    text.contains("#[lang =") || text.contains("#[lang=")
}

/// What a test's auxiliary crates are built with: its revision's `--cfg`
/// and its target.
pub fn base_cfg(rev: Option<&str>, cfg: &[String]) -> Vec<String> {
    let mut base: Vec<String> = rev.map(str::to_string).into_iter().collect();
    base.extend(cfg.iter().filter(|c| c.starts_with("rustc:--target=")).cloned());
    base
}

/// `rustc --print cfg` with the flags among `options` (`rustc:flag`; run
/// once for each set), or `None` if rustc does not take them.
pub fn rustc_cfg(options: &[String]) -> Option<String> {
    static CACHE: std::sync::Mutex<BTreeMap<Vec<String>, Option<String>>> = std::sync::Mutex::new(BTreeMap::new());
    let flags: Vec<String> = options.iter().filter_map(|c| c.strip_prefix("rustc:")).map(str::to_string).collect();
    let mut cache = CACHE.lock().unwrap();
    cache
        .entry(flags.clone())
        .or_insert_with(|| {
            let out = Command::new("rustc")
                .args(["--print", "cfg", "-Zunstable-options"])
                .args(&flags)
                .env("RUSTC_BOOTSTRAP", "1")
                .output()
                .ok()?;
            out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
        })
        .clone()
}

/// The name and file of `//@ aux-build: file.rs` (the file's name, with
/// `-` as `_`) or `//@ aux-crate: [options:]name=file.rs`.
pub fn aux_spec(directive: &str, value: &str) -> Option<(String, String)> {
    if directive == "aux-crate" {
        let (name, file) = value.split_once('=')?;
        // Options before a single `:` (`noprelude:name`); a namespaced
        // crate's name has `::` in it (`my_api::utils`).
        let mut name = name.trim();
        while let Some(i) = name.find(':') {
            if name[i + 1..].starts_with(':') {
                break;
            }
            name = &name[i + 1..];
        }
        return Some((name.to_string(), file.trim().to_string()));
    }
    let file = value.trim();
    let stem = Path::new(file).file_stem()?.to_string_lossy().replace('-', "_");
    Some((stem, file.to_string()))
}

/// The name a crate gives itself, `#![crate_name = "name"]`.
pub fn crate_name_attr(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let rest = text.split("#![crate_name").nth(1)?;
    let value = rest.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    Some(value.split('"').next()?.to_string())
}

/// Adds the auxiliary crates `files` (from `dir`) to `out`, with those
/// they use in turn, each once, and gives the proc-macro crates among
/// `files`, built by rustc. A crate name used for two different crates
/// leaves the test out.
pub fn aux_crates(
    dir: &Path,
    files: &[(String, String, bool)],
    base: &[String],
    out: &mut Vec<Aux>,
    depth: usize,
    build: PmBuilder,
) -> Result<Vec<(String, PathBuf)>, &'static str> {
    if depth > 8 {
        return Err("auxiliary crates");
    }
    let mut pm = Vec::new();
    // (The macro crates made so far, by source: a later one may call their macros.)
    let mut pm_srcs: Vec<(String, PathBuf, Edition)> = Vec::new();
    for (name, file, proc_macro) in files {
        let path = dir.join(file);
        let text = std::fs::read_to_string(&path).map_err(|_| "auxiliary crates")?;
        let mut edition = Edition::E2015;
        let mut cfg: Vec<String> = base.to_vec();
        let mut nested = Vec::new();
        let mut is_pm = *proc_macro || text.contains("crate_type = \"proc-macro\"");
        for line in text.lines() {
            let Some(d) = line.trim_start().strip_prefix("//@") else { continue };
            let (n, v) = d.split_once(':').map_or((d.trim(), ""), |(n, v)| (n.trim(), v.trim()));
            match n {
                "edition" => {
                    let start: String = v.chars().take_while(char::is_ascii_digit).collect();
                    edition = Edition::parse(&start).ok_or("edition")?;
                }
                "aux-build" | "aux-crate" | "proc-macro" => {
                    let (nn, nf) = aux_spec(n, v).ok_or("auxiliary crates")?;
                    let nn = if n == "aux-build" { crate_name_attr(&dir.join(&nf)).unwrap_or(nn) } else { nn };
                    nested.push((nn, nf, n == "proc-macro"));
                }
                "compile-flags" => {
                    let mut flags = v.split_whitespace();
                    while let Some(f) = flags.next() {
                        if f == "--cfg" {
                            cfg.extend(flags.next().map(|c| c.trim_matches('\'').to_string()));
                        } else if let Some(c) = f.strip_prefix("--cfg=") {
                            cfg.push(c.trim_matches('\'').to_string());
                        } else if f == "--edition" {
                            edition = flags.next().and_then(Edition::parse).ok_or("edition")?;
                        } else if let Some(e) = f.strip_prefix("--edition=") {
                            edition = Edition::parse(e).ok_or("edition")?;
                        } else if f.contains("proc-macro") {
                            is_pm = true;
                        }
                    }
                }
                _ => {}
            }
        }
        if is_pm {
            // Built for the host by rustc, and run by its proc-macro server.
            if !nested.is_empty() {
                return Err("proc-macro crates with auxiliary crates");
            }
            let mut libs: Vec<(String, PathBuf, Edition)> = out.iter().filter(|a| !a.lang).map(|a| (a.name.clone(), a.path.clone(), a.edition)).collect();
            libs.extend(pm_srcs.iter().cloned());
            pm.push((name.clone(), build(&path, name, edition, &libs)?));
            pm_srcs.push((name.clone(), path.clone(), edition));
            continue;
        }
        let nested_pm = aux_crates(dir, &nested, base, out, depth + 1, build)?;
        let deps = nested.into_iter().filter(|n| !nested_pm.iter().any(|p| p.0 == n.0)).map(|n| n.0).collect();
        let a = Aux { name: name.clone(), path, edition, cfg, deps, pm: nested_pm, lang: defines_lang_items(&text) };
        match out.iter().find(|x| x.name == a.name) {
            Some(x) if *x != a => return Err("auxiliary crates with the same name"),
            Some(_) => {}
            None => out.push(a),
        }
    }
    Ok(pm)
}


/// Whether proc-macro crates are built by Epitome itself, into hosts (the
/// default), in place of rustc and the toolchain's server
/// (`EPITOME_UI_HOSTS=server`).
pub fn use_hosts() -> bool {
    !std::env::var_os("EPITOME_UI_HOSTS").is_some_and(|v| v == "server" || v == "0")
}

/// Whether those hosts are executables (`EPITOME_UI_HOSTS=exe`), not code
/// loaded into the test (the default).
pub fn exe_hosts() -> bool {
    std::env::var_os("EPITOME_UI_HOSTS").is_some_and(|v| v == "exe")
}

/// The proc-macro crates loaded into this process, by `path#edition` (the
/// library a crate is given as; a child process builds its own, from the
/// cache the parent filled).
pub static JITS: std::sync::Mutex<BTreeMap<PathBuf, std::sync::Arc<crate::jit::JitHost>>> = std::sync::Mutex::new(BTreeMap::new());

/// Whether `ignore-x` / `only-x` names this host.
pub fn host_is(x: &str) -> bool {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    x == os
        || x == arch
        || x == std::env::consts::FAMILY
        || (x == "apple" && matches!(os, "macos" | "ios"))
        || (x == "64bit" && cfg!(target_pointer_width = "64"))
        || (x == "32bit" && cfg!(target_pointer_width = "32"))
        || (x == "gnu" && cfg!(target_env = "gnu"))
        || (x == "msvc" && cfg!(target_env = "msvc"))
        || (x == "musl" && cfg!(target_env = "musl"))
        || (x == "osx" && os == "macos")
        || (x == "arm64" && arch == "aarch64")
        || x.strip_suffix("-unknown-linux-gnu").is_some_and(|a| a == arch && os == "linux")
        || x.strip_suffix("-apple-darwin")
            .is_some_and(|a| (a == arch || (a == "arm64" && arch == "aarch64")) && os == "macos")
}


/// A crate's configuration: the host's, or with rustc flags among the
/// options (`rustc:--target=x`, `rustc:-Cpanic=abort`) what `rustc --print
/// cfg` gives with them, with `--cfg` options added.
pub fn cfg_with(options: &[String]) -> Option<CfgSet> {
    if options.is_empty() {
        return None;
    }
    let printed = options.iter().any(|c| c.starts_with("rustc:")).then(|| rustc_cfg(options)).flatten();
    let mut cfg = match printed {
        Some(text) => CfgSet::from_print_cfg(&text),
        None => CfgSet::host(),
    };
    // (`-Zpolonius` but not `=off`: the borrow checker is the permissive one.)
    if options.iter().any(|c| c.strip_prefix("rustc:-Zpolonius").is_some_and(|v| v != "=off")) {
        cfg.set("epitome_polonius");
    }
    // (`-Zpolonius=next`, the alpha: the region solver's location-sensitive mode.)
    if options.iter().any(|c| c == "rustc:-Zpolonius=next") {
        cfg.set("epitome_polonius_alpha");
    }
    // (`-Znext-solver`: an `impl Trait` the body defines is its hidden type there.)
    if options.iter().any(|c| c.strip_prefix("rustc:-Znext-solver").is_some_and(|v| v != "=no")) {
        cfg.set("epitome_next_solver");
    }
    // (`-Zunleash-the-miri-inside-of-you`: constants may do what only a run may.)
    if options.iter().any(|c| c.starts_with("rustc:-Zunleash-the-miri-inside-of-you")) {
        cfg.set("epitome_unleash");
    }
    if options.iter().any(|c| c.starts_with("rustc:-Zextra-const-ub-checks")) {
        cfg.set("epitome_extra_const_ub");
    }
    for c in options.iter().filter(|c| !c.starts_with("rustc:")) {
        // `--cfg r#false` sets `false`.
        let c = c.strip_prefix("r#").unwrap_or(c);
        match c.split_once('=') {
            Some((n, v)) => cfg.set_value(n, v.trim_matches('"')),
            None => cfg.set(c),
        };
    }
    Some(cfg)
}

/// A crate that may use the standard crates and `deps`.
pub fn crate_root(
    name: String,
    path: &Path,
    edition: Edition,
    cfg: &[String],
    deps: &[String],
    pm: &[(String, PathBuf)],
) -> CrateRoot {
    let mut all: Vec<String> = STD.map(String::from).to_vec();
    all.extend(deps.iter().cloned());
    let mut root = CrateRoot::new(name, path).edition(edition).deps(all);
    for (n, lib) in pm {
        root = root.proc_macro(n.clone(), lib.clone());
    }
    match cfg_with(cfg) {
        Some(c) => root.cfg(c),
        None => root,
    }
}

/// Whether source text names the crate `core` (`core::`, not as the end
/// of another name such as `minicore::`).
pub fn names_core(text: &str) -> bool {
    text.match_indices("core::")
        .any(|(i, _)| !text[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_'))
}

/// How far rustc gets with a test's flags: the stages after it are not
/// checked.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// `-Zparse-crate-root-only`, `-Zunpretty=normal` and the like.
    Parse,
    /// `-Zunpretty=expanded`.
    Expand,
    /// `-Zunpretty=hir`.
    Resolve,
    Check,
}

impl Stage {
    pub fn of(cfg: &[String]) -> Stage {
        let mut stage = Stage::Check;
        for c in cfg {
            if c == "rustc:-Zparse-crate-root-only" {
                stage = stage.min(Stage::Parse);
            } else if let Some(u) = c.strip_prefix("rustc:-Zunpretty=") {
                let s = if u.contains("expanded") {
                    Stage::Expand
                } else if matches!(u, "normal" | "identified" | "ast-tree") {
                    Stage::Parse
                } else if matches!(u, "hir" | "hir-tree" | "hir,identified") {
                    Stage::Resolve
                } else {
                    Stage::Check
                };
                stage = stage.min(s);
            }
        }
        stage
    }
}


/// What [`check`] found: the session and its stages' results. The test
/// crates are `first..crates.len()`, in the order of the tests.
pub struct Checked<'s> {
    pub session: &'s Session,
    pub crates: Vec<crate::session::ParsedCrate<'s>>,
    pub r: crate::resolve::Resolver<'s>,
    pub tcx: crate::ty::TyCtxt<'s>,
    pub res: crate::typeck::TypeckResults,
    pub first: usize,
    pub expanded: crate::expand::ExpandStats,
    pub parse_errors: Vec<Option<String>>,
    pub diagnostics: Vec<crate::borrowck::Diagnostic>,
    pub dumped: Vec<crate::regions::VarianceDump>,
    pub aux_index: BTreeMap<String, usize>,
}

/// A session for `tests`: the proc-macro hosts their crates use loaded.
pub fn session_for(tests: &[&Test]) -> Session {
    // The toolchain's proc-macro server, if any crate uses proc macros.
    let uses_pm = tests.iter().any(|t| !t.pm.is_empty() || t.aux.iter().any(|a| !a.pm.is_empty()));
    let server = if uses_pm && !use_hosts() { crate::proc_macro::Server::from_rustc() } else { None };
    // With `EPITOME_UI_HOSTS=1` the proc-macro "libraries" are hosts.
    let libs: Vec<(String, PathBuf)> = if use_hosts() {
        tests.iter().flat_map(|t| t.pm.iter().chain(t.aux.iter().flat_map(|a| a.pm.iter()))).cloned().collect()
    } else {
        Vec::new()
    };
    let (hosts, jit) = if exe_hosts() {
        (libs.into_iter().map(|(_, l)| l).collect(), Default::default())
    } else {
        let mut jits = JITS.lock().unwrap();
        let mut list = Vec::new();
        for (name, key) in libs {
            if !jits.contains_key(&key) {
                // In a child: the host the parent built, loaded from its cache.
                let text = key.to_string_lossy().into_owned();
                let (text, libs) = decode_libs(&text);
                let Some((path, year)) = text.rsplit_once('#') else { continue };
                if let Ok(h) = crate::jit::JitHost::build_with(Path::new(path), &name, year, &libs) {
                    jits.insert(key.clone(), std::sync::Arc::new(h));
                }
            }
            if let Some(h) = jits.get(&key) {
                list.push((key, h.clone()));
            }
        }
        (Vec::new(), crate::session::JitHosts(list))
    };
    Session::new(Options {
        cfg: Some(CfgSet::host()),
        proc_macro_server: server,
        proc_macro_hosts: hosts,
        proc_macro_jit: jit,
        ..Default::default()
    })
}

/// Runs `tests` in `session` (made by [`session_for`]; the library from
/// `library`), for what `want` asks, and gives every stage's results.
pub fn check<'s>(session: &'s Session, library: &Path, tests: &[&Test], want: Want) -> Checked<'s> {
    // Tests whose crates are all `#![no_core]` (over `minicore`) need no
    // standard library, which is most of a session's work: unless they
    // name `core` or derive (which writes `::core` paths), as rustc finds
    // `core` in the sysroot even then.
    let no_core = |p: &Path| {
        std::fs::read_to_string(p).is_ok_and(|t| t.contains("#![no_core]") && !names_core(&t) && !t.contains("derive"))
    };
    let standalone = tests.iter().all(|t| no_core(&t.path) && t.aux.iter().all(|a| no_core(&a.path)));
    let mut std_crates: Vec<&str> = if standalone { Vec::new() } else { STD[..3].to_vec() };
    // `proc_macro` too, from the sysroot as rustc finds it, if a test or
    // auxiliary crate names it.
    let names_pm = |p: &Path| std::fs::read_to_string(p).is_ok_and(|t| t.contains("proc_macro"));
    if !standalone && tests.iter().any(|t| names_pm(&t.path) || t.aux.iter().any(|a| names_pm(&a.path))) {
        std_crates.push("proc_macro");
    }
    // `test` too, for `extern crate test;`.
    let names_test = |p: &Path| std::fs::read_to_string(p).is_ok_and(|t| t.contains("extern crate test;"));
    if !standalone && tests.iter().any(|t| names_test(&t.path) || t.aux.iter().any(|a| names_test(&a.path))) {
        std_crates.push("test");
    }
    // `std_detect` too, for the macros `std` re-exports (`is_x86_feature_detected!`).
    let names_detect = |p: &Path| std::fs::read_to_string(p).is_ok_and(|t| t.contains("feature_detected"));
    if !standalone && tests.iter().any(|t| names_detect(&t.path) || t.aux.iter().any(|a| names_detect(&a.path))) {
        std_crates.insert(2, "std_detect");
    }
    let names_hash = |p: &Path| std::fs::read_to_string(p).is_ok_and(|t| t.contains("HashMap") || t.contains("HashSet") || t.contains("hash_map") || t.contains("hash_set"));
    let with_hash = !standalone && tests.iter().any(|t| names_hash(&t.path) || t.aux.iter().any(|a| names_hash(&a.path)));
    let mut roots: Vec<CrateRoot> = Vec::new();
    for n in &std_crates {
        if *n == "std" && with_hash {
            roots.extend(crate::sysroot::hashbrown_root());
        }
        roots.push(CrateRoot::new(*n, library.join(n).join("src/lib.rs")).edition(Edition::E2024));
    }
    let mut aux_index: BTreeMap<String, usize> = BTreeMap::new();
    for a in tests.iter().flat_map(|t| &t.aux) {
        if !aux_index.contains_key(a.name.as_str()) {
            aux_index.insert(a.name.clone(), roots.len());
            roots.push(crate_root(a.name.clone(), &a.path, a.edition, &a.cfg, &a.deps, &a.pm));
        }
    }
    let first = roots.len();
    // Names no program could mean, so that one test's paths cannot find
    // another test.
    roots.extend(
        tests
            .iter()
            .enumerate()
            .map(|(i, t)| crate_root(format!("__ui_test_{i}"), &t.path, t.edition, &t.cfg, &t.deps, &t.pm)),
    );
    let mut prof = Profile::new();
    let mut crates = session.parse_crates(roots);
    prof.lap("parse");
    // `-Zparse-crate-root-only`: the test is of the parser only.
    let parse_errors: Vec<Option<String>> = crates
        .iter()
        .map(|c| c.errors.first().map(|e| e.render_in(&session.sources).lines().next().unwrap_or("").to_string()))
        .collect();
    let expanded = session.expand(&mut crates);
    prof.lap("expand");
    let r = session.resolve(&crates);
    prof.lap("resolve");
    let tcx = session.collect_types(&crates, &r);
    prof.lap("collect types");
    let mut res = session.typeck(&crates, &r, &tcx);
    prof.lap("typeck");
    // The borrow checker, over the tests' crates.
    // (Also for a `check-pass` test, where it must find nothing.)
    let only: Vec<u32> = (first as u32..crates.len() as u32).collect();
    let diagnostics = match want {
        Want::Variance => Vec::new(),
        Want::Typeck | Want::PassTypeck => {
            let mut v = session.with_name_diagnostics(session.typeck_diagnostics(&crates, &res, &only), &crates, &r, &only);
            v.extend(session.pattern_diagnostics(&crates, &r, &tcx, &res, &only));
            v.extend(session.unsafety_diagnostics(&crates, &r, &tcx, &res, &only));
            v.extend(session.item_diagnostics(&crates, &r, &tcx, &only));
            // (Where type checking has said a line needs a trait, it has.)
            let said: std::collections::HashSet<_> = v.iter().map(|d| (d.file.clone(), d.line, d.code)).collect();
            v.extend(session.form_diagnostics(&crates, &r, &tcx, &res, &only).into_iter().filter(|d| d.code != Code::E0277 || !said.contains(&(d.file.clone(), d.line, d.code))));
            v.extend(session.coherence_diagnostics(&crates, &r, &tcx, &only));
            v.extend(session.gate_diagnostics(&crates, &r, &tcx, &res, &only));
            v.extend(session.privacy_diagnostics(&crates, &r, &tcx, &res, &only));
            v.extend(session.constant_diagnostics(&crates, &r, &tcx, &mut res, &only));
            v.extend(session.main_diagnostics(&crates, &r, &only));
            v.extend(session.early_diagnostics(&crates, &only));
            crate::typeck::quiet_ambiguity(&session, &crates, &only, &mut v);
            // (`-Zno-analysis` stops before `main` is looked for.)
            v.retain(|d| d.code != crate::error::Code::E0601 || !std::fs::read_to_string(&d.file).is_ok_and(|t| t.contains("-Zno-analysis")));
            // (A binding that may not be one says nothing of coverage.)
            let shadowing: std::collections::HashSet<_> = v.iter().filter(|d| d.code == crate::error::Code::E0530).map(|d| (d.file.clone(), d.line)).collect();
            v.retain(|d| d.code != crate::error::Code::E0005 || !shadowing.contains(&(d.file.clone(), d.line)));
            // (A private field is an error of type checking: the body is not checked for unsafety.)
            let tainted: std::collections::HashSet<_> = v.iter().filter(|d| d.code == crate::error::Code::E0616).map(|d| d.file.clone()).collect();
            v.retain(|d| d.code != crate::error::Code::E0133 || !tainted.contains(&d.file));
            v
        }
        Want::Borrowck => session.borrowck(&crates, &r, &tcx, &res, &only),
        Want::Pass => {
            let mut v = session.borrowck(&crates, &r, &tcx, &res, &only);
            v.extend(session.constant_diagnostics(&crates, &r, &tcx, &mut res, &only));
            v
        }
    };
    prof.lap("diagnostics");
    let dumped = if want == Want::Variance { session.dump_variances(&crates, &r, &tcx, &only) } else { Vec::new() };
    Checked { session, crates, r, tcx, res, first, expanded, parse_errors, diagnostics, dumped, aux_index }
}

/// Builds the proc-macro crate at `path` with Epitome, compiled and loaded
/// into this process (in `JITS`), and gives the key it is known by.
pub fn jit_host(path: &Path, name: &str, edition: Edition, libs: &[(String, PathBuf, Edition)]) -> Option<PathBuf> {
    let libs: Vec<(String, PathBuf, String)> = libs.iter().map(|l| (l.0.clone(), l.1.clone(), year(l.2).to_string())).collect();
    let host = match crate::jit::JitHost::build_with(path, name, year(edition), &libs) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("cannot build the proc-macro crate {}: {e}", path.display());
            return None;
        }
    };
    let mut key = format!("{}#{}", path.display(), year(edition));
    for l in &libs {
        key.push_str(&format!("\u{1}{}\u{2}{}\u{2}{}", l.0, l.1.display(), l.2));
    }
    let key = PathBuf::from(key);
    JITS.lock().unwrap().insert(key.clone(), std::sync::Arc::new(host));
    Some(key)
}

/// The tests (by index) in batches whose auxiliary crates do not clash: one
/// name, one crate, at most `cap` to a batch; those that define lang items
/// (the session's) each on their own, last.
pub fn batches(tests: &[Test], cap: usize) -> Vec<Vec<usize>> {
    let mut batches: Vec<(Vec<usize>, BTreeMap<&str, &Aux>)> = Vec::new();
    let mut alone = Vec::new();
    for (i, t) in tests.iter().enumerate() {
        if t.alone {
            alone.push(vec![i]);
            continue;
        }
        let fits = |(b, names): &(Vec<usize>, BTreeMap<&str, &Aux>)| {
            b.len() < cap && !t.aux.iter().any(|a| names.get(a.name.as_str()).is_some_and(|b| *b != a))
        };
        let k = batches.iter().position(fits).unwrap_or_else(|| {
            batches.push(Default::default());
            batches.len() - 1
        });
        batches[k].0.push(i);
        batches[k].1.extend(t.aux.iter().map(|a| (a.name.as_str(), a)));
    }
    batches.into_iter().map(|b| b.0).chain(alone).collect()
}

/// What `epitome-rustc --batch` asks for.
#[derive(Clone)]
pub struct BatchOptions {
    pub want: Want,
    /// Borrow check as well (with `Want::Typeck`).
    pub borrowck: bool,
    /// The edition of a test that names none.
    pub edition: Edition,
    /// Compare with the errors the test's `.stderr` expects.
    pub expect: bool,
    pub verbose: bool,
}

/// The result lines for `specs` (`path` or `path#revision`), run in as few
/// sessions as their auxiliary crates allow, in the order of `specs` (a
/// test with revisions has a line for each): `path: ok`, or the codes with
/// their lines, or what `--expect` makes of them.
pub fn run_files(library: &Path, specs: &[String], o: &BatchOptions) -> Vec<String> {
    let build = |p: &Path, n: &str, e: Edition, l: &[(String, PathBuf, Edition)]| jit_host(p, n, e, l).ok_or("proc-macro crates Epitome cannot build");
    // Per spec: its lines, filled in as the tests run.
    let mut lines: Vec<Vec<Option<String>>> = Vec::new();
    let mut tests: Vec<Test> = Vec::new();
    // For each test: its spec and its place among that spec's lines.
    let mut places: Vec<(usize, usize)> = Vec::new();
    for (si, spec) in specs.iter().enumerate() {
        let (file, rev) = match spec.rsplit_once('#') {
            Some((f, r)) if f.ends_with(".rs") => (f, Some(r)),
            _ => (spec.as_str(), None),
        };
        let found: Vec<_> = select(Path::new(""), Path::new(file), o.want, true, o.edition, &build)
            .into_iter()
            .filter(|(n, _)| rev.is_none_or(|r| n.rsplit_once('#').is_some_and(|x| x.1 == r)))
            .collect();
        let mut mine = Vec::new();
        if found.is_empty() {
            mine.push(Some(format!("{spec}: ERROR (no such file or revision)")));
        }
        for (name, what) in found {
            let k = mine.len();
            match what {
                Selected::Ignored => mine.push(Some(format!("{name}: IGNORED"))),
                Selected::LeftOut(why) => mine.push(Some(format!("{name}: SKIP ({why})"))),
                Selected::Run(t) => {
                    mine.push(None);
                    places.push((si, k));
                    tests.push(t);
                }
            }
        }
        lines.push(mine);
    }
    for group in batches(&tests, 4000) {
        let ts: Vec<&Test> = group.iter().map(|&i| &tests[i]).collect();
        let session = session_for(&ts);
        let mut c = check(&session, library, &ts, o.want);
        let only: Vec<u32> = (c.first as u32..c.crates.len() as u32).collect();
        let mut diags = std::mem::take(&mut c.diagnostics);
        if o.borrowck && o.want != Want::Borrowck {
            diags.extend(session.borrowck(&c.crates, &c.r, &c.tcx, &c.res, &only));
        }
        for (j, &ti) in group.iter().enumerate() {
            let t = &tests[ti];
            let k = c.first + j;
            // (A check-pass test whose flags stop rustc early, `-Zunpretty=expanded`, is not checked further.)
            let reached = !matches!(o.want, Want::Pass | Want::PassTypeck) || Stage::of(&t.cfg) == Stage::Check;
            let mut found: Vec<(String, usize)> = diags.iter().filter(|d| reached && d.krate as usize == k).map(|d| (d.code.to_string(), d.line)).collect();
            found.sort();
            let mut notes: Vec<String> = Vec::new();
            let flat = |s: String| s.split_whitespace().collect::<Vec<_>>().join("_");
            for a in &t.aux {
                if let Some(e) = c.crates[c.aux_index[a.name.as_str()]].errors.first() {
                    notes.push(flat(format!("aux-error({}:{})", a.name, e.render_in(&session.sources).lines().next().unwrap_or(""))));
                }
            }
            if let Some(m) = c.expanded.unresolved_by_crate.get(&k) {
                notes.push(flat(format!("macro-not-found({}!)", m.keys().next().unwrap())));
            }
            if let Some(e) = c.crates[k].errors.iter().find(|e| e.kind.code().is_none()) {
                notes.push(flat(format!("error({})", e.render_in(&session.sources).lines().next().unwrap_or(""))));
            }
            if let Some((why, _)) = c.res.crate_stats[k].reasons.iter().find(|(w, _)| w.code().is_none()) {
                notes.push(flat(format!("unchecked({why})")));
            }
            let shown: Vec<String> = found.iter().map(|(c, l)| format!("{c}@{l}")).collect();
            let mut head = shown.join(" ");
            for n in &notes {
                head += &format!("{}{n}", if head.is_empty() { "" } else { " " });
            }
            if o.expect {
                let rev = t.rel.split_once('#').map(|x| x.1);
                let mut codes: Vec<Code> = Vec::new();
                if !matches!(o.want, Want::Borrowck | Want::Pass) {
                    codes.extend(crate::typeck::CODES);
                }
                if o.want == Want::Borrowck || o.borrowck {
                    codes.extend(crate::borrowck::CODES);
                }
                let stderr_exists = {
                    let stem = t.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    match rev {
                        Some(r) => t.path.with_file_name(format!("{stem}.{r}.stderr")),
                        None => t.path.with_extension("stderr"),
                    }
                    .exists()
                        || t.path.with_file_name(format!("{stem}.64bit.stderr")).exists()
                };
                let expected = match expected_errors(&t.path, rev, &codes) {
                    Some(e) => Some(e),
                    None if !stderr_exists => Some(Vec::new()),
                    None => None,
                };
                let verdict = match expected {
                    None => format!("UNKNOWN (expects errors Epitome has no code for) {head}"),
                    Some(e) => {
                        let set = |v: Vec<&String>| {
                            let mut v: Vec<String> = v.into_iter().cloned().collect();
                            v.sort();
                            v.dedup();
                            v
                        };
                        let (want_c, got_c) = (set(e.iter().map(|x| &x.0).collect()), set(found.iter().map(|x| &x.0).collect()));
                        if want_c == got_c && notes.is_empty() {
                            format!("PASS [{}]", if head.is_empty() { "ok" } else { &head })
                        } else {
                            let missing: Vec<_> = want_c.iter().filter(|c| !got_c.contains(c)).cloned().collect();
                            let extra: Vec<_> = got_c.iter().filter(|c| !want_c.contains(c)).cloned().collect();
                            if missing.is_empty() && extra.is_empty() {
                                format!("FAIL (not fully checked) [{head}]")
                            } else {
                            format!("FAIL (missing {}; extra {}) [{}]", missing.join(" "), extra.join(" "), if head.is_empty() { "ok" } else { &head })
                            }
                        }
                    }
                };
                head = verdict;
            } else if head.is_empty() {
                head = "ok".into();
            }
            let mut text = format!("{}: {head}", t.rel);
            if o.verbose {
                for d in diags.iter().filter(|d| d.krate as usize == k) {
                    text += &format!("\n    {d}");
                }
            }
            let (si, li) = places[ti];
            lines[si][li] = Some(text);
        }
    }
    lines.into_iter().flatten().map(|l| l.unwrap_or_default()).collect()
}

/// A host's key (see `jit_host`): its `path#year` and the library crates
/// it was built with.
fn decode_libs(key: &str) -> (String, Vec<(String, PathBuf, String)>) {
    let mut parts = key.split('\u{1}');
    let head = parts.next().unwrap_or("").to_string();
    let libs = parts
        .filter_map(|p| {
            let mut f = p.split('\u{2}');
            Some((f.next()?.to_string(), PathBuf::from(f.next()?), f.next()?.to_string()))
        })
        .collect();
    (head, libs)
}
