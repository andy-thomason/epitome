//! The matrix instructions run: assembled `v_mfma_*` against a plain matrix multiply.
//!
//! The operands are placed in registers by the layout AMD documents (see `mfma.rs`),
//! written out again here, element by element; the values are small integers so every
//! sum is exact in every format, and the result must equal `C + A·B` to the bit.
//! (This checks the arithmetic, the number formats, the register tuples, `a` and `v`
//! files and the constant-zero accumulator: it cannot check the layout against silicon.)

use epitome_codegen::abi::Syntax;
use epitome_codegen::assembler::Assembler;
use epitome_codegen::object::SectionKind;
use epitome_codegen::target::Target;
use epitome_emu::mfma::{In, Spec};
use epitome_emu::{Error, Stop, generated::gfx950};

const CODE: u64 = 0x1000;

fn t() -> Target {
    Target::load_path(&format!("{}/../codegen/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// A small deterministic pseudo-random integer in -4..=4.
fn val(seed: &mut u64) -> i32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 33) % 9) as i32 - 4
}

/// The bits of the integer `x` in the input format.
fn enc(f: In, x: i32) -> u64 {
    match f {
        In::I8 => x as i8 as u8 as u64,
        In::F32 => (x as f32).to_bits() as u64,
        In::F64 => (x as f64).to_bits(),
        // (The format's codes: the one whose value is x. Decoding is checked on its own.)
        _ => (0..(1u64 << f.bits())).find(|&c| f.value(c) == x as f64 && !(x == 0 && c >> (f.bits() - 1) == 1)).unwrap(),
    }
}

fn run(name: &str, acc: bool, zero: bool) {
    let spec = Spec::parse(&name.to_uppercase()).unwrap();
    let (m, n, k, nb) = (spec.m as usize, spec.n as usize, spec.k as usize, spec.blocks as usize);
    let (ea, ed) = (m * k * nb / 64, m * n * nb / 64);
    let mut seed = 12345 + name.len() as u64;
    let a: Vec<i32> = (0..nb * m * k).map(|_| val(&mut seed)).collect();
    let b: Vec<i32> = (0..nb * k * n).map(|_| val(&mut seed)).collect();
    let c: Vec<i32> = (0..nb * m * n).map(|_| val(&mut seed) * 3).collect();

    let mut gpu = gfx950::gpu(t());
    // (Launching first: it puts the lane number in v0.)
    gpu.launch(64, 0);
    gpu.wave.vgpr[0] = [0; 64];
    // Registers: A at v0.., B at v16.., C/D at 32.. (the D at 128..).
    let (ra, rb, rc, rd) = (0usize, 16usize, 32usize, 128usize);
    let put = |gpu: &mut epitome_emu::Gpu, a_file: bool, r0: usize, lane: usize, j: usize, bits: u32, v: u64| {
        let file = if a_file { &mut gpu.wave.agpr } else { &mut gpu.wave.vgpr };
        let off = j as u32 * bits;
        let w = r0 + (off / 32) as usize;
        match bits {
            64 => {
                file[w][lane] = v as u32;
                file[w + 1][lane] = (v >> 32) as u32;
            }
            32 => file[w][lane] = v as u32,
            _ => file[w][lane] |= (v as u32) << (off % 32),
        }
    };
    let groups = (k / ea).max(1);
    for b_ in 0..nb {
        for kk in 0..k {
            let (g, j) = (b_ * groups + kk / ea, kk % ea);
            for i in 0..m {
                put(&mut gpu, false, ra, i + m * g, j, spec.a.bits(), enc(spec.a, a[(b_ * m + i) * k + kk]));
            }
            for col in 0..n {
                put(&mut gpu, false, rb, col + n * g, j, spec.b.bits(), enc(spec.b, b[(b_ * k + kk) * n + col]));
            }
        }
    }
    // C: element e of lane l is at (block, row, col) — AMD's table for each size.
    let at = |e: usize, l: usize| match m {
        4 => (l / 4, e, l % 4),
        16 => (e / 4, 4 * (l / 16) + e % 4, l % 16),
        _ => (e / 16, 8 * ((e % 16) / 4) + 4 * (l / 32) + e % 4, l % 32),
    };
    let (obits, f64out) = (if name.contains("f64") { 64 } else { 32 }, name.contains("f64"));
    for l in 0..64 {
        for e in 0..ed {
            let (b_, i, j) = at(e, l);
            let x = c[(b_ * m + i) * n + j];
            let bits = if f64out { (x as f64).to_bits() } else if spec.out == epitome_emu::mfma::Out::I32 { x as u32 as u64 } else { (x as f32).to_bits() as u64 };
            put(&mut gpu, acc, rc, l, e, obits, bits);
        }
    }

    let regs = |r: usize, n: usize, c: char| format!("{c}[{r}:{}]", r + n - 1);
    let (na, nbr, nd) = (ea * spec.a.bits() as usize / 32, ea * spec.b.bits() as usize / 32, ed * obits as usize / 32);
    let x = if acc { 'a' } else { 'v' };
    let src2 = if zero { "0".to_string() } else { regs(rc, nd, x) };
    let text = format!(
        "{name} {}, {}, {}, {src2}\ns_endpgm\n",
        regs(rd, nd, x),
        regs(ra, na.max(2), 'v').replace(&format!("{}]", ra + na.max(2) - 1), &format!("{}]", ra + na.max(2) - 1)),
        regs(rb, nbr.max(2), 'v'),
    );
    // (A one-register source is written `v0`, a longer one as a tuple.)
    let text = text
        .replace(&format!("v[{ra}:{}]", ra + na.max(2) - 1), &if na == 1 { format!("v{ra}") } else { format!("v[{ra}:{}]", ra + na - 1) })
        .replace(&format!("v[{rb}:{}]", rb + nbr.max(2) - 1), &if nbr == 1 { format!("v{rb}") } else { format!("v[{rb}:{}]", rb + nbr - 1) });
    let asm = Assembler::new(&gpu.target).assemble(&text, Some(Syntax::Elf)).unwrap_or_else(|e| panic!("{e}\n{text}"));
    let code = asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone();
    gpu.mem.write_bytes(CODE, &code);
    gpu.wave.pc = CODE;
    assert_eq!(gpu.run(None, 100).unwrap(), Stop::Reached, "{text}");

    for l in 0..64 {
        for e in 0..ed {
            let (b_, i, j) = at(e, l);
            let want = (if zero { 0 } else { c[(b_ * m + i) * n + j] }) + (0..k).map(|kk| a[(b_ * m + i) * k + kk] * b[(b_ * k + kk) * n + j]).sum::<i32>();
            let file = if acc { &gpu.wave.agpr } else { &gpu.wave.vgpr };
            let got = if f64out {
                let w = rd + e * 2;
                f64::from_bits(file[w][l] as u64 | (file[w + 1][l] as u64) << 32) as i32
            } else if spec.out == epitome_emu::mfma::Out::I32 {
                file[rd + e][l] as i32
            } else {
                f32::from_bits(file[rd + e][l]) as i32
            };
            assert_eq!(got, want, "{text}: block {b_} row {i} col {j} (lane {l}, element {e})");
        }
    }
}

