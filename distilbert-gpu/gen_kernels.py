#!/usr/bin/env python3
"""Writes `kernels.rs`: the DistilBERT kernels for the MI355X (gfx950) as `asm!`, for
`epitome-rustc` to assemble with Epitome's description of the machine and for the emulator to run.

    python3 gen_kernels.py > kernels.rs

The kernels are generated because they repeat: a row of 768 floats is twelve 64-lane chunks, a
sum across the lanes is sixty-four adds, a matrix product is a loop of four matrix instructions.
Conventions (a block is one wave of 64 lanes, `v0` the lane's number):

  * `s[4:5]` is the kernel argument segment; the compiler loads each `in` operand from it into
    `s16` upward. The kernels' own scalars are `s40` to `s63`, and `s64` to `s95` hold the lanes'
    values for a reduction.
  * A sum across the lanes (the machine's `v_readlane` is not in the description, nor DPP or LDS)
    goes through memory: each lane stores its value in a scratch row, the wave loads the 64
    values into scalar registers and adds them to every lane, in lane order.
  * A matrix is row-major `f32`, its rows padded to a multiple of 16 (the matrix unit's tile).
    `gemm` is `C = A·Bᵀ + bias` by tiles of 16×16 on `v_mfma_f32_16x16x4_f32`.
"""
import struct
import sys


def fb(x):
    return "0x%08x" % struct.unpack("<I", struct.pack("<f", x))[0]


class Kernel:
    def __init__(self, name, doc, params):
        self.name, self.doc, self.params = name, doc, params
        self.lines = []

    def a(self, text, comment=""):
        self.lines.append((text, comment))

    def label(self, name):
        self.lines.append((name + ":", ""))

    def rust(self):
        out = [f"/// {self.doc}", '#[epitome::target("gfx950")]']
        sig = ", ".join(f"{n}: {t}" for n, t, _ in self.params)
        out.append(f"pub fn {self.name}({sig}) {{")
        out.append("    unsafe {")
        out.append("        asm!(")
        for text, c in self.lines:
            lit = f'"{text}",'
            out.append(f"            {lit:<56}// {c}" if c else f"            {lit}")
        for n, t, cls in self.params:
            out.append(f"            {n} = in({cls}) {n},")
        out.append("        );")
        out.append("    }")
        out.append("}")
        return "\n".join(out)


def P(name, kind):
    return (name, "u64" if kind == "p" else "u32", "sgpr64" if kind == "p" else "sgpr32")


def reduce(k, vin, vout, op, scratch, voff="v1"):
    """`vout` (in every lane) := the sum or maximum of `vin` over the 64 lanes."""
    k.a(f"global_store_dword {voff}, {vin}, {scratch}", "each lane's value into the scratch row")
    k.a("s_waitcnt 0")
    for half in range(2):
        for i in range(16):
            k.a(f"s_load_dwordx2 s[{64 + 2 * i}:{65 + 2 * i}], {scratch}, {hex(half * 128 + 8 * i)}")
        k.a("s_waitcnt 0")
        for j in range(32):
            s = f"s{64 + j}"
            if half == 0 and j == 0:
                k.a(f"v_mov_b32_e32 {vout}, " + (s if op == "max" else "0"))
                if op == "max":
                    continue
            k.a(f"v_{'add' if op == 'sum' else 'max'}_f32_e32 {vout}, {s}, {vout}")


# ---------------------------------------------------------------------------

