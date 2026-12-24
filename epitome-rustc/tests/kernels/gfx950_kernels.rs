//! Rust on the host (x86-64 here) calling code for an AMD MI355X (gfx950): the functions
//! marked `#[epitome::target("gfx950")]` are written as `asm!`, assembled with Epitome's
//! description of the machine, and run on the emulated GPU; `main`, the arithmetic round
//! them and the printing run on the host.
//!
//!     epitome-rustc --std -o gfx950_kernels gfx950_kernels.rs && ./gfx950_kernels
//!
//! A kernel's arguments are in the kernel argument segment, which `s[4:5]` points to: a
//! word (8 bytes) for each, three for a slice (its address in the machine's memory, its
//! length, its element's size); the `asm!` operands bind them to registers. The wave has
//! 64 lanes; `v0` is the lane's number.
//! (`tests/kernels.rs` runs this; the emulator is in `libepitome_emu_launch`.)
//!
//! run on: host
//! prints: lane squares plus one: [1, 2, 5, 10, 17, 26, 37, 50] ... [3845, 3970]
//! prints: scaled: [7, 10, 13, 16, 19] ... 124 then 999 999
//! prints: grid of 4 blocks of 96: 0 1 4 ... 89401, the rest untouched: true
//! prints: 2-D launch: 0 101 ... 2010307, all right: true
//! prints: 16x16x16 matrix multiply on the matrix unit: worst error 0
//! prints: row 0: [145, 48, -49, -146] row 15: [-215, -72, 71, 214]
//! prints: device buffers kept between two launches: [1.0, 3.5, 6.0, 8.5] ... 158.5 (x untouched: true)
use std::arch::asm;

// A kernel's arguments reach its `asm!` as operands: `in(sgpr64)` of a slice's address
// (`p.as_ptr()`, `p.as_mut_ptr()`) or `in(sgpr32)` of a number or a slice's length
// (`p.len()`); the compiler loads them from the kernel argument segment (`s[4:5]`) into
// scalar registers from `s16` up and the template names them as `{name}`. `const` operands
// are written in. A launch's own values are `{block_id_x}` (and `_y`, `_z`), `{grid_dim_x}`
// (the grid's size in blocks) and `{block_dim_x}` (a block's, in threads). `s0` to `s3` and `s9` to
// `s15` are the kernel's own; `v0` is the work-item's id in its block, x in bits 0 to 9, y in 10
// to 19, z in 20 to 29.

/// `out[lane] = lane * lane + 1` for the 64 lanes of a wave.
#[epitome::target("gfx950")]
pub fn squares(out: &mut [u32]) {
    unsafe {
        asm!(
            "v_mul_u32_u24_e32 v1, v0, v0",
            "v_add_u32_e32 v1, 1, v1",
            "v_lshlrev_b32_e32 v2, 2, v0",
            "global_store_dword v2, v1, {dst}",
            "s_endpgm",
            dst = in(sgpr64) out.as_mut_ptr(),
        );
    }
}

/// `out[lane] = lane * k + BIAS` for the lanes below `n`; the others are left alone.
#[epitome::target("gfx950")]
pub fn scaled(out: &mut [u32], k: u32, n: u32) {
    unsafe {
        asm!(
            "v_mul_u32_u24_e32 v1, {k}, v0",
            "v_add_u32_e32 v1, {bias}, v1",
            "v_lshlrev_b32_e32 v2, 2, v0",
            "v_cmp_gt_u32_e32 vcc, {n}, v0",           // lane < n
            "s_and_saveexec_b64 s[0:1], vcc",          // only those lanes go on
            "global_store_dword v2, v1, {dst}",
            "s_endpgm",
            dst = in(sgpr64) out.as_mut_ptr(),
            k = in(sgpr32) k,
            n = in(sgpr32) n,
            bias = const 7,
        );
    }
}

/// `out[i] = i * i` for `i < n`, where `i` is the work-item's place in the grid.
#[epitome::target("gfx950")]
pub fn grid_squares(out: &mut [u32], n: u32) {
    unsafe {
        asm!(
            "v_and_b32_e32 v1, 0x3ff, v0",             // thread id x
            "v_mov_b32_e32 v3, {block_id_x}",
            "v_mul_u32_u24_e32 v3, {block_dim_x}, v3", // block id * threads in a block
            "v_add_u32_e32 v3, v3, v1",                // i
            "v_cmp_gt_u32_e32 vcc, {n}, v3",
            "s_and_saveexec_b64 s[0:1], vcc",
            "v_mul_u32_u24_e32 v4, v3, v3",
            "v_lshlrev_b32_e32 v5, 2, v3",
            "global_store_dword v5, v4, {dst}",
            "s_endpgm",
            dst = in(sgpr64) out.as_mut_ptr(),
            n = in(sgpr32) n,
        );
    }
}

