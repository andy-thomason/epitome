//! More AArch64 NEON intrinsics: interleaved loads and stores, pairwise and
//! saturating arithmetic, fixed point, complex numbers, SHA-3, matrix multiplies.
#![no_std]
#![no_main]
#![feature(stdarch_neon_dotprod, stdarch_neon_i8mm, stdarch_neon_fcma, stdarch_neon_sha3, stdarch_neon_feat_lut, stdarch_neon_ftts)]
#![allow(unused_features)]

use core::arch::aarch64::*;
use core::mem::transmute;

unsafe extern "C" {
    fn putchar(c: i32) -> i32;
}

fn put_i64(n: i64) {
    let mut buf = [0u8; 20];
    let mut i = 0;
    let neg = n < 0;
    let mut m = n.unsigned_abs();
    loop {
        buf[i] = b'0' + (m % 10) as u8;
        i += 1;
        m /= 10;
        if m == 0 {
            break;
        }
    }
    unsafe {
        if neg {
            putchar(b'-' as i32);
        }
        while i > 0 {
            i -= 1;
            putchar(buf[i] as i32);
        }
        putchar(b' ' as i32);
    }
}

fn nl() {
    unsafe {
        putchar(10);
    }
}

fn label(s: &str) {
    for b in s.bytes() {
        unsafe {
            putchar(b as i32);
        }
    }
    unsafe {
        putchar(b':' as i32);
        putchar(b' ' as i32);
    }
}

