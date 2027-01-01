//! `epitome-rustc [options] root.rs...`: for now, loads each crate (its
//! root file and the files of its modules, all parsed in parallel) and
//! reports every error with its position.
//!
//! Options:
//!
//! - `--edition 2015|2018|2021|2024` (default 2024), also `--edition=N`.
//! - `--threads N`: worker threads (default one per core).
//! - `--cfg name` or `--cfg 'name="value"'`: set a configuration option,
//!   on top of the host's (`target_os`, `unix`, `debug_assertions`, ...).
//! - `--no-cfg`: do not strip `cfg`; load every module whose file exists.
//! - `--crate-type proc-macro`: build the crate (the last root file) into a
//!   host executable at `-o PATH` (see `proc_macro::build_host`).
//! - `--crate-edition name=year`: crate `name`'s own edition.
//! - `--extern name=lib.so`: a proc-macro library (built by rustc) that the
//!   crates use, as `name`.
//! - `--crate-name NAME`: the name of the crate whose root file comes next
//!   (by default the file's stem, with `-` as `_`).
//!   `--extern name=macros.rs` (a source file) compiles the crate here and
//!   loads it into this process (`jit`), where its macros run; with
//!   `--proc-macro-exe`, builds a host executable instead, which runs for
//!   each call.
//! - `--extern-host name=EXE`: a proc-macro crate built by Epitome itself,
//!   as a host executable (see `proc_macro::host_source`), used as `name`.
//! - `--proc-macro-server PATH`: the server that runs proc macros; by
//!   default the one beside the `rustc` on `PATH`.
//! - `--dump-ast`: print each file's syntax tree, one node per line.
//! - `--sexp`: print each file's syntax tree on one line.
//! - `--pretty`: print each file's syntax tree back as Rust source.
//! - `--tokens file.rs`: print the tokens of one file, one per line.
//! - `--list-files`: print the path of each file loaded, one per line.
//! - `--no-expand`: stop before macro expansion (it runs by default, so
//!   `--pretty` shows the expanded tree).
//! - `--expand-stats`: print what expansion did, and the macros most often
//!   not found.
//! - `--resolve-stats`: resolve names, and print how many paths resolved
//!   and the first segments of those that did not.
//! - `--dump-res`: resolve names, and print every path with what it
//!   resolved to.
//! - `--dump-sigs`: work out every item's signature, and print them.
//! - `--types-stats`: count signatures, and why any have error types.
//! - `--dump-types`: type check every body, and print each expression's
//!   and pattern's type.
//! - `--typeck`: type check, and print the errors that have a rustc code.
//! - `--typeck-stats`: type check every body, and count what failed and why.
//! - `--dump-mono`: monomorphise from the last crate's `main` (or its
//!   non-generic functions), and print every item needed.
//! - `--mono-stats`: monomorphise, and count the items and what failed.
//! - `--dump-ir`: monomorphise, lower every function instance to Epitome
//!   IR, and print the module, with the source of each statement as a
//!   comment.
//! - `--lower-stats`: lower, and list each function that could not be
//!   lowered (its body traps) with why.
//! - `-o PATH`: monomorphise from the last crate's `main`, lower, optimise
//!   with Epitome's optimiser, compile for the host with Epitome's code
//!   generator, and link with `cc` (and libm) into the executable `PATH`. It fails if
//!   any function of the last crate could not be lowered. The libraries the
//!   crates' `extern` blocks name with `#[link(name = "..")]` are linked
//!   too (`kind = "framework"` as a macOS framework).
//! - `-l [KIND=]NAME`: link with library `NAME` as well (`KIND` is
//!   `dylib`, `static` or `framework`), after those of `#[link]`.
//! - `-L [KIND=]DIR`: look for libraries in `DIR` (frameworks, for `KIND`
//!   `framework`).
//! - `-C link-arg=ARG` (and `-C link-args="A B"`): pass `ARG` to `cc` when
//!   linking, after everything else.
//! - `-O0`: with `-o`, do not optimise the crates given (`-C opt-level=0`).
//! - `-C opt-level=0|1|2|3|s|z` (also `-Copt-level=..`): how much to
//!   optimise the crates given (default 2). The standard library's crates
//!   (those from rust-src) are optimised at 2 whatever this is, and built
//!   without `debug_assertions`, as rustc's prebuilt `std` is; a generic
//!   function is optimised as the crate it is written in is.
//! - `-C debug-assertions=yes|no`: whether the crates given are built
//!   with `cfg(debug_assertions)` (default yes, at every level; the
//!   standard library's never are). rustc's `-O` turns them off.
//! - `--crate-opt name=level`: crate `name`'s own optimisation level, in
//!   place of the above (`--crate-opt std=0`, `--crate-opt prog=3`).
//! - `-C panic=unwind|abort|immediate-abort` (also `-Cpanic=...`): the
//!   panic strategy `std` and `core` are built for (`cfg(panic = ..)`;
//!   default `unwind`). With `immediate-abort` a panic aborts at once,
//!   without formatting or printing its message, which leaves the
//!   message-formatting code out of the program.
//! - `--emit=obj`: with `-o`, write the object file to `PATH`, unlinked.
//! - `--fn-crates FILE`: with `-o` or `--dump-ir`, write each function
//!   lowered from a Rust function or closure to `FILE`, a line each: its
//!   symbol, the name of the crate it is written in, and its heading
//!   (`fn <Buffer>::format<f32> (mod.rs)`), tab-separated (so code size
//!   can be put down to crates: a symbol of an impl's method does not
//!   name its crate).
//! - Kernels: a function of the last crate marked
//!   `#[epitome::target("riscv64")]` is compiled for that machine too (see
//!   `device`), into the object `PATH.riscv64.o`, linked into an image the
//!   program carries. A call of a kernel launches it: `__epitome_launch`,
//!   which an RV64 interpreter compiled into the program gives
//!   (`runtime/rv64.rs`), or the program itself with `--launch-runtime
//!   none`. `--emit=kernels` writes only the objects.
//! - `--lib`: compile the last crate as a library: monomorphise from all
//!   its non-generic functions (even if it has a `main`), and make them
//!   external, so that optimising keeps them. With `-o`, use `--emit=obj`.
//! - `--std`: load `std` and the crates it is built from (from the
//!   toolchain's rust-src, as `sysroot::std_crates` lists them) before
//!   the crates given, with the feature and environment they expect.
//! - `--batch LIST [FILE.rs...] [--std] [--typeck|--borrowck|--check-pass] [--edition N]
//!   [--expect] [--verbose] [--jobs N] [--timeout SECS] [--solver-diff FILE]`: type check (and
//!   with both `--typeck` and `--borrowck`, borrow check; `--borrowck`
//!   alone checks only borrows; `--typeck` is the default) many test files
//!   (`--check-pass`: what `tests/ui_check_pass.rs` runs for `check-pass` tests: names, borrows and constants, no type checking)
//!   in as few processes as possible, loading `std` once for each, and
//!   print a line per test, in order: `path: ok`, or `path: E0277@12
//!   E0308@20` (codes with lines, sorted). `LIST` is a file of paths, one
//!   a line (`file.rs#rev` for one revision of a test with
//!   `//@ revisions`; `#` starts a comment line; `-` reads stdin), or a
//!   `.rs` file itself, and any number of them may follow. Each test is its
//!   own crate, seeing only `std` and its own `//@ aux-build` crates; its
//!   edition and `--cfg` come from its `//@` headers (`--edition`, default
//!   2015 as for rustc's tests, is for those that name none). `--verbose` prints each diagnostic indented below the line.
//!   `--expect` compares with what the test's `.stderr` expects, by set of
//!   codes as `tests/ui_check_pass.rs` does, and prints `path: PASS [..]`
//!   or `path: FAIL (missing E0308; extra E0599) [..]`. Other lines are
//!   `IGNORED` (`//@ ignore-*`), `SKIP (why)` (needs what the batch cannot
//!   give), `ERROR`. The tests run in `--jobs` child processes (default a
//!   quarter of the hardware threads); a child that crashes or runs longer
//!   than `--timeout` (60 s and 0.2 s a test) is run again in halves, so
//!   the test at fault alone gets `path: CRASH (..)` or `path: TIMEOUT`
//!   (and the exit code is 1). The library is `EPITOME_RUST_LIBRARY`, or
//!   `EPITOME_RUST/library`, or the toolchain's rust-src.
//!   `--solver-diff FILE` (or `EPITOME_SOLVER_DIFF=FILE`) also asks the new trait
//!   solver (`src/solve/`) each trait question the checker asks (the outermost
//!   `select` calls) and appends a line `file:line: goal: old=.. new=..` to FILE
//!   where the two answers disagree (`Yes`/`No`/`Maybe`; `new=panic` if the new
//!   solver panicked), and a `# summary` line of counters per process at the end.
//!   It changes no result; a line already logged is counted, not repeated.
//! - `--dump-layout`: the layout of every non-generic struct, enum, union
//!   and type alias of the last crate given.
//! - `--parse-tree dir`: parse every `.rs` file under `dir` (each on its
//!   own, not following modules), and report each that fails and a count.
//!   Each file is read in the edition of the nearest `Cargo.toml` above it
//!   (2015 if it names none, as for Cargo), or `--edition` if there is no
//!   `Cargo.toml`. With `--roundtrip`, each file is also printed and
//!   parsed again, and must give the same tree.

