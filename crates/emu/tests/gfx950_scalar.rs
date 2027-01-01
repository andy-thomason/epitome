//! The MI355X's (gfx950) scalar machine, run from its description.
//!
//! Programs are assembled by Epitome's assembler with `crates/codegen/targets/gfx950`
//! and run on the wave `epitome-emu-gen` made from the same description:
//! the bodies there were translated from AMD's pseudocode (`sem_gfx950.py`).
//! Expected values are computed here, in Rust.
//!
//! `GFX950_DIR` names another description directory (the generator must have
//! been run on the same one: a hash of the instruction names is checked).

use epitome_codegen::{abi::Syntax, assembler::Assembler, object::SectionKind, target::Target};
use epitome_emu::{Gpu, Stop, generated::gfx950};

const BASE: u64 = 0x1000;

fn load(text: &str) -> (Gpu, u64) {
    let dir = std::env::var("GFX950_DIR")
        .unwrap_or_else(|_| format!("{}/../codegen/targets/gfx950", env!("CARGO_MANIFEST_DIR")));
    let t = Target::load_path(&dir).unwrap();
    let asm = Assembler::new(&t).assemble(text, Some(Syntax::Elf)).unwrap_or_else(|e| panic!("{e}\n{text}"));
    let code = asm.object.sections.iter().find(|s| s.kind == SectionKind::Text).unwrap().data.clone();
    let mut gpu = gfx950::gpu(t);
    gpu.mem.write_bytes(BASE, &code);
    gpu.wave.pc = BASE;
    (gpu, BASE + code.len() as u64)
}

fn run(text: &str) -> Gpu {
    let (mut gpu, end) = load(text);
    match gpu.run(Some(end), 10_000) {
        Ok(Stop::Reached) => gpu,
        other => panic!("{other:?} at pc {:#x} after {} instructions", gpu.wave.pc, gpu.retired),
    }
}

#[test]
fn loop_sums_one_to_five() {
    let g = run("s_mov_b32 s0, 5\ns_mov_b32 s1, 0\nloop:\ns_add_u32 s1, s1, s0\ns_sub_u32 s0, s0, 1\ns_cmp_lg_u32 s0, 0\ns_cbranch_scc1 loop\n");
    assert_eq!(g.wave.sgpr[1], 15);
    assert_eq!(g.wave.sgpr[0], 0);
    assert_eq!(g.retired, 2 + 4 * 5, "two moves, then add, sub, cmp and branch five times");
}

#[test]
fn exec_mask_and_program_counter() {
    // The prologue of a guarded kernel: EXEC &= condition, save the old EXEC, and
    // read the address of the next instruction.
    let (mut gpu, end) = load("s_and_saveexec_b64 s[4:5], vcc\ns_getpc_b64 s[6:7]\ns_cbranch_execz skip\ns_mov_b32 s9, 33\nskip:\n");
    gpu.wave.vcc = 0xff;
    assert_eq!(gpu.run(Some(end), 100).unwrap(), Stop::Reached);
    assert_eq!(gpu.wave.exec, 0xff, "EXEC & VCC");
    assert_eq!((gpu.wave.sgpr[4], gpu.wave.sgpr[5]), (u32::MAX, u32::MAX), "the old EXEC was saved");
    assert_eq!(gpu.wave.sgpr[6] as u64 | (gpu.wave.sgpr[7] as u64) << 32, BASE + 8, "s_getpc is the next instruction's address");
    assert_eq!(gpu.wave.sgpr[9], 33, "EXEC was not zero, so the branch was not taken");

    // With nothing active the branch skips the move.
    let (mut gpu, end) = load("s_and_saveexec_b64 s[4:5], vcc\ns_cbranch_execz skip\ns_mov_b32 s9, 33\nskip:\n");
    gpu.wave.vcc = 0;
    gpu.run(Some(end), 100).unwrap();
    assert_eq!(gpu.wave.exec, 0);
    assert_eq!(gpu.wave.sgpr[9], 0, "EXEC was zero, so the branch skipped the move");
}

#[test]
fn integer_alu() {
    let x: u32 = 0x1234_5678;
    let g = run(
        "s_mov_b32 s10, 0x12345678\n\
         s_lshl_b32 s11, s10, 4\n\
         s_lshr_b32 s12, s10, 4\n\
         s_ashr_i32 s13, -16, 2\n\
         s_not_b32 s14, s10\n\
         s_xor_b32 s15, s10, s11\n\
         s_and_b32 s16, s10, 0xff\n\
         s_min_i32 s17, -3, 5\n\
         s_max_u32 s18, 7, 9\n\
         s_mul_i32 s19, s10, 3\n\
         s_bcnt1_i32_b32 s20, s10\n\
         s_add_u32 s23, s10, 0x12345678\n",
    );
    let s = |n: usize| g.wave.sgpr[n];
    assert_eq!(s(10), x);
    assert_eq!(s(11), x << 4);
    assert_eq!(s(12), x >> 4);
    assert_eq!(s(13) as i32, -16 >> 2);
    assert_eq!(s(14), !x);
    assert_eq!(s(15), x ^ (x << 4));
    assert_eq!(s(16), x & 0xff);
    assert_eq!(s(17) as i32, -3);
    assert_eq!(s(18), 9);
    assert_eq!(s(19), x.wrapping_mul(3));
    assert_eq!(s(20), x.count_ones());
    assert_eq!(s(23), x.wrapping_add(x));
}

