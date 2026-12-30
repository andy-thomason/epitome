// Written by gen_abi.py: change that, not this.
//@ x86-64 only
#![feature(f16, repr_simd, simd_ffi)]
#![allow(non_camel_case_types, improper_ctypes, improper_ctypes_definitions, dead_code, unused_features)]

use std::hint::black_box;

/// Prints the bytes of each value in `out` that are part of its type,
/// then the `int` and the `double` after them.
fn show(name: &str, size: usize, ranges: &[(usize, usize)], out: &[u8]) {
    print!("{name}:");
    for value in out[..11 * size].chunks(size) {
        print!(" ");
        for &(at, n) in ranges {
            for b in &value[at..at + n] {
                print!("{b:02x}");
            }
        }
    }
    println!(" | {:?}", &out[11 * size..11 * size + 12]);
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_i8([i8; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_i8(out: *mut u8, i: i32, a0: V4_i8, x: f64, a1: V4_i8, a2: V4_i8, a3: V4_i8, a4: V4_i8, a5: V4_i8, a6: V4_i8, a7: V4_i8, a8: V4_i8, a9: V4_i8) -> V4_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 4);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(4), 4);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(8), 4);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(12), 4);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(16), 4);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(20), 4);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(24), 4);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(28), 4);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(32), 4);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(36), 4);
        out.add(44).cast::<i32>().write_unaligned(i);
        out.add(48).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V2_i16([i16; 2]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V2_i16(out: *mut u8, i: i32, a0: V2_i16, x: f64, a1: V2_i16, a2: V2_i16, a3: V2_i16, a4: V2_i16, a5: V2_i16, a6: V2_i16, a7: V2_i16, a8: V2_i16, a9: V2_i16) -> V2_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 4);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(4), 4);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(8), 4);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(12), 4);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(16), 4);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(20), 4);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(24), 4);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(28), 4);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(32), 4);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(36), 4);
        out.add(44).cast::<i32>().write_unaligned(i);
        out.add(48).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V2_f16([f16; 2]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V2_f16(out: *mut u8, i: i32, a0: V2_f16, x: f64, a1: V2_f16, a2: V2_f16, a3: V2_f16, a4: V2_f16, a5: V2_f16, a6: V2_f16, a7: V2_f16, a8: V2_f16, a9: V2_f16) -> V2_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 4);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(4), 4);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(8), 4);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(12), 4);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(16), 4);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(20), 4);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(24), 4);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(28), 4);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(32), 4);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(36), 4);
        out.add(44).cast::<i32>().write_unaligned(i);
        out.add(48).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V8_i8([i8; 8]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V8_i8(out: *mut u8, i: i32, a0: V8_i8, x: f64, a1: V8_i8, a2: V8_i8, a3: V8_i8, a4: V8_i8, a5: V8_i8, a6: V8_i8, a7: V8_i8, a8: V8_i8, a9: V8_i8) -> V8_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 8);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(8), 8);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(16), 8);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(24), 8);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(32), 8);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(40), 8);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(48), 8);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(56), 8);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(64), 8);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(72), 8);
        out.add(88).cast::<i32>().write_unaligned(i);
        out.add(92).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_i16([i16; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_i16(out: *mut u8, i: i32, a0: V4_i16, x: f64, a1: V4_i16, a2: V4_i16, a3: V4_i16, a4: V4_i16, a5: V4_i16, a6: V4_i16, a7: V4_i16, a8: V4_i16, a9: V4_i16) -> V4_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 8);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(8), 8);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(16), 8);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(24), 8);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(32), 8);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(40), 8);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(48), 8);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(56), 8);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(64), 8);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(72), 8);
        out.add(88).cast::<i32>().write_unaligned(i);
        out.add(92).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V2_i32([i32; 2]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V2_i32(out: *mut u8, i: i32, a0: V2_i32, x: f64, a1: V2_i32, a2: V2_i32, a3: V2_i32, a4: V2_i32, a5: V2_i32, a6: V2_i32, a7: V2_i32, a8: V2_i32, a9: V2_i32) -> V2_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 8);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(8), 8);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(16), 8);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(24), 8);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(32), 8);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(40), 8);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(48), 8);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(56), 8);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(64), 8);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(72), 8);
        out.add(88).cast::<i32>().write_unaligned(i);
        out.add(92).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_f16([f16; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_f16(out: *mut u8, i: i32, a0: V4_f16, x: f64, a1: V4_f16, a2: V4_f16, a3: V4_f16, a4: V4_f16, a5: V4_f16, a6: V4_f16, a7: V4_f16, a8: V4_f16, a9: V4_f16) -> V4_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 8);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(8), 8);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(16), 8);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(24), 8);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(32), 8);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(40), 8);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(48), 8);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(56), 8);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(64), 8);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(72), 8);
        out.add(88).cast::<i32>().write_unaligned(i);
        out.add(92).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V2_f32([f32; 2]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V2_f32(out: *mut u8, i: i32, a0: V2_f32, x: f64, a1: V2_f32, a2: V2_f32, a3: V2_f32, a4: V2_f32, a5: V2_f32, a6: V2_f32, a7: V2_f32, a8: V2_f32, a9: V2_f32) -> V2_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 8);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(8), 8);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(16), 8);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(24), 8);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(32), 8);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(40), 8);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(48), 8);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(56), 8);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(64), 8);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(72), 8);
        out.add(88).cast::<i32>().write_unaligned(i);
        out.add(92).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V32_i8([i8; 32]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V32_i8(out: *mut u8, i: i32, a0: V32_i8, x: f64, a1: V32_i8, a2: V32_i8, a3: V32_i8, a4: V32_i8, a5: V32_i8, a6: V32_i8, a7: V32_i8, a8: V32_i8, a9: V32_i8) -> V32_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V16_i16([i16; 16]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V16_i16(out: *mut u8, i: i32, a0: V16_i16, x: f64, a1: V16_i16, a2: V16_i16, a3: V16_i16, a4: V16_i16, a5: V16_i16, a6: V16_i16, a7: V16_i16, a8: V16_i16, a9: V16_i16) -> V16_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V8_i32([i32; 8]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V8_i32(out: *mut u8, i: i32, a0: V8_i32, x: f64, a1: V8_i32, a2: V8_i32, a3: V8_i32, a4: V8_i32, a5: V8_i32, a6: V8_i32, a7: V8_i32, a8: V8_i32, a9: V8_i32) -> V8_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_i64([i64; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_i64(out: *mut u8, i: i32, a0: V4_i64, x: f64, a1: V4_i64, a2: V4_i64, a3: V4_i64, a4: V4_i64, a5: V4_i64, a6: V4_i64, a7: V4_i64, a8: V4_i64, a9: V4_i64) -> V4_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V16_f16([f16; 16]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V16_f16(out: *mut u8, i: i32, a0: V16_f16, x: f64, a1: V16_f16, a2: V16_f16, a3: V16_f16, a4: V16_f16, a5: V16_f16, a6: V16_f16, a7: V16_f16, a8: V16_f16, a9: V16_f16) -> V16_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V8_f32([f32; 8]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V8_f32(out: *mut u8, i: i32, a0: V8_f32, x: f64, a1: V8_f32, a2: V8_f32, a3: V8_f32, a4: V8_f32, a5: V8_f32, a6: V8_f32, a7: V8_f32, a8: V8_f32, a9: V8_f32) -> V8_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_f64([f64; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_f64(out: *mut u8, i: i32, a0: V4_f64, x: f64, a1: V4_f64, a2: V4_f64, a3: V4_f64, a4: V4_f64, a5: V4_f64, a6: V4_f64, a7: V4_f64, a8: V4_f64, a9: V4_f64) -> V4_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 32);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(32), 32);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(64), 32);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(96), 32);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(128), 32);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(160), 32);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(192), 32);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(224), 32);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(256), 32);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(288), 32);
        out.add(352).cast::<i32>().write_unaligned(i);
        out.add(356).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[link(name = "cabi_vec", kind = "static")]
