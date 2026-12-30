//! `epitome-cc`: a C compiler.
//!
//! ```text
//! epitome-cc [-E | -fsyntax-only | --dump-ast | -S | -c] [-I DIR] [-iquote DIR]
//!            [-isystem DIR] [-nostdinc] [-D NAME[=VALUE]] [-U NAME] [-include FILE]
//!            [-std=STD] [-O0] [-dM] [-L DIR] [-lNAME] [-o OUT] FILE...
//! ```
//!
//! With no mode flag each `.c` file is compiled and everything is linked into
//! an executable (`a.out`, or `-o OUT`) with `cc`; `.o` and `.a` files go
//! to the linker as they are. `-c` stops at object files, `-S` prints the IR of
//! one file, `-E` prints the preprocessed text, `-dM` the macro definitions
//! after preprocessing, `-fsyntax-only` parses, and `--dump-ast` prints the tree.
//!
//! `-std=` takes `c11`, `gnu11`, `c17`, `gnu17` (the default, as GCC 13's),
//! `c2x`, `gnu2x` (C23 as GCC 13 reports it, `__STDC_VERSION__` 202000L) and
//! `c23`, `gnu23` (C23 as published, 202311L). The `gnu` modes are GNU C, the
//! reference: `linux` and `unix` are defined, `#elifdef` and `[[gnu::...]]`
//! attributes are known. The `c` modes are ISO C: `__STRICT_ANSI__`, and
//! trigraphs in C11 and C17.

use epitome_cc::pp::{Options, Preprocessor, Std, render};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Link,
    Object,
    EmitIr,
    Preprocess,
    Macros,
    SyntaxOnly,
    DumpAst,
}

struct Cli {
    opts: Options,
    defs: Vec<(bool, String)>,
    inputs: Vec<PathBuf>,
    output: Option<PathBuf>,
    mode: Mode,
    opt: bool,
    link_args: Vec<String>,
}