#[test]
fn carry_and_overflow_set_scc() {
    // s_add_u32 sets SCC to the carry out; s_sub_u32 to the borrow; s_add_i32 to
    // signed overflow.
    let g = run("s_mov_b32 s0, -1\ns_add_u32 s1, s0, 1\n");
    assert_eq!((g.wave.sgpr[1], g.wave.scc), (0, true), "0xffffffff + 1 carries");
    let g = run("s_sub_u32 s1, 3, 5\n");
    assert_eq!((g.wave.sgpr[1], g.wave.scc), (0xffff_fffe, true), "3 - 5 borrows");
    let g = run("s_add_i32 s1, 0x7fffffff, 1\n");
    assert_eq!((g.wave.sgpr[1], g.wave.scc), (0x8000_0000, true), "i32::MAX + 1 overflows");
    let g = run("s_add_i32 s1, 2, 3\n");
    assert_eq!((g.wave.sgpr[1], g.wave.scc), (5, false));
}

#[test]
fn sixteen_bit_immediates() {
    let g = run(
        "s_movk_i32 s0, 0x7ff\n\
         s_movk_i32 s1, 0xfffe\n\
         s_movk_i32 s2, 0x5\n\
         s_mulk_i32 s2, 0xfffd\n\
         s_mov_b32 s3, 0x7fffffff\n\
         s_addk_i32 s3, 0x1\n\
         s_cmovk_i32 s4, 0x9\n\
         s_mov_b32 s5, 40\n\
         s_addk_i32 s5, 0xffff\n\
         s_cmovk_i32 s6, 0x9\n\
         s_cmpk_eq_i32 s5, 0x27\n",
    );
    assert_eq!(g.wave.sgpr[..3].iter().map(|&x| x as i32).collect::<Vec<_>>(), [0x7ff, -2, -15]);
    assert_eq!((g.wave.sgpr[3], g.wave.sgpr[4]), (0x8000_0000, 9), "the addition overflowed, which sets SCC");
    assert_eq!((g.wave.sgpr[5], g.wave.sgpr[6]), (39, 0), "this one did not");
    assert!(g.wave.scc);
}

#[test]
fn sixty_four_bit_logic_of_registers() {
    let (a, b) = (0xffff_0000_1234_5678_u64, 0x0f0f_0f0f_ffff_0000_u64);
    let set = |r: usize, v: u64| format!("s_mov_b32 s{r}, {:#x}\ns_mov_b32 s{}, {:#x}\n", v as u32, r + 1, v >> 32);
    let ops: [(&str, u64); 8] = [
        ("and", a & b),
        ("or", a | b),
        ("xor", a ^ b),
        ("andn2", a & !b),
        ("orn2", a | !b),
        ("nand", !(a & b)),
        ("nor", !(a | b)),
        ("xnor", !(a ^ b)),
    ];
    for (op, want) in ops {
        // The result is not zero, so SCC is set and the first is selected.
        let g = run(&format!("{}{}s_{op}_b64 s[4:5], s[0:1], s[2:3]\ns_cselect_b64 s[6:7], s[0:1], s[2:3]\n", set(0, a), set(2, b)));
        let pair = |r: usize| g.wave.sgpr[r] as u64 | (g.wave.sgpr[r + 1] as u64) << 32;
        assert_eq!(pair(4), want, "s_{op}_b64");
        assert_eq!(pair(6), a, "s_cselect_b64 after s_{op}_b64");
    }
    let g = run(&format!("{}s_xor_b64 s[4:5], s[0:1], s[0:1]\ns_cselect_b64 s[6:7], s[0:1], 7\n", set(0, a)));
    assert_eq!((g.wave.sgpr[4], g.wave.sgpr[5]), (0, 0));
    assert_eq!((g.wave.sgpr[6], g.wave.sgpr[7]), (7, 0), "zero clears SCC");
}

#[test]
fn sixty_four_bit_operations() {
    let g = run("s_mov_b64 s[26:27], 0x80000001\ns_lshl_b64 s[24:25], s[26:27], 4\ns_not_b64 s[28:29], s[26:27]\n");
    let pair = |n: usize| g.wave.sgpr[n] as u64 | (g.wave.sgpr[n + 1] as u64) << 32;
    assert_eq!(pair(26), 0x8000_0001, "a literal in a 64-bit move is zero-extended");
    assert_eq!(pair(24), 0x8000_0001u64 << 4);
    assert_eq!(pair(28), !0x8000_0001u64);
}