unsafe extern "C" {
    fn c_V4_i8(out: *mut u8, i: i32, a0: V4_i8, x: f64, a1: V4_i8, a2: V4_i8, a3: V4_i8, a4: V4_i8, a5: V4_i8, a6: V4_i8, a7: V4_i8, a8: V4_i8, a9: V4_i8) -> V4_i8;
    fn call_V4_i8(v: *const V4_i8, out: *mut u8);
    fn c_V2_i16(out: *mut u8, i: i32, a0: V2_i16, x: f64, a1: V2_i16, a2: V2_i16, a3: V2_i16, a4: V2_i16, a5: V2_i16, a6: V2_i16, a7: V2_i16, a8: V2_i16, a9: V2_i16) -> V2_i16;
    fn call_V2_i16(v: *const V2_i16, out: *mut u8);
    fn c_V2_f16(out: *mut u8, i: i32, a0: V2_f16, x: f64, a1: V2_f16, a2: V2_f16, a3: V2_f16, a4: V2_f16, a5: V2_f16, a6: V2_f16, a7: V2_f16, a8: V2_f16, a9: V2_f16) -> V2_f16;
    fn call_V2_f16(v: *const V2_f16, out: *mut u8);
    fn c_V8_i8(out: *mut u8, i: i32, a0: V8_i8, x: f64, a1: V8_i8, a2: V8_i8, a3: V8_i8, a4: V8_i8, a5: V8_i8, a6: V8_i8, a7: V8_i8, a8: V8_i8, a9: V8_i8) -> V8_i8;
    fn call_V8_i8(v: *const V8_i8, out: *mut u8);
    fn c_V4_i16(out: *mut u8, i: i32, a0: V4_i16, x: f64, a1: V4_i16, a2: V4_i16, a3: V4_i16, a4: V4_i16, a5: V4_i16, a6: V4_i16, a7: V4_i16, a8: V4_i16, a9: V4_i16) -> V4_i16;
    fn call_V4_i16(v: *const V4_i16, out: *mut u8);
    fn c_V2_i32(out: *mut u8, i: i32, a0: V2_i32, x: f64, a1: V2_i32, a2: V2_i32, a3: V2_i32, a4: V2_i32, a5: V2_i32, a6: V2_i32, a7: V2_i32, a8: V2_i32, a9: V2_i32) -> V2_i32;
    fn call_V2_i32(v: *const V2_i32, out: *mut u8);
    fn c_V4_f16(out: *mut u8, i: i32, a0: V4_f16, x: f64, a1: V4_f16, a2: V4_f16, a3: V4_f16, a4: V4_f16, a5: V4_f16, a6: V4_f16, a7: V4_f16, a8: V4_f16, a9: V4_f16) -> V4_f16;
    fn call_V4_f16(v: *const V4_f16, out: *mut u8);
    fn c_V2_f32(out: *mut u8, i: i32, a0: V2_f32, x: f64, a1: V2_f32, a2: V2_f32, a3: V2_f32, a4: V2_f32, a5: V2_f32, a6: V2_f32, a7: V2_f32, a8: V2_f32, a9: V2_f32) -> V2_f32;
    fn call_V2_f32(v: *const V2_f32, out: *mut u8);
    fn c_V32_i8(out: *mut u8, i: i32, a0: V32_i8, x: f64, a1: V32_i8, a2: V32_i8, a3: V32_i8, a4: V32_i8, a5: V32_i8, a6: V32_i8, a7: V32_i8, a8: V32_i8, a9: V32_i8) -> V32_i8;
    fn call_V32_i8(v: *const V32_i8, out: *mut u8);
    fn c_V16_i16(out: *mut u8, i: i32, a0: V16_i16, x: f64, a1: V16_i16, a2: V16_i16, a3: V16_i16, a4: V16_i16, a5: V16_i16, a6: V16_i16, a7: V16_i16, a8: V16_i16, a9: V16_i16) -> V16_i16;
    fn call_V16_i16(v: *const V16_i16, out: *mut u8);
    fn c_V8_i32(out: *mut u8, i: i32, a0: V8_i32, x: f64, a1: V8_i32, a2: V8_i32, a3: V8_i32, a4: V8_i32, a5: V8_i32, a6: V8_i32, a7: V8_i32, a8: V8_i32, a9: V8_i32) -> V8_i32;
    fn call_V8_i32(v: *const V8_i32, out: *mut u8);
    fn c_V4_i64(out: *mut u8, i: i32, a0: V4_i64, x: f64, a1: V4_i64, a2: V4_i64, a3: V4_i64, a4: V4_i64, a5: V4_i64, a6: V4_i64, a7: V4_i64, a8: V4_i64, a9: V4_i64) -> V4_i64;
    fn call_V4_i64(v: *const V4_i64, out: *mut u8);
    fn c_V16_f16(out: *mut u8, i: i32, a0: V16_f16, x: f64, a1: V16_f16, a2: V16_f16, a3: V16_f16, a4: V16_f16, a5: V16_f16, a6: V16_f16, a7: V16_f16, a8: V16_f16, a9: V16_f16) -> V16_f16;
    fn call_V16_f16(v: *const V16_f16, out: *mut u8);
    fn c_V8_f32(out: *mut u8, i: i32, a0: V8_f32, x: f64, a1: V8_f32, a2: V8_f32, a3: V8_f32, a4: V8_f32, a5: V8_f32, a6: V8_f32, a7: V8_f32, a8: V8_f32, a9: V8_f32) -> V8_f32;
    fn call_V8_f32(v: *const V8_f32, out: *mut u8);
    fn c_V4_f64(out: *mut u8, i: i32, a0: V4_f64, x: f64, a1: V4_f64, a2: V4_f64, a3: V4_f64, a4: V4_f64, a5: V4_f64, a6: V4_f64, a7: V4_f64, a8: V4_f64, a9: V4_f64) -> V4_f64;
    fn call_V4_f64(v: *const V4_f64, out: *mut u8);
}