def gemm(row_bias):
    name = "gemm_row_bias" if row_bias else "gemm"
    k = Kernel(
        name,
        ("`C[m][n] = Σₖ A[m][k]·B[n][k] + bias[%s]` for one 16×16 tile of C a block (block x is the tile's column, "
         "y its row, z the head); `A` and `B` are read along `k` (stride 1), rows `sam` and `sbn` floats apart, `K` a "
         "multiple of 16, and `C` rows `ldc` floats apart; `za`, `zb`, `zc` are bytes added to the pointers for each z.")
        % ("m" if row_bias else "n"),
        [P("a", "p"), P("b", "p"), P("c", "p"), P("bias", "p"), P("sam", "u"), P("sbn", "u"), P("ldc", "u"), P("k", "u"),
         P("za", "u"), P("zb", "u"), P("zc", "u")],
    )
    k.a("v_and_b32_e32 v1, 63, v0", "lane")
    k.a("v_and_b32_e32 v2, 15, v1", "lm = lane % 16")
    k.a("v_lshrrev_b32_e32 v3, 4, v1", "lg = lane / 16")
    k.a("s_lshl_b32 s40, {block_id_x}, 4", "n0")
    k.a("s_lshl_b32 s41, {block_id_y}, 4", "m0")
    for reg, ptr, z in ((44, "a", "za"), (46, "b", "zb"), (48, "c", "zc")):
        k.a(f"s_mul_i32 s42, {{block_id_z}}, {{{z}}}")
        k.a(f"s_mov_b64 s[{reg}:{reg + 1}], {{{ptr}}}")
        k.a(f"s_add_u32 s{reg}, s{reg}, s42")
        k.a(f"s_addc_u32 s{reg + 1}, s{reg + 1}, 0")
    k.a("v_add_u32_e32 v4, s41, v2", "m0 + lm")
    k.a("v_mul_lo_u32 v4, v4, {sam}")
    k.a("v_lshlrev_b32_e32 v5, 2, v3", "lg * 4 bytes")
    k.a("v_lshl_add_u32 v4, v4, 2, v5", "A's byte offset of this lane's element")
    k.a("v_add_u32_e32 v5, s40, v2", "n0 + lm")
    k.a("v_mul_lo_u32 v5, v5, {sbn}")
    k.a("v_lshlrev_b32_e32 v6, 2, v3")
    k.a("v_lshl_add_u32 v5, v5, 2, v6", "B's")
    # The accumulator starts as the bias.
    if row_bias:
        k.a("v_lshlrev_b32_e32 v7, 2, v3")
        k.a("v_add_u32_e32 v7, s41, v7", "m0 + 4 lg")
        k.a("v_lshlrev_b32_e32 v7, 2, v7")
        for r in range(4):
            k.a(f"global_load_dword v{20 + r}, v7, {{bias}}" + (f" offset:{4 * r}" if r else ""), "the bias of this lane's four rows")
        k.a("s_waitcnt 0")
    else:
        k.a("v_add_u32_e32 v7, s40, v2")
        k.a("v_lshlrev_b32_e32 v7, 2, v7")
        k.a("global_load_dword v24, v7, {bias}")
        k.a("s_waitcnt 0")
        for r in range(4):
            k.a(f"v_mov_b32_e32 v{20 + r}, v24")
    k.a("s_mov_b32 s50, 0")
    k.label("loop")
    for j in range(4):
        k.a(f"global_load_dword v{8 + j}, v4, s[44:45]" + (f" offset:{16 * j}" if j else ""))
    for j in range(4):
        k.a(f"global_load_dword v{12 + j}, v5, s[46:47]" + (f" offset:{16 * j}" if j else ""))
    k.a("s_waitcnt 0")
    for j in range(4):
        k.a(f"v_mfma_f32_16x16x4_f32 v[20:23], v{8 + j}, v{12 + j}, v[20:23]")
    k.a("v_add_u32_e32 v4, 64, v4", "16 elements on")
    k.a("v_add_u32_e32 v5, 64, v5")
    k.a("s_add_u32 s50, s50, 16")
    k.a("s_cmp_lt_u32 s50, {k}")
    k.a("s_cbranch_scc1 loop")
    k.a("v_lshlrev_b32_e32 v6, 2, v3")
    k.a("v_add_u32_e32 v6, s41, v6", "m0 + 4 lg")
    k.a("v_mul_lo_u32 v6, v6, {ldc}")
    k.a("v_add_u32_e32 v6, s40, v6")
    k.a("v_add_u32_e32 v6, v2, v6")
    k.a("v_lshlrev_b32_e32 v6, 2, v6", "C's byte offset of row 4 lg, column n0 + lm")
    k.a("s_lshl_b32 s51, {ldc}, 2", "a row on")
    for r in range(4):
        k.a(f"global_store_dword v6, v{20 + r}, s[48:49]")
        if r < 3:
            k.a("v_add_u32_e32 v6, s51, v6")
    k.a("s_endpgm")
    return k


