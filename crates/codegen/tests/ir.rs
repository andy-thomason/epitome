//! Hand-written IR for what crates' code showed us we did wrong or not at
//! all: each `tests/ir/NAME.ll`, built by us and by clang, linked with
//! `NAME.main.c` (built by clang) and run on this machine; the two must
//! print the same. On an AArch64 Mac with clang, or on x86-64 Linux (with
//! its triple and data layout, leaving out what calls AArch64's
//! intrinsics). A file with the line `; clang cannot build this` is built
//! by us only, and its driver checks the results itself (and fails if
//! they are wrong).
//!
//! On x86-64 Linux with what `qemu/mod.rs` needs, they are built and run
//! for AArch64 Linux too, AArch64's intrinsics included; those with the
//! line `; for AArch64 Linux` (AAPCS64's `va_list`), only so, and those
//! with `; for AArch64` (its results in registers), not for x86-64.

use std::path::{Path, PathBuf};
use std::process::Command;

mod qemu;

use epitome_codegen::target::Target;
use epitome_codegen::{Options, compile};

/// What a test whose driver says `// links: compiler-builtins` links too:
/// the runtime's functions (quad precision's `__addtf3`...) from Rust's
/// compiler_builtins, and the symbol it expects of a Rust program.
fn runtime(main: &std::path::Path, tmp: &std::path::Path) -> Vec<std::path::PathBuf> {
    let text = std::fs::read_to_string(main).unwrap_or_default();
    if !text.contains("// links: compiler-builtins") {
        return Vec::new();
    }
    let Ok(o) = Command::new("rustc").arg("--print").arg("sysroot").output() else { return Vec::new() };
    let lib = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()).join("lib/rustlib/aarch64-apple-darwin/lib");
    let Some(rlib) = std::fs::read_dir(&lib).ok().and_then(|d| {
        d.filter_map(|e| e.ok().map(|e| e.path())).find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("libcompiler_builtins-") && n.ends_with(".rlib"))
        })
    }) else {
        return Vec::new();
    };
    let stub = tmp.join("rust_eh_personality.c");
    std::fs::write(&stub, "void rust_eh_personality(void) {}\n").unwrap();
    vec![stub, rlib]
}