fn test_V4_i8() {
    let v: [V4_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], V4_i8>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_V4_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_V4_i8", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_V4_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_i8", 4, &[(0, 4)], &out);
}

fn test_V2_i16() {
    let v: [V2_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_i16>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_V2_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_V2_i16", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_V2_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V2_i16", 4, &[(0, 4)], &out);
}

fn test_V2_f16() {
    let v: [V2_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], V2_f16>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_V2_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_V2_f16", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_V2_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V2_f16", 4, &[(0, 4)], &out);
}

fn test_V8_i8() {
    let v: [V8_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], V8_i8>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_V8_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_V8_i8", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_V8_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V8_i8", 8, &[(0, 8)], &out);
}

fn test_V4_i16() {
    let v: [V4_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_i16>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_V4_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_V4_i16", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_V4_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_i16", 8, &[(0, 8)], &out);
}

fn test_V2_i32() {
    let v: [V2_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_i32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_V2_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_V2_i32", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_V2_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V2_i32", 8, &[(0, 8)], &out);
}

fn test_V4_f16() {
    let v: [V4_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], V4_f16>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_V4_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_V4_f16", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_V4_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_f16", 8, &[(0, 8)], &out);
}

fn test_V2_f32() {
    let v: [V2_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], V2_f32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_V2_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_V2_f32", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_V2_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V2_f32", 8, &[(0, 8)], &out);
}

