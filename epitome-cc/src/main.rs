//! `epitome-cc`: so far, only `-E`, the preprocessor.
//!
//! ```text
//! epitome-cc [-E | -fsyntax-only | --dump-ast] [-I DIR] [-iquote DIR] [-isystem DIR] [-nostdinc]
//!            [-D NAME[=VALUE]] [-U NAME] [-include FILE] [-std=STD]
//!            [-dM] [-o OUT] FILE.c
//! ```
//!
//! `-dM` prints the macro definitions after preprocessing instead of the text.
//! Without `-E`, nothing else can be done yet.
//!
//! `-std=` takes `c11`, `gnu11`, `c17`, `gnu17` (the default, as GCC 13's),
//! `c2x`, `gnu2x` (C23 as GCC 13 reports it, `__STDC_VERSION__` 202000L) and
//! `c23`, `gnu23` (C23 as published, 202311L). The `gnu` modes are GNU C, the
//! reference: `linux` and `unix` are defined, `#elifdef` and `[[gnu::...]]`
//! attributes are known. The `c` modes are ISO C: `__STRICT_ANSI__`, and
//! trigraphs in C11 and C17.

use epitome_cc::pp::{Options, Preprocessor, Std, render};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut opts = Options::default();
    let mut defs: Vec<(bool, String)> = Vec::new();
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut preprocess = false;
    let mut dump = false;
    let mut syntax_only = false;
    let mut emit_ir = false;
    let mut compile_only = false;
    let mut opt = true;
    let mut libs: Vec<String> = Vec::new();
    let mut dump_ast = false;
    let mut nostdinc = false;
    let mut args = std::env::args().skip(1);
    // An option's value may follow it or be joined to it (`-I dir`, `-Idir`).
    let value = |a: &str, flag: &str, args: &mut std::iter::Skip<std::env::Args>| -> Option<String> {
        if a == flag { args.next() } else { Some(a[flag.len()..].to_string()) }
    };
    while let Some(a) = args.next() {
        let a = a.as_str();
        if a == "-E" {
            preprocess = true;
        } else if a == "-S" || a == "--emit-ir" {
            emit_ir = true;
        } else if a == "-c" {
            compile_only = true;
        } else if a == "-O0" {
            opt = false;
        } else if a.starts_with("-O") {
            opt = true;
        } else if a.starts_with("-l") && a.len() > 2 {
            libs.push(a.to_string());
        } else if a == "-fsyntax-only" {
            syntax_only = true;
        } else if a == "--dump-ast" {
            syntax_only = true;
            dump_ast = true;
        } else if a == "-dM" {
            dump = true;
        } else if a == "-nostdinc" {
            nostdinc = true;
        } else if a.starts_with("-isystem") {
            let Some(v) = value(a, "-isystem", &mut args) else { return usage("-isystem needs a directory") };
            opts.include.push(PathBuf::from(v)); // searched with -I; -isystem only matters for warnings
        } else if a.starts_with("-iquote") {
            let Some(v) = value(a, "-iquote", &mut args) else { return usage("-iquote needs a directory") };
            opts.iquote.push(PathBuf::from(v));
        } else if a.starts_with("-include") {
            let Some(v) = value(a, "-include", &mut args) else { return usage("-include needs a file") };
            opts.forced.push(PathBuf::from(v));
        } else if a.starts_with("-I") {
            let Some(v) = value(a, "-I", &mut args) else { return usage("-I needs a directory") };
            opts.include.push(PathBuf::from(v));
        } else if a.starts_with("-D") {
            let Some(v) = value(a, "-D", &mut args) else { return usage("-D needs a macro") };
            defs.push((true, v));
        } else if a.starts_with("-U") {
            let Some(v) = value(a, "-U", &mut args) else { return usage("-U needs a macro") };
            defs.push((false, v));
        } else if let Some(s) = a.strip_prefix("-std=") {
            match Std::parse(s) {
                Some(s) => opts.std = s,
                None => return usage(&format!("unknown standard {}", s)),
            }
        } else if a == "-o" {
            output = args.next().map(PathBuf::from);
        } else if a.starts_with('-') && a.len() > 1 {
            return usage(&format!("unknown option {}", a));
        } else {
            input = Some(PathBuf::from(a));
        }
    }
    if nostdinc {
        opts.system.clear();
    }
    let Some(input) = input else { return usage("no input file") };

    let std = opts.std;
    let c23 = opts.std.c23();
    let mut pp = Preprocessor::new(opts);
    for (def, v) in &defs {
        if *def { pp.define(v) } else { pp.undef(v) }
    }
    let toks = pp.preprocess_file(&input);
    for d in &pp.diags {
        eprintln!("{}", pp.files.render(d));
    }
    if syntax_only && !preprocess {
        if pp.has_errors() {
            return ExitCode::FAILURE;
        }
        return match epitome_cc::parse::parse(&toks, std) {
            Ok(ast) => {
                if dump_ast {
                    for c in ast.children(ast.root) {
                        println!("{}", ast.dump(*c));
                    }
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{}:{}: error: {}", pp.files.name(e.loc.file), e.loc.line, e.msg);
                ExitCode::FAILURE
            }
        };
    }
    if !preprocess && !dump {
        if pp.has_errors() {
            return ExitCode::FAILURE;
        }
        let ast = match epitome_cc::parse::parse(&toks, std) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{}:{}: error: {}", pp.files.name(e.loc.file), e.loc.line, e.msg);
                return ExitCode::FAILURE;
            }
        };
        let mut module = match epitome_cc::lower::lower(&ast, std) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{}:{}: error: {}", pp.files.name(e.loc.file), e.loc.line, e.msg);
                return ExitCode::FAILURE;
            }
        };
        if emit_ir {
            let text = module.to_string();
            let res = match &output {
                Some(p) => std::fs::write(p, text),
                None => std::io::stdout().write_all(text.as_bytes()),
            };
            return if res.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
        }
        let out = output.clone().unwrap_or_else(|| if compile_only { input.with_extension("o") } else { PathBuf::from("a.out") });
        return match epitome_cc::driver::build(&mut module, &out, opt, compile_only, &libs) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("epitome-cc: {}", e);
                ExitCode::FAILURE
            }
        };
    }
    let text = if dump { pp.macro_defs().join("\n") + "\n" } else { render(&toks, c23) };
    let res = match &output {
        Some(p) => std::fs::write(p, text),
        None => std::io::stdout().write_all(text.as_bytes()),
    };
    if let Err(e) = res {
        eprintln!("epitome-cc: {}", e);
        return ExitCode::FAILURE;
    }
    if pp.has_errors() { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("epitome-cc: {}", msg);
    eprintln!("usage: epitome-cc -E [-I DIR] [-iquote DIR] [-isystem DIR] [-nostdinc] [-D N[=V]] [-U N] [-include F] [-std=S] [-dM] [-o OUT] FILE");
    ExitCode::from(2)
}