/// Each thread of a 2-D grid of 2-D blocks writes `bx*1000000 + by*10000 + ty*100 + tx` to its
/// own place, `out[(block * threads in a block) + ty * block_x + tx]`, for blocks of 8x4.
#[epitome::target("gfx950")]
pub fn ids2d(out: &mut [u32]) {
    unsafe {
        asm!(
            "v_and_b32_e32 v1, 0x3ff, v0",             // tx
            "v_lshrrev_b32_e32 v2, 10, v0",
            "v_and_b32_e32 v2, 0x3ff, v2",             // ty
            "v_mov_b32_e32 v3, {block_id_y}",
            "v_mul_u32_u24_e32 v4, {grid_dim_x}, v3",  // by * grid_x
            "v_mov_b32_e32 v5, {block_id_x}",
            "v_add_u32_e32 v4, v4, v5",                // the block's number
            "v_mul_u32_u24_e32 v4, 32, v4",
            "v_lshlrev_b32_e32 v6, 3, v2",
            "v_add_u32_e32 v4, v4, v6",
            "v_add_u32_e32 v4, v4, v1",                // the work-item's number
            "v_lshlrev_b32_e32 v4, 2, v4",
            "v_mul_u32_u24_e32 v7, 0x64, v2",
            "v_add_u32_e32 v7, v7, v1",
            "v_mul_u32_u24_e32 v8, 0x2710, v3",
            "v_add_u32_e32 v7, v7, v8",
            "v_mul_u32_u24_e32 v8, 0xf4240, v5",
            "v_add_u32_e32 v7, v7, v8",
            "global_store_dword v4, v7, {dst}",
            "s_endpgm",
            dst = in(sgpr64) out.as_mut_ptr(),
        );
    }
}

/// `d = a·b + 0` for 16×16 matrices: `a` is row-major half floats (as `u16`s), `bt` is `b`
/// transposed, row-major, and `d` is row-major `f32`s. Lane `l` holds A[l%16][4(l/16)..+4]
/// and B[4(l/16)..+4][l%16] in two registers each (that is what the matrix unit wants), and
/// gets the results of rows 4(l/16)+r, column l%16.
#[epitome::target("gfx950")]
pub fn matmul16(a: &[u16], bt: &[u16], d: &mut [f32]) {
    unsafe {
        asm!(
            "v_and_b32_e32 v1, 15, v0",             // v1 = column (or row of A): l % 16
            "v_lshrrev_b32_e32 v2, 4, v0",          // v2 = l / 16
            "v_lshlrev_b32_e32 v3, 5, v1",          // v3 = (l%16) * 32 bytes
            "v_lshlrev_b32_e32 v4, 3, v2",          // v4 = (l/16) * 8 bytes
            "v_add_u32_e32 v3, v3, v4",             // v3 = byte offset of this lane's four halves
            "global_load_dwordx2 v[10:11], v3, {a}",
            "global_load_dwordx2 v[12:13], v3, {bt}",
            "v_mov_b32_e32 v20, 0",
            "v_mov_b32_e32 v21, 0",
            "v_mov_b32_e32 v22, 0",
            "v_mov_b32_e32 v23, 0",
            "s_waitcnt 112",
            "v_mfma_f32_16x16x16_f16 v[20:23], v[10:11], v[12:13], v[20:23]",
            // d[(4*(l/16) + r) * 16 + l%16] = v[20 + r]
            "v_lshlrev_b32_e32 v5, 2, v1",          // (l%16) * 4
            "v_lshlrev_b32_e32 v6, 8, v2",          // (l/16) * 256 = 4 rows * 64 bytes
            "v_add_u32_e32 v5, v5, v6",
            "global_store_dword v5, v20, {d}",
            "global_store_dword v5, v21, {d} offset:64",
            "global_store_dword v5, v22, {d} offset:128",
            "global_store_dword v5, v23, {d} offset:192",
            "s_endpgm",
            a = in(sgpr64) a.as_ptr(),
            bt = in(sgpr64) bt.as_ptr(),
            d = in(sgpr64) d.as_mut_ptr(),
        );
    }
}