// A vector's lanes as integers (floats by their bits, so the output is the
// same everywhere).
macro_rules! show {
    ($name:expr, $v:expr, $t:ty, $n:expr) => {{
        label($name);
        let a: [$t; $n] = unsafe { transmute($v) };
        for x in a {
            put_i64(x as i64);
        }
        nl();
    }};
}
macro_rules! showf {
    ($name:expr, $v:expr, $n:expr) => {{
        label($name);
        let a: [u32; $n] = unsafe { transmute($v) };
        for x in a {
            put_i64(x as i64);
        }
        nl();
    }};
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    unsafe {
        let mem: [u8; 96] = {
            let mut m = [0u8; 96];
            let mut i = 0;
            while i < 96 {
                m[i] = (i as u8).wrapping_mul(7).wrapping_add(3);
                i += 1;
            }
            m
        };
        let p = mem.as_ptr();
        show!("ld2q_u8", vld2q_u8(p), u8, 32);
        show!("ld3q_u8", vld3q_u8(p), u8, 48);
        show!("ld4q_u8", vld4q_u8(p), u8, 64);
        show!("ld2_s16", vld2_s16(p as *const i16), i16, 8);
        show!("ld3_u32", vld3_u32(p as *const u32), u32, 6);
        show!("ld4q_s32", vld4q_s32(p as *const i32), i32, 16);
        show!("ld2_dup", vld2_dup_s32(p as *const i32), i32, 4);
        show!("ld3q_dup", vld3q_dup_u16(p as *const u16), u16, 24);
        let z8: uint8x16_t = transmute([100u8, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115]);
        let z8b = transmute::<_, uint8x16_t>([200u8; 16]);
        let pair = uint8x16x2_t(z8, z8b);
        show!("ld2q_lane", vld2q_lane_u8::<5>(p, pair), u8, 32);
        let z32: int32x4_t = transmute([1i32, 2, 3, 4]);
        let w32: int32x4_t = transmute([5i32, 6, 7, 8]);
        let mut out = [0u8; 96];
        vst2q_s32(out.as_mut_ptr() as *mut i32, int32x4x2_t(z32, w32));
        show!("st2q", transmute::<_, [u8; 32]>([out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7], out[8], out[9], out[10], out[11], out[12], out[13], out[14], out[15], out[16], out[17], out[18], out[19], out[20], out[21], out[22], out[23], out[24], out[25], out[26], out[27], out[28], out[29], out[30], out[31]]), u8, 32);
        let mut out = [0u8; 96];
        vst3q_u8(out.as_mut_ptr(), uint8x16x3_t(z8, z8b, z8));
        show!("st3q", transmute::<_, [u8; 48]>(core::array::from_fn::<u8, 48, _>(|i| out[i])), u8, 48);
        let mut out = [0u8; 96];
        vst4q_s32(out.as_mut_ptr() as *mut i32, int32x4x4_t(z32, w32, z32, w32));
        show!("st4q", transmute::<_, [u8; 64]>(core::array::from_fn::<u8, 64, _>(|i| out[i])), u8, 64);
        let mut out = [0u8; 96];
        vst2q_lane_u8::<3>(out.as_mut_ptr(), uint8x16x2_t(z8, z8b));
        show!("st2q_lane", transmute::<_, [u8; 8]>(core::array::from_fn::<u8, 8, _>(|i| out[i])), u8, 8);
        let mut out = [0u8; 96];
        vst1q_s32_x2(out.as_mut_ptr() as *mut i32, int32x4x2_t(z32, w32));
        show!("st1q_x2", transmute::<_, [u8; 32]>(core::array::from_fn::<u8, 32, _>(|i| out[i])), u8, 32);

        let a8: int8x16_t = transmute([1i8, -2, 3, -4, 100, -100, 7, 8, 9, -10, 11, -12, 120, -120, 15, 16]);
        let b8: int8x16_t = transmute([10i8, 20, -30, 40, 100, -100, 70, 80, 9, 9, 9, 9, 100, -100, 1, 2]);
        let u16a: uint16x8_t = transmute([1u16, 60000, 3, 65535, 5, 6, 7, 8]);
        let a64: int64x2_t = transmute([i64::MIN, -5]);
        let b64: int64x2_t = transmute([i64::MIN, 7]);
        let f4: float32x4_t = transmute([1.5f32, -2.5, 3.25, 100.0]);
        let g4: float32x4_t = transmute([0.5f32, -4.0, -8.0, 0.25]);
        show!("paddl_s8", vpaddlq_s8(a8), i16, 8);
        show!("paddl_u16", vpaddlq_u16(u16a), u32, 4);
        show!("abs64", vabsq_s64(a64), i64, 2);
        show!("qabs8", vqabsq_s8(transmute::<_, int8x16_t>([-128i8, -1, 0, 5, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])), i8, 16);
        label("qaddsub");
        put_i64(vqadds_s32(i32::MAX, 5) as i64);
        put_i64(vqaddd_s64(i64::MAX, 5));
        put_i64(vqsubd_s64(i64::MIN, 5));
        put_i64(vqaddd_u64(u64::MAX, 5) as i64);
        put_i64(vqsubd_u64(3, 5) as i64);
        put_i64(vqaddb_s8(100, 100) as i64);
        put_i64(vqsubh_u16(3, 4) as i64);
        nl();
        show!("uqadd64", vqaddq_s64(a64, b64), i64, 2);
        show!("suqadd", vuqaddq_s8(a8, transmute::<_, uint8x16_t>([200u8; 16])), i8, 16);
        show!("usqadd", vsqaddq_u8(transmute::<_, uint8x16_t>([200u8, 100, 5, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]), a8), u8, 16);
        show!("qdmull", vqdmull_s16(vget_low_s16(transmute::<_, int16x8_t>([-32768i16, 1, 2, 3, 4, 5, 6, 7])), vget_low_s16(transmute::<_, int16x8_t>([-32768i16, 5, 6, 7, 8, 9, 10, 11]))), i32, 4);
        label("qdmulls");
        put_i64(vqdmulls_s32(i32::MIN, i32::MIN));
        put_i64(vqdmulls_s32(1000, 2000));
        nl();
        let c32: int32x4_t = transmute([1i32 << 30, -5, 100000, i32::MIN]);
        let d32: int32x4_t = transmute([1i32 << 30, 7, 100000, i32::MIN]);
        let e32: int32x4_t = transmute([5i32, 6, 7, 8]);
        show!("qrdmlah", vqrdmlahq_s32(e32, c32, d32), i32, 4);
        show!("qrdmlsh", vqrdmlshq_s32(e32, c32, d32), i32, 4);
        show!("qshlu", vqshluq_n_s32::<3>(transmute::<_, int32x4_t>([1i32, -1, 1 << 30, 7])), u32, 4);
        showf!("cvt_n_f", vcvtq_n_f32_s32::<4>(transmute::<_, int32x4_t>([16i32, -33, 1 << 20, 7])), 4);
        show!("cvt_n_s", vcvtq_n_s32_f32::<3>(f4), i32, 4);
        show!("cvt_n_u", vcvtq_n_u32_f32::<2>(g4), u32, 4);
        show!("cage", vcageq_f32(f4, g4), u32, 4);
        show!("cagt", vcagtq_f32(f4, g4), u32, 4);
        showf!("abd_f", vabdq_f32(f4, g4), 4);
        show!("mul_p8", vmulq_p8(transmute::<_, poly8x16_t>(a8), transmute::<_, poly8x16_t>(b8)), u8, 16);
        showf!("cadd90", vcaddq_rot90_f32(f4, g4), 4);
        showf!("cadd270", vcaddq_rot270_f32(f4, g4), 4);
        showf!("cmla0", vcmlaq_f32(f4, g4, f4), 4);
        showf!("cmla90", vcmlaq_rot90_f32(f4, g4, f4), 4);
        showf!("cmla180", vcmlaq_rot180_f32(f4, g4, f4), 4);
        showf!("cmla270", vcmlaq_rot270_f32(f4, g4, f4), 4);
        let u8a: uint8x16_t = transmute([1u8, 2, 3, 250, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255]);
        let u8b: uint8x16_t = transmute([10u8, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160]);
        show!("eor3", veor3q_u8(u8a, u8b, z8), u8, 16);
        show!("bcax", vbcaxq_u8(u8a, u8b, z8), u8, 16);
        let q1: uint64x2_t = transmute([0x0123456789abcdefu64, u64::MAX]);
        let q2: uint64x2_t = transmute([0xfedcba9876543210u64, 0x8000000000000001]);
        show!("rax1", vrax1q_u64(q1, q2), u64, 2);
        show!("xar", vxarq_u64::<13>(q1, q2), u64, 2);
        let acc: int32x4_t = transmute([1i32, 2, 3, 4]);
        show!("smmla", vmmlaq_s32(acc, a8, b8), i32, 4);
        show!("ummla", vmmlaq_u32(transmute::<_, uint32x4_t>(acc), u8a, u8b), u32, 4);
        show!("usmmla", vusmmlaq_s32(acc, u8a, b8), i32, 4);
        show!("usdot", vusdotq_s32(acc, u8a, b8), i32, 4);
        let fr: float32x4_t = transmute([2.5f32, -3.7, 3.0e9, f32::NAN]);
        showf!("rnd32z", vrnd32zq_f32(fr), 4);
        showf!("rnd32x", vrnd32xq_f32(fr), 4);
        showf!("rnd64z", vrnd64zq_f32(fr), 4);
        showf!("rnd64x", vrnd64xq_f32(fr), 4);
        label("recpx");
        put_i64(vrecpxs_f32(8.0).to_bits() as i64);
        put_i64(vrecpxs_f32(0.0).to_bits() as i64);
        put_i64(vrecpxs_f32(-0.3).to_bits() as i64);
        nl();
    }
    0
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
