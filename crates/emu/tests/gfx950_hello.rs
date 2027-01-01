//! Hello, world on the MI355X (gfx950), from Rust source to an output buffer.
//!
//! `kernels/hello` is a Rust kernel. Nightly rustc's AMDGPU backend compiles it to
//! gfx950 assembly (`kernels/hello/build.sh`); this test then
//!
//! 1. assembles that code with Epitome's assembler and the gfx950 description
//!    (`crates/codegen/targets/gfx950`),
//! 2. checks that the bytes are those `llvm-mc -mcpu=gfx950` makes,
//! 3. disassembles them with Epitome's disassembler, and
//! 4. **runs** them: the wave Epitome generated from the same description executes
//!    the kernel with 64 lanes, and the buffer it was given holds `Hello, world!\n`.
//!
//! Two things are done here that an assembler and linker would do: the kernel
//! addresses its string by `symbol@rel32@lo/hi` relocations, which are resolved to
//! numbers once the code and data are placed; and `s_waitcnt vmcnt(0) lgkmcnt(0)` is
//! written as its number, 112 (llvm-mc prints the counters; the entry is a number).
//!
//! Skipped where nightly Rust (with `rust-src`) or an `llvm-mc` that knows gfx950
//! (LLVM 20 or later; `LLVM_MC` names one) is not installed.

use std::io::Write;
use std::process::{Command, Stdio};

use epitome_codegen::abi::Syntax;
use epitome_codegen::assembler::Assembler;
use epitome_codegen::mir;
use epitome_codegen::object::SectionKind;
use epitome_codegen::target::Target;
use epitome_emu::{Stop, generated::gfx950};

const CODE: u64 = 0x1000;
const KERNARG: u64 = 0x3000;
const OUT: u64 = 0x4000;
const DATA: u64 = 0x20000;

fn gfx950() -> Target {
    Target::load_path(&format!("{}/../codegen/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn llvm_mc() -> Option<String> {
    let names = std::env::var("LLVM_MC").map(|n| vec![n]).unwrap_or_else(|_| {
        vec!["llvm-mc-22".into(), "llvm-mc-20".into(), "/usr/lib/llvm-20/bin/llvm-mc".into(), "llvm-mc".into()]
    });
    names.into_iter().find(|n| {
        Command::new(n).args(["-triple=amdgcn-amd-amdhsa", "-mcpu=gfx950", "--version"]).output().is_ok_and(|o| {
            let v = String::from_utf8_lossy(&o.stdout);
            let major = v.split("version ").nth(1).and_then(|r| r.split('.').next()?.parse::<u32>().ok());
            v.contains("amdgcn") && major.is_some_and(|m| m >= 20)
        })
    })
}

/// The kernel's assembly, from rustc; `None` if there is no nightly to build it.
fn compile_kernel() -> Option<String> {
    let dir = format!("{}/kernels/hello", env!("CARGO_MANIFEST_DIR"));
    if !Command::new("rustc").args(["+nightly", "--version"]).output().is_ok_and(|o| o.status.success()) {
        return None;
    }
    let out = Command::new("sh").arg(format!("{dir}/build.sh")).output().unwrap();
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        // (No rust-src, or no network for build-std's crates: not a failure of ours.)
        if err.contains("rust-src") || err.contains("Could not resolve") || err.contains("failed to download") {
            eprintln!("skipped: cannot build the kernel: {err}");
            return None;
        }
        panic!("kernel did not compile:\n{err}");
    }
    Some(std::fs::read_to_string(format!("{dir}/hello.s")).unwrap())
}

/// The kernel's instructions and labels: from `hello:` to its `s_endpgm`.
fn kernel_body(asm: &str) -> Vec<String> {
    let mut lines = asm.lines().skip_while(|l| l.trim() != "hello:").skip(1);
    let mut body = Vec::new();
    for l in &mut lines {
        let l = l.split(';').next().unwrap().trim();
        if l.is_empty() {
            continue;
        }
        body.push(l.to_string());
        if l == "s_endpgm" {
            break;
        }
    }
    body
}

/// The bytes of the kernel's string: the `.ascii` after the label that ends `MESSAGE:`.
fn message(asm: &str) -> Vec<u8> {
    let mut lines = asm.lines().skip_while(|l| !l.trim_end().ends_with("MESSAGE:"));
    let line = lines.find(|l| l.trim_start().starts_with(".ascii")).expect("the message");
    let s = line.split_once('"').unwrap().1.rsplit_once('"').unwrap().0;
    let (mut out, mut it) = (Vec::new(), s.bytes().peekable());
    while let Some(b) = it.next() {
        if b != b'\\' {
            out.push(b);
            continue;
        }
        match it.next().unwrap() {
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            d @ b'0'..=b'7' => {
                let mut v = (d - b'0') as u32;
                for _ in 0..2 {
                    if let Some(&n @ b'0'..=b'7') = it.peek() {
                        v = v * 8 + (n - b'0') as u32;
                        it.next();
                    }
                }
                out.push(v as u8);
            }
            other => panic!("unknown escape \\{}", other as char),
        }
    }
    out
}

/// What llvm-mc makes of `text`: the code of the object file it writes (labels
/// resolved: `--show-encoding` leaves a branch to a label unresolved), taken out with
/// llvm-objcopy from beside it.
fn llvm_bytes(mc: &str, text: &str) -> Vec<u8> {
    let objcopy = mc.replacen("llvm-mc", "llvm-objcopy", 1);
    let tmp = std::env::temp_dir();
    let (obj, bin) = (tmp.join(format!("epitome-hello-{}.o", std::process::id())), tmp.join(format!("epitome-hello-{}.bin", std::process::id())));
    let mut child = Command::new(mc)
        .args(["-triple=amdgcn-amd-amdhsa", "-mcpu=gfx950", "-filetype=obj", "-o"])
        .arg(&obj)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let text = text.to_string();
    std::thread::spawn(move || stdin.write_all(text.as_bytes()).unwrap());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "llvm-mc: {}", String::from_utf8_lossy(&out.stderr));
    let st = Command::new(&objcopy).args(["-O", "binary", "--only-section=.text"]).arg(&obj).arg(&bin).status().unwrap();
    assert!(st.success(), "{objcopy} failed");
    let bytes = std::fs::read(&bin).unwrap();
    let _ = (std::fs::remove_file(&obj), std::fs::remove_file(&bin));
    bytes
}