/// `y[lane] += a * x[lane]` on device buffers (by their addresses, `DeviceBuf::addr`): float
/// arithmetic on the vector unit, with `a` the bits of an `f32`.
#[epitome::target("gfx950")]
pub fn axpy(x: u64, y: u64, a: u32) {
    unsafe {
        asm!(
            "v_lshlrev_b32_e32 v1, 2, v0",
            "global_load_dword v2, v1, {x}",
            "global_load_dword v3, v1, {y}",
            "s_waitcnt 0",
            "v_fmac_f32_e32 v3, {a}, v2",
            "global_store_dword v1, v3, {y}",
            "s_endpgm",
            x = in(sgpr64) x,
            y = in(sgpr64) y,
            a = in(sgpr32) a,
        );
    }
}

/// A half float's bits, for a value that is one exactly (small integers).
fn half(x: i32) -> u16 {
    if x == 0 {
        return 0;
    }
    let s = if x < 0 { 0x8000 } else { 0 };
    let m = x.unsigned_abs();
    let e = 31 - m.leading_zeros(); // m = 2^e * 1.f
    let frac = (m << (10 - e)) & 0x3ff;
    s | (((e + 15) as u16) << 10) | frac as u16
}

fn main() {
    let mut out = [0u32; 64];
    squares(&mut out);
    println!("lane squares plus one: {:?} ... {:?}", &out[..8], &out[62..]);

    let mut v = [999u32; 64];
    scaled(&mut v, 3, 40);
    println!("scaled: {:?} ... {} then {} {}", &v[..5], v[39], v[40], v[63]);

    // A grid: 4 blocks of 96 threads (two waves each, the second half full) for 300 elements.
    let mut g = vec![u32::MAX; 400];
    epitome_gpu::launch!(grid_squares(&mut g, 300), grid = 4, block = 96);
    let right = (0..300u32).all(|i| g[i as usize] == i * i) && g[300..].iter().all(|&x| x == u32::MAX);
    println!("grid of 4 blocks of 96: {} {} {} ... {}, the rest untouched: {right}", g[0], g[1], g[2], g[299]);

    // A 2-D grid of 2-D blocks: 3x2 blocks of 8x4 threads.
    let mut ids = vec![0u32; 6 * 32];
    epitome_gpu::launch!(ids2d(&mut ids), grid = (3, 2), block = (8, 4));
    let mut want = Vec::new();
    for by in 0..2u32 {
        for bx in 0..3u32 {
            for ty in 0..4u32 {
                for tx in 0..8u32 {
                    want.push(bx * 1_000_000 + by * 10_000 + ty * 100 + tx);
                }
            }
        }
    }
    println!("2-D launch: {} {} ... {}, all right: {}", ids[0], ids[9], ids[191], ids == want);

    // d = a · b, with a[i][k] = i - 7 + (k % 3), b[k][j] = (j % 5) - 2 + k % 2.
    let (mut a, mut bt) = ([0u16; 256], [0u16; 256]);
    let (mut av, mut bv) = ([[0i32; 16]; 16], [[0i32; 16]; 16]);
    for i in 0..16 {
        for k in 0..16 {
            av[i][k] = i as i32 - 7 + (k as i32 % 3);
            bv[k][i] = (i as i32 % 5) - 2 + (k as i32 % 2);
            a[i * 16 + k] = half(av[i][k]);
        }
    }
    for j in 0..16 {
        for k in 0..16 {
            bt[j * 16 + k] = half(bv[k][j]);
        }
    }
    let mut d = [0f32; 256];
    matmul16(&a, &bt, &mut d);
    let mut worst = 0f32;
    for i in 0..16 {
        for j in 0..16 {
            let want: i32 = (0..16).map(|k| av[i][k] * bv[k][j]).sum();
            worst = worst.max((d[i * 16 + j] - want as f32).abs());
        }
    }
    println!("16x16x16 matrix multiply on the matrix unit: worst error {worst}");
    let row = |i: usize| -> Vec<i32> { d[i * 16..i * 16 + 4].iter().map(|&x| x as i32).collect() };
    println!("row 0: {:?} row 15: {:?}", row(0), row(15));

    // Device buffers: uploaded once, used by two launches, read back.
    let x = epitome_gpu::DeviceBuf::from_slice(&(0..64).map(|i| i as f32).collect::<Vec<f32>>());
    let y = epitome_gpu::DeviceBuf::from_slice(&[1.0f32; 64]);
    axpy(x.addr(), y.addr(), 2.0f32.to_bits());
    axpy(x.addr(), y.addr(), 0.5f32.to_bits());
    let (mut yv, mut xv) = ([0f32; 64], [0f32; 64]);
    y.download(&mut yv);
    x.download(&mut xv);
    let untouched = (0..64).all(|i| xv[i] == i as f32);
    println!("device buffers kept between two launches: {:?} ... {:?} (x untouched: {untouched})", &yv[..4], yv[63]);
}
