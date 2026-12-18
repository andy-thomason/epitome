//! AArch64 NEON intrinsics from `core::arch::aarch64`.
#![no_std]
#![no_main]
#![feature(stdarch_neon_dotprod)]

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
        let a32: int32x4_t = transmute([1i32, -2, 300000, -4]);
        let b32: int32x4_t = transmute([10i32, 20, -30, 40]);
        let a16: int16x8_t = transmute([1i16, -2, 3, -4, 30000, -30000, 7, 8]);
        let b16: int16x8_t = transmute([10i16, 20, -30, 40, 30000, -30000, 70, 80]);
        let a8: int8x16_t = transmute([1i8, -2, 3, -4, 100, -100, 7, 8, 9, -10, 11, -12, 120, -120, 15, 16]);
        let b8: int8x16_t = transmute([10i8, 20, -30, 40, 100, -100, 70, 80, 9, 9, 9, 9, 100, -100, 1, 2]);
        let u8a: uint8x16_t = transmute([1u8, 2, 3, 250, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255]);
        let u8b: uint8x16_t = transmute([10u8, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160]);
        let f4: float32x4_t = transmute([1.5f32, -2.5, 3.25, 100.0]);
        let g4: float32x4_t = transmute([0.5f32, 4.0, -8.0, 0.25]);

        show!("addp", vpaddq_s32(a32, b32), i32, 4);
        show!("addp8", vpadd_s8(vget_low_s8(a8), vget_high_s8(a8)), i8, 8);
        show!("mull", vmull_s16(vget_low_s16(a16), vget_low_s16(b16)), i32, 4);
        show!("mull_u8", vmull_u8(vget_low_u8(u8a), vget_low_u8(u8b)), u16, 8);
        show!("mlal", vmlal_s16(a32, vget_low_s16(a16), vget_low_s16(b16)), i32, 4);
        show!("qadd", vqaddq_s8(a8, b8), i8, 16);
        show!("qsub", vqsubq_s16(a16, b16), i16, 8);
        show!("uqadd", vqaddq_u8(u8a, u8b), u8, 16);
        show!("qdmulh", vqdmulhq_s16(a16, b16), i16, 8);
        show!("qrdmulh", vqrdmulhq_s32(a32, b32), i32, 4);
        show!("rshl", vrshlq_s32(a32, transmute::<_, int32x4_t>([-1i32, 2, -3, 0])), i32, 4);
        show!("shl", vshlq_s16(a16, transmute::<_, int16x8_t>([1i16, -1, 3, -3, 20, -20, 0, 5])), i16, 8);
        show!("ushl", vshlq_u8(u8a, transmute::<_, int8x16_t>([1i8, -1, 2, -2, 3, -3, 0, 4, 5, -5, 6, -6, 7, -7, 8, -8])), u8, 16);
        show!("qshl", vqshlq_s8(a8, transmute::<_, int8x16_t>([2i8, 1, 3, 4, 2, 2, 1, 0, 1, 1, 1, 1, 2, 2, 3, 3])), i8, 16);
        show!("max", vmaxq_s32(a32, b32), i32, 4);
        show!("min", vminq_u8(u8a, u8b), u8, 16);
        show!("fmax", vmaxq_f32(f4, g4), u32, 4);
        showf!("fmin", vminq_f32(f4, g4), 4);
        showf!("fmaxnm", vmaxnmq_f32(f4, g4), 4);
        label("maxv");
        put_i64(vmaxvq_u8(u8a) as i64);
        put_i64(vminvq_s32(a32) as i64);
        put_i64(vaddlvq_u8(u8a) as i64);
        put_i64(vaddv_s16(vget_low_s16(a16)) as i64);
        nl();
        show!("abd", vabdq_s32(a32, b32), i32, 4);
        show!("uabd", vabdq_u8(u8a, u8b), u8, 16);
        show!("hadd", vhaddq_s8(a8, b8), i8, 16);
        show!("rhadd", vrhaddq_u8(u8a, u8b), u8, 16);
        showf!("recpe", vrecpeq_f32(f4), 4);
        showf!("rsqrte", vrsqrteq_f32(transmute::<_, float32x4_t>([4.0f32, 16.0, 2.0, 100.0])), 4);
        showf!("recps", vrecpsq_f32(f4, g4), 4);
        showf!("rsqrts", vrsqrtsq_f32(f4, g4), 4);
        show!("cvtzs", vcvtq_s32_f32(f4), i32, 4);
        show!("cvtns", vcvtnq_s32_f32(transmute::<_, float32x4_t>([0.5f32, 1.5, 2.5, -0.5])), i32, 4);
        show!("cvtps", vcvtpq_s32_f32(f4), i32, 4);
        show!("cvtms", vcvtmq_s32_f32(f4), i32, 4);
        show!("cvtas", vcvtaq_s32_f32(transmute::<_, float32x4_t>([0.5f32, 1.5, 2.5, -0.5])), i32, 4);
        showf!("rndn", vrndnq_f32(transmute::<_, float32x4_t>([0.5f32, 1.5, 2.5, -0.5])), 4);
        showf!("rnda", vrndaq_f32(transmute::<_, float32x4_t>([0.5f32, 1.5, 2.5, -0.5])), 4);
        show!("tbl1", vtbl1_u8(vget_low_u8(u8a), transmute::<_, uint8x8_t>([0u8, 3, 7, 8, 2, 255, 1, 4])), u8, 8);
        show!("qtbl1", vqtbl1q_u8(u8a, transmute::<_, uint8x16_t>([15u8, 0, 3, 16, 2, 255, 1, 4, 8, 9, 10, 11, 12, 13, 14, 1])), u8, 16);
        show!("qtbx1", vqtbx1q_u8(u8b, u8a, transmute::<_, uint8x16_t>([15u8, 0, 3, 16, 2, 255, 1, 4, 8, 9, 10, 11, 12, 13, 14, 1])), u8, 16);
        show!("qtbl2", vqtbl2q_u8(uint8x16x2_t(u8a, u8b), transmute::<_, uint8x16_t>([31u8, 16, 3, 32, 2, 255, 17, 4, 8, 9, 10, 11, 12, 13, 14, 20])), u8, 16);
        show!("pmax", vpmaxq_s32(a32, b32), i32, 4);
        show!("pmin", vpminq_u8(u8a, u8b), u8, 16);
        show!("dot", vdotq_s32(a32, a8, b8), i32, 4);
        show!("udot", vdotq_u32(transmute::<_, uint32x4_t>([1u32, 2, 3, 4]), u8a, u8b), u32, 4);
        show!("pmull8", vmull_p8(vget_low_p8(transmute(u8a)), vget_low_p8(transmute(u8b))), u16, 8);
        show!("qabs", vqabsq_s8(a8), i8, 16);
        show!("qneg", vqnegq_s16(a16), i16, 8);
        show!("abs", vabsq_s32(a32), i32, 4);
        show!("qmovn", vqmovn_s32(a32), i16, 4);
        show!("qmovun", vqmovun_s16(a16), u8, 8);
        show!("uqmovn", vqmovn_u16(transmute::<_, uint16x8_t>([1u16, 300, 4660, 255, 256, 0, 5, 65535])), u8, 8);
        show!("rshrn", vrshrn_n_s32::<3>(a32), i16, 4);
        show!("qrshrn", vqrshrn_n_s32::<3>(a32), i16, 4);
        show!("sli", vsliq_n_s32::<4>(a32, b32), i32, 4);
        show!("sri", vsriq_n_s32::<4>(a32, b32), i32, 4);
        show!("cls", vclsq_s32(a32), i32, 4);
        show!("clz", vclzq_u8(u8a), u8, 16);
        show!("cnt", vcntq_u8(u8a), u8, 16);
        show!("rbit", vrbitq_u8(u8a), u8, 16);
        show!("addhn", vaddhn_s32(a32, b32), i16, 4);
        show!("raddhn", vraddhn_s32(a32, b32), i16, 4);
        show!("subl", vsubl_s16(vget_low_s16(a16), vget_low_s16(b16)), i32, 4);
        show!("abal", vabal_u8(transmute::<_, uint16x8_t>([1u16; 8]), vget_low_u8(u8a), vget_low_u8(u8b)), u16, 8);
        showf!("mulx", vmulxq_f32(f4, g4), 4);
        showf!("fma", vfmaq_f32(f4, g4, g4), 4);
        showf!("sqrt", vsqrtq_f32(transmute::<_, float32x4_t>([4.0f32, 16.0, 2.0, 100.0])), 4);
        showf!("abs", vabsq_f32(f4), 4);
        showf!("addp_f", vpaddq_f32(f4, g4), 4);
        label("addv_f");
        put_i64(vaddvq_f32(f4).to_bits() as i64);
        put_i64(vmaxvq_f32(f4).to_bits() as i64);
        nl();
        let cr = __crc32b(0xffff_ffff, 0x61);
        let cd = __crc32d(7, 0x0123_4567_89ab_cdef);
        let cc = __crc32cw(5, 0xdead_beef);
        label("crc");
        put_i64(cr as i64);
        put_i64(cd as i64);
        put_i64(cc as i64);
        nl();
        let key: uint8x16_t = transmute([0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        let st: uint8x16_t = transmute([0u8, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255]);
        show!("aese", vaeseq_u8(st, key), u8, 16);
        show!("aesd", vaesdq_u8(st, key), u8, 16);
        show!("aesmc", vaesmcq_u8(st), u8, 16);
        show!("aesimc", vaesimcq_u8(st), u8, 16);
        let h: uint32x4_t = transmute([0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476]);
        let k: uint32x4_t = transmute([0x5a82_7999u32, 0x6ed9_eba1, 0x8f1b_bcdc, 0xca62_c1d6]);
        show!("sha1c", vsha1cq_u32(h, 0x9fb4_98b3, k), u32, 4);
        show!("sha1h", vsha1h_u32(0x1234_5678), u32, 1);
        show!("sha256h", vsha256hq_u32(h, k, h), u32, 4);
        show!("sha256su0", vsha256su0q_u32(h, k), u32, 4);
        show!("sha256su1", vsha256su1q_u32(h, k, h), u32, 4);
    }
    0
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