use epitome_rustc::ast::Ast;
use epitome_rustc::cfg::CfgSet;
use epitome_rustc::hash::FastMap;
use epitome_rustc::lexer::{Edition, lex};
use epitome_rustc::parse::parse_str;
use epitome_rustc::pretty::{first_difference, pretty};
use epitome_rustc::session::{CrateRoot, Options, Session};
use epitome_rustc::source::Source;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod batch_cli;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if batch_cli::wanted(&args) {
        return batch_cli::main(args);
    }
    let mut edition = Edition::default();
    let mut options = Options::default();
    let (mut dump, mut sexp, mut tokens, mut print, mut roundtrip) = (false, false, false, false, false);
    let mut list_files = false;
    let (mut no_expand, mut expand_stats) = (false, false);
    let (mut resolve_stats, mut dump_res) = (false, false);
    let (mut dump_sigs, mut types_stats) = (false, false);
    let (mut dump_types, mut typeck_stats) = (false, false);
    let mut typeck = false;
    // Type errors in every crate, the libraries' too.
    let mut typeck_all = false;
    let (mut borrowck, mut borrowck_all) = (false, false);
    let mut dump_variances = false;
    let (mut dump_cfg, mut cfg_stats, mut cfg_compilable, mut dump_cfg_rust) = (false, false, false, false);
    let mut dump_layout = false;
    let (mut dump_mono, mut mono_stats) = (false, false);
    let (mut dump_ir, mut lower_stats) = (false, false);
    let mut test_mode = false;
    let mut test_filter: Vec<String> = Vec::new();
    let mut output: Option<PathBuf> = None;
    let mut fn_crates: Option<PathBuf> = None;
    let mut link = Link::default();
    let (mut emit_obj, mut lib, mut emit_kernels) = (false, false, false);
    let mut launch_runtime = true;
    // The optimisation level of the crates given, and of crates by name.
    let mut opt_level = "2".to_string();
    let mut crate_opt: Vec<(String, String)> = Vec::new();
    let level_ok = |l: &str| matches!(l, "0" | "1" | "2" | "3" | "s" | "z");
    let mut tree: Option<PathBuf> = None;
    let mut cfg = CfgSet::host();
    let mut externs: Vec<(String, PathBuf)> = Vec::new();
    let mut no_aux = false;
    let mut no_cfg = false;
    let mut with_std = false;
    let mut proc_macro_exe = false;
    let mut files = Vec::new();
    // `--crate-name N`: the name of the next file's crate.
    let mut pending_name: Option<String> = None;
    let mut crate_editions: Vec<(String, Edition)> = Vec::new();
    let mut proc_macro_crate = false;
    let mut target_flag: Option<String> = None;
    let mut crate_names: std::collections::HashMap<PathBuf, String> = std::collections::HashMap::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| arg.strip_prefix(&format!("{name}=")).map(str::to_string).or_else(|| args.next());
        match arg.as_str() {
            "--dump-ast" => dump = true,
            "--sexp" => sexp = true,
            "--tokens" => tokens = true,
            "--pretty" => print = true,
            "--roundtrip" => roundtrip = true,
            "--no-cfg" => no_cfg = true,
            "--no-aux" => no_aux = true,
            "--list-files" => list_files = true,
            "--no-expand" => no_expand = true,
            "--expand-stats" => expand_stats = true,
            "--resolve-stats" => resolve_stats = true,
            "--dump-res" => dump_res = true,
            "--dump-sigs" => dump_sigs = true,
            "--types-stats" => types_stats = true,
            "--dump-types" => dump_types = true,
            "--typeck-stats" => typeck_stats = true,
            "--typeck" => typeck = true,
            "--typeck-all" => (typeck, typeck_all) = (true, true),
            "--dump-variances" => dump_variances = true,
            "--borrowck" => borrowck = true,
            "--borrowck-all" => {
                borrowck = true;
                borrowck_all = true;
            }
            "--dump-cfg" => dump_cfg = true,
            "--dump-cfg-rust" => {
                dump_cfg = true;
                dump_cfg_rust = true;
            }
            "--cfg-stats" => cfg_stats = true,
            "--cfg-compilable" => cfg_compilable = true,
            "--dump-layout" => dump_layout = true,
            "--dump-mono" => dump_mono = true,
            "--mono-stats" => mono_stats = true,
            "--dump-ir" => dump_ir = true,
            "-O0" => opt_level = "0".to_string(),
            _ if arg.starts_with("--fn-crates") => fn_crates = value("--fn-crates").map(PathBuf::from),
            _ if arg.starts_with("--crate-opt") => {
                let v = value("--crate-opt").unwrap_or_default();
                match v.split_once('=') {
                    Some((n, l)) if level_ok(l) => crate_opt.push((n.to_string(), l.to_string())),
                    _ => {
                        eprintln!("error: `--crate-opt` takes `name=level` (level 0, 1, 2, 3, s or z), not `{v}`");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--emit=obj" => emit_obj = true,
            "--emit=kernels" => emit_kernels = true,
            _ if arg.starts_with("--launch-runtime") => match value("--launch-runtime").as_deref() {
                Some("rv64") => launch_runtime = true,
                Some("none") => launch_runtime = false,
                v => {
                    eprintln!("error: `--launch-runtime` is `rv64` or `none`, not {v:?}");
                    return ExitCode::FAILURE;
                }
            },
            "--lib" => lib = true,
            "--std" => with_std = true,
            "--proc-macro-exe" => proc_macro_exe = true,
            "-o" => output = value("-o").map(PathBuf::from),
            "--lower-stats" => lower_stats = true,
            "--test" => test_mode = true,
            _ if arg.starts_with("--test-filter") => {
                test_mode = true;
                test_filter = value("--test-filter").map(|v| v.split('|').map(str::to_string).collect()).unwrap_or_default();
            }
            _ if arg.starts_with("-C") => {
                let v = if arg == "-C" { value("-C").unwrap_or_default() } else { arg[2..].to_string() };
                match v.strip_prefix("panic=") {
                    Some(p @ ("unwind" | "abort" | "immediate-abort")) => {
                        cfg.replace_value("panic", p);
                    }
                    _ if v.starts_with("link-arg=") => link.args.push(v["link-arg=".len()..].to_string()),
                    _ if v.starts_with("link-args=") => link.args.extend(v["link-args=".len()..].split_whitespace().map(str::to_string)),
                    _ if v.strip_prefix("opt-level=").is_some_and(level_ok) => opt_level = v["opt-level=".len()..].to_string(),
                    _ if v.starts_with("debug-assertions=") => match &v["debug-assertions=".len()..] {
                        "y" | "yes" | "on" | "true" => {
                            cfg.set("debug_assertions");
                        }
                        "n" | "no" | "off" | "false" => {
                            cfg.unset("debug_assertions");
                        }
                        _ => {
                            eprintln!("error: `-C debug-assertions` takes yes or no, not `{v}`");
                            return ExitCode::FAILURE;
                        }
                    },
                    _ => {
                        eprintln!("error: unknown codegen option `{v}`");
                        return ExitCode::FAILURE;
                    }
                }
            }
            _ if arg.starts_with("-l") => {
                let v = if arg == "-l" { value("-l").unwrap_or_default() } else { arg[2..].to_string() };
                // `[KIND[:MODIFIERS]=]NAME[:RENAME]`: the name to link by.
                let (kind, name) = match v.split_once('=') {
                    Some((k, n)) => (Some(k.split(':').next().unwrap_or(k).to_string()), n),
                    None => (None, v.as_str()),
                };
                let name = name.rsplit(':').next().unwrap_or(name).to_string();
                link.libs.push(epitome_rustc::session::NativeLib { name, kind });
            }
            _ if arg.starts_with("-L") => {
                let v = if arg == "-L" { value("-L").unwrap_or_default() } else { arg[2..].to_string() };
                match v.split_once('=') {
                    Some(("framework", d)) => link.frameworks.push(PathBuf::from(d)),
                    Some(("dependency" | "crate" | "native" | "all", d)) => link.dirs.push(PathBuf::from(d)),
                    _ => link.dirs.push(PathBuf::from(v)),
                }
            }
            _ if arg.starts_with("--cfg") => {
                let v = value("--cfg").unwrap_or_default();
                match v.split_once('=') {
                    Some((n, val)) => cfg.set_value(n.trim(), val.trim().trim_matches('"')),
                    None => cfg.set(v.trim()),
                };
            }
            _ if arg.starts_with("--edition") => {
                let v = value("--edition").unwrap_or_default();
                let Some(e) = Edition::parse(&v) else {
                    eprintln!("error: unknown edition `{v}`");
                    return ExitCode::FAILURE;
                };
                edition = e;
            }
            _ if arg.starts_with("--threads") => {
                let v = value("--threads").unwrap_or_default();
                let Ok(n) = v.parse() else {
                    eprintln!("error: bad thread count `{v}`");
                    return ExitCode::FAILURE;
                };
                options.threads = n;
            }
            _ if arg.starts_with("--parse-tree") => tree = value("--parse-tree").map(PathBuf::from),
            _ if arg.starts_with("--crate-name") => pending_name = value("--crate-name"),
            _ if arg.starts_with("--crate-edition") => {
                let v = value("--crate-edition").unwrap_or_default();
                match v.split_once('=') {
                    Some((n, y)) if Edition::parse(y).is_some() => crate_editions.push((n.to_string(), Edition::parse(y).unwrap())),
                    _ => {
                        eprintln!("error: `--crate-edition` takes `name=year`, not `{v}`");
                        return ExitCode::FAILURE;
                    }
                }
            }
            _ if arg.starts_with("--crate-type") => {
                let v = value("--crate-type").unwrap_or_default();
                match v.as_str() {
                    "proc-macro" => proc_macro_crate = true,
                    // Kinds of output that change nothing in checking.
                    "lib" | "rlib" | "bin" | "dylib" | "cdylib" | "staticlib" => {}
                    _ => {
                        eprintln!("error: unknown crate type `{v}`");
                        return ExitCode::FAILURE;
                    }
                }
            }
            _ if arg.starts_with("--target") && !arg.starts_with("--target-") => {
                let t = value("--target").unwrap_or_default();
                target_flag = Some(t);
            }
            _ if arg.starts_with("-Z") => {
                let v = if arg == "-Z" { args.next().unwrap_or_default() } else { arg[2..].to_string() };
                match v.split('=').next().unwrap_or("") {
                    "unleash-the-miri-inside-of-you" => {
                        cfg.set("epitome_unleash");
                    }
                    "extra-const-ub-checks" => {
                        cfg.set("epitome_extra_const_ub");
                    }
                    // Everything else (`validate-mir`, `mir-opt-level`, `inline-mir`,
                    // `verbose-internals`, `write-long-types-to-disk`, `threads`, ..)
                    // changes nothing here.
                    _ => {}
                }
            }
            "--diagnostic-width" | "--error-format" | "--color" | "--cap-lints" | "--emit" | "--out-dir" | "--sysroot" | "--print" | "--check-cfg" | "-A" | "-W" | "-D" | "-F" => {
                let _ = args.next();
            }
            "-O" | "-g" | "--verbose" | "-v" => {}
            _ if ["--diagnostic-width=", "--error-format=", "--color=", "--cap-lints=", "--emit=", "--out-dir=", "--sysroot=", "--print=", "--check-cfg=", "--json=", "-Aunused", "-Wunused"].iter().any(|p| arg.starts_with(p)) || (arg.len() > 2 && matches!(&arg[..2], "-A" | "-W" | "-D" | "-F")) => {}
            _ if arg.starts_with("--extern-host") => {
                let v = value("--extern-host").unwrap_or_default();
                let Some((name, path)) = v.split_once('=') else {
                    eprintln!("error: expected `--extern-host name=path`");
                    return ExitCode::FAILURE;
                };
                options.proc_macro_hosts.push(PathBuf::from(path));
                externs.push((name.to_string(), PathBuf::from(path)));
            }
            _ if arg.starts_with("--extern") => {
                let v = value("--extern").unwrap_or_default();
                let Some((name, path)) = v.split_once('=') else {
                    eprintln!("error: expected `--extern name=path`");
                    return ExitCode::FAILURE;
                };
                externs.push((name.to_string(), PathBuf::from(path)));
            }
            _ if arg.starts_with("--proc-macro-server") => {
                options.proc_macro_server = value("--proc-macro-server").map(PathBuf::from);
            }
            _ if arg.starts_with('-') => {
                eprintln!("error: unknown option `{arg}`");
                return ExitCode::FAILURE;
            }
            _ => {
                let f = PathBuf::from(arg);
                if let Some(n) = pending_name.take() {
                    crate_names.insert(f.clone(), n);
                }
                files.push(f);
            }
        }
    }
    if let Some(dir) = tree {
        return parse_tree(&dir, edition, roundtrip, options);
    }
    if files.is_empty() {
        eprintln!("usage: epitome-rustc [--edition N] [--threads N] [--dump-ast | --sexp | --pretty] root.rs...");
        return ExitCode::FAILURE;
    }
    if tokens {
        return print_tokens(&files);
    }

    // `--target T`: the configuration rustc prints for it.
    if let Some(t) = &target_flag {
        let printed = std::process::Command::new("rustc").args(["--print", "cfg", "--target", t]).output().ok().filter(|o| o.status.success());
        match printed {
            Some(o) => {
                let mut c = CfgSet::from_print_cfg(&String::from_utf8_lossy(&o.stdout));
                for n in ["epitome_unleash", "epitome_extra_const_ub"] {
                    if cfg.is_set(n) {
                        c.set(n);
                    }
                }
                cfg = c;
            }
            None => {
                eprintln!("error: rustc does not know the target `{t}`");
                return ExitCode::FAILURE;
            }
        }
    }
    // `std` and its crates first, as rust-src has them.
    let mut std_roots = Vec::new();
    if with_std {
        let roots = epitome_rustc::sysroot::rust_src()
            .ok_or_else(|| "no rust-src: `rustup component add rust-src`".to_string())
            .and_then(|lib| epitome_rustc::sysroot::std_crates(&lib, cfg.has_value("panic", "unwind")));
        match roots {
            Ok(r) => std_roots = r,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        }
        // The core tests use `rand`.
        if test_mode {
            if let Some(more) = epitome_rustc::sysroot::rust_src().and_then(|lib| epitome_rustc::sysroot::test_crates(&lib).ok()) {
                std_roots.extend(more);
            }
        }
        for (n, v) in epitome_rustc::sysroot::std_cfg() {
            match v {
                Some(v) => cfg.set_value(n, v),
                None => cfg.set(n),
            };
        }
        options.env.extend(epitome_rustc::sysroot::std_env(std::env::consts::ARCH));
    }
    // The standard library's crates (from rust-src) are built as rustc's
    // prebuilt `std` is: without `debug_assertions`.
    // (Not what is given on the command line, though it is in `library/`: the core tests.)
    let mut base_cfg: Option<CfgSet> = None;
    let is_library = |p: &Path| p.to_string_lossy().contains("/lib/rustlib/src/rust/library/") && !files.iter().any(|f| f.as_path() == p);
    let library_cfg = (!no_cfg).then(|| {
        let mut c = cfg.clone();
        c.unset("debug_assertions");
        c
    });
    if !no_cfg {
        if test_mode {
            cfg.set("test");
        }
        base_cfg = Some(cfg.clone());
        options.cfg = Some(cfg);
    }
    // `--crate-type proc-macro`: the macro crate built into a host, at `-o`.
    let compiler = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("epitome-rustc"));
    if proc_macro_crate {
        let (Some(src), Some(out)) = (files.last(), output.as_ref()) else {
            eprintln!("error: `--crate-type proc-macro` takes the crate's root file and `-o PATH`");
            return ExitCode::FAILURE;
        };
        let name = crate_names.get(src).cloned().unwrap_or_else(|| crate_name(src));
        let e = crate_editions.iter().rev().find(|(n, _)| *n == name).map_or(edition, |(_, e)| *e);
        return match epitome_rustc::proc_macro::build_host(&compiler, src, &name, e.year(), None) {
            Ok(host) => match std::fs::copy(&host, out) {
                Ok(_) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("error: cannot write `{}`: {err}", out.display());
                    ExitCode::FAILURE
                }
            },
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        };
    }
    // `--extern name=macros.rs`: the proc-macro crate's source, compiled and
    // loaded into this process (`--proc-macro-exe`: built into a host
    // executable, here and again only when it changes, and run for each
    // call).
    for (name, path) in externs.iter_mut() {
        if path.extension().is_some_and(|e| e == "rs") {
            let e = crate_editions.iter().rev().find(|(n, _)| n == name).map_or(edition, |(_, e)| *e);
            if proc_macro_exe {
                match epitome_rustc::proc_macro::build_host(&compiler, path, name, e.year(), None) {
                    Ok(host) => {
                        options.proc_macro_hosts.push(host.clone());
                        *path = host;
                    }
                    Err(err) => {
                        eprintln!("error: {err}");
                        return ExitCode::FAILURE;
                    }
                }
            } else {
                match epitome_rustc::jit::JitHost::build(path, name, e.year()) {
                    Ok(host) => options.proc_macro_jit.0.push((path.clone(), std::sync::Arc::new(host))),
                    Err(err) => {
                        eprintln!("error: building the proc macros of `{}` failed:\n{err}", path.display());
                        return ExitCode::FAILURE;
                    }
                }
            }
        }
    }
    if !externs.is_empty() && options.proc_macro_server.is_none() && options.proc_macro_hosts.len() + options.proc_macro_jit.0.len() < externs.len() {
        options.proc_macro_server = epitome_rustc::proc_macro::Server::from_rustc();
    }
    let session = Session::new(options);
    // A program with kernels gets the launch runtime, as a crate before
    // its own (written out of the compiler, where the session can read it).
    let mut runtime: Vec<CrateRoot> = Vec::new();
    if launch_runtime
        && !emit_kernels
        && output.is_some()
        && let Some(last) = files.last()
        && std::fs::read_to_string(last).is_ok_and(|t| t.contains("epitome::target"))
    {
        let text = include_str!("../runtime/rv64.rs");
        let path = std::env::temp_dir().join(format!("epitome-launch-rv64-{:016x}.rs", epitome_rustc::hash::fnv(text.as_bytes())));
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text)
            && let Err(e) = std::fs::write(&path, text)
        {
            eprintln!("error: writing the launch runtime to {}: {e}", path.display());
            return ExitCode::FAILURE;
        }
        runtime.push(CrateRoot::new("epitome_launch_rv64", path).edition(Edition::E2024));
    }
    // `//@ aux-build` and `//@ aux-crate` of the last file: its auxiliary
    // crates, loaded before it as the UI harness does.
    let mut aux_roots: Vec<CrateRoot> = Vec::new();
    let mut aux_names: Vec<String> = Vec::new();
    if !no_aux
        && !proc_macro_crate
        && let Some(last) = files.last()
    {
        let mut aux = Vec::new();
        let dir = last.parent().map(Path::to_path_buf).unwrap_or_default();
        match aux_crates(&dir, last, edition, &mut aux, 0) {
            Ok(()) => {
                for a in aux {
                    let mut c = base_cfg.clone();
                    if let Some(c) = c.as_mut() {
                        for o in &a.cfg {
                            match o.split_once('=') {
                                Some((n, v)) => c.set_value(n.trim(), v.trim().trim_matches('"')),
                                None => c.set(o.trim()),
                            };
                        }
                    }
                    let mut all: Vec<String> = ["core", "alloc", "std", "proc_macro"].map(String::from).to_vec();
                    all.extend(a.deps.iter().cloned());
                    let mut root = CrateRoot::new(a.name.clone(), a.path.clone()).edition(a.edition).deps(all);
                    if let Some(c) = c {
                        root = root.cfg(c);
                    }
                    aux_names.push(a.name.clone());
                    aux_roots.push(root);
                }
            }
            Err(e) => eprintln!("warning: auxiliary crates not loaded: {e}"),
        }
    }
    let runtime_names: Vec<String> = runtime.iter().map(|r| r.name.clone()).collect();
    let roots: Vec<CrateRoot> = std_roots
        .into_iter()
        .chain(runtime)
        .chain(aux_roots)
        .chain(files.iter().map(|f| {
            let name = crate_names.get(f).cloned().unwrap_or_else(|| crate_name(f));
            let e = crate_editions.iter().rev().find(|(n, _)| *n == name).map_or(edition, |(_, e)| *e);
            let mut root = CrateRoot::new(name, f).edition(e);
            if !aux_names.is_empty() && files.last() == Some(f) {
                let mut all: Vec<String> = ["core", "alloc", "std", "proc_macro"].map(String::from).to_vec();
                all.extend(aux_names.iter().cloned());
                root = root.deps(all);
            }
            for (name, lib) in &externs {
                root = root.proc_macro(name.clone(), lib.clone());
            }
            root
        }))
        .map(|root| match &library_cfg {
            Some(c) if is_library(&root.root) || runtime_names.contains(&root.name) => root.cfg(c.clone()),
            _ => root,
        })
        .collect();
    // Each crate's optimisation level: its own (`--crate-opt`), else 2 for
    // the standard library's and `-C opt-level` for the others.
    let levels: Vec<String> = roots
        .iter()
        .map(|root| match crate_opt.iter().rev().find(|(n, _)| *n == root.name) {
            Some((_, l)) => l.clone(),
            None if is_library(&root.root) || runtime_names.contains(&root.name) => "2".to_string(),
            None => opt_level.clone(),
        })
        .collect();
    let mut crates = session.parse_crates(roots);
    // A crate whose root file could not be read or parsed has no files,
    // and what comes after parsing needs every crate's root (the first
    // crate's is where trait selection starts): report and stop.
    if crates.iter().any(|c| c.files.is_empty()) {
        for e in crates.iter().flat_map(|c| &c.errors) {
            eprint!("{}", e.render_in(&session.sources));
        }
        return ExitCode::FAILURE;
    }
    if !no_expand {
        let stats = session.expand(&mut crates);
        if expand_stats {
            eprintln!(
                "expansion: {} rounds, {} calls expanded, {} built-in calls left, {} files loaded",
                stats.rounds, stats.expanded, stats.builtins_left, stats.files_loaded
            );
            eprintln!("per round: {:?}", stats.per_round);
            eprintln!("found only by name (not by scope, path or import): {:?}", stats.found_by_name);
            if stats.per_round.last().is_some_and(|&n| n > 0) {
                eprintln!("still expanding in the last round: {:?}", stats.last_round);
            }
            let mut missing: Vec<_> = stats.unresolved.iter().collect();
            missing.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let total: usize = missing.iter().map(|m| m.1).sum();
            eprintln!("not found: {total} calls to {} macros", missing.len());
            for (name, n) in missing.iter().take(20) {
                eprintln!("  {n:6} {name}!");
            }
        }
    }
    // `--test`: the crate's `#[test]` functions run by a `main` added to it.
    if test_mode {
        let last = crates.len() - 1;
        if let Err(e) = epitome_rustc::testmain::add_test_main(&session, &mut crates, last, &test_filter) {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
        // (The runner's own macros.)
        session.expand(&mut crates);
    }
    if dump_variances || dump_sigs || types_stats || dump_types || typeck_stats || typeck || borrowck || dump_cfg || cfg_stats || dump_layout || dump_mono || mono_stats || dump_ir || lower_stats || output.is_some() {
        let r = session.resolve(&crates);
        let t = std::time::Instant::now();
        let tcx = session.collect_types(&crates, &r);
        let elapsed = t.elapsed();
        if dump_sigs {
            print!("{}", epitome_rustc::ty::dump_signatures(&tcx, &r));
        }
        if types_stats {
            let s = tcx.stats();
            eprintln!(
                "types: {} signatures ({} with error types), {} impls, {} distinct types, in {:.3} s",
                s.signatures,
                s.with_errors,
                s.impls,
                s.distinct_types,
                elapsed.as_secs_f64()
            );
            for (why, n) in s.reasons.iter().take(20) {
                eprintln!("  {n:6} {why}");
            }
        }
        if dump_layout {
            let index = epitome_rustc::typeck::Index::new(&tcx, &r);
            let cx = epitome_rustc::layout::LayoutCx::new(&tcx, &r, &crates, &index, Default::default());
            print!("{}", cx.dump(Some(crates.len() as u32 - 1)));
        }
        // The kernels, each machine's in a module of its own, linked into
        // an image for the host to carry.
        let mut images: Vec<(String, Vec<u8>)> = Vec::new();
        if let Some(out) = &output {
            let last = crates.len() as u32 - 1;
            let mut machines: Vec<String> = epitome_rustc::device::kernels(&r, &crates, last).into_iter().map(|(_, t)| t).collect();
            machines.sort();
            machines.dedup();
            let program = files.last().expect("a crate root");
            for name in machines {
                let Some(machine) = epitome_rustc::device::machine(&name) else {
                    eprintln!("error: no machine `{name}` for `#[epitome::target]` (there is `riscv64`)");
                    return ExitCode::FAILURE;
                };
                let level = levels.last().cloned().unwrap_or_else(|| "2".to_string());
                let mut lowered = match epitome_rustc::device::compile(program, &crate_name(program), edition, &machine, session.options.threads, &level) {
                    Ok(l) => l,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                if lower_stats {
                    eprintln!(
                        "lower ({name} kernels): {} functions, {} not lowered, {} that trap where they use something not supported",
                        lowered.functions,
                        lowered.failures.len(),
                        lowered.partial.len()
                    );
                    for f in lowered.failures.iter().chain(&lowered.partial) {
                        eprintln!("  {}: {}", f.name, f.why);
                    }
                }
                let path = PathBuf::from(format!("{}.{name}.o", out.display()));
                if let Err(e) = build(&mut lowered.module, machine.target, &path, Some(epitome_opt::inline::OptLevel::O2), true, &Link::default()) {
                    eprintln!("error: {name}: {e}");
                    return ExitCode::FAILURE;
                }
                if !emit_kernels {
                    let object = std::fs::read(&path).unwrap_or_default();
                    let stubs = ["putchar", "memcpy", "memmove", "memset", "memcmp", "bcmp"];
                    match epitome_codegen::flat::link_riscv64(&[object], 0x1_0000, 0x1000, &stubs) {
                        Ok(image) => images.push((name.clone(), image.encode(&name))),
                        Err(e) => {
                            eprintln!("error: linking the {name} kernels: {e}");
                            return ExitCode::FAILURE;
                        }
                    }
                }
            }
            if emit_kernels {
                return ExitCode::SUCCESS;
            }
        }
        if dump_mono || mono_stats || dump_ir || lower_stats || output.is_some() {
            let index = epitome_rustc::typeck::Index::new(&tcx, &r);
            // Only the bodies the program reaches are type checked, as
            // monomorphisation finds them.
            // (`EPITOME_TYPECK_ALL` checks every body first, as before.)
            let mut res = epitome_rustc::typeck::TypeckResults::empty(&crates);
            let t = std::time::Instant::now();
            let roots = epitome_rustc::mono::roots(&r, &tcx, &crates, crates.len() as u32 - 1, lib);
            let mono = if std::env::var_os("EPITOME_TYPECK_ALL").is_some() {
                res = session.typeck_with(&crates, &r, &tcx, &index);
                session.collect_mono_items(&crates, &r, &tcx, &index, &res, roots.clone())
            } else {
                session.collect_mono_items_lazily(&crates, &r, &tcx, &index, &mut res, roots.clone())
            };
            let elapsed = t.elapsed();
            if dump_mono {
                print!("{}", mono.dump(&r, &tcx));
            }
            if mono_stats {
                let missed: usize = mono.unresolved.iter().map(|x| x.1).sum();
                eprintln!(
                    "mono: {} items from {} uses ({missed} not resolved), {} bodies type checked, in {:.3} s",
                    mono.items.len(),
                    mono.uses,
                    res.stats.bodies,
                    elapsed.as_secs_f64()
                );
                // All of them with EPITOME_MONO_ALL set.
                let shown = if std::env::var_os("EPITOME_MONO_ALL").is_some() { usize::MAX } else { 20 };
                for (why, n) in mono.unresolved.iter().take(shown) {
                    eprintln!("  {n:6} {why}");
                }
            }
            if dump_ir || output.is_some() {
                let mut diags = session.const_eval(&crates, &r, &tcx, &index, &mut res, &mono, epitome_rustc::lower::Target::host());
                diags.extend(session.length_mismatches(&crates, &r, &tcx, &index, &res, &[crates.len() as u32 - 1]));
                for d in &diags {
                    println!("{d}");
                }
                if !diags.is_empty() {
                    return ExitCode::FAILURE;
                }
            }
            if dump_ir || lower_stats || output.is_some() {
                let t = std::time::Instant::now();
                let target = epitome_rustc::lower::Target::host();
                let mut lowered = session.lower(&crates, &r, &tcx, &index, &res, &mono, target);
                if lib {
                    lowered.export(&roots);
                }
                let elapsed = t.elapsed();
                if dump_ir {
                    print!("{}", lowered.dump());
                }
                if let Some(path) = &fn_crates {
                    let text: String =
                        lowered.fn_crates(&r).iter().map(|(f, k, t)| format!("{f}\t{}\t{t}\n", crates[*k as usize].name)).collect();
                    if let Err(e) = std::fs::write(path, text) {
                        eprintln!("error: {}: {e}", path.display());
                        return ExitCode::FAILURE;
                    }
                }
                if lower_stats {
                    eprintln!(
                        "lower: {} functions, {} not lowered, {} that trap where they use something not supported, in {:.3} s",
                        lowered.functions,
                        lowered.failures.len(),
                        lowered.partial.len(),
                        elapsed.as_secs_f64()
                    );
                    for f in lowered.failures.iter().chain(&lowered.partial) {
                        eprintln!("  {}: {}", f.name, f.why);
                    }
                }
                if let Some(out) = &output {
                    // Any function not lowered is an error, the standard
                    // library's included (to be relaxed later).
                    // (A library has no `main`.)
                    let missing: Vec<_> = lowered.failures.iter().filter(|f| !f.why.contains("`main` or `lang_start` was not declared")).collect();
                    // (`--test` runs what it can: one that did not lower
                    // traps if it is called.)
                    if test_mode && !missing.is_empty() {
                        eprintln!("warning: {} functions could not be lowered (they trap if called)", missing.len());
                        if std::env::var_os("EPITOME_LOWER_WHY").is_some() {
                            for f in &missing {
                                eprintln!("  {}: {}", f.name, f.why);
                            }
                        }
                    } else if !missing.is_empty() {
                        for f in missing {
                            eprintln!("error: could not lower {}: {}", f.name, f.why);
                        }
                        return ExitCode::FAILURE;
                    }
                    // Each function at its crate's level; what lowering made
                    // itself at the given crates' (2 if that is 0).
                    let level = levels.iter().any(|l| l != "0").then(|| {
                        lowered.set_opt_levels(&r, |k| levels.get(k as usize).cloned());
                        epitome_opt::inline::OptLevel::parse(&opt_level).unwrap_or(epitome_opt::inline::OptLevel::O2)
                    });
                    // Each machine's image, where the program launches it.
                    for (name, bytes) in &images {
                        let m = &mut lowered.module;
                        if let Some(g) = m.find_global(&format!("epitome.image.{name}"))
                            && let epitome_ir::module::Value::Const(c) = m.const_bytes(bytes)
                        {
                            let ty = m.consts.get(c).ty;
                            if let epitome_ir::module::GlobalKind::Variable(v) = &mut m.globals[g.index()].kind {
                                v.init = Some(c);
                                v.ty = ty;
                            }
                        }
                    }
                    // The crates' own libraries, then those given.
                    let mut link = link.clone();
                    let mut libs = session.native_libs(&crates);
                    libs.append(&mut link.libs);
                    link.libs = libs;
                    if let Err(e) = build(&mut lowered.module, target, out, level, emit_obj, &link) {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
        }
        if dump_cfg || cfg_stats {
            let res = session.typeck(&crates, &r, &tcx);
            // `--dump-cfg` shows the last crate; the statistics, all.
            // ( shows the bodies of any crate with it in their name.)
            let filter = std::env::var("EPITOME_CFG_FILTER").ok();
            let only: Vec<u32> = if cfg_stats || filter.is_some() { (0..crates.len() as u32).collect() } else { vec![crates.len() as u32 - 1] };
            let t = std::time::Instant::now();
            let out = session.cfgs(&crates, &r, &tcx, &res, &only);
            let elapsed = t.elapsed();
            if dump_cfg {
                for c in out.cfgs.iter().filter(|c| filter.as_ref().is_none_or(|f| c.name.contains(f.as_str()))) {
                    if dump_cfg_rust {
                        println!("{}", session.show_cfg(&crates, &r, &tcx, c, cfg_compilable));
                    } else {
                        println!("{}", session.annotate_cfg(&crates, &r, &tcx, c));
                    }
                }
                for (_, name, why) in &out.failed {
                    eprintln!("{name}: not built: {why}");
                }
            }
            if cfg_stats {
                let bad = out.cfgs.iter().filter(|c| c.validate().is_err()).count();
                eprintln!(
                    "cfg: {} built ({} invalid), {} not, in {:.3} s",
                    out.cfgs.len(),
                    bad,
                    out.failed.len(),
                    elapsed.as_secs_f64()
                );
                for (why, n, example) in out.reasons().iter().take(40) {
                    eprintln!("  {n:6} {why}   (e.g. {example})");
                }
            }
        }
        if dump_variances {
            // The structs, enums, unions, aliases, functions and `impl Trait`s
            // of the last crate.
            let v = session.variances(&crates, &r, &tcx);
            let last = crates.len() as u32 - 1;
            println!("key: + covariant, - contravariant, o invariant, * bivariant (unused)");
            for (i, def) in r.defs.iter().enumerate() {
                if def.krate == last
                    && let Some(text) = v.show(epitome_rustc::resolve::DefId(i as u32))
                {
                    println!("{:<40} {text}", r.def_path(epitome_rustc::resolve::DefId(i as u32)));
                }
            }
            for d in session.opaque_variances(&crates, last) {
                println!("{:<40} {}", format!("impl at {}:{}", d.file, d.line), d.text);
            }
        }
        if borrowck {
            // The last crate given is the program; the others are libraries.
            let res = session.typeck(&crates, &r, &tcx);
            let only: Vec<u32> = if borrowck_all { (0..crates.len() as u32).collect() } else { vec![crates.len() as u32 - 1] };
            let diags = session.borrowck(&crates, &r, &tcx, &res, &only);
            for d in &diags {
                println!("{d}");
            }
            if !diags.is_empty() {
                return ExitCode::FAILURE;
            }
        }
        if typeck {
            // The last crate given is the program.
            let mut res = session.typeck(&crates, &r, &tcx);
            if typeck_all {
                for (k, f, n, why) in &res.errors {
                    let file = &crates[*k as usize].files[*f as usize];
                    println!("{}: {}", crates[*k as usize].name, session.diagnostic_at(&file.ast, *n, *k, why.clone()));
                }
                return if res.errors.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
            }
            let only = [crates.len() as u32 - 1];
            let mut diags = session.with_name_diagnostics(session.typeck_diagnostics(&crates, &res, &only), &crates, &r, &only);
            diags.extend(session.pattern_diagnostics(&crates, &r, &tcx, &res, &only));
            diags.extend(session.unsafety_diagnostics(&crates, &r, &tcx, &res, &only));
            diags.extend(session.item_diagnostics(&crates, &r, &tcx, &only));
            // (Where type checking has said a line needs a trait, it has.)
            let said: std::collections::HashSet<_> = diags.iter().map(|d| (d.file.clone(), d.line, d.code)).collect();
            diags.extend(session.form_diagnostics(&crates, &r, &tcx, &res, &only).into_iter().filter(|d| d.code != epitome_rustc::error::Code::E0277 || !said.contains(&(d.file.clone(), d.line, d.code))));
            diags.extend(session.coherence_diagnostics(&crates, &r, &tcx, &only));
            diags.extend(session.gate_diagnostics(&crates, &r, &tcx, &res, &only));
            let private = session.privacy_diagnostics(&crates, &r, &tcx, &res, &only);
            // (A field that is private is an error of type checking: the body is not checked for unsafety.)
            let tainted: std::collections::HashSet<_> = private.iter().chain(diags.iter()).filter(|d| d.code == epitome_rustc::error::Code::E0616).map(|d| d.file.clone()).collect();
            diags.retain(|d| d.code != epitome_rustc::error::Code::E0133 || !tainted.contains(&d.file));
            diags.extend(private);
            if diags.is_empty() {
                diags = session.constant_diagnostics(&crates, &r, &tcx, &mut res, &only);
            }
            epitome_rustc::typeck::quiet_ambiguity(&session, &crates, &only, &mut diags);
            for d in &diags {
                println!("{d}");
            }
            if !diags.is_empty() {
                return ExitCode::FAILURE;
            }
        }
        if dump_types || typeck_stats {
            let t = std::time::Instant::now();
            let res = session.typeck(&crates, &r, &tcx);
            let elapsed = t.elapsed();
            if dump_types {
                print!("{}", res.dump(&crates, &r, &tcx, &session.sources));
            }
            if typeck_stats {
                let s = &res.stats;
                eprintln!(
                    "typeck: {} bodies ({} clean), {} nodes typed, {} with error types, {} unknown, in {:.3} s",
                    s.bodies,
                    s.clean_bodies,
                    s.nodes,
                    s.error_nodes,
                    s.unknown_nodes,
                    elapsed.as_secs_f64()
                );
                for (why, n) in s.reasons.iter().take(25) {
                    eprintln!("  {n:6} {why}");
                }
            }
        }
    }
    if resolve_stats || dump_res {
        let t = std::time::Instant::now();
        let r = session.resolve(&crates);
        let elapsed = t.elapsed();
        if dump_res {
            print!("{}", r.dump(&crates, &session.sources));
        }
        if resolve_stats {
            let s = r.stats(&crates);
            eprintln!(
                "resolution: {} defs, {} modules, {} imports ({} failed), in {:.3} s",
                s.defs,
                s.modules,
                s.imports,
                s.imports_failed,
                elapsed.as_secs_f64()
            );
            eprintln!(
                "paths: {} resolved, {} partial (left to type checking), {} unresolved, of {}",
                s.resolved, s.partial, s.unresolved, s.paths
            );
            for (name, n) in s.unresolved_names.iter().take(25) {
                eprintln!("  {n:6} {name}");
            }
            eprintln!("imports that did not resolve (first 40):");
            for line in r.failed_import_lines().iter().take(40) {
                eprintln!("  {line}");
            }
        }
    }
    if list_files {
        let mut included = session.included.lock().unwrap().clone();
        included.sort();
        included.dedup();
        for f in included {
            println!("{}", f.display());
        }
    }
    let mut failed = false;
    for c in &crates {
        for f in &c.files {
            if list_files {
                println!("{}", f.source.name);
            }
            let several = crates.len() > 1 || c.files.len() > 1;
            if several && (dump || sexp || print) {
                println!("// {}", f.source.name);
            }
            if dump {
                print!("{}", f.ast.dump(f.ast.root));
            }
            if sexp {
                println!("{}", f.ast.sexp(f.ast.root));
            }
            if print {
                print!("{}", pretty(&f.ast));
            }
        }
        for e in &c.errors {
            eprint!("{}", e.render_in(&session.sources));
            failed = true;
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// The crate an item is defined in.
fn item_crate(r: &epitome_rustc::resolve::Resolver, it: epitome_rustc::mono::Item) -> Option<u32> {
    use epitome_rustc::mono::Item;
    let d = match it {
        Item::Fn(d, _) | Item::Closure(_, d, _) | Item::Static(d) | Item::Foreign(d) | Item::Intrinsic(d, _) | Item::Const(d, _) => d,
        Item::VTable(..) | Item::DropGlue(_) => return None,
        Item::ConstExpr(k, ..) => return Some(k),
    };
    Some(r.defs[d.0 as usize].krate)
}

/// What linking adds to the object file: libraries, where to look for
/// them, and arguments for `cc`.
#[derive(Clone, Debug, Default)]
struct Link {
    libs: Vec<epitome_rustc::session::NativeLib>,
    dirs: Vec<PathBuf>,
    frameworks: Vec<PathBuf>,
    args: Vec<String>,
}

/// Optimises `m` (at `level`, for the functions without a level of their
/// own; not at all if `None`), compiles it for `target` and writes the
/// object file, then links it with `cc` into `out`, with what `link` adds
/// (unless `emit_obj`, when the object file is `out`).
fn build(
    m: &mut epitome_ir::Module,
    target: epitome_rustc::lower::Target,
    out: &Path,
    level: Option<epitome_opt::inline::OptLevel>,
    emit_obj: bool,
    link: &Link,
) -> Result<(), String> {
    // `EPITOME_BUILD_TRACE`: the time and the memory in use after each stage.
    let started = std::time::Instant::now();
    let trace = |what: &str| {
        if std::env::var_os("EPITOME_BUILD_TRACE").is_some() {
            let rss = std::fs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|t| t.lines().find(|l| l.starts_with("VmRSS")).map(|l| l.split_whitespace().nth(1).unwrap_or("?").to_string()))
                .unwrap_or_default();
            eprintln!("build: {what}: {:.1} s, {} MB", started.elapsed().as_secs_f64(), rss.parse::<u64>().unwrap_or(0) / 1024);
        }
    };
    trace("start");
    // The machine's description is read while the module is optimised:
    // both take a while, and the reading uses one thread.
    let t = std::thread::scope(|s| {
        let description = s.spawn(|| {
            if target.triple.starts_with("x86_64") {
                epitome_codegen::target::Target::x86_64()
            } else if target.triple.starts_with("riscv64") {
                epitome_codegen::target::Target::riscv64()
            } else {
                epitome_codegen::target::Target::aarch64()
            }
        });
        if let Some(level) = level {
            epitome_opt::pipeline::run(m, &epitome_opt::pipeline::Options { level, ..Default::default() });
        }
        trace("optimised");
        description.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
    });
    // The object is encoded from the machine code, so the assembly text
    // (which `compile` writes for every function otherwise, and that nothing
    // here reads) is not made: as `epitome-llc` does for an object.
    let compiled = epitome_codegen::compile(&t, m, &epitome_codegen::Options { no_asm: true, ..Default::default() })?;
    trace("compiled");
    let object = compiled.object_file(&t)?;
    trace("object written");
    let obj_path = if emit_obj { out.to_path_buf() } else { out.with_extension("o") };
    std::fs::write(&obj_path, object).map_err(|e| format!("{}: {e}", obj_path.display()))?;
    if emit_obj {
        return Ok(());
    }
    let mut cc = std::process::Command::new("cc");
    cc.arg(&obj_path).arg("-o").arg(out);
    for d in &link.dirs {
        cc.arg("-L").arg(d);
    }
    for d in &link.frameworks {
        cc.arg("-F").arg(d);
    }
    let darwin = target.triple.contains("apple");
    for lib in &link.libs {
        match lib.kind.as_deref() {
            // What `cc` links anyway (macOS's libSystem, which `std`
            // names), and libm, which goes last.
            _ if (darwin && lib.name == "System") || lib.name == "m" => {}
            Some("framework") if darwin => {
                cc.arg("-framework").arg(&lib.name);
            }
            Some("framework" | "raw-dylib") => {}
            // A static library's archive, wherever a shared one is too.
            Some("static") if !darwin => {
                cc.arg("-Wl,-Bstatic").arg(format!("-l{}", lib.name)).arg("-Wl,-Bdynamic");
            }
            _ => {
                cc.arg(format!("-l{}", lib.name));
            }
        }
    }
    // libm: Epitome's code generator calls `floorf`, `fma` and their
    // kin where the machine has no instruction for them.
    cc.arg("-lm").args(&link.args);
    let status = cc.status();
    let _ = std::fs::remove_file(&obj_path);
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("linking with cc failed: {s}")),
        Err(e) => Err(format!("cannot run cc: {e}")),
    }
}

/// A crate's name from its root file: the file's name, or for `lib.rs`,
/// `main.rs` and `mod.rs` the directory's (above `src`).
fn crate_name(root: &Path) -> String {
    let stem = root.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
    if !matches!(stem.as_str(), "lib" | "main" | "mod") {
        return stem.replace('-', "_");
    }
    let mut dir = root.parent();
    // (Cargo's `tests/lib.rs` of a package, as `coretests`'s: the package.)
    if dir.is_some_and(|d| d.file_name().is_some_and(|n| n == "src" || n == "tests")) {
        dir = dir.and_then(Path::parent);
    }
    dir.and_then(|d| d.file_name()).map_or(stem, |n| n.to_string_lossy().replace('-', "_"))
}

fn print_tokens(files: &[PathBuf]) -> ExitCode {
    for file in files {
        let src = match std::fs::read_to_string(file) {
            Ok(t) => Source::new(file.display().to_string(), t),
            Err(e) => {
                eprintln!("error: {}: {e}", file.display());
                return ExitCode::FAILURE;
            }
        };
        match lex(&src.text) {
            Ok(ts) => ts.iter().for_each(|t| println!("{}", t.0)),
            Err(e) => {
                eprint!("{}", e.render(&src));
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

/// Parses every `.rs` file under `dir`, in parallel.
fn parse_tree(dir: &Path, edition: Edition, roundtrip: bool, options: Options) -> ExitCode {
    let mut files = Vec::new();
    collect(dir, &mut files);
    files.sort();
    let mut editions = FastMap::default();
    let roots: Vec<CrateRoot> = files
        .iter()
        .map(|f| {
            let e = f.parent().and_then(|d| crate_edition(d, &mut editions)).unwrap_or(edition);
            CrateRoot::new(f.display().to_string(), f).edition(e).follow_modules(false)
        })
        .collect();
    let session = Session::new(options);
    let crates = session.parse_crates(roots);
    let mut failed = 0;
    for c in &crates {
        for e in &c.errors {
            eprint!("{}", e.render_in(&session.sources));
        }
        let mut bad = !c.errors.is_empty();
        if roundtrip
            && let Some(f) = c.files.first()
            && let Err(message) = check_roundtrip(&f.ast, c.edition)
        {
            eprintln!("{}: roundtrip: {message}", f.source.name);
            bad = true;
        }
        failed += bad as usize;
    }
    println!("{} files, {} failed", files.len(), failed);
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Prints `ast`, parses the output, and compares the trees.
fn check_roundtrip(ast: &Ast, edition: Edition) -> Result<(), String> {
    let src = Source::new("<pretty>", pretty(ast));
    let again = parse_str(&src.text, edition).map_err(|e| format!("the output does not parse:\n{}", e.render(&src)))?;
    match first_difference(ast, ast.root, &again, again.root) {
        None => Ok(()),
        Some((a, b)) => Err(format!("the tree changed:\n  {a}\n  {b}")),
    }
}

/// The edition of the package whose `Cargo.toml` is nearest above `dir`.
fn crate_edition(dir: &Path, cache: &mut FastMap<PathBuf, Option<Edition>>) -> Option<Edition> {
    if let Some(&e) = cache.get(dir) {
        return e;
    }
    let manifest = dir.join("Cargo.toml");
    let e = if let Ok(text) = std::fs::read_to_string(&manifest) {
        // `edition = "2021"` in `[package]`; a workspace's own manifest
        // may have none, and `edition.workspace = true` is not followed.
        let value = text.lines().find_map(|l| {
            let rest = l.trim().strip_prefix("edition")?.trim_start().strip_prefix('=')?;
            Some(rest.trim().trim_matches('"').to_string())
        });
        Some(value.and_then(|v| Edition::parse(&v)).unwrap_or(Edition::E2015))
    } else {
        dir.parent().and_then(|p| crate_edition(p, cache))
    };
    cache.insert(dir.to_path_buf(), e);
    e
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::crate_name;
    use std::path::Path;

    #[test]
    fn crate_names_are_identifiers() {
        assert_eq!(crate_name(Path::new("a/test-macros.rs")), "test_macros");
        assert_eq!(crate_name(Path::new("my-crate/src/lib.rs")), "my_crate");
        assert_eq!(crate_name(Path::new("hello.rs")), "hello");
    }
}

/// An auxiliary crate named by a `//@ aux-build` or `//@ aux-crate` line.
struct Aux {
    name: String,
    path: PathBuf,
    edition: Edition,
    cfg: Vec<String>,
    deps: Vec<String>,
}

/// The name and file of `//@ aux-build: file.rs` (the file's stem, `-` as
/// `_`, or its `#![crate_name]`) or `//@ aux-crate: [options:]name=file.rs`.
fn aux_spec(dir: &Path, directive: &str, value: &str) -> Option<(String, String)> {
    if directive == "aux-crate" {
        let (name, file) = value.split_once('=')?;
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
    let text = std::fs::read_to_string(dir.join(file)).ok()?;
    let named = text
        .split("#![crate_name")
        .nth(1)
        .and_then(|r| r.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?.split('"').next().map(str::to_string));
    Some((named.unwrap_or(stem), file.to_string()))
}

/// Adds the auxiliary crates of `file` (and theirs, first) to `out`, each
/// once. Proc-macro auxiliary crates are not loaded (`--extern` does).
fn aux_crates(dir: &Path, file: &Path, default: Edition, out: &mut Vec<Aux>, depth: usize) -> Result<(), String> {
    if depth > 8 {
        return Err("auxiliary crates nest too deeply".into());
    }
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut nested = Vec::new();
    for line in text.lines() {
        let Some(d) = line.trim_start().strip_prefix("//@") else { continue };
        let (n, v) = d.split_once(':').map_or((d.trim(), ""), |(n, v)| (n.trim(), v.trim()));
        if matches!(n, "aux-build" | "aux-crate") {
            nested.push(aux_spec(dir, n, v).ok_or("bad auxiliary crate directive")?);
        }
    }
    for (name, f) in &nested {
        let path = dir.join(f);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if text.contains("crate_type = \"proc-macro\"") {
            continue;
        }
        let mut edition = Edition::E2015;
        let mut cfg = Vec::new();
        for line in text.lines() {
            let Some(d) = line.trim_start().strip_prefix("//@") else { continue };
            let (n, v) = d.split_once(':').map_or((d.trim(), ""), |(n, v)| (n.trim(), v.trim()));
            match n {
                "edition" => edition = Edition::parse(&v.chars().take_while(char::is_ascii_digit).collect::<String>()).unwrap_or(edition),
                "compile-flags" => {
                    let mut flags = v.split_whitespace();
                    while let Some(f) = flags.next() {
                        if f == "--cfg" {
                            cfg.extend(flags.next().map(|c| c.trim_matches('\'').to_string()));
                        } else if let Some(c) = f.strip_prefix("--cfg=") {
                            cfg.push(c.trim_matches('\'').to_string());
                        } else if f == "--edition" {
                            edition = flags.next().and_then(Edition::parse).unwrap_or(edition);
                        } else if let Some(e) = f.strip_prefix("--edition=") {
                            edition = Edition::parse(e).unwrap_or(edition);
                        }
                    }
                }
                _ => {}
            }
        }
        let before = out.len();
        aux_crates(dir, &path, edition, out, depth + 1)?;
        let mut deps = Vec::new();
        for line in text.lines() {
            if let Some(d) = line.trim_start().strip_prefix("//@")
                && let Some((n, v)) = d.split_once(':')
                && matches!(n.trim(), "aux-build" | "aux-crate")
                && let Some((nn, _)) = aux_spec(dir, n.trim(), v.trim())
            {
                deps.push(nn);
            }
        }
        let _ = before;
        if !out.iter().any(|a| a.name == *name) {
            out.push(Aux { name: name.clone(), path, edition, cfg, deps });
        }
    }
    let _ = default;
    Ok(())
}
