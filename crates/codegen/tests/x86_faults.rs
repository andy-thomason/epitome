//! What the x86-64 back end once got wrong, quietly: programs in LLVM IR
//! (`tests/x86_faults/`) that C seldom makes, compiled here and by clang,
//! and run (on x86-64 Linux, with clang; elsewhere they are compiled only).
//! A program of two modules, functions and their callers, is linked each
//! way, so that both sides of a convention are checked. (C's own are
//! `tests/x86/convert.c` and `aligned.c`, of `x86_programs.rs`.)

use std::path::{Path, PathBuf};
use std::process::Command;

use epitome_codegen::target::Target;
use epitome_codegen::{Options, compile};

/// Masks with lanes of different widths, or given none.
#[test]
fn masks() {
    check("masks", &["masks"], "table_main.c", &[]);
    check("masks-avx2", &["masks"], "table_main.c", &["+avx2"]);
}

/// Integers of odd widths, to and from floats and with constants.
#[test]
fn widths() {
    check("widths", &["widths"], "table_main.c", &[]);
}

/// Results of more values than rax and rdx, or xmm0 and xmm1, hold.
#[test]
fn returns() {
    check("returns", &["returns", "returns_callers"], "table_main.c", &[]);
    check("returns-avx2", &["returns", "returns_callers"], "table_main.c", &["+avx2"]);
}

/// Arguments on the stack in slots wider than 16 bytes, or half there.
#[test]
fn wide_arguments() {
    check("wide-args", &["wide_args", "wide_args_callers"], "table_main.c", &["+avx2"]);
}

/// Big frames stop at a stack's guard page.
#[test]
fn stack_probes() {
    let asm = check("probes", &["probes"], "probes_main.c", &[]).remove(0);
    let body = |f: &str| {
        let at = asm.find(&format!("\n{f}:")).unwrap();
        &asm[at..at + asm[at..].find(".cfi_endproc").unwrap()]
    };
    assert_eq!(body("three_pages").matches("movq $0, 0(%rsp)").count(), 2);
    assert!(body("many_pages").contains("jne ") && body("many_pages").contains(".cfi_def_cfa %r11"));
    assert!(body("aligned").contains("andq $-64, %rsp"));
    for f in ["small", "not_asked"] {
        assert!(!body(f).contains("movq $0"), "{}", body(f));
    }
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(out.status.success(), "{cmd:?}: {}\n{}", out.status, String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Compiles `modules` for x86-64 with `features`, links them with `main` in
/// every mixture of our objects and clang's, and checks that each prints
/// what clang's alone do. Returns our assembly of each.
fn check(name: &str, modules: &[&str], main: &str, features: &[&str]) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/x86_faults");
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("x86-faults-{name}"));
    std::fs::create_dir_all(&tmp).unwrap();
    let t = Target::x86_64();
    let opts = Options { mattr: features.iter().map(|f| f.to_string()).collect(), ..Default::default() };
    let clang = Command::new("clang").arg("--version").output().is_ok_and(|o| o.status.success());
    let runs = cfg!(target_arch = "x86_64") && cfg!(target_os = "linux") && clang;
    if !runs {
        eprintln!("needs clang on x86-64 Linux to run; compiled only");
    }
    let flags: Vec<String> = features.iter().map(|f| f.replace('+', "-m")).collect();
    let (mut asm, mut objects) = (Vec::new(), Vec::new());
    for module in modules {
        let ll = dir.join(format!("{module}.ll"));
        let mut m = epitome_ir::parse_module(&std::fs::read_to_string(&ll).unwrap()).unwrap();
        let c = compile(&t, &mut m, &opts).unwrap_or_else(|e| panic!("{module}: {e}"));
        let (ours, theirs) = (tmp.join(format!("{module}.ours.o")), tmp.join(format!("{module}.theirs.o")));
        std::fs::write(&ours, c.object_file(&t).unwrap()).unwrap();
        asm.push(c.asm);
        if runs {
            run(Command::new("clang").args(["-O1", "-w", "-c"]).args(&flags).arg(&ll).arg("-o").arg(&theirs));
        }
        objects.push([theirs, ours]);
    }
    if !runs {
        return asm;
    }
    // (Bit k of `mix`: whether module k is ours.)
    let outputs: Vec<String> = (0..1usize << modules.len())
        .map(|mix| {
            let exe = tmp.join(format!("run{mix}"));
            run(Command::new("clang")
                .arg("-O1")
                .args(objects.iter().enumerate().map(|(k, o)| &o[mix >> k & 1]))
                .arg(dir.join(main))
                .args(["-lpthread", "-o"])
                .arg(&exe));
            run(&mut Command::new(&exe))
        })
        .collect();
    for (mix, out) in outputs.iter().enumerate() {
        for (k, (ours, want)) in out.lines().zip(outputs[0].lines()).enumerate() {
            assert_eq!(ours, want, "{name}, line {k} (of {modules:?}, ours are {mix:#b})");
        }
        assert_eq!(*out, outputs[0], "{name} ({mix:#b})");
    }
    asm
}