fn assemble(t: &Target, text: &str) -> Vec<u8> {
    let a = Assembler::new(t).assemble(text, Some(Syntax::Elf)).unwrap_or_else(|e| panic!("{e}\n{text}"));
    a.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone()
}

/// The body with what a linker would do done: `s_waitcnt`'s counters as a number, and
/// the two `symbol@rel32` literals of the address computation as the numbers they
/// resolve to with the string at `DATA` and the code at `CODE`.
fn resolve(t: &Target, body: &[String]) -> Vec<String> {
    let waitcnt = |l: &String| if l.starts_with("s_waitcnt vmcnt(0) lgkmcnt(0)") { "s_waitcnt 112".to_string() } else { l.clone() };
    let mut out: Vec<String> = body.iter().map(waitcnt).collect();
    let Some(lo) = out.iter().position(|l| l.contains("@rel32@lo")) else { return out };
    // (The address of the instruction with the low half: the code before it, assembled.)
    // (Labels give no bytes: they are put on the end, for the branches before the string.)
    let labels: Vec<&String> = out.iter().filter(|l| l.ends_with(':')).collect();
    let prefix = out[..lo].iter().chain(labels).cloned().collect::<Vec<_>>().join("\n") + "\n";
    let before = assemble(t, &prefix);
    let at = CODE + before.len() as u64;
    // s_getpc_b64 gives the address of the next instruction: this one. The literal is at
    // +4 in it, and `+4` is the addend: S + 4 - (at + 4) = S - at; likewise for the high
    // half, whose literal is in the instruction 8 bytes on (`+12`).
    let delta = DATA.wrapping_sub(at);
    let last = |line: &str, v: u32| format!("{}, {v:#x}", line.rsplit_once(", ").unwrap().0);
    out[lo] = last(&out[lo], delta as u32);
    out[lo + 1] = last(&out[lo + 1], (delta >> 32) as u32);
    out
}

#[test]
fn rust_hello_kernel_runs_on_the_emulated_mi355x() {
    let (Some(mc), Some(asm)) = (llvm_mc(), compile_kernel()) else {
        eprintln!("skipped: needs nightly rustc and llvm-mc 20 or later");
        return;
    };
    let t = gfx950();
    let body = resolve(&t, &kernel_body(&asm));
    assert!(body.len() > 5 && body.last().unwrap() == "s_endpgm", "kernel body: {body:?}");
    let text = body.join("\n") + "\n";
    println!("{text}");

    // Epitome's assembler and llvm-mc agree on every byte.
    let code = assemble(&t, &text);
    assert_eq!(code, llvm_bytes(&mc, &text), "Epitome and llvm-mc encode the kernel differently");

    // And its disassembler gives each instruction's mnemonic back.
    let (mut pc, mut names) = (0, Vec::new());
    while pc < code.len() {
        let (line, len) = mir::disassemble(&t, &code[pc..], pc as u64);
        println!("{pc:4x}: {line}");
        names.push(line.split_whitespace().next().unwrap().to_string());
        pc += len;
    }
    let wanted: Vec<_> =
        body.iter().filter(|l| !l.ends_with(':')).map(|l| l.split_whitespace().next().unwrap().to_string()).collect();
    assert_eq!(names, wanted);

    // Run it: 64 lanes, the buffer's address in the kernel argument segment, which s[4:5]
    // points to. Lane i writes byte i of the message, for i < 14.
    let message = message(&asm);
    assert_eq!(message, b"Hello, world!\n");
    let mut gpu = gfx950::gpu(t);
    gpu.mem.write_bytes(CODE, &code);
    gpu.mem.write_bytes(DATA, &message);
    gpu.mem.write_uint(KERNARG, 8, OUT);
    gpu.mem.write_bytes(OUT, &[b'.'; 64]);
    gpu.wave.pc = CODE;
    gpu.launch(64, KERNARG);
    assert_eq!(gpu.run(None, 10_000).unwrap(), Stop::Reached, "ran {} instructions", gpu.retired);
    assert!(gpu.wave.halted);

    let mut out = [0u8; 64];
    gpu.mem.read_bytes(OUT, &mut out).unwrap();
    assert_eq!(&out[..14], b"Hello, world!\n", "the buffer holds {:?}", String::from_utf8_lossy(&out[..20]));
    assert!(out[14..].iter().all(|&b| b == b'.'), "lanes 14 and up must not write");
    assert_eq!(gpu.wave.exec, (1 << 14) - 1, "EXEC is the lanes that wrote");
    println!("{} instructions retired; the buffer reads {:?}", gpu.retired, String::from_utf8_lossy(&out[..14]));
}