fn output(obj: &std::path::Path, main: &std::path::Path, exe: &std::path::Path) -> Result<String, String> {
    let extra = runtime(main, exe.parent().unwrap());
    let st = Command::new("clang")
        .arg(obj)
        .arg(main)
        .args(&extra)
        .arg("-lm")
        .arg("-o")
        .arg(exe)
        .status()
        .map_err(|e| e.to_string())?;
    if !st.success() {
        return Err(format!("linking {} failed", exe.display()));
    }
    let o = Command::new(exe).output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err(format!("{} failed", exe.display()));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

fn has_line(src: &str, line: &str) -> bool {
    src.lines().any(|l| l == line)
}

#[test]
fn ir_behaves_as_clangs_build() {
    let x86 = cfg!(target_arch = "x86_64") && cfg!(target_os = "linux");
    let ok = (cfg!(target_arch = "aarch64") && cfg!(target_os = "macos") || x86)
        && Command::new("clang").arg("--version").output().is_ok_and(|o| o.status.success());
    if !ok {
        eprintln!("needs clang on an AArch64 Mac or x86-64 Linux; skipping");
        return;
    }
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/ir");
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ir");
    std::fs::create_dir_all(&tmp).unwrap();
    let t = if x86 { Target::x86_64() } else { Target::aarch64() };
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".ll").map(str::to_string))
        .collect();
    names.sort();
    let mut failures = Vec::new();
    for name in &names {
        let ll = dir.join(format!("{name}.ll"));
        let main = dir.join(format!("{name}.main.c"));
        let mut ll = ll;
        // (AArch64's own, and Linux's for it.)
        let text = std::fs::read_to_string(&ll).unwrap();
        if has_line(&text, "; for AArch64 Linux") || (x86 && has_line(&text, "; for AArch64")) {
            continue;
        }
        // (x86-64's own tests only there.)
        if !x86 && std::fs::read_to_string(&ll).unwrap().contains("target triple = \"x86_64") {
            continue;
        }
        if x86 {
            // This machine's triple and layout; not AArch64's intrinsics.
            let text = std::fs::read_to_string(&ll).unwrap();
            // (Nor number_minmax: of two NaNs, clang's x86 build returns a
            // signalling one as it is, where LLVM's reference says a quiet
            // one, as ours does.)
            // (Nor module_asm, whose assembly is AArch64's.)
            if text.contains("@llvm.aarch64.") || ["number_minmax", "module_asm"].contains(&name.as_str()) {
                continue;
            }
            let text: String = text
                .lines()
                .map(|l| match l {
                    l if l.starts_with("target triple") => "target triple = \"x86_64-unknown-linux-gnu\"".to_string(),
                    l if l.starts_with("target datalayout") => String::new(),
                    l => l.to_string(),
                })
                .collect::<Vec<_>>()
                .join("\n");
            ll = tmp.join(format!("{name}.x86.ll"));
            std::fs::write(&ll, text).unwrap();
        }
        let run = || -> Result<(), String> {
            let src = std::fs::read_to_string(&ll).map_err(|e| e.to_string())?;
            let mut m = epitome_ir::parse_module(&src).map_err(|e| format!("{e:?}"))?;
            let ours = tmp.join(format!("{name}.ours.o"));
            std::fs::write(&ours, compile(&t, &mut m, &Options::default())?.object_file(&t)?).unwrap();
            if src.lines().any(|l| l == "; clang cannot build this") {
                output(&ours, &main, &tmp.join(format!("{name}.ours")))?;
                println!("ok {name}");
                return Ok(());
            }
            let theirs = tmp.join(format!("{name}.clang.o"));
            let st = Command::new("clang").arg("-c").arg(&ll).arg("-o").arg(&theirs).status().unwrap();
            if !st.success() {
                return Err("clang could not build it".into());
            }
            let a = output(&ours, &main, &tmp.join(format!("{name}.ours")))?;
            let b = output(&theirs, &main, &tmp.join(format!("{name}.clang")))?;
            if a != b {
                return Err("differs from clang's build".into());
            }
            println!("ok {name}");
            Ok(())
        };
        if let Err(e) = run() {
            failures.push(format!("{name}: {e}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The same for AArch64 Linux, under qemu.
#[test]
fn ir_behaves_as_clangs_build_for_aarch64_linux() {
    let Some(tools) = qemu::tools() else {
        eprintln!("needs x86-64 Linux with clang, qemu-aarch64 and rustup's aarch64-unknown-linux-musl; skipping");
        return;
    };
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/ir");
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ir-aarch64-linux");
    std::fs::create_dir_all(&tmp).unwrap();
    let t = Target::aarch64();
    let only = std::env::var("EPITOME_IR").ok();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".ll").map(str::to_string))
        .filter(|n| only.as_ref().is_none_or(|o| n.contains(o.as_str())))
        .collect();
    names.sort();
    let stub = tmp.join("personality.c");
    std::fs::write(&stub, "void rust_eh_personality(void) {}\n").unwrap();
    let mut failures = Vec::new();
    for name in &names {
        let main = dir.join(format!("{name}.main.c"));
        let text = std::fs::read_to_string(dir.join(format!("{name}.ll"))).unwrap();
        // (Nor module_asm, whose assembly is Mach-O's.)
        if text.contains("target triple = \"x86_64") || name == "module_asm" {
            continue;
        }
        let src: String = std::iter::once("target triple = \"aarch64-unknown-linux-gnu\"")
            .chain(text.lines().filter(|l| !l.starts_with("target triple") && !l.starts_with("target datalayout")))
            .flat_map(|l| [l, "\n"])
            .collect();
        // (A way to probe the stack that is macOS's.)
        let src = src.replace("\"probe-stack\"=\"__chkstk_darwin\"", "");
        let output = |obj: &Path, exe: &Path| -> Result<String, String> {
            tools.link(&["-march=armv8.2-a+fp16"], &[&stub, &main, obj], exe)?;
            let o = Command::new(&tools.qemu).args(["-cpu", "max"]).arg(exe).output().map_err(|e| e.to_string())?;
            if !o.status.success() {
                return Err(format!("{} failed: {}", exe.display(), String::from_utf8_lossy(&o.stderr)));
            }
            Ok(String::from_utf8_lossy(&o.stdout).into_owned())
        };
        let run = || -> Result<(), String> {
            let ll = tmp.join(format!("{name}.ll"));
            std::fs::write(&ll, &src).unwrap();
            let mut m = epitome_ir::parse_module(&src).map_err(|e| format!("{e:?}"))?;
            let ours = tmp.join(format!("{name}.ours.o"));
            std::fs::write(&ours, compile(&t, &mut m, &Options::default())?.object_file(&t)?).unwrap();
            let a = output(&ours, &tmp.join(format!("{name}.ours")))?;
            if src.lines().any(|l| l == "; clang cannot build this") {
                return Ok(());
            }
            let theirs = tmp.join(format!("{name}.clang.o"));
            tools.build_ir(&ll, &theirs)?;
            let b = output(&theirs, &tmp.join(format!("{name}.clang")))?;
            if a != b {
                return Err(format!("differs from clang's build:\nours:\n{a}\nclang's:\n{b}"));
            }
            Ok(())
        };
        match run() {
            Ok(()) => println!("ok {name}"),
            Err(e) => failures.push(format!("{name}: {e}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