def embed():
    k = Kernel("embed", "`x[p] = words[ids[p]] + positions[p]` for the row `p` the block's x is (768 floats).",
               [P("x", "p"), P("words", "p"), P("pos", "p"), P("ids", "p")])
    k.a("v_lshlrev_b32_e32 v1, 2, v0", "lane * 4 bytes")
    k.a("s_lshl_b32 s40, {block_id_x}, 2")
    k.a("s_mov_b64 s[42:43], {ids}")
    k.a("s_add_u32 s42, s42, s40")
    k.a("s_addc_u32 s43, s43, 0")
    k.a("s_load_dword s44, s[42:43], 0x0", "the token's id")
    k.a("s_waitcnt 0")
    k.a("s_mul_i32 s45, s44, 0xc00", "its row of the word table")
    k.a("s_mul_i32 s48, {block_id_x}, 0xc00", "and of the position table and the output")
    for reg, base, off in ((46, "words", "s45"), (50, "pos", "s48"), (52, "x", "s48")):
        k.a(f"s_mov_b64 s[{reg}:{reg + 1}], {{{base}}}")
        k.a(f"s_add_u32 s{reg}, s{reg}, {off}")
        k.a(f"s_addc_u32 s{reg + 1}, s{reg + 1}, 0")
    for c in range(12):
        k.a(f"global_load_dword v{10 + c}, v1, s[46:47]" + (f" offset:{256 * c}" if c else ""))
        k.a(f"global_load_dword v{22 + c}, v1, s[50:51]" + (f" offset:{256 * c}" if c else ""))
    k.a("s_waitcnt 0")
    for c in range(12):
        k.a(f"v_add_f32_e32 v{10 + c}, v{10 + c}, v{22 + c}")
        k.a(f"global_store_dword v1, v{10 + c}, s[52:53]" + (f" offset:{256 * c}" if c else ""))
    k.a("s_endpgm")
    return k