fn main() -> ExitCode {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(m) => return usage(&m),
    };
    if cli.inputs.is_empty() {
        return usage("no input file");
    }
    let mut objects: Vec<PathBuf> = Vec::new();
    let mut temps: Vec<PathBuf> = Vec::new();
    let mut ok = true;
    for input in &cli.inputs {
        let ext = input.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        if cli.mode == Mode::Link && matches!(ext.as_str(), "o" | "a" | "so") {
            objects.push(input.clone());
            continue;
        }
        match compile_file(&cli, input, &mut temps) {
            Ok(Some(obj)) => objects.push(obj),
            Ok(None) => {}
            Err(()) => ok = false,
        }
    }
    if !ok {
        cleanup(&temps);
        return ExitCode::FAILURE;
    }
    if cli.mode == Mode::Link {
        let out = cli.output.clone().unwrap_or_else(|| PathBuf::from("a.out"));
        let r = epitome_cc::driver::link(&objects, &out, &cli.link_args);
        cleanup(&temps);
        if let Err(e) = r {
            eprintln!("epitome-cc: {}", e);
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn cleanup(temps: &[PathBuf]) {
    for t in temps {
        let _ = std::fs::remove_file(t);
    }
}

fn parse_args() -> Result<Cli, String> {
    let mut cli = Cli { opts: Options::default(), defs: vec![], inputs: vec![], output: None, mode: Mode::Link, opt: true, link_args: vec![] };
    let mut nostdinc = false;
    let mut args = std::env::args().skip(1);
    // An option's value may follow it or be joined to it (`-I dir`, `-Idir`).
    fn value(a: &str, flag: &str, args: &mut std::iter::Skip<std::env::Args>) -> Result<String, String> {
        if a == flag { args.next().ok_or_else(|| format!("{} needs a value", flag)) } else { Ok(a[flag.len()..].to_string()) }
    }
    while let Some(a) = args.next() {
        let a = a.as_str();
        match a {
            "-E" => cli.mode = Mode::Preprocess,
            "-dM" => cli.mode = Mode::Macros,
            "-fsyntax-only" => cli.mode = Mode::SyntaxOnly,
            "--dump-ast" => cli.mode = Mode::DumpAst,
            "-S" | "--emit-ir" => cli.mode = Mode::EmitIr,
            "-c" => cli.mode = Mode::Object,
            "-O0" => cli.opt = false,
            "-nostdinc" => nostdinc = true,
            "-o" => cli.output = Some(PathBuf::from(args.next().ok_or("-o needs a file")?)),
            _ if a.starts_with("-O") => cli.opt = true,
            _ if a.starts_with("-isystem") => cli.opts.include.push(PathBuf::from(value(a, "-isystem", &mut args)?)),
            _ if a.starts_with("-iquote") => cli.opts.iquote.push(PathBuf::from(value(a, "-iquote", &mut args)?)),
            _ if a.starts_with("-include") => cli.opts.forced.push(PathBuf::from(value(a, "-include", &mut args)?)),
            _ if a.starts_with("-I") => cli.opts.include.push(PathBuf::from(value(a, "-I", &mut args)?)),
            _ if a.starts_with("-D") => cli.defs.push((true, value(a, "-D", &mut args)?)),
            _ if a.starts_with("-U") => cli.defs.push((false, value(a, "-U", &mut args)?)),
            _ if a.starts_with("-L") => {
                let v = value(a, "-L", &mut args)?;
                cli.link_args.push(format!("-L{}", v));
            }
            _ if a.starts_with("-l") && a.len() > 2 => cli.link_args.push(a.to_string()),
            _ if a.starts_with("-std=") => cli.opts.std = Std::parse(&a[5..]).ok_or_else(|| format!("unknown standard {}", &a[5..]))?,
            _ if a.starts_with('-') && a.len() > 1 => return Err(format!("unknown option {}", a)),
            _ => cli.inputs.push(PathBuf::from(a)),
        }
    }
    if nostdinc {
        cli.opts.system.clear();
    }
    if cli.output.is_some() && cli.inputs.len() > 1 && matches!(cli.mode, Mode::Object | Mode::EmitIr | Mode::Preprocess | Mode::Macros) {
        return Err("-o with several input files".into());
    }
    Ok(cli)
}

fn print_diags(pp: &Preprocessor) {
    for d in &pp.diags {
        eprintln!("{}", pp.files.render(d));
    }
}

fn write_out(output: &Option<PathBuf>, text: &str) -> std::io::Result<()> {
    match output {
        Some(p) => std::fs::write(p, text),
        None => std::io::stdout().write_all(text.as_bytes()),
    }
}

/// Process one input file according to the mode. For `Link` and `Object` it returns the object file.
fn compile_file(cli: &Cli, input: &Path, temps: &mut Vec<PathBuf>) -> Result<Option<PathBuf>, ()> {
    let std = cli.opts.std;
    let opts = Options {
        include: cli.opts.include.clone(),
        iquote: cli.opts.iquote.clone(),
        system: cli.opts.system.clone(),
        forced: cli.opts.forced.clone(),
        std,
        predefined: cli.opts.predefined,
    };
    let mut pp = Preprocessor::new(opts);
    for (def, v) in &cli.defs {
        if *def { pp.define(v) } else { pp.undef(v) }
    }
    let toks = pp.preprocess_file(input);
    print_diags(&pp);
    if pp.has_errors() {
        return Err(());
    }
    match cli.mode {
        Mode::Preprocess => {
            write_out(&cli.output, &render(&toks, std.c23())).map_err(|e| eprintln!("epitome-cc: {}", e))?;
            return Ok(None);
        }
        Mode::Macros => {
            write_out(&cli.output, &(pp.macro_defs().join("\n") + "\n")).map_err(|e| eprintln!("epitome-cc: {}", e))?;
            return Ok(None);
        }
        _ => {}
    }
    let ast = epitome_cc::parse::parse(&toks, std).map_err(|e| eprintln!("{}:{}: error: {}", pp.files.name(e.loc.file), e.loc.line, e.msg))?;
    match cli.mode {
        Mode::SyntaxOnly => return Ok(None),
        Mode::DumpAst => {
            for c in ast.children(ast.root) {
                println!("{}", ast.dump(*c));
            }
            return Ok(None);
        }
        _ => {}
    }
    let mut module = epitome_cc::lower::lower(&ast, std).map_err(|e| eprintln!("{}:{}: error: {}", pp.files.name(e.loc.file), e.loc.line, e.msg))?;
    if cli.mode == Mode::EmitIr {
        write_out(&cli.output, &module.to_string()).map_err(|e| eprintln!("epitome-cc: {}", e))?;
        return Ok(None);
    }
    let obj = match (&cli.output, cli.mode) {
        (Some(o), Mode::Object) => o.clone(),
        _ => {
            let stem = input.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "out".into());
            let dir = if cli.mode == Mode::Object { input.parent().map(|p| p.to_path_buf()).unwrap_or_default() } else { std::env::temp_dir() };
            let p = dir.join(format!("{}.{}.o", stem, std::process::id()));
            if cli.mode == Mode::Link {
                temps.push(p.clone());
            }
            p
        }
    };
    let obj = if cli.mode == Mode::Object && cli.output.is_none() { input.with_extension("o") } else { obj };
    epitome_cc::driver::compile(&mut module, &obj, cli.opt).map_err(|e| eprintln!("epitome-cc: {}: {}", input.display(), e))?;
    Ok(Some(obj))
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("epitome-cc: {}", msg);
    eprintln!("usage: epitome-cc [-E | -fsyntax-only | --dump-ast | -S | -c] [-I DIR] [-D N[=V]] [-std=S] [-O0] [-lNAME] [-o OUT] FILE...");
    ExitCode::from(2)
}