#[test]
fn matrix_multiplies_match_a_plain_multiply() {
    for name in [
        "v_mfma_f32_16x16x16_f16",
        "v_mfma_f32_32x32x8_f16",
        "v_mfma_f32_16x16x16_bf16",
        "v_mfma_f32_32x32x8_bf16",
        "v_mfma_f32_16x16x32_f16",
        "v_mfma_f32_32x32x16_bf16",
        "v_mfma_f32_32x32x2_f32",
        "v_mfma_f32_16x16x4_f32",
        "v_mfma_f32_32x32x1_2b_f32",
        "v_mfma_f32_16x16x1_4b_f32",
        "v_mfma_f32_4x4x1_16b_f32",
        "v_mfma_f32_32x32x4_2b_f16",
        "v_mfma_f32_4x4x4_16b_f16",
        "v_mfma_i32_16x16x32_i8",
        "v_mfma_i32_32x32x16_i8",
        "v_mfma_i32_16x16x64_i8",
        "v_mfma_f32_16x16x32_fp8_fp8",
        "v_mfma_f32_16x16x32_bf8_fp8",
        "v_mfma_f32_32x32x16_fp8_bf8",
        "v_mfma_f64_16x16x4_f64",
    ] {
        for (acc, zero) in [(false, false), (true, false), (false, true), (true, true)] {
            run(name, acc, zero);
        }
    }
}

#[test]
fn eight_bit_formats() {
    // OCP: E4M3 has no infinity and one NaN pattern; E5M2 is IEEE-like.
    assert_eq!(In::Fp8.value(0x38), 1.0);
    assert_eq!(In::Fp8.value(0x7e), 448.0);
    assert!(In::Fp8.value(0x7f).is_nan() && In::Fp8.value(0xff).is_nan());
    assert_eq!(In::Fp8.value(0x01), 2f64.powi(-9));
    assert_eq!(In::Fp8.value(0xb8), -1.0);
    assert_eq!(In::Bf8.value(0x3c), 1.0);
    assert_eq!(In::Bf8.value(0x7b), 57344.0);
    assert_eq!(In::Bf8.value(0x7c), f64::INFINITY);
    assert!(In::Bf8.value(0x7d).is_nan());
    assert_eq!(In::Bf8.value(0x01), 2f64.powi(-16));
    assert_eq!(In::F16.value(0x3c00), 1.0);
    assert_eq!(In::F16.value(0xc000), -2.0);
    assert_eq!(In::F16.value(0x0001), 2f64.powi(-24));
    assert_eq!(In::Bf16.value(0x3f80), 1.0);
    assert_eq!(In::I8.value(0xff), -1.0);
}

#[test]
fn what_is_not_emulated_is_refused() {
    let mut gpu = gfx950::gpu(t());
    let text = "v_mfma_f32_16x16x16_f16 v[0:3], v[4:5], v[6:7], v[0:3] cbsz:1\ns_endpgm\n";
    let asm = Assembler::new(&gpu.target).assemble(text, Some(Syntax::Elf)).unwrap();
    let code = asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone();
    gpu.mem.write_bytes(CODE, &code);
    gpu.wave.pc = CODE;
    gpu.launch(64, 0);
    let e = gpu.run(None, 10).unwrap_err();
    assert!(matches!(e, Error::Unsupported { .. }), "{e}");
}