def layer_norm():
    k = Kernel("layer_norm", "`y = gamma·(x - mean)/√(var + eps) + beta` of the row `a + b` (768 floats) the block's x is; "
               "`invd` and `eps` are `f32` bits; `scratch` is 256 bytes a row.",
               [P("y", "p"), P("a", "p"), P("b", "p"), P("gamma", "p"), P("beta", "p"), P("scratch", "p"), P("invd", "u"), P("eps", "u")])
    k.a("v_lshlrev_b32_e32 v1, 2, v0", "lane * 4 bytes")
    k.a("s_mul_i32 s40, {block_id_x}, 0xc00", "the row's byte offset")
    k.a("s_lshl_b32 s41, {block_id_x}, 8")
    for reg, base, off in ((44, "y", "s40"), (46, "a", "s40"), (48, "b", "s40"), (50, "scratch", "s41")):
        k.a(f"s_mov_b64 s[{reg}:{reg + 1}], {{{base}}}")
        k.a(f"s_add_u32 s{reg}, s{reg}, {off}")
        k.a(f"s_addc_u32 s{reg + 1}, s{reg + 1}, 0")
    for c in range(12):
        k.a(f"global_load_dword v{10 + c}, v1, s[46:47]" + (f" offset:{256 * c}" if c else ""))
        k.a(f"global_load_dword v{34 + c}, v1, s[48:49]" + (f" offset:{256 * c}" if c else ""))
    k.a("s_waitcnt 0")
    for c in range(12):
        k.a(f"v_add_f32_e32 v{10 + c}, v{10 + c}, v{34 + c}", "x = a + b" if c == 0 else "")
    k.a("v_mov_b32_e32 v30, v10")
    for c in range(1, 12):
        k.a(f"v_add_f32_e32 v30, v{10 + c}, v30")
    reduce(k, "v30", "v31", "sum", "s[50:51]")
    k.a("v_mul_f32_e32 v31, {invd}, v31", "the mean")
    for c in range(12):
        k.a(f"v_sub_f32_e32 v{10 + c}, v{10 + c}, v31")
    k.a("v_mul_f32_e32 v30, v10, v10")
    for c in range(1, 12):
        k.a(f"v_fmac_f32_e32 v30, v{10 + c}, v{10 + c}")
    reduce(k, "v30", "v32", "sum", "s[50:51]")
    k.a("v_mul_f32_e32 v32, {invd}, v32", "the variance")
    k.a("v_add_f32_e32 v32, {eps}, v32")
    k.a("v_rsq_f32_e32 v32, v32", "1 / the standard deviation")
    for c in range(12):
        k.a(f"global_load_dword v22, v1, {{gamma}}" + (f" offset:{256 * c}" if c else ""))
        k.a(f"global_load_dword v23, v1, {{beta}}" + (f" offset:{256 * c}" if c else ""))
        k.a("s_waitcnt 0")
        k.a(f"v_mul_f32_e32 v24, v{10 + c}, v32")
        k.a("v_mul_f32_e32 v24, v24, v22")
        k.a("v_add_f32_e32 v24, v24, v23")
        k.a("global_store_dword v1, v24, s[44:45]" + (f" offset:{256 * c}" if c else ""))
    k.a("s_endpgm")
    return k


def softmax():
    k = Kernel("softmax", "Softmax of the first `n` of the 64 scores of row `x` of head `y` (scaled by 1/√64) in place; the "
               "others become 0. `s` is 12 heads of 64 rows of 64 floats, `scratch` 256 bytes a row.",
               [P("s", "p"), P("scratch", "p"), P("n", "u")])
    k.a("v_lshlrev_b32_e32 v2, 2, v0", "lane * 4 bytes")
    k.a("s_lshl_b32 s40, {block_id_y}, 6")
    k.a("s_add_u32 s40, s40, {block_id_x}", "head * 64 + row")
    k.a("s_lshl_b32 s41, s40, 8", "its byte offset (64 floats a row)")
    for reg, base in ((44, "s"), (46, "scratch")):
        k.a(f"s_mov_b64 s[{reg}:{reg + 1}], {{{base}}}")
        k.a(f"s_add_u32 s{reg}, s{reg}, s41")
        k.a(f"s_addc_u32 s{reg + 1}, s{reg + 1}, 0")
    k.a("global_load_dword v3, v2, s[44:45]")
    k.a("s_waitcnt 0")
    k.a(f"v_mul_f32_e32 v3, {fb(0.125)}, v3", "1/√64")
    k.a("v_cmp_gt_u32_e32 vcc, {n}, v0", "lane < n")
    k.a(f"v_mov_b32_e32 v7, {fb(float('-inf'))}")
    k.a("v_cndmask_b32_e32 v3, v7, v3, vcc", "the others -inf")
    reduce(k, "v3", "v4", "max", "s[46:47]", "v2")
    k.a("v_sub_f32_e32 v5, v3, v4")
    k.a(f"v_mul_f32_e32 v5, {fb(1.4426950408889634)}, v5")
    k.a("v_exp_f32_e32 v5, v5")
    reduce(k, "v5", "v6", "sum", "s[46:47]", "v2")
    k.a("v_rcp_f32_e32 v6, v6")
    k.a("v_mul_f32_e32 v5, v5, v6")
    k.a("global_store_dword v2, v5, s[44:45]")
    k.a("s_endpgm")
    return k


