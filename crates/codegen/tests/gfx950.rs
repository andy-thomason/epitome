//! The gfx950 (CDNA4, MI355X) description's own checks, that every entry
//! encodes, decodes and disassembles as itself; and its sample lines against
//! LLVM's assembler (`llvm-mc -mcpu=gfx950`), which must take each and give
//! the same bytes.
//!
//! The second is skipped when there is no llvm-mc 20 or later with the AMDGPU
//! target (`LLVM_MC` names one; otherwise a few names are tried).

use std::io::Write;
use std::process::{Command, Stdio};

use epitome_codegen::abi::Syntax;
use epitome_codegen::assembler::Assembler;
use epitome_codegen::check;
use epitome_codegen::target::Target;

fn gfx950() -> Target {
    Target::load_path(&format!("{}/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Our bytes for one line, or why there are none.
fn assemble(asm: &Assembler, line: &str) -> Result<Vec<u8>, String> {
    asm.assemble(&format!("\t{line}\n"), Some(Syntax::Elf))
        .map(|a| a.object.sections.iter().flat_map(|s| s.data.clone()).collect())
        .map_err(|e| e.to_string())
}

#[test]
fn description_passes_its_checks() {
    let report = check::check(&gfx950());
    for name in ["encodings", "assembly"] {
        let s = report.sections.iter().find(|s| s.name == name).unwrap();
        assert!(s.errors.is_empty(), "{}", report.render(true));
    }
}

/// A vector instruction reads one scalar value (the constant bus), however
/// many of its operands are that value. (What is taken and refused here is
/// what llvm-mc 20 takes and refuses.)
/// Operations on 64-bit values: their registers start at an even one.
#[test]
fn sixty_four_bit_operations_assemble() {
    let t = gfx950();
    let asm = Assembler::new(&t);
    for line in [
        "v_add_f64 v[0:1], v[2:3], v[4:5]",
        "v_mul_f64 v[0:1], -v[2:3], |v[4:5]|",
        "v_fma_f64 v[0:1], v[2:3], s[4:5], v[6:7]",
        "v_fmac_f64_e32 v[0:1], v[2:3], v[4:5]",
        "v_lshlrev_b64 v[0:1], 3, v[2:3]",
        "v_cmp_lt_f64_e64 s[0:1], v[2:3], v[4:5]",
        "v_cmp_eq_u64_e64 vcc, s[2:3], v[4:5]",
        "v_mad_u64_u32 v[0:1], vcc, v2, v3, v[4:5]",
        "v_div_fmas_f64 v[0:1], v[2:3], v[4:5], v[6:7]",
        "v_pk_fma_f32 v[0:1], v[2:3], v[4:5], v[6:7]",
        "s_and_b64 exec, exec, vcc",
        "s_cselect_b64 s[0:1], s[2:3], -1",
    ] {
        assert!(assemble(&asm, line).is_ok(), "refused: {line}");
    }
    for line in [
        "v_add_f64 v[0:1], v[3:4], v[4:5]",
        "v_add_f64 v[1:2], v[2:3], v[4:5]",
        "v_add_f64 v[0:1], s[2:3], s[4:5]",
        "s_and_b64 s[0:1], s[3:4], vcc",
    ] {
        assert!(assemble(&asm, line).is_err(), "taken: {line}");
    }
}

#[test]
fn a_vector_instruction_reads_one_scalar() {
    let t = gfx950();
    let asm = Assembler::new(&t);
    for line in [
        "v_add_f32_e64 v0, s2, v1",
        "v_add_f32_e64 v0, s2, s2",
        "v_add_f32_e64 v0, -s2, |s2|",
        "v_add_f32_e64 v0, 1.0, s2",
        "v_add_f32_e64 v0, src_scc, src_scc",
        "v_fma_f32 v0, s2, s2, s2",
        "v_fma_f32 v0, 1.0, 2.0, s3",
        "v_pk_add_f16 v0, s2, s2",
        "v_ldexp_f64 v[0:1], s[2:3], v1",
        "v_ldexp_f64 v[0:1], src_scc, src_scc",
        "v_lshl_add_u64 v[0:1], s[2:3], 1, s[2:3]",
    ] {
        assert!(assemble(&asm, line).is_ok(), "refused: {line}");
    }
    for line in [
        "v_add_f32_e64 v0, s2, s3",
        "v_add_f32_e64 v0, s2, vcc_lo",
        "v_add_f32_e64 v0, m0, s2",
        "v_add_f32_e64 v0, s2, src_scc",
        "v_add_f32_e64 v0, src_shared_base, src_scc",
        "v_fma_f32 v0, s2, v1, s3",
        "v_fma_f32 v0, v1, s2, s3",
        "v_pk_add_f16 v0, s2, s3",
        "v_cmp_lt_f32_e64 s[0:1], s2, s3",
        // (Of two sizes, they are two.)
        "v_ldexp_f64 v[0:1], s[2:3], s2",
        "v_ldexp_f64 v[0:1], vcc, vcc_lo",
        "v_lshl_add_u64 v[0:1], s[2:3], 1, s[4:5]",
    ] {
        assert!(assemble(&asm, line).is_err(), "taken: {line}");
    }
}

fn llvm_mc() -> Option<String> {
    let names = std::env::var("LLVM_MC").map(|n| vec![n]).unwrap_or_else(|_| {
        ["llvm-mc-22", "llvm-mc-21", "llvm-mc-20", "/usr/lib/llvm-20/bin/llvm-mc", "llvm-mc"].map(String::from).to_vec()
    });
    names.into_iter().find(|n| {
        Command::new(n).arg("--version").output().is_ok_and(|o| {
            let v = String::from_utf8_lossy(&o.stdout);
            let major = v.split("version ").nth(1).and_then(|r| r.split('.').next()?.parse::<u32>().ok());
            v.contains("amdgcn") && major.is_some_and(|m| m >= 20)
        })
    })
}

/// llvm-mc's bytes for each line; `None` for a line it refuses, and empty for
/// one with a fixup for bytes (a branch to a label).
fn their_bytes(mc: &str, lines: &[String]) -> Vec<Option<Vec<u8>>> {
    let mut child = Command::new(mc)
        .args(["-triple=amdgcn-amd-amdhsa", "-mcpu=gfx950", "-show-encoding"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let out = child.wait_with_output().unwrap();
    let refused: std::collections::HashSet<usize> = String::from_utf8_lossy(&out.stderr)
        .lines()
        .filter(|l| l.contains("error"))
        .filter_map(|l| l.strip_prefix("<stdin>:")?.split(':').next()?.parse::<usize>().ok())
        .map(|n| n - 1)
        .collect();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut read = text.lines().filter_map(|l| {
        let enc = l.split_once("; encoding: [")?.1.trim_end_matches(']');
        let bytes: Option<Vec<u8>> =
            enc.split(',').map(|b| b.trim().strip_prefix("0x").and_then(|h| u8::from_str_radix(h, 16).ok())).collect();
        Some(bytes.unwrap_or_default())
    });
    (0..lines.len()).map(|k| if refused.contains(&k) { None } else { read.next() }).collect()
}

#[test]
fn sample_lines_assemble_as_llvm_mcs() {
    let Some(mc) = llvm_mc() else {
        eprintln!("needs llvm-mc 20 or later with the AMDGPU target; skipping");
        return;
    };
    let t = gfx950();
    let asm = Assembler::new(&t);
    // Each sample line, without its label and comment.
    let lines: Vec<String> = check::sample_assembly(&t, Syntax::Elf, 3)
        .lines()
        .filter_map(|l| l.split_once(":\t"))
        .map(|(_, l)| l.split_once('\t').map_or(l, |(l, _)| l).trim().to_string())
        .collect();
    let mut wrong = Vec::new();
    for (line, their) in lines.iter().zip(their_bytes(&mc, &lines)) {
        match (their, assemble(&asm, line)) {
            (None, _) => wrong.push(format!("{line}: llvm-mc refuses it")),
            (Some(b), _) if b.is_empty() => {}
            (Some(b), Ok(ours)) if b == ours => {}
            (Some(b), ours) => wrong.push(format!("{line}: ours {ours:02x?}, llvm-mc's {b:02x?}")),
        }
    }
    eprintln!("{} lines; {} differ", lines.len(), wrong.len());
    assert!(wrong.is_empty(), "{} of {} differ:\n{}", wrong.len(), lines.len(), wrong[..wrong.len().min(40)].join("\n"));
}
