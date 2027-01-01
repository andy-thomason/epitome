//! The matrix instructions of the MI355X: Epitome's assembler against llvm-mc.
//!
//! Every MFMA and SMFMAC the description has is assembled in several operand
//! shapes (`v` and `a` registers, the constant 0, `a` sources, `cbsz`/`abid`/`blgp`) and the
//! bytes compared with those of `llvm-mc -mcpu=gfx950`; the disassembler must give
//! each mnemonic back. Skipped without an llvm-mc that knows gfx950 (LLVM 20+).

use std::io::Write;
use std::process::{Command, Stdio};

use epitome_codegen::abi::Syntax;
use epitome_codegen::assembler::Assembler;
use epitome_codegen::mir;
use epitome_codegen::object::SectionKind;
use epitome_codegen::target::Target;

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

fn llvm_bytes(mc: &str, text: &str) -> Vec<u8> {
    let objcopy = mc.replacen("llvm-mc", "llvm-objcopy", 1);
    let tmp = std::env::temp_dir();
    let id = std::process::id();
    let (obj, bin) = (tmp.join(format!("epitome-mfma-{id}.o")), tmp.join(format!("epitome-mfma-{id}.bin")));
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
    assert!(Command::new(&objcopy).args(["-O", "binary", "--only-section=.text"]).arg(&obj).arg(&bin).status().unwrap().success());
    let bytes = std::fs::read(&bin).unwrap();
    let _ = (std::fs::remove_file(&obj), std::fs::remove_file(&bin));
    bytes
}

/// One tuple of `n` registers from `r`, in `v` or `a`.
fn tuple(c: char, r: u32, n: u32) -> String {
    if n == 1 { format!("{c}{r}") } else { format!("{c}[{r}:{}]", r + n - 1) }
}

#[test]
fn mfma_assembles_as_llvm_mc_does() {
    let Some(mc) = llvm_mc() else {
        eprintln!("skipped: needs llvm-mc 20 or later");
        return;
    };
    let t = Target::load_path(&format!("{}/../codegen/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap();
    // The widths come from the description's own entries: each instruction's
    // operand tables are named `mfma_t<registers>`.
    let src = std::fs::read_to_string(format!("{}/../codegen/targets/gfx950/20-vector.ll", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut lines = Vec::new();
    for l in src.lines().filter(|l| l.starts_with("define void @V_") && l.contains(".VOP3P_MFMA")) {
        let full = l["define void @".len()..].split('(').next().unwrap();
        let name = full.split('.').next().unwrap().to_lowercase();
        let w = |op: &str| -> u32 {
            let e = &l[..l.find(&format!("%{op}")).unwrap()];
            let t = e.rsplit("\"mfma_").next().unwrap();
            t.trim_start_matches(|c: char| c.is_alphabetic()).split('"').next().unwrap().parse().unwrap()
        };
        let (d, a, b) = (w("vdst"), w("src0"), w("src1"));
        let (zero, acc, sparse) = (full.ends_with(".zero"), full.contains(".acc"), name.contains("smfmac"));
        let c = if sparse { 1 } else { d };
        let x = if acc { 'a' } else { 'v' };
        let src2 = |r| if sparse { "v8".to_string() } else if zero { "0".to_string() } else { tuple(x, r, c) };
        lines.push(format!("{name} {}, {}, {}, {}", tuple(x, 16, d), tuple('v', 32, a), tuple('v', 64, b), src2(16)));
        // Sources of `a` registers, and every modifier.
        let more = if sparse { "cbsz:1 abid:2" } else if name.contains("f64") { "cbsz:1 abid:2 neg:[1,0,1]" } else { "cbsz:1 abid:2 blgp:3" };
        lines.push(format!("{name} {}, {}, {}, {} {more}", tuple(x, 0, d), tuple('a', 4, a), tuple('a', 64, b), src2(0)));
    }
    assert!(lines.len() > 100, "{} lines", lines.len());
    let text = lines.join("\n") + "\n";
    let a = Assembler::new(&t).assemble(&text, Some(Syntax::Elf)).unwrap_or_else(|e| panic!("{e}"));
    let code = a.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone();
    let want = llvm_bytes(&mc, &text);
    assert_eq!(code.len(), want.len());
    for (k, line) in lines.iter().enumerate() {
        assert_eq!(code[k * 8..k * 8 + 8], want[k * 8..k * 8 + 8], "line {k}: {line}");
    }
    // And back.
    for (k, line) in lines.iter().enumerate() {
        let (d, n) = mir::disassemble(&t, &code[k * 8..], 0);
        assert_eq!(n, 8);
        assert_eq!(d.split_whitespace().next(), line.split_whitespace().next(), "{d} <- {line}");
        assert_eq!(d.replace(' ', ""), line.replace(' ', ""), "line {k}");
    }
    println!("{} instructions agree", lines.len());
}