def gelu():
    k = Kernel("gelu", "`x = gelu(x)` in place for the 64 floats at column 64·x of row y, rows `stride` bytes apart "
               "(erf by Abramowitz and Stegun 7.1.26, error under 1.5e-7).",
               [P("x", "p"), P("stride", "u")])
    k.a("v_lshlrev_b32_e32 v1, 2, v0")
    k.a("s_lshl_b32 s41, {block_id_x}, 8")
    k.a("s_mul_i32 s40, {block_id_y}, {stride}")
    k.a("s_add_u32 s40, s40, s41")
    k.a("s_mov_b64 s[44:45], {x}")
    k.a("s_add_u32 s44, s44, s40")
    k.a("s_addc_u32 s45, s45, 0")
    k.a("global_load_dword v3, v1, s[44:45]")
    k.a("s_waitcnt 0")
    k.a(f"v_mul_f32_e32 v4, {fb(0.7071067811865476)}, v3", "z = x/√2")
    k.a("v_sub_f32_e32 v5, 0, v4")
    k.a("v_max_f32_e32 v5, v4, v5", "|z|")
    k.a(f"v_mul_f32_e32 v6, {fb(0.3275911)}, v5")
    k.a("v_add_f32_e32 v6, 1.0, v6")
    k.a("v_rcp_f32_e32 v6, v6", "t = 1/(1 + p|z|)")
    a1, a2, a3, a4, a5 = 0.254829592, -0.284496736, 1.421413741, -1.453152027, 1.061405429
    k.a(f"v_mov_b32_e32 v8, {fb(a5)}")
    for a in (a4, a3, a2, a1):
        k.a(f"v_fmaak_f32 v8, v8, v6, {fb(a)}", "Horner")
    k.a("v_mul_f32_e32 v8, v8, v6", "(a1 t + ... + a5 t^5)")
    k.a("v_mul_f32_e32 v9, v5, v5")
    k.a(f"v_mul_f32_e32 v9, {fb(-1.4426950408889634)}, v9")
    k.a("v_exp_f32_e32 v9, v9", "e^(-z²)")
    k.a("v_mul_f32_e32 v8, v8, v9")
    k.a("v_sub_f32_e32 v8, 1.0, v8", "erf |z|")
    k.a("v_cmp_gt_f32_e32 vcc, 0, v4", "z < 0")
    k.a("v_sub_f32_e32 v10, 0, v8")
    k.a("v_cndmask_b32_e32 v8, v8, v10, vcc", "erf z")
    k.a("v_add_f32_e32 v8, 1.0, v8")
    k.a("v_mul_f32_e32 v8, v8, v3")
    k.a("v_mul_f32_e32 v8, 0.5, v8")
    k.a("global_store_dword v1, v8, s[44:45]")
    k.a("s_endpgm")
    return k


def relu():
    k = Kernel("relu", "`x = max(x, 0)` in place for the 64 floats at column 64·x.", [P("x", "p")])
    k.a("v_lshlrev_b32_e32 v1, 2, v0")
    k.a("s_lshl_b32 s41, {block_id_x}, 8")
    k.a("s_mov_b64 s[44:45], {x}")
    k.a("s_add_u32 s44, s44, s41")
    k.a("s_addc_u32 s45, s45, 0")
    k.a("global_load_dword v3, v1, s[44:45]")
    k.a("s_waitcnt 0")
    k.a("v_max_f32_e32 v3, 0, v3")
    k.a("global_store_dword v1, v3, s[44:45]")
    k.a("s_endpgm")
    return k


def main():
    print("//! The DistilBERT kernels for the MI355X (gfx950), generated by `gen_kernels.py`: do not edit.")
    print("use std::arch::asm;\n")
    for k in (embed(), layer_norm(), gemm(False), gemm(True), softmax(), gelu(), relu()):
        print(k.rust())
        print()


main()