fn test_V32_i8() {
    let v: [V32_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V32_i8>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V32_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V32_i8", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V32_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V32_i8", 32, &[(0, 32)], &out);
}

fn test_V16_i16() {
    let v: [V16_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_i16>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V16_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V16_i16", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V16_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V16_i16", 32, &[(0, 32)], &out);
}

fn test_V8_i32() {
    let v: [V8_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_i32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V8_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V8_i32", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V8_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V8_i32", 32, &[(0, 32)], &out);
}

fn test_V4_i64() {
    let v: [V4_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V4_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V4_i64", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V4_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_i64", 32, &[(0, 32)], &out);
}

fn test_V16_f16() {
    let v: [V16_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V16_f16>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V16_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V16_f16", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V16_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V16_f16", 32, &[(0, 32)], &out);
}

fn test_V8_f32() {
    let v: [V8_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V8_f32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V8_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V8_f32", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V8_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V8_f32", 32, &[(0, 32)], &out);
}

fn test_V4_f64() {
    let v: [V4_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], V4_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_V4_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_V4_f64", 32, &[(0, 32)], &out);
    let mut out = [0u8; 364];
    unsafe { call_V4_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_f64", 32, &[(0, 32)], &out);
}

fn main() {
    test_V4_i8();
    test_V2_i16();
    test_V2_f16();
    test_V8_i8();
    test_V4_i16();
    test_V2_i32();
    test_V4_f16();
    test_V2_f32();
    test_V32_i8();
    test_V16_i16();
    test_V8_i32();
    test_V4_i64();
    test_V16_f16();
    test_V8_f32();
    test_V4_f64();
}
