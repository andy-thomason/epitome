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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_bool(out: *mut u8, i: i32, a0: bool, x: f64, a1: bool, a2: bool, a3: bool, a4: bool, a5: bool, a6: bool, a7: bool, a8: bool, a9: bool) -> bool {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 1);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(1), 1);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(2), 1);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(3), 1);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(4), 1);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(5), 1);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(6), 1);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(7), 1);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(8), 1);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(9), 1);
        out.add(11).cast::<i32>().write_unaligned(i);
        out.add(15).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_i8(out: *mut u8, i: i32, a0: i8, x: f64, a1: i8, a2: i8, a3: i8, a4: i8, a5: i8, a6: i8, a7: i8, a8: i8, a9: i8) -> i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 1);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(1), 1);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(2), 1);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(3), 1);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(4), 1);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(5), 1);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(6), 1);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(7), 1);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(8), 1);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(9), 1);
        out.add(11).cast::<i32>().write_unaligned(i);
        out.add(15).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_u8(out: *mut u8, i: i32, a0: u8, x: f64, a1: u8, a2: u8, a3: u8, a4: u8, a5: u8, a6: u8, a7: u8, a8: u8, a9: u8) -> u8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 1);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(1), 1);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(2), 1);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(3), 1);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(4), 1);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(5), 1);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(6), 1);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(7), 1);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(8), 1);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(9), 1);
        out.add(11).cast::<i32>().write_unaligned(i);
        out.add(15).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_i16(out: *mut u8, i: i32, a0: i16, x: f64, a1: i16, a2: i16, a3: i16, a4: i16, a5: i16, a6: i16, a7: i16, a8: i16, a9: i16) -> i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 2);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(2), 2);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(4), 2);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(6), 2);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(8), 2);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(10), 2);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(12), 2);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(14), 2);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(16), 2);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(18), 2);
        out.add(22).cast::<i32>().write_unaligned(i);
        out.add(26).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_u16(out: *mut u8, i: i32, a0: u16, x: f64, a1: u16, a2: u16, a3: u16, a4: u16, a5: u16, a6: u16, a7: u16, a8: u16, a9: u16) -> u16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 2);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(2), 2);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(4), 2);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(6), 2);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(8), 2);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(10), 2);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(12), 2);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(14), 2);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(16), 2);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(18), 2);
        out.add(22).cast::<i32>().write_unaligned(i);
        out.add(26).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_i32(out: *mut u8, i: i32, a0: i32, x: f64, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32, a9: i32) -> i32 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_u32(out: *mut u8, i: i32, a0: u32, x: f64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32) -> u32 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_i64(out: *mut u8, i: i32, a0: i64, x: f64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64, a9: i64) -> i64 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_u64(out: *mut u8, i: i32, a0: u64, x: f64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64) -> u64 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_i128(out: *mut u8, i: i32, a0: i128, x: f64, a1: i128, a2: i128, a3: i128, a4: i128, a5: i128, a6: i128, a7: i128, a8: i128, a9: i128) -> i128 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_u128(out: *mut u8, i: i32, a0: u128, x: f64, a1: u128, a2: u128, a3: u128, a4: u128, a5: u128, a6: u128, a7: u128, a8: u128, a9: u128) -> u128 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_isize(out: *mut u8, i: i32, a0: isize, x: f64, a1: isize, a2: isize, a3: isize, a4: isize, a5: isize, a6: isize, a7: isize, a8: isize, a9: isize) -> isize {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_usize(out: *mut u8, i: i32, a0: usize, x: f64, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, a6: usize, a7: usize, a8: usize, a9: usize) -> usize {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_f16(out: *mut u8, i: i32, a0: f16, x: f64, a1: f16, a2: f16, a3: f16, a4: f16, a5: f16, a6: f16, a7: f16, a8: f16, a9: f16) -> f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 2);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(2), 2);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(4), 2);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(6), 2);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(8), 2);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(10), 2);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(12), 2);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(14), 2);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(16), 2);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(18), 2);
        out.add(22).cast::<i32>().write_unaligned(i);
        out.add(26).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_f32(out: *mut u8, i: i32, a0: f32, x: f64, a1: f32, a2: f32, a3: f32, a4: f32, a5: f32, a6: f32, a7: f32, a8: f32, a9: f32) -> f32 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_f64(out: *mut u8, i: i32, a0: f64, x: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: f64, a7: f64, a8: f64, a9: f64) -> f64 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_char(out: *mut u8, i: i32, a0: char, x: f64, a1: char, a2: char, a3: char, a4: char, a5: char, a6: char, a7: char, a8: char, a9: char) -> char {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_ptr(out: *mut u8, i: i32, a0: *const u8, x: f64, a1: *const u8, a2: *const u8, a3: *const u8, a4: *const u8, a5: *const u8, a6: *const u8, a7: *const u8, a8: *const u8, a9: *const u8) -> *const u8 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8 { a: i8 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8(out: *mut u8, i: i32, a0: S_i8, x: f64, a1: S_i8, a2: S_i8, a3: S_i8, a4: S_i8, a5: S_i8, a6: S_i8, a7: S_i8, a8: S_i8, a9: S_i8) -> S_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 1);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(1), 1);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(2), 1);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(3), 1);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(4), 1);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(5), 1);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(6), 1);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(7), 1);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(8), 1);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(9), 1);
        out.add(11).cast::<i32>().write_unaligned(i);
        out.add(15).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8_i8 { a: i8, b: i8 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8_i8(out: *mut u8, i: i32, a0: S_i8_i8, x: f64, a1: S_i8_i8, a2: S_i8_i8, a3: S_i8_i8, a4: S_i8_i8, a5: S_i8_i8, a6: S_i8_i8, a7: S_i8_i8, a8: S_i8_i8, a9: S_i8_i8) -> S_i8_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 2);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(2), 2);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(4), 2);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(6), 2);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(8), 2);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(10), 2);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(12), 2);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(14), 2);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(16), 2);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(18), 2);
        out.add(22).cast::<i32>().write_unaligned(i);
        out.add(26).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8_i8_i8 { a: i8, b: i8, c: i8 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8_i8_i8(out: *mut u8, i: i32, a0: S_i8_i8_i8, x: f64, a1: S_i8_i8_i8, a2: S_i8_i8_i8, a3: S_i8_i8_i8, a4: S_i8_i8_i8, a5: S_i8_i8_i8, a6: S_i8_i8_i8, a7: S_i8_i8_i8, a8: S_i8_i8_i8, a9: S_i8_i8_i8) -> S_i8_i8_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 3);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(3), 3);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(6), 3);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(9), 3);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(12), 3);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(15), 3);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(18), 3);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(21), 3);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(24), 3);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(27), 3);
        out.add(33).cast::<i32>().write_unaligned(i);
        out.add(37).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8_i8_i8_i8 { a: i8, b: i8, c: i8, d: i8 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8_i8_i8_i8(out: *mut u8, i: i32, a0: S_i8_i8_i8_i8, x: f64, a1: S_i8_i8_i8_i8, a2: S_i8_i8_i8_i8, a3: S_i8_i8_i8_i8, a4: S_i8_i8_i8_i8, a5: S_i8_i8_i8_i8, a6: S_i8_i8_i8_i8, a7: S_i8_i8_i8_i8, a8: S_i8_i8_i8_i8, a9: S_i8_i8_i8_i8) -> S_i8_i8_i8_i8 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i16 { a: i16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i16(out: *mut u8, i: i32, a0: S_i16, x: f64, a1: S_i16, a2: S_i16, a3: S_i16, a4: S_i16, a5: S_i16, a6: S_i16, a7: S_i16, a8: S_i16, a9: S_i16) -> S_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 2);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(2), 2);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(4), 2);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(6), 2);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(8), 2);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(10), 2);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(12), 2);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(14), 2);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(16), 2);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(18), 2);
        out.add(22).cast::<i32>().write_unaligned(i);
        out.add(26).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i16_i16 { a: i16, b: i16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i16_i16(out: *mut u8, i: i32, a0: S_i16_i16, x: f64, a1: S_i16_i16, a2: S_i16_i16, a3: S_i16_i16, a4: S_i16_i16, a5: S_i16_i16, a6: S_i16_i16, a7: S_i16_i16, a8: S_i16_i16, a9: S_i16_i16) -> S_i16_i16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i16_i16_i16 { a: i16, b: i16, c: i16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i16_i16_i16(out: *mut u8, i: i32, a0: S_i16_i16_i16, x: f64, a1: S_i16_i16_i16, a2: S_i16_i16_i16, a3: S_i16_i16_i16, a4: S_i16_i16_i16, a5: S_i16_i16_i16, a6: S_i16_i16_i16, a7: S_i16_i16_i16, a8: S_i16_i16_i16, a9: S_i16_i16_i16) -> S_i16_i16_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 6);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(6), 6);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(12), 6);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(18), 6);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(24), 6);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(30), 6);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(36), 6);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(42), 6);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(48), 6);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(54), 6);
        out.add(66).cast::<i32>().write_unaligned(i);
        out.add(70).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i16_i16_i16_i16 { a: i16, b: i16, c: i16, d: i16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i16_i16_i16_i16(out: *mut u8, i: i32, a0: S_i16_i16_i16_i16, x: f64, a1: S_i16_i16_i16_i16, a2: S_i16_i16_i16_i16, a3: S_i16_i16_i16_i16, a4: S_i16_i16_i16_i16, a5: S_i16_i16_i16_i16, a6: S_i16_i16_i16_i16, a7: S_i16_i16_i16_i16, a8: S_i16_i16_i16_i16, a9: S_i16_i16_i16_i16) -> S_i16_i16_i16_i16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i32 { a: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i32(out: *mut u8, i: i32, a0: S_i32, x: f64, a1: S_i32, a2: S_i32, a3: S_i32, a4: S_i32, a5: S_i32, a6: S_i32, a7: S_i32, a8: S_i32, a9: S_i32) -> S_i32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i32_i32 { a: i32, b: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i32_i32(out: *mut u8, i: i32, a0: S_i32_i32, x: f64, a1: S_i32_i32, a2: S_i32_i32, a3: S_i32_i32, a4: S_i32_i32, a5: S_i32_i32, a6: S_i32_i32, a7: S_i32_i32, a8: S_i32_i32, a9: S_i32_i32) -> S_i32_i32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i32_i32_i32 { a: i32, b: i32, c: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i32_i32_i32(out: *mut u8, i: i32, a0: S_i32_i32_i32, x: f64, a1: S_i32_i32_i32, a2: S_i32_i32_i32, a3: S_i32_i32_i32, a4: S_i32_i32_i32, a5: S_i32_i32_i32, a6: S_i32_i32_i32, a7: S_i32_i32_i32, a8: S_i32_i32_i32, a9: S_i32_i32_i32) -> S_i32_i32_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 12);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(12), 12);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(24), 12);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(36), 12);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(48), 12);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(60), 12);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(72), 12);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(84), 12);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(96), 12);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(108), 12);
        out.add(132).cast::<i32>().write_unaligned(i);
        out.add(136).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i32_i32_i32_i32 { a: i32, b: i32, c: i32, d: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i32_i32_i32_i32(out: *mut u8, i: i32, a0: S_i32_i32_i32_i32, x: f64, a1: S_i32_i32_i32_i32, a2: S_i32_i32_i32_i32, a3: S_i32_i32_i32_i32, a4: S_i32_i32_i32_i32, a5: S_i32_i32_i32_i32, a6: S_i32_i32_i32_i32, a7: S_i32_i32_i32_i32, a8: S_i32_i32_i32_i32, a9: S_i32_i32_i32_i32) -> S_i32_i32_i32_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64 { a: i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64(out: *mut u8, i: i32, a0: S_i64, x: f64, a1: S_i64, a2: S_i64, a3: S_i64, a4: S_i64, a5: S_i64, a6: S_i64, a7: S_i64, a8: S_i64, a9: S_i64) -> S_i64 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64_i64 { a: i64, b: i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64_i64(out: *mut u8, i: i32, a0: S_i64_i64, x: f64, a1: S_i64_i64, a2: S_i64_i64, a3: S_i64_i64, a4: S_i64_i64, a5: S_i64_i64, a6: S_i64_i64, a7: S_i64_i64, a8: S_i64_i64, a9: S_i64_i64) -> S_i64_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64_i64_i64 { a: i64, b: i64, c: i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64_i64_i64(out: *mut u8, i: i32, a0: S_i64_i64_i64, x: f64, a1: S_i64_i64_i64, a2: S_i64_i64_i64, a3: S_i64_i64_i64, a4: S_i64_i64_i64, a5: S_i64_i64_i64, a6: S_i64_i64_i64, a7: S_i64_i64_i64, a8: S_i64_i64_i64, a9: S_i64_i64_i64) -> S_i64_i64_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 24);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(24), 24);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(48), 24);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(72), 24);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(96), 24);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(120), 24);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(144), 24);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(168), 24);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(192), 24);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(216), 24);
        out.add(264).cast::<i32>().write_unaligned(i);
        out.add(268).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64_i64_i64_i64 { a: i64, b: i64, c: i64, d: i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64_i64_i64_i64(out: *mut u8, i: i32, a0: S_i64_i64_i64_i64, x: f64, a1: S_i64_i64_i64_i64, a2: S_i64_i64_i64_i64, a3: S_i64_i64_i64_i64, a4: S_i64_i64_i64_i64, a5: S_i64_i64_i64_i64, a6: S_i64_i64_i64_i64, a7: S_i64_i64_i64_i64, a8: S_i64_i64_i64_i64, a9: S_i64_i64_i64_i64) -> S_i64_i64_i64_i64 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16 { a: f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16(out: *mut u8, i: i32, a0: S_f16, x: f64, a1: S_f16, a2: S_f16, a3: S_f16, a4: S_f16, a5: S_f16, a6: S_f16, a7: S_f16, a8: S_f16, a9: S_f16) -> S_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 2);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(2), 2);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(4), 2);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(6), 2);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(8), 2);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(10), 2);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(12), 2);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(14), 2);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(16), 2);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(18), 2);
        out.add(22).cast::<i32>().write_unaligned(i);
        out.add(26).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_f16 { a: f16, b: f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_f16(out: *mut u8, i: i32, a0: S_f16_f16, x: f64, a1: S_f16_f16, a2: S_f16_f16, a3: S_f16_f16, a4: S_f16_f16, a5: S_f16_f16, a6: S_f16_f16, a7: S_f16_f16, a8: S_f16_f16, a9: S_f16_f16) -> S_f16_f16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_f16_f16 { a: f16, b: f16, c: f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_f16_f16(out: *mut u8, i: i32, a0: S_f16_f16_f16, x: f64, a1: S_f16_f16_f16, a2: S_f16_f16_f16, a3: S_f16_f16_f16, a4: S_f16_f16_f16, a5: S_f16_f16_f16, a6: S_f16_f16_f16, a7: S_f16_f16_f16, a8: S_f16_f16_f16, a9: S_f16_f16_f16) -> S_f16_f16_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 6);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(6), 6);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(12), 6);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(18), 6);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(24), 6);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(30), 6);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(36), 6);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(42), 6);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(48), 6);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(54), 6);
        out.add(66).cast::<i32>().write_unaligned(i);
        out.add(70).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_f16_f16_f16 { a: f16, b: f16, c: f16, d: f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_f16_f16_f16(out: *mut u8, i: i32, a0: S_f16_f16_f16_f16, x: f64, a1: S_f16_f16_f16_f16, a2: S_f16_f16_f16_f16, a3: S_f16_f16_f16_f16, a4: S_f16_f16_f16_f16, a5: S_f16_f16_f16_f16, a6: S_f16_f16_f16_f16, a7: S_f16_f16_f16_f16, a8: S_f16_f16_f16_f16, a9: S_f16_f16_f16_f16) -> S_f16_f16_f16_f16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32 { a: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32(out: *mut u8, i: i32, a0: S_f32, x: f64, a1: S_f32, a2: S_f32, a3: S_f32, a4: S_f32, a5: S_f32, a6: S_f32, a7: S_f32, a8: S_f32, a9: S_f32) -> S_f32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32_f32 { a: f32, b: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32_f32(out: *mut u8, i: i32, a0: S_f32_f32, x: f64, a1: S_f32_f32, a2: S_f32_f32, a3: S_f32_f32, a4: S_f32_f32, a5: S_f32_f32, a6: S_f32_f32, a7: S_f32_f32, a8: S_f32_f32, a9: S_f32_f32) -> S_f32_f32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32_f32_f32 { a: f32, b: f32, c: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32_f32_f32(out: *mut u8, i: i32, a0: S_f32_f32_f32, x: f64, a1: S_f32_f32_f32, a2: S_f32_f32_f32, a3: S_f32_f32_f32, a4: S_f32_f32_f32, a5: S_f32_f32_f32, a6: S_f32_f32_f32, a7: S_f32_f32_f32, a8: S_f32_f32_f32, a9: S_f32_f32_f32) -> S_f32_f32_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 12);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(12), 12);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(24), 12);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(36), 12);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(48), 12);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(60), 12);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(72), 12);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(84), 12);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(96), 12);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(108), 12);
        out.add(132).cast::<i32>().write_unaligned(i);
        out.add(136).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32_f32_f32_f32 { a: f32, b: f32, c: f32, d: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32_f32_f32_f32(out: *mut u8, i: i32, a0: S_f32_f32_f32_f32, x: f64, a1: S_f32_f32_f32_f32, a2: S_f32_f32_f32_f32, a3: S_f32_f32_f32_f32, a4: S_f32_f32_f32_f32, a5: S_f32_f32_f32_f32, a6: S_f32_f32_f32_f32, a7: S_f32_f32_f32_f32, a8: S_f32_f32_f32_f32, a9: S_f32_f32_f32_f32) -> S_f32_f32_f32_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64 { a: f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64(out: *mut u8, i: i32, a0: S_f64, x: f64, a1: S_f64, a2: S_f64, a3: S_f64, a4: S_f64, a5: S_f64, a6: S_f64, a7: S_f64, a8: S_f64, a9: S_f64) -> S_f64 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64_f64 { a: f64, b: f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64_f64(out: *mut u8, i: i32, a0: S_f64_f64, x: f64, a1: S_f64_f64, a2: S_f64_f64, a3: S_f64_f64, a4: S_f64_f64, a5: S_f64_f64, a6: S_f64_f64, a7: S_f64_f64, a8: S_f64_f64, a9: S_f64_f64) -> S_f64_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64_f64_f64 { a: f64, b: f64, c: f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64_f64_f64(out: *mut u8, i: i32, a0: S_f64_f64_f64, x: f64, a1: S_f64_f64_f64, a2: S_f64_f64_f64, a3: S_f64_f64_f64, a4: S_f64_f64_f64, a5: S_f64_f64_f64, a6: S_f64_f64_f64, a7: S_f64_f64_f64, a8: S_f64_f64_f64, a9: S_f64_f64_f64) -> S_f64_f64_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 24);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(24), 24);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(48), 24);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(72), 24);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(96), 24);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(120), 24);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(144), 24);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(168), 24);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(192), 24);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(216), 24);
        out.add(264).cast::<i32>().write_unaligned(i);
        out.add(268).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64_f64_f64_f64 { a: f64, b: f64, c: f64, d: f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64_f64_f64_f64(out: *mut u8, i: i32, a0: S_f64_f64_f64_f64, x: f64, a1: S_f64_f64_f64_f64, a2: S_f64_f64_f64_f64, a3: S_f64_f64_f64_f64, a4: S_f64_f64_f64_f64, a5: S_f64_f64_f64_f64, a6: S_f64_f64_f64_f64, a7: S_f64_f64_f64_f64, a8: S_f64_f64_f64_f64, a9: S_f64_f64_f64_f64) -> S_f64_f64_f64_f64 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_f32 { a: f16, b: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_f32(out: *mut u8, i: i32, a0: S_f16_f32, x: f64, a1: S_f16_f32, a2: S_f16_f32, a3: S_f16_f32, a4: S_f16_f32, a5: S_f16_f32, a6: S_f16_f32, a7: S_f16_f32, a8: S_f16_f32, a9: S_f16_f32) -> S_f16_f32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32_f16 { a: f32, b: f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32_f16(out: *mut u8, i: i32, a0: S_f32_f16, x: f64, a1: S_f32_f16, a2: S_f32_f16, a3: S_f32_f16, a4: S_f32_f16, a5: S_f32_f16, a6: S_f32_f16, a7: S_f32_f16, a8: S_f32_f16, a9: S_f32_f16) -> S_f32_f16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_f16_f32 { a: f16, b: f16, c: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_f16_f32(out: *mut u8, i: i32, a0: S_f16_f16_f32, x: f64, a1: S_f16_f16_f32, a2: S_f16_f16_f32, a3: S_f16_f16_f32, a4: S_f16_f16_f32, a5: S_f16_f16_f32, a6: S_f16_f16_f32, a7: S_f16_f16_f32, a8: S_f16_f16_f32, a9: S_f16_f16_f32) -> S_f16_f16_f32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_i16 { a: f16, b: i16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_i16(out: *mut u8, i: i32, a0: S_f16_i16, x: f64, a1: S_f16_i16, a2: S_f16_i16, a3: S_f16_i16, a4: S_f16_i16, a5: S_f16_i16, a6: S_f16_i16, a7: S_f16_i16, a8: S_f16_i16, a9: S_f16_i16) -> S_f16_i16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16_i32 { a: f16, b: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16_i32(out: *mut u8, i: i32, a0: S_f16_i32, x: f64, a1: S_f16_i32, a2: S_f16_i32, a3: S_f16_i32, a4: S_f16_i32, a5: S_f16_i32, a6: S_f16_i32, a7: S_f16_i32, a8: S_f16_i32, a9: S_f16_i32) -> S_f16_i32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8_f16 { a: i8, b: f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8_f16(out: *mut u8, i: i32, a0: S_i8_f16, x: f64, a1: S_i8_f16, a2: S_i8_f16, a3: S_i8_f16, a4: S_i8_f16, a5: S_i8_f16, a6: S_i8_f16, a7: S_i8_f16, a8: S_i8_f16, a9: S_i8_f16) -> S_i8_f16 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32_i32 { a: f32, b: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32_i32(out: *mut u8, i: i32, a0: S_f32_i32, x: f64, a1: S_f32_i32, a2: S_f32_i32, a3: S_f32_i32, a4: S_f32_i32, a5: S_f32_i32, a6: S_f32_i32, a7: S_f32_i32, a8: S_f32_i32, a9: S_f32_i32) -> S_f32_i32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i32_f32 { a: i32, b: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i32_f32(out: *mut u8, i: i32, a0: S_i32_f32, x: f64, a1: S_i32_f32, a2: S_i32_f32, a3: S_i32_f32, a4: S_i32_f32, a5: S_i32_f32, a6: S_i32_f32, a7: S_i32_f32, a8: S_i32_f32, a9: S_i32_f32) -> S_i32_f32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64_i64 { a: f64, b: i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64_i64(out: *mut u8, i: i32, a0: S_f64_i64, x: f64, a1: S_f64_i64, a2: S_f64_i64, a3: S_f64_i64, a4: S_f64_i64, a5: S_f64_i64, a6: S_f64_i64, a7: S_f64_i64, a8: S_f64_i64, a9: S_f64_i64) -> S_f64_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64_f64 { a: i64, b: f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64_f64(out: *mut u8, i: i32, a0: S_i64_f64, x: f64, a1: S_i64_f64, a2: S_i64_f64, a3: S_i64_f64, a4: S_i64_f64, a5: S_i64_f64, a6: S_i64_f64, a7: S_i64_f64, a8: S_i64_f64, a9: S_i64_f64) -> S_i64_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64_f32 { a: f64, b: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64_f32(out: *mut u8, i: i32, a0: S_f64_f32, x: f64, a1: S_f64_f32, a2: S_f64_f32, a3: S_f64_f32, a4: S_f64_f32, a5: S_f64_f32, a6: S_f64_f32, a7: S_f64_f32, a8: S_f64_f32, a9: S_f64_f32) -> S_f64_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32_f64 { a: f32, b: f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32_f64(out: *mut u8, i: i32, a0: S_f32_f64, x: f64, a1: S_f32_f64, a2: S_f32_f64, a3: S_f32_f64, a4: S_f32_f64, a5: S_f32_f64, a6: S_f32_f64, a7: S_f32_f64, a8: S_f32_f64, a9: S_f32_f64) -> S_f32_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8_i64 { a: i8, b: i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8_i64(out: *mut u8, i: i32, a0: S_i8_i64, x: f64, a1: S_i8_i64, a2: S_i8_i64, a3: S_i8_i64, a4: S_i8_i64, a5: S_i8_i64, a6: S_i8_i64, a7: S_i8_i64, a8: S_i8_i64, a9: S_i8_i64) -> S_i8_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64_i8 { a: i64, b: i8 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64_i8(out: *mut u8, i: i32, a0: S_i64_i8, x: f64, a1: S_i64_i8, a2: S_i64_i8, a3: S_i64_i8, a4: S_i64_i8, a5: S_i64_i8, a6: S_i64_i8, a7: S_i64_i8, a8: S_i64_i8, a9: S_i64_i8) -> S_i64_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i32_i64_i32 { a: i32, b: i64, c: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i32_i64_i32(out: *mut u8, i: i32, a0: S_i32_i64_i32, x: f64, a1: S_i32_i64_i32, a2: S_i32_i64_i32, a3: S_i32_i64_i32, a4: S_i32_i64_i32, a5: S_i32_i64_i32, a6: S_i32_i64_i32, a7: S_i32_i64_i32, a8: S_i32_i64_i32, a9: S_i32_i64_i32) -> S_i32_i64_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 24);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(24), 24);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(48), 24);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(72), 24);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(96), 24);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(120), 24);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(144), 24);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(168), 24);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(192), 24);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(216), 24);
        out.add(264).cast::<i32>().write_unaligned(i);
        out.add(268).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8_i128 { a: i8, b: i128 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8_i128(out: *mut u8, i: i32, a0: S_i8_i128, x: f64, a1: S_i8_i128, a2: S_i8_i128, a3: S_i8_i128, a4: S_i8_i128, a5: S_i8_i128, a6: S_i8_i128, a7: S_i8_i128, a8: S_i8_i128, a9: S_i8_i128) -> S_i8_i128 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i128 { a: i128 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i128(out: *mut u8, i: i32, a0: S_i128, x: f64, a1: S_i128, a2: S_i128, a3: S_i128, a4: S_i128, a5: S_i128, a6: S_i128, a7: S_i128, a8: S_i128, a9: S_i128) -> S_i128 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_bool_f32 { a: bool, b: f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_bool_f32(out: *mut u8, i: i32, a0: S_bool_f32, x: f64, a1: S_bool_f32, a2: S_bool_f32, a3: S_bool_f32, a4: S_bool_f32, a5: S_bool_f32, a6: S_bool_f32, a7: S_bool_f32, a8: S_bool_f32, a9: S_bool_f32) -> S_bool_f32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8x3 { a: [i8; 3] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8x3(out: *mut u8, i: i32, a0: S_i8x3, x: f64, a1: S_i8x3, a2: S_i8x3, a3: S_i8x3, a4: S_i8x3, a5: S_i8x3, a6: S_i8x3, a7: S_i8x3, a8: S_i8x3, a9: S_i8x3) -> S_i8x3 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 3);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(3), 3);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(6), 3);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(9), 3);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(12), 3);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(15), 3);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(18), 3);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(21), 3);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(24), 3);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(27), 3);
        out.add(33).cast::<i32>().write_unaligned(i);
        out.add(37).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i8x17 { a: [i8; 17] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i8x17(out: *mut u8, i: i32, a0: S_i8x17, x: f64, a1: S_i8x17, a2: S_i8x17, a3: S_i8x17, a4: S_i8x17, a5: S_i8x17, a6: S_i8x17, a7: S_i8x17, a8: S_i8x17, a9: S_i8x17) -> S_i8x17 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 17);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(17), 17);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(34), 17);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(51), 17);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(68), 17);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(85), 17);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(102), 17);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(119), 17);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(136), 17);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(153), 17);
        out.add(187).cast::<i32>().write_unaligned(i);
        out.add(191).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16x3 { a: [f16; 3] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16x3(out: *mut u8, i: i32, a0: S_f16x3, x: f64, a1: S_f16x3, a2: S_f16x3, a3: S_f16x3, a4: S_f16x3, a5: S_f16x3, a6: S_f16x3, a7: S_f16x3, a8: S_f16x3, a9: S_f16x3) -> S_f16x3 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 6);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(6), 6);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(12), 6);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(18), 6);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(24), 6);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(30), 6);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(36), 6);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(42), 6);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(48), 6);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(54), 6);
        out.add(66).cast::<i32>().write_unaligned(i);
        out.add(70).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16x5 { a: [f16; 5] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16x5(out: *mut u8, i: i32, a0: S_f16x5, x: f64, a1: S_f16x5, a2: S_f16x5, a3: S_f16x5, a4: S_f16x5, a5: S_f16x5, a6: S_f16x5, a7: S_f16x5, a8: S_f16x5, a9: S_f16x5) -> S_f16x5 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 10);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(10), 10);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(20), 10);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(30), 10);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(40), 10);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(50), 10);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(60), 10);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(70), 10);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(80), 10);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(90), 10);
        out.add(110).cast::<i32>().write_unaligned(i);
        out.add(114).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16x8 { a: [f16; 8] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16x8(out: *mut u8, i: i32, a0: S_f16x8, x: f64, a1: S_f16x8, a2: S_f16x8, a3: S_f16x8, a4: S_f16x8, a5: S_f16x8, a6: S_f16x8, a7: S_f16x8, a8: S_f16x8, a9: S_f16x8) -> S_f16x8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f16x9 { a: [f16; 9] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f16x9(out: *mut u8, i: i32, a0: S_f16x9, x: f64, a1: S_f16x9, a2: S_f16x9, a3: S_f16x9, a4: S_f16x9, a5: S_f16x9, a6: S_f16x9, a7: S_f16x9, a8: S_f16x9, a9: S_f16x9) -> S_f16x9 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 18);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(18), 18);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(36), 18);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(54), 18);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(72), 18);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(90), 18);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(108), 18);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(126), 18);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(144), 18);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(162), 18);
        out.add(198).cast::<i32>().write_unaligned(i);
        out.add(202).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32x3 { a: [f32; 3] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32x3(out: *mut u8, i: i32, a0: S_f32x3, x: f64, a1: S_f32x3, a2: S_f32x3, a3: S_f32x3, a4: S_f32x3, a5: S_f32x3, a6: S_f32x3, a7: S_f32x3, a8: S_f32x3, a9: S_f32x3) -> S_f32x3 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 12);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(12), 12);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(24), 12);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(36), 12);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(48), 12);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(60), 12);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(72), 12);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(84), 12);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(96), 12);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(108), 12);
        out.add(132).cast::<i32>().write_unaligned(i);
        out.add(136).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f32x5 { a: [f32; 5] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f32x5(out: *mut u8, i: i32, a0: S_f32x5, x: f64, a1: S_f32x5, a2: S_f32x5, a3: S_f32x5, a4: S_f32x5, a5: S_f32x5, a6: S_f32x5, a7: S_f32x5, a8: S_f32x5, a9: S_f32x5) -> S_f32x5 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 20);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(20), 20);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(40), 20);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(60), 20);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(80), 20);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(100), 20);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(120), 20);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(140), 20);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(160), 20);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(180), 20);
        out.add(220).cast::<i32>().write_unaligned(i);
        out.add(224).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_f64x3 { a: [f64; 3] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_f64x3(out: *mut u8, i: i32, a0: S_f64x3, x: f64, a1: S_f64x3, a2: S_f64x3, a3: S_f64x3, a4: S_f64x3, a5: S_f64x3, a6: S_f64x3, a7: S_f64x3, a8: S_f64x3, a9: S_f64x3) -> S_f64x3 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 24);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(24), 24);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(48), 24);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(72), 24);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(96), 24);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(120), 24);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(144), 24);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(168), 24);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(192), 24);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(216), 24);
        out.add(264).cast::<i32>().write_unaligned(i);
        out.add(268).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S_i64x4 { a: [i64; 4] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_S_i64x4(out: *mut u8, i: i32, a0: S_i64x4, x: f64, a1: S_i64x4, a2: S_i64x4, a3: S_i64x4, a4: S_i64x4, a5: S_i64x4, a6: S_i64x4, a7: S_i64x4, a8: S_i64x4, a9: S_i64x4) -> S_i64x4 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub union U_f32_i32 { a: f32, b: i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_U_f32_i32(out: *mut u8, i: i32, a0: U_f32_i32, x: f64, a1: U_f32_i32, a2: U_f32_i32, a3: U_f32_i32, a4: U_f32_i32, a5: U_f32_i32, a6: U_f32_i32, a7: U_f32_i32, a8: U_f32_i32, a9: U_f32_i32) -> U_f32_i32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub union U_f64_f16x4 { a: f64, b: [f16; 4] }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_U_f64_f16x4(out: *mut u8, i: i32, a0: U_f64_f16x4, x: f64, a1: U_f64_f16x4, a2: U_f64_f16x4, a3: U_f64_f16x4, a4: U_f64_f16x4, a5: U_f64_f16x4, a6: U_f64_f16x4, a7: U_f64_f16x4, a8: U_f64_f16x4, a9: U_f64_f16x4) -> U_f64_f16x4 {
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
pub struct V16_i8([i8; 16]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V16_i8(out: *mut u8, i: i32, a0: V16_i8, x: f64, a1: V16_i8, a2: V16_i8, a3: V16_i8, a4: V16_i8, a5: V16_i8, a6: V16_i8, a7: V16_i8, a8: V16_i8, a9: V16_i8) -> V16_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V8_i16([i16; 8]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V8_i16(out: *mut u8, i: i32, a0: V8_i16, x: f64, a1: V8_i16, a2: V8_i16, a3: V8_i16, a4: V8_i16, a5: V8_i16, a6: V8_i16, a7: V8_i16, a8: V8_i16, a9: V8_i16) -> V8_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_i32([i32; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_i32(out: *mut u8, i: i32, a0: V4_i32, x: f64, a1: V4_i32, a2: V4_i32, a3: V4_i32, a4: V4_i32, a5: V4_i32, a6: V4_i32, a7: V4_i32, a8: V4_i32, a9: V4_i32) -> V4_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V2_i64([i64; 2]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V2_i64(out: *mut u8, i: i32, a0: V2_i64, x: f64, a1: V2_i64, a2: V2_i64, a3: V2_i64, a4: V2_i64, a5: V2_i64, a6: V2_i64, a7: V2_i64, a8: V2_i64, a9: V2_i64) -> V2_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V8_f16([f16; 8]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V8_f16(out: *mut u8, i: i32, a0: V8_f16, x: f64, a1: V8_f16, a2: V8_f16, a3: V8_f16, a4: V8_f16, a5: V8_f16, a6: V8_f16, a7: V8_f16, a8: V8_f16, a9: V8_f16) -> V8_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V4_f32([f32; 4]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V4_f32(out: *mut u8, i: i32, a0: V4_f32, x: f64, a1: V4_f32, a2: V4_f32, a3: V4_f32, a4: V4_f32, a5: V4_f32, a6: V4_f32, a7: V4_f32, a8: V4_f32, a9: V4_f32) -> V4_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(simd)]
#[derive(Clone, Copy)]
pub struct V2_f64([f64; 2]);
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_V2_f64(out: *mut u8, i: i32, a0: V2_f64, x: f64, a1: V2_f64, a2: V2_f64, a3: V2_f64, a4: V2_f64, a5: V2_f64, a6: V2_f64, a7: V2_f64, a8: V2_f64, a9: V2_f64) -> V2_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V16_i8 { v: V16_i8 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V16_i8(out: *mut u8, i: i32, a0: W_V16_i8, x: f64, a1: W_V16_i8, a2: W_V16_i8, a3: W_V16_i8, a4: W_V16_i8, a5: W_V16_i8, a6: W_V16_i8, a7: W_V16_i8, a8: W_V16_i8, a9: W_V16_i8) -> W_V16_i8 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V8_i16 { v: V8_i16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V8_i16(out: *mut u8, i: i32, a0: W_V8_i16, x: f64, a1: W_V8_i16, a2: W_V8_i16, a3: W_V8_i16, a4: W_V8_i16, a5: W_V8_i16, a6: W_V8_i16, a7: W_V8_i16, a8: W_V8_i16, a9: W_V8_i16) -> W_V8_i16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V4_i32 { v: V4_i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V4_i32(out: *mut u8, i: i32, a0: W_V4_i32, x: f64, a1: W_V4_i32, a2: W_V4_i32, a3: W_V4_i32, a4: W_V4_i32, a5: W_V4_i32, a6: W_V4_i32, a7: W_V4_i32, a8: W_V4_i32, a9: W_V4_i32) -> W_V4_i32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V2_i64 { v: V2_i64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V2_i64(out: *mut u8, i: i32, a0: W_V2_i64, x: f64, a1: W_V2_i64, a2: W_V2_i64, a3: W_V2_i64, a4: W_V2_i64, a5: W_V2_i64, a6: W_V2_i64, a7: W_V2_i64, a8: W_V2_i64, a9: W_V2_i64) -> W_V2_i64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V8_f16 { v: V8_f16 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V8_f16(out: *mut u8, i: i32, a0: W_V8_f16, x: f64, a1: W_V8_f16, a2: W_V8_f16, a3: W_V8_f16, a4: W_V8_f16, a5: W_V8_f16, a6: W_V8_f16, a7: W_V8_f16, a8: W_V8_f16, a9: W_V8_f16) -> W_V8_f16 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V4_f32 { v: V4_f32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V4_f32(out: *mut u8, i: i32, a0: W_V4_f32, x: f64, a1: W_V4_f32, a2: W_V4_f32, a3: W_V4_f32, a4: W_V4_f32, a5: W_V4_f32, a6: W_V4_f32, a7: W_V4_f32, a8: W_V4_f32, a9: W_V4_f32) -> W_V4_f32 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct W_V2_f64 { v: V2_f64 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_W_V2_f64(out: *mut u8, i: i32, a0: W_V2_f64, x: f64, a1: W_V2_f64, a2: W_V2_f64, a3: W_V2_f64, a4: W_V2_f64, a5: W_V2_f64, a6: W_V2_f64, a7: W_V2_f64, a8: W_V2_f64, a9: W_V2_f64) -> W_V2_f64 {
    unsafe {
        std::ptr::copy_nonoverlapping((&raw const a0).cast::<u8>(), out.add(0), 16);
        std::ptr::copy_nonoverlapping((&raw const a1).cast::<u8>(), out.add(16), 16);
        std::ptr::copy_nonoverlapping((&raw const a2).cast::<u8>(), out.add(32), 16);
        std::ptr::copy_nonoverlapping((&raw const a3).cast::<u8>(), out.add(48), 16);
        std::ptr::copy_nonoverlapping((&raw const a4).cast::<u8>(), out.add(64), 16);
        std::ptr::copy_nonoverlapping((&raw const a5).cast::<u8>(), out.add(80), 16);
        std::ptr::copy_nonoverlapping((&raw const a6).cast::<u8>(), out.add(96), 16);
        std::ptr::copy_nonoverlapping((&raw const a7).cast::<u8>(), out.add(112), 16);
        std::ptr::copy_nonoverlapping((&raw const a8).cast::<u8>(), out.add(128), 16);
        std::ptr::copy_nonoverlapping((&raw const a9).cast::<u8>(), out.add(144), 16);
        out.add(176).cast::<i32>().write_unaligned(i);
        out.add(180).cast::<f64>().write_unaligned(x);
    }
    a9
}

#[link(name = "cabi", kind = "static")]
unsafe extern "C" {
    fn c_bool(out: *mut u8, i: i32, a0: bool, x: f64, a1: bool, a2: bool, a3: bool, a4: bool, a5: bool, a6: bool, a7: bool, a8: bool, a9: bool) -> bool;
    fn call_bool(v: *const bool, out: *mut u8);
    fn c_i8(out: *mut u8, i: i32, a0: i8, x: f64, a1: i8, a2: i8, a3: i8, a4: i8, a5: i8, a6: i8, a7: i8, a8: i8, a9: i8) -> i8;
    fn call_i8(v: *const i8, out: *mut u8);
    fn c_u8(out: *mut u8, i: i32, a0: u8, x: f64, a1: u8, a2: u8, a3: u8, a4: u8, a5: u8, a6: u8, a7: u8, a8: u8, a9: u8) -> u8;
    fn call_u8(v: *const u8, out: *mut u8);
    fn c_i16(out: *mut u8, i: i32, a0: i16, x: f64, a1: i16, a2: i16, a3: i16, a4: i16, a5: i16, a6: i16, a7: i16, a8: i16, a9: i16) -> i16;
    fn call_i16(v: *const i16, out: *mut u8);
    fn c_u16(out: *mut u8, i: i32, a0: u16, x: f64, a1: u16, a2: u16, a3: u16, a4: u16, a5: u16, a6: u16, a7: u16, a8: u16, a9: u16) -> u16;
    fn call_u16(v: *const u16, out: *mut u8);
    fn c_i32(out: *mut u8, i: i32, a0: i32, x: f64, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32, a9: i32) -> i32;
    fn call_i32(v: *const i32, out: *mut u8);
    fn c_u32(out: *mut u8, i: i32, a0: u32, x: f64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32) -> u32;
    fn call_u32(v: *const u32, out: *mut u8);
    fn c_i64(out: *mut u8, i: i32, a0: i64, x: f64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64, a9: i64) -> i64;
    fn call_i64(v: *const i64, out: *mut u8);
    fn c_u64(out: *mut u8, i: i32, a0: u64, x: f64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64) -> u64;
    fn call_u64(v: *const u64, out: *mut u8);
    fn c_i128(out: *mut u8, i: i32, a0: i128, x: f64, a1: i128, a2: i128, a3: i128, a4: i128, a5: i128, a6: i128, a7: i128, a8: i128, a9: i128) -> i128;
    fn call_i128(v: *const i128, out: *mut u8);
    fn c_u128(out: *mut u8, i: i32, a0: u128, x: f64, a1: u128, a2: u128, a3: u128, a4: u128, a5: u128, a6: u128, a7: u128, a8: u128, a9: u128) -> u128;
    fn call_u128(v: *const u128, out: *mut u8);
    fn c_isize(out: *mut u8, i: i32, a0: isize, x: f64, a1: isize, a2: isize, a3: isize, a4: isize, a5: isize, a6: isize, a7: isize, a8: isize, a9: isize) -> isize;
    fn call_isize(v: *const isize, out: *mut u8);
    fn c_usize(out: *mut u8, i: i32, a0: usize, x: f64, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, a6: usize, a7: usize, a8: usize, a9: usize) -> usize;
    fn call_usize(v: *const usize, out: *mut u8);
    fn c_f16(out: *mut u8, i: i32, a0: f16, x: f64, a1: f16, a2: f16, a3: f16, a4: f16, a5: f16, a6: f16, a7: f16, a8: f16, a9: f16) -> f16;
    fn call_f16(v: *const f16, out: *mut u8);
    fn c_f32(out: *mut u8, i: i32, a0: f32, x: f64, a1: f32, a2: f32, a3: f32, a4: f32, a5: f32, a6: f32, a7: f32, a8: f32, a9: f32) -> f32;
    fn call_f32(v: *const f32, out: *mut u8);
    fn c_f64(out: *mut u8, i: i32, a0: f64, x: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: f64, a7: f64, a8: f64, a9: f64) -> f64;
    fn call_f64(v: *const f64, out: *mut u8);
    fn c_char(out: *mut u8, i: i32, a0: char, x: f64, a1: char, a2: char, a3: char, a4: char, a5: char, a6: char, a7: char, a8: char, a9: char) -> char;
    fn call_char(v: *const char, out: *mut u8);
    fn c_ptr(out: *mut u8, i: i32, a0: *const u8, x: f64, a1: *const u8, a2: *const u8, a3: *const u8, a4: *const u8, a5: *const u8, a6: *const u8, a7: *const u8, a8: *const u8, a9: *const u8) -> *const u8;
    fn call_ptr(v: *const *const u8, out: *mut u8);
    fn c_S_i8(out: *mut u8, i: i32, a0: S_i8, x: f64, a1: S_i8, a2: S_i8, a3: S_i8, a4: S_i8, a5: S_i8, a6: S_i8, a7: S_i8, a8: S_i8, a9: S_i8) -> S_i8;
    fn call_S_i8(v: *const S_i8, out: *mut u8);
    fn c_S_i8_i8(out: *mut u8, i: i32, a0: S_i8_i8, x: f64, a1: S_i8_i8, a2: S_i8_i8, a3: S_i8_i8, a4: S_i8_i8, a5: S_i8_i8, a6: S_i8_i8, a7: S_i8_i8, a8: S_i8_i8, a9: S_i8_i8) -> S_i8_i8;
    fn call_S_i8_i8(v: *const S_i8_i8, out: *mut u8);
    fn c_S_i8_i8_i8(out: *mut u8, i: i32, a0: S_i8_i8_i8, x: f64, a1: S_i8_i8_i8, a2: S_i8_i8_i8, a3: S_i8_i8_i8, a4: S_i8_i8_i8, a5: S_i8_i8_i8, a6: S_i8_i8_i8, a7: S_i8_i8_i8, a8: S_i8_i8_i8, a9: S_i8_i8_i8) -> S_i8_i8_i8;
    fn call_S_i8_i8_i8(v: *const S_i8_i8_i8, out: *mut u8);
    fn c_S_i8_i8_i8_i8(out: *mut u8, i: i32, a0: S_i8_i8_i8_i8, x: f64, a1: S_i8_i8_i8_i8, a2: S_i8_i8_i8_i8, a3: S_i8_i8_i8_i8, a4: S_i8_i8_i8_i8, a5: S_i8_i8_i8_i8, a6: S_i8_i8_i8_i8, a7: S_i8_i8_i8_i8, a8: S_i8_i8_i8_i8, a9: S_i8_i8_i8_i8) -> S_i8_i8_i8_i8;
    fn call_S_i8_i8_i8_i8(v: *const S_i8_i8_i8_i8, out: *mut u8);
    fn c_S_i16(out: *mut u8, i: i32, a0: S_i16, x: f64, a1: S_i16, a2: S_i16, a3: S_i16, a4: S_i16, a5: S_i16, a6: S_i16, a7: S_i16, a8: S_i16, a9: S_i16) -> S_i16;
    fn call_S_i16(v: *const S_i16, out: *mut u8);
    fn c_S_i16_i16(out: *mut u8, i: i32, a0: S_i16_i16, x: f64, a1: S_i16_i16, a2: S_i16_i16, a3: S_i16_i16, a4: S_i16_i16, a5: S_i16_i16, a6: S_i16_i16, a7: S_i16_i16, a8: S_i16_i16, a9: S_i16_i16) -> S_i16_i16;
    fn call_S_i16_i16(v: *const S_i16_i16, out: *mut u8);
    fn c_S_i16_i16_i16(out: *mut u8, i: i32, a0: S_i16_i16_i16, x: f64, a1: S_i16_i16_i16, a2: S_i16_i16_i16, a3: S_i16_i16_i16, a4: S_i16_i16_i16, a5: S_i16_i16_i16, a6: S_i16_i16_i16, a7: S_i16_i16_i16, a8: S_i16_i16_i16, a9: S_i16_i16_i16) -> S_i16_i16_i16;
    fn call_S_i16_i16_i16(v: *const S_i16_i16_i16, out: *mut u8);
    fn c_S_i16_i16_i16_i16(out: *mut u8, i: i32, a0: S_i16_i16_i16_i16, x: f64, a1: S_i16_i16_i16_i16, a2: S_i16_i16_i16_i16, a3: S_i16_i16_i16_i16, a4: S_i16_i16_i16_i16, a5: S_i16_i16_i16_i16, a6: S_i16_i16_i16_i16, a7: S_i16_i16_i16_i16, a8: S_i16_i16_i16_i16, a9: S_i16_i16_i16_i16) -> S_i16_i16_i16_i16;
    fn call_S_i16_i16_i16_i16(v: *const S_i16_i16_i16_i16, out: *mut u8);
    fn c_S_i32(out: *mut u8, i: i32, a0: S_i32, x: f64, a1: S_i32, a2: S_i32, a3: S_i32, a4: S_i32, a5: S_i32, a6: S_i32, a7: S_i32, a8: S_i32, a9: S_i32) -> S_i32;
    fn call_S_i32(v: *const S_i32, out: *mut u8);
    fn c_S_i32_i32(out: *mut u8, i: i32, a0: S_i32_i32, x: f64, a1: S_i32_i32, a2: S_i32_i32, a3: S_i32_i32, a4: S_i32_i32, a5: S_i32_i32, a6: S_i32_i32, a7: S_i32_i32, a8: S_i32_i32, a9: S_i32_i32) -> S_i32_i32;
    fn call_S_i32_i32(v: *const S_i32_i32, out: *mut u8);
    fn c_S_i32_i32_i32(out: *mut u8, i: i32, a0: S_i32_i32_i32, x: f64, a1: S_i32_i32_i32, a2: S_i32_i32_i32, a3: S_i32_i32_i32, a4: S_i32_i32_i32, a5: S_i32_i32_i32, a6: S_i32_i32_i32, a7: S_i32_i32_i32, a8: S_i32_i32_i32, a9: S_i32_i32_i32) -> S_i32_i32_i32;
    fn call_S_i32_i32_i32(v: *const S_i32_i32_i32, out: *mut u8);
    fn c_S_i32_i32_i32_i32(out: *mut u8, i: i32, a0: S_i32_i32_i32_i32, x: f64, a1: S_i32_i32_i32_i32, a2: S_i32_i32_i32_i32, a3: S_i32_i32_i32_i32, a4: S_i32_i32_i32_i32, a5: S_i32_i32_i32_i32, a6: S_i32_i32_i32_i32, a7: S_i32_i32_i32_i32, a8: S_i32_i32_i32_i32, a9: S_i32_i32_i32_i32) -> S_i32_i32_i32_i32;
    fn call_S_i32_i32_i32_i32(v: *const S_i32_i32_i32_i32, out: *mut u8);
    fn c_S_i64(out: *mut u8, i: i32, a0: S_i64, x: f64, a1: S_i64, a2: S_i64, a3: S_i64, a4: S_i64, a5: S_i64, a6: S_i64, a7: S_i64, a8: S_i64, a9: S_i64) -> S_i64;
    fn call_S_i64(v: *const S_i64, out: *mut u8);
    fn c_S_i64_i64(out: *mut u8, i: i32, a0: S_i64_i64, x: f64, a1: S_i64_i64, a2: S_i64_i64, a3: S_i64_i64, a4: S_i64_i64, a5: S_i64_i64, a6: S_i64_i64, a7: S_i64_i64, a8: S_i64_i64, a9: S_i64_i64) -> S_i64_i64;
    fn call_S_i64_i64(v: *const S_i64_i64, out: *mut u8);
    fn c_S_i64_i64_i64(out: *mut u8, i: i32, a0: S_i64_i64_i64, x: f64, a1: S_i64_i64_i64, a2: S_i64_i64_i64, a3: S_i64_i64_i64, a4: S_i64_i64_i64, a5: S_i64_i64_i64, a6: S_i64_i64_i64, a7: S_i64_i64_i64, a8: S_i64_i64_i64, a9: S_i64_i64_i64) -> S_i64_i64_i64;
    fn call_S_i64_i64_i64(v: *const S_i64_i64_i64, out: *mut u8);
    fn c_S_i64_i64_i64_i64(out: *mut u8, i: i32, a0: S_i64_i64_i64_i64, x: f64, a1: S_i64_i64_i64_i64, a2: S_i64_i64_i64_i64, a3: S_i64_i64_i64_i64, a4: S_i64_i64_i64_i64, a5: S_i64_i64_i64_i64, a6: S_i64_i64_i64_i64, a7: S_i64_i64_i64_i64, a8: S_i64_i64_i64_i64, a9: S_i64_i64_i64_i64) -> S_i64_i64_i64_i64;
    fn call_S_i64_i64_i64_i64(v: *const S_i64_i64_i64_i64, out: *mut u8);
    fn c_S_f16(out: *mut u8, i: i32, a0: S_f16, x: f64, a1: S_f16, a2: S_f16, a3: S_f16, a4: S_f16, a5: S_f16, a6: S_f16, a7: S_f16, a8: S_f16, a9: S_f16) -> S_f16;
    fn call_S_f16(v: *const S_f16, out: *mut u8);
    fn c_S_f16_f16(out: *mut u8, i: i32, a0: S_f16_f16, x: f64, a1: S_f16_f16, a2: S_f16_f16, a3: S_f16_f16, a4: S_f16_f16, a5: S_f16_f16, a6: S_f16_f16, a7: S_f16_f16, a8: S_f16_f16, a9: S_f16_f16) -> S_f16_f16;
    fn call_S_f16_f16(v: *const S_f16_f16, out: *mut u8);
    fn c_S_f16_f16_f16(out: *mut u8, i: i32, a0: S_f16_f16_f16, x: f64, a1: S_f16_f16_f16, a2: S_f16_f16_f16, a3: S_f16_f16_f16, a4: S_f16_f16_f16, a5: S_f16_f16_f16, a6: S_f16_f16_f16, a7: S_f16_f16_f16, a8: S_f16_f16_f16, a9: S_f16_f16_f16) -> S_f16_f16_f16;
    fn call_S_f16_f16_f16(v: *const S_f16_f16_f16, out: *mut u8);
    fn c_S_f16_f16_f16_f16(out: *mut u8, i: i32, a0: S_f16_f16_f16_f16, x: f64, a1: S_f16_f16_f16_f16, a2: S_f16_f16_f16_f16, a3: S_f16_f16_f16_f16, a4: S_f16_f16_f16_f16, a5: S_f16_f16_f16_f16, a6: S_f16_f16_f16_f16, a7: S_f16_f16_f16_f16, a8: S_f16_f16_f16_f16, a9: S_f16_f16_f16_f16) -> S_f16_f16_f16_f16;
    fn call_S_f16_f16_f16_f16(v: *const S_f16_f16_f16_f16, out: *mut u8);
    fn c_S_f32(out: *mut u8, i: i32, a0: S_f32, x: f64, a1: S_f32, a2: S_f32, a3: S_f32, a4: S_f32, a5: S_f32, a6: S_f32, a7: S_f32, a8: S_f32, a9: S_f32) -> S_f32;
    fn call_S_f32(v: *const S_f32, out: *mut u8);
    fn c_S_f32_f32(out: *mut u8, i: i32, a0: S_f32_f32, x: f64, a1: S_f32_f32, a2: S_f32_f32, a3: S_f32_f32, a4: S_f32_f32, a5: S_f32_f32, a6: S_f32_f32, a7: S_f32_f32, a8: S_f32_f32, a9: S_f32_f32) -> S_f32_f32;
    fn call_S_f32_f32(v: *const S_f32_f32, out: *mut u8);
    fn c_S_f32_f32_f32(out: *mut u8, i: i32, a0: S_f32_f32_f32, x: f64, a1: S_f32_f32_f32, a2: S_f32_f32_f32, a3: S_f32_f32_f32, a4: S_f32_f32_f32, a5: S_f32_f32_f32, a6: S_f32_f32_f32, a7: S_f32_f32_f32, a8: S_f32_f32_f32, a9: S_f32_f32_f32) -> S_f32_f32_f32;
    fn call_S_f32_f32_f32(v: *const S_f32_f32_f32, out: *mut u8);
    fn c_S_f32_f32_f32_f32(out: *mut u8, i: i32, a0: S_f32_f32_f32_f32, x: f64, a1: S_f32_f32_f32_f32, a2: S_f32_f32_f32_f32, a3: S_f32_f32_f32_f32, a4: S_f32_f32_f32_f32, a5: S_f32_f32_f32_f32, a6: S_f32_f32_f32_f32, a7: S_f32_f32_f32_f32, a8: S_f32_f32_f32_f32, a9: S_f32_f32_f32_f32) -> S_f32_f32_f32_f32;
    fn call_S_f32_f32_f32_f32(v: *const S_f32_f32_f32_f32, out: *mut u8);
    fn c_S_f64(out: *mut u8, i: i32, a0: S_f64, x: f64, a1: S_f64, a2: S_f64, a3: S_f64, a4: S_f64, a5: S_f64, a6: S_f64, a7: S_f64, a8: S_f64, a9: S_f64) -> S_f64;
    fn call_S_f64(v: *const S_f64, out: *mut u8);
    fn c_S_f64_f64(out: *mut u8, i: i32, a0: S_f64_f64, x: f64, a1: S_f64_f64, a2: S_f64_f64, a3: S_f64_f64, a4: S_f64_f64, a5: S_f64_f64, a6: S_f64_f64, a7: S_f64_f64, a8: S_f64_f64, a9: S_f64_f64) -> S_f64_f64;
    fn call_S_f64_f64(v: *const S_f64_f64, out: *mut u8);
    fn c_S_f64_f64_f64(out: *mut u8, i: i32, a0: S_f64_f64_f64, x: f64, a1: S_f64_f64_f64, a2: S_f64_f64_f64, a3: S_f64_f64_f64, a4: S_f64_f64_f64, a5: S_f64_f64_f64, a6: S_f64_f64_f64, a7: S_f64_f64_f64, a8: S_f64_f64_f64, a9: S_f64_f64_f64) -> S_f64_f64_f64;
    fn call_S_f64_f64_f64(v: *const S_f64_f64_f64, out: *mut u8);
    fn c_S_f64_f64_f64_f64(out: *mut u8, i: i32, a0: S_f64_f64_f64_f64, x: f64, a1: S_f64_f64_f64_f64, a2: S_f64_f64_f64_f64, a3: S_f64_f64_f64_f64, a4: S_f64_f64_f64_f64, a5: S_f64_f64_f64_f64, a6: S_f64_f64_f64_f64, a7: S_f64_f64_f64_f64, a8: S_f64_f64_f64_f64, a9: S_f64_f64_f64_f64) -> S_f64_f64_f64_f64;
    fn call_S_f64_f64_f64_f64(v: *const S_f64_f64_f64_f64, out: *mut u8);
    fn c_S_f16_f32(out: *mut u8, i: i32, a0: S_f16_f32, x: f64, a1: S_f16_f32, a2: S_f16_f32, a3: S_f16_f32, a4: S_f16_f32, a5: S_f16_f32, a6: S_f16_f32, a7: S_f16_f32, a8: S_f16_f32, a9: S_f16_f32) -> S_f16_f32;
    fn call_S_f16_f32(v: *const S_f16_f32, out: *mut u8);
    fn c_S_f32_f16(out: *mut u8, i: i32, a0: S_f32_f16, x: f64, a1: S_f32_f16, a2: S_f32_f16, a3: S_f32_f16, a4: S_f32_f16, a5: S_f32_f16, a6: S_f32_f16, a7: S_f32_f16, a8: S_f32_f16, a9: S_f32_f16) -> S_f32_f16;
    fn call_S_f32_f16(v: *const S_f32_f16, out: *mut u8);
    fn c_S_f16_f16_f32(out: *mut u8, i: i32, a0: S_f16_f16_f32, x: f64, a1: S_f16_f16_f32, a2: S_f16_f16_f32, a3: S_f16_f16_f32, a4: S_f16_f16_f32, a5: S_f16_f16_f32, a6: S_f16_f16_f32, a7: S_f16_f16_f32, a8: S_f16_f16_f32, a9: S_f16_f16_f32) -> S_f16_f16_f32;
    fn call_S_f16_f16_f32(v: *const S_f16_f16_f32, out: *mut u8);
    fn c_S_f16_i16(out: *mut u8, i: i32, a0: S_f16_i16, x: f64, a1: S_f16_i16, a2: S_f16_i16, a3: S_f16_i16, a4: S_f16_i16, a5: S_f16_i16, a6: S_f16_i16, a7: S_f16_i16, a8: S_f16_i16, a9: S_f16_i16) -> S_f16_i16;
    fn call_S_f16_i16(v: *const S_f16_i16, out: *mut u8);
    fn c_S_f16_i32(out: *mut u8, i: i32, a0: S_f16_i32, x: f64, a1: S_f16_i32, a2: S_f16_i32, a3: S_f16_i32, a4: S_f16_i32, a5: S_f16_i32, a6: S_f16_i32, a7: S_f16_i32, a8: S_f16_i32, a9: S_f16_i32) -> S_f16_i32;
    fn call_S_f16_i32(v: *const S_f16_i32, out: *mut u8);
    fn c_S_i8_f16(out: *mut u8, i: i32, a0: S_i8_f16, x: f64, a1: S_i8_f16, a2: S_i8_f16, a3: S_i8_f16, a4: S_i8_f16, a5: S_i8_f16, a6: S_i8_f16, a7: S_i8_f16, a8: S_i8_f16, a9: S_i8_f16) -> S_i8_f16;
    fn call_S_i8_f16(v: *const S_i8_f16, out: *mut u8);
    fn c_S_f32_i32(out: *mut u8, i: i32, a0: S_f32_i32, x: f64, a1: S_f32_i32, a2: S_f32_i32, a3: S_f32_i32, a4: S_f32_i32, a5: S_f32_i32, a6: S_f32_i32, a7: S_f32_i32, a8: S_f32_i32, a9: S_f32_i32) -> S_f32_i32;
    fn call_S_f32_i32(v: *const S_f32_i32, out: *mut u8);
    fn c_S_i32_f32(out: *mut u8, i: i32, a0: S_i32_f32, x: f64, a1: S_i32_f32, a2: S_i32_f32, a3: S_i32_f32, a4: S_i32_f32, a5: S_i32_f32, a6: S_i32_f32, a7: S_i32_f32, a8: S_i32_f32, a9: S_i32_f32) -> S_i32_f32;
    fn call_S_i32_f32(v: *const S_i32_f32, out: *mut u8);
    fn c_S_f64_i64(out: *mut u8, i: i32, a0: S_f64_i64, x: f64, a1: S_f64_i64, a2: S_f64_i64, a3: S_f64_i64, a4: S_f64_i64, a5: S_f64_i64, a6: S_f64_i64, a7: S_f64_i64, a8: S_f64_i64, a9: S_f64_i64) -> S_f64_i64;
    fn call_S_f64_i64(v: *const S_f64_i64, out: *mut u8);
    fn c_S_i64_f64(out: *mut u8, i: i32, a0: S_i64_f64, x: f64, a1: S_i64_f64, a2: S_i64_f64, a3: S_i64_f64, a4: S_i64_f64, a5: S_i64_f64, a6: S_i64_f64, a7: S_i64_f64, a8: S_i64_f64, a9: S_i64_f64) -> S_i64_f64;
    fn call_S_i64_f64(v: *const S_i64_f64, out: *mut u8);
    fn c_S_f64_f32(out: *mut u8, i: i32, a0: S_f64_f32, x: f64, a1: S_f64_f32, a2: S_f64_f32, a3: S_f64_f32, a4: S_f64_f32, a5: S_f64_f32, a6: S_f64_f32, a7: S_f64_f32, a8: S_f64_f32, a9: S_f64_f32) -> S_f64_f32;
    fn call_S_f64_f32(v: *const S_f64_f32, out: *mut u8);
    fn c_S_f32_f64(out: *mut u8, i: i32, a0: S_f32_f64, x: f64, a1: S_f32_f64, a2: S_f32_f64, a3: S_f32_f64, a4: S_f32_f64, a5: S_f32_f64, a6: S_f32_f64, a7: S_f32_f64, a8: S_f32_f64, a9: S_f32_f64) -> S_f32_f64;
    fn call_S_f32_f64(v: *const S_f32_f64, out: *mut u8);
    fn c_S_i8_i64(out: *mut u8, i: i32, a0: S_i8_i64, x: f64, a1: S_i8_i64, a2: S_i8_i64, a3: S_i8_i64, a4: S_i8_i64, a5: S_i8_i64, a6: S_i8_i64, a7: S_i8_i64, a8: S_i8_i64, a9: S_i8_i64) -> S_i8_i64;
    fn call_S_i8_i64(v: *const S_i8_i64, out: *mut u8);
    fn c_S_i64_i8(out: *mut u8, i: i32, a0: S_i64_i8, x: f64, a1: S_i64_i8, a2: S_i64_i8, a3: S_i64_i8, a4: S_i64_i8, a5: S_i64_i8, a6: S_i64_i8, a7: S_i64_i8, a8: S_i64_i8, a9: S_i64_i8) -> S_i64_i8;
    fn call_S_i64_i8(v: *const S_i64_i8, out: *mut u8);
    fn c_S_i32_i64_i32(out: *mut u8, i: i32, a0: S_i32_i64_i32, x: f64, a1: S_i32_i64_i32, a2: S_i32_i64_i32, a3: S_i32_i64_i32, a4: S_i32_i64_i32, a5: S_i32_i64_i32, a6: S_i32_i64_i32, a7: S_i32_i64_i32, a8: S_i32_i64_i32, a9: S_i32_i64_i32) -> S_i32_i64_i32;
    fn call_S_i32_i64_i32(v: *const S_i32_i64_i32, out: *mut u8);
    fn c_S_i8_i128(out: *mut u8, i: i32, a0: S_i8_i128, x: f64, a1: S_i8_i128, a2: S_i8_i128, a3: S_i8_i128, a4: S_i8_i128, a5: S_i8_i128, a6: S_i8_i128, a7: S_i8_i128, a8: S_i8_i128, a9: S_i8_i128) -> S_i8_i128;
    fn call_S_i8_i128(v: *const S_i8_i128, out: *mut u8);
    fn c_S_i128(out: *mut u8, i: i32, a0: S_i128, x: f64, a1: S_i128, a2: S_i128, a3: S_i128, a4: S_i128, a5: S_i128, a6: S_i128, a7: S_i128, a8: S_i128, a9: S_i128) -> S_i128;
    fn call_S_i128(v: *const S_i128, out: *mut u8);
    fn c_S_bool_f32(out: *mut u8, i: i32, a0: S_bool_f32, x: f64, a1: S_bool_f32, a2: S_bool_f32, a3: S_bool_f32, a4: S_bool_f32, a5: S_bool_f32, a6: S_bool_f32, a7: S_bool_f32, a8: S_bool_f32, a9: S_bool_f32) -> S_bool_f32;
    fn call_S_bool_f32(v: *const S_bool_f32, out: *mut u8);
    fn c_S_i8x3(out: *mut u8, i: i32, a0: S_i8x3, x: f64, a1: S_i8x3, a2: S_i8x3, a3: S_i8x3, a4: S_i8x3, a5: S_i8x3, a6: S_i8x3, a7: S_i8x3, a8: S_i8x3, a9: S_i8x3) -> S_i8x3;
    fn call_S_i8x3(v: *const S_i8x3, out: *mut u8);
    fn c_S_i8x17(out: *mut u8, i: i32, a0: S_i8x17, x: f64, a1: S_i8x17, a2: S_i8x17, a3: S_i8x17, a4: S_i8x17, a5: S_i8x17, a6: S_i8x17, a7: S_i8x17, a8: S_i8x17, a9: S_i8x17) -> S_i8x17;
    fn call_S_i8x17(v: *const S_i8x17, out: *mut u8);
    fn c_S_f16x3(out: *mut u8, i: i32, a0: S_f16x3, x: f64, a1: S_f16x3, a2: S_f16x3, a3: S_f16x3, a4: S_f16x3, a5: S_f16x3, a6: S_f16x3, a7: S_f16x3, a8: S_f16x3, a9: S_f16x3) -> S_f16x3;
    fn call_S_f16x3(v: *const S_f16x3, out: *mut u8);
    fn c_S_f16x5(out: *mut u8, i: i32, a0: S_f16x5, x: f64, a1: S_f16x5, a2: S_f16x5, a3: S_f16x5, a4: S_f16x5, a5: S_f16x5, a6: S_f16x5, a7: S_f16x5, a8: S_f16x5, a9: S_f16x5) -> S_f16x5;
    fn call_S_f16x5(v: *const S_f16x5, out: *mut u8);
    fn c_S_f16x8(out: *mut u8, i: i32, a0: S_f16x8, x: f64, a1: S_f16x8, a2: S_f16x8, a3: S_f16x8, a4: S_f16x8, a5: S_f16x8, a6: S_f16x8, a7: S_f16x8, a8: S_f16x8, a9: S_f16x8) -> S_f16x8;
    fn call_S_f16x8(v: *const S_f16x8, out: *mut u8);
    fn c_S_f16x9(out: *mut u8, i: i32, a0: S_f16x9, x: f64, a1: S_f16x9, a2: S_f16x9, a3: S_f16x9, a4: S_f16x9, a5: S_f16x9, a6: S_f16x9, a7: S_f16x9, a8: S_f16x9, a9: S_f16x9) -> S_f16x9;
    fn call_S_f16x9(v: *const S_f16x9, out: *mut u8);
    fn c_S_f32x3(out: *mut u8, i: i32, a0: S_f32x3, x: f64, a1: S_f32x3, a2: S_f32x3, a3: S_f32x3, a4: S_f32x3, a5: S_f32x3, a6: S_f32x3, a7: S_f32x3, a8: S_f32x3, a9: S_f32x3) -> S_f32x3;
    fn call_S_f32x3(v: *const S_f32x3, out: *mut u8);
    fn c_S_f32x5(out: *mut u8, i: i32, a0: S_f32x5, x: f64, a1: S_f32x5, a2: S_f32x5, a3: S_f32x5, a4: S_f32x5, a5: S_f32x5, a6: S_f32x5, a7: S_f32x5, a8: S_f32x5, a9: S_f32x5) -> S_f32x5;
    fn call_S_f32x5(v: *const S_f32x5, out: *mut u8);
    fn c_S_f64x3(out: *mut u8, i: i32, a0: S_f64x3, x: f64, a1: S_f64x3, a2: S_f64x3, a3: S_f64x3, a4: S_f64x3, a5: S_f64x3, a6: S_f64x3, a7: S_f64x3, a8: S_f64x3, a9: S_f64x3) -> S_f64x3;
    fn call_S_f64x3(v: *const S_f64x3, out: *mut u8);
    fn c_S_i64x4(out: *mut u8, i: i32, a0: S_i64x4, x: f64, a1: S_i64x4, a2: S_i64x4, a3: S_i64x4, a4: S_i64x4, a5: S_i64x4, a6: S_i64x4, a7: S_i64x4, a8: S_i64x4, a9: S_i64x4) -> S_i64x4;
    fn call_S_i64x4(v: *const S_i64x4, out: *mut u8);
    fn c_U_f32_i32(out: *mut u8, i: i32, a0: U_f32_i32, x: f64, a1: U_f32_i32, a2: U_f32_i32, a3: U_f32_i32, a4: U_f32_i32, a5: U_f32_i32, a6: U_f32_i32, a7: U_f32_i32, a8: U_f32_i32, a9: U_f32_i32) -> U_f32_i32;
    fn call_U_f32_i32(v: *const U_f32_i32, out: *mut u8);
    fn c_U_f64_f16x4(out: *mut u8, i: i32, a0: U_f64_f16x4, x: f64, a1: U_f64_f16x4, a2: U_f64_f16x4, a3: U_f64_f16x4, a4: U_f64_f16x4, a5: U_f64_f16x4, a6: U_f64_f16x4, a7: U_f64_f16x4, a8: U_f64_f16x4, a9: U_f64_f16x4) -> U_f64_f16x4;
    fn call_U_f64_f16x4(v: *const U_f64_f16x4, out: *mut u8);
    fn c_V16_i8(out: *mut u8, i: i32, a0: V16_i8, x: f64, a1: V16_i8, a2: V16_i8, a3: V16_i8, a4: V16_i8, a5: V16_i8, a6: V16_i8, a7: V16_i8, a8: V16_i8, a9: V16_i8) -> V16_i8;
    fn call_V16_i8(v: *const V16_i8, out: *mut u8);
    fn c_V8_i16(out: *mut u8, i: i32, a0: V8_i16, x: f64, a1: V8_i16, a2: V8_i16, a3: V8_i16, a4: V8_i16, a5: V8_i16, a6: V8_i16, a7: V8_i16, a8: V8_i16, a9: V8_i16) -> V8_i16;
    fn call_V8_i16(v: *const V8_i16, out: *mut u8);
    fn c_V4_i32(out: *mut u8, i: i32, a0: V4_i32, x: f64, a1: V4_i32, a2: V4_i32, a3: V4_i32, a4: V4_i32, a5: V4_i32, a6: V4_i32, a7: V4_i32, a8: V4_i32, a9: V4_i32) -> V4_i32;
    fn call_V4_i32(v: *const V4_i32, out: *mut u8);
    fn c_V2_i64(out: *mut u8, i: i32, a0: V2_i64, x: f64, a1: V2_i64, a2: V2_i64, a3: V2_i64, a4: V2_i64, a5: V2_i64, a6: V2_i64, a7: V2_i64, a8: V2_i64, a9: V2_i64) -> V2_i64;
    fn call_V2_i64(v: *const V2_i64, out: *mut u8);
    fn c_V8_f16(out: *mut u8, i: i32, a0: V8_f16, x: f64, a1: V8_f16, a2: V8_f16, a3: V8_f16, a4: V8_f16, a5: V8_f16, a6: V8_f16, a7: V8_f16, a8: V8_f16, a9: V8_f16) -> V8_f16;
    fn call_V8_f16(v: *const V8_f16, out: *mut u8);
    fn c_V4_f32(out: *mut u8, i: i32, a0: V4_f32, x: f64, a1: V4_f32, a2: V4_f32, a3: V4_f32, a4: V4_f32, a5: V4_f32, a6: V4_f32, a7: V4_f32, a8: V4_f32, a9: V4_f32) -> V4_f32;
    fn call_V4_f32(v: *const V4_f32, out: *mut u8);
    fn c_V2_f64(out: *mut u8, i: i32, a0: V2_f64, x: f64, a1: V2_f64, a2: V2_f64, a3: V2_f64, a4: V2_f64, a5: V2_f64, a6: V2_f64, a7: V2_f64, a8: V2_f64, a9: V2_f64) -> V2_f64;
    fn call_V2_f64(v: *const V2_f64, out: *mut u8);
    fn c_W_V16_i8(out: *mut u8, i: i32, a0: W_V16_i8, x: f64, a1: W_V16_i8, a2: W_V16_i8, a3: W_V16_i8, a4: W_V16_i8, a5: W_V16_i8, a6: W_V16_i8, a7: W_V16_i8, a8: W_V16_i8, a9: W_V16_i8) -> W_V16_i8;
    fn call_W_V16_i8(v: *const W_V16_i8, out: *mut u8);
    fn c_W_V8_i16(out: *mut u8, i: i32, a0: W_V8_i16, x: f64, a1: W_V8_i16, a2: W_V8_i16, a3: W_V8_i16, a4: W_V8_i16, a5: W_V8_i16, a6: W_V8_i16, a7: W_V8_i16, a8: W_V8_i16, a9: W_V8_i16) -> W_V8_i16;
    fn call_W_V8_i16(v: *const W_V8_i16, out: *mut u8);
    fn c_W_V4_i32(out: *mut u8, i: i32, a0: W_V4_i32, x: f64, a1: W_V4_i32, a2: W_V4_i32, a3: W_V4_i32, a4: W_V4_i32, a5: W_V4_i32, a6: W_V4_i32, a7: W_V4_i32, a8: W_V4_i32, a9: W_V4_i32) -> W_V4_i32;
    fn call_W_V4_i32(v: *const W_V4_i32, out: *mut u8);
    fn c_W_V2_i64(out: *mut u8, i: i32, a0: W_V2_i64, x: f64, a1: W_V2_i64, a2: W_V2_i64, a3: W_V2_i64, a4: W_V2_i64, a5: W_V2_i64, a6: W_V2_i64, a7: W_V2_i64, a8: W_V2_i64, a9: W_V2_i64) -> W_V2_i64;
    fn call_W_V2_i64(v: *const W_V2_i64, out: *mut u8);
    fn c_W_V8_f16(out: *mut u8, i: i32, a0: W_V8_f16, x: f64, a1: W_V8_f16, a2: W_V8_f16, a3: W_V8_f16, a4: W_V8_f16, a5: W_V8_f16, a6: W_V8_f16, a7: W_V8_f16, a8: W_V8_f16, a9: W_V8_f16) -> W_V8_f16;
    fn call_W_V8_f16(v: *const W_V8_f16, out: *mut u8);
    fn c_W_V4_f32(out: *mut u8, i: i32, a0: W_V4_f32, x: f64, a1: W_V4_f32, a2: W_V4_f32, a3: W_V4_f32, a4: W_V4_f32, a5: W_V4_f32, a6: W_V4_f32, a7: W_V4_f32, a8: W_V4_f32, a9: W_V4_f32) -> W_V4_f32;
    fn call_W_V4_f32(v: *const W_V4_f32, out: *mut u8);
    fn c_W_V2_f64(out: *mut u8, i: i32, a0: W_V2_f64, x: f64, a1: W_V2_f64, a2: W_V2_f64, a3: W_V2_f64, a4: W_V2_f64, a5: W_V2_f64, a6: W_V2_f64, a7: W_V2_f64, a8: W_V2_f64, a9: W_V2_f64) -> W_V2_f64;
    fn call_W_V2_f64(v: *const W_V2_f64, out: *mut u8);
    fn c_variadic(out: *mut u8, n: i32, ...);
}

fn test_bool() {
    let v: [bool; 10] = black_box([
        true,
        false,
        true,
        false,
        true,
        false,
        true,
        false,
        true,
        false,
    ]);
    let mut out = [0u8; 23];
    unsafe {
        let got = c_bool(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(10), 1);
    }
    show("c_bool", 1, &[(0, 1)], &out);
    let mut out = [0u8; 23];
    unsafe { call_bool(v.as_ptr(), out.as_mut_ptr()) };
    show("r_bool", 1, &[(0, 1)], &out);
}

fn test_i8() {
    let v: [i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 1], i8>([1]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([24]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([47]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([70]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([93]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([116]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([19]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([42]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([65]) },
        unsafe { std::mem::transmute::<[u8; 1], i8>([88]) },
    ]);
    let mut out = [0u8; 23];
    unsafe {
        let got = c_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(10), 1);
    }
    show("c_i8", 1, &[(0, 1)], &out);
    let mut out = [0u8; 23];
    unsafe { call_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_i8", 1, &[(0, 1)], &out);
}

fn test_u8() {
    let v: [u8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 1], u8>([1]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([24]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([47]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([70]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([93]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([116]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([19]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([42]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([65]) },
        unsafe { std::mem::transmute::<[u8; 1], u8>([88]) },
    ]);
    let mut out = [0u8; 23];
    unsafe {
        let got = c_u8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(10), 1);
    }
    show("c_u8", 1, &[(0, 1)], &out);
    let mut out = [0u8; 23];
    unsafe { call_u8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_u8", 1, &[(0, 1)], &out);
}

fn test_i16() {
    let v: [i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 2], i16>([1, 4]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([24, 27]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([47, 50]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([70, 73]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([93, 96]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([116, 119]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([19, 22]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([42, 45]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([65, 68]) },
        unsafe { std::mem::transmute::<[u8; 2], i16>([88, 91]) },
    ]);
    let mut out = [0u8; 34];
    unsafe {
        let got = c_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(20), 2);
    }
    show("c_i16", 2, &[(0, 2)], &out);
    let mut out = [0u8; 34];
    unsafe { call_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_i16", 2, &[(0, 2)], &out);
}

fn test_u16() {
    let v: [u16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 2], u16>([1, 4]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([24, 27]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([47, 50]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([70, 73]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([93, 96]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([116, 119]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([19, 22]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([42, 45]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([65, 68]) },
        unsafe { std::mem::transmute::<[u8; 2], u16>([88, 91]) },
    ]);
    let mut out = [0u8; 34];
    unsafe {
        let got = c_u16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(20), 2);
    }
    show("c_u16", 2, &[(0, 2)], &out);
    let mut out = [0u8; 34];
    unsafe { call_u16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_u16", 2, &[(0, 2)], &out);
}

fn test_i32() {
    let v: [i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], i32>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], i32>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_i32", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_i32", 4, &[(0, 4)], &out);
}

fn test_u32() {
    let v: [u32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], u32>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], u32>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_u32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_u32", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_u32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_u32", 4, &[(0, 4)], &out);
}

fn test_i64() {
    let v: [i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], i64>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], i64>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_i64", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_i64", 8, &[(0, 8)], &out);
}

fn test_u64() {
    let v: [u64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], u64>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], u64>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_u64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_u64", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_u64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_u64", 8, &[(0, 8)], &out);
}

fn test_i128() {
    let v: [i128; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], i128>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], i128>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_i128(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_i128", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_i128(v.as_ptr(), out.as_mut_ptr()) };
    show("r_i128", 16, &[(0, 16)], &out);
}

fn test_u128() {
    let v: [u128; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], u128>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], u128>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_u128(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_u128", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_u128(v.as_ptr(), out.as_mut_ptr()) };
    show("r_u128", 16, &[(0, 16)], &out);
}

fn test_isize() {
    let v: [isize; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], isize>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], isize>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_isize(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_isize", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_isize(v.as_ptr(), out.as_mut_ptr()) };
    show("r_isize", 8, &[(0, 8)], &out);
}

fn test_usize() {
    let v: [usize; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], usize>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], usize>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_usize(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_usize", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_usize(v.as_ptr(), out.as_mut_ptr()) };
    show("r_usize", 8, &[(0, 8)], &out);
}

fn test_f16() {
    let v: [f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 2], f16>([1, 4]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([24, 27]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([47, 50]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([70, 73]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([93, 96]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([116, 119]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([19, 22]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([42, 45]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([65, 68]) },
        unsafe { std::mem::transmute::<[u8; 2], f16>([88, 91]) },
    ]);
    let mut out = [0u8; 34];
    unsafe {
        let got = c_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(20), 2);
    }
    show("c_f16", 2, &[(0, 2)], &out);
    let mut out = [0u8; 34];
    unsafe { call_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_f16", 2, &[(0, 2)], &out);
}

fn test_f32() {
    let v: [f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], f32>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], f32>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_f32", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_f32", 4, &[(0, 4)], &out);
}

fn test_f64() {
    let v: [f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], f64>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], f64>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_f64", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_f64", 8, &[(0, 8)], &out);
}

fn test_char() {
    let v: [char; 10] = black_box([
        '\u{4e00}',
        '\u{4e01}',
        '\u{4e02}',
        '\u{4e03}',
        '\u{4e04}',
        '\u{4e05}',
        '\u{4e06}',
        '\u{4e07}',
        '\u{4e08}',
        '\u{4e09}',
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_char(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_char", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_char(v.as_ptr(), out.as_mut_ptr()) };
    show("r_char", 4, &[(0, 4)], &out);
}

fn test_ptr() {
    let v: [*const u8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], *const u8>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_ptr(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_ptr", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_ptr(v.as_ptr(), out.as_mut_ptr()) };
    show("r_ptr", 8, &[(0, 8)], &out);
}

fn test_S_i8() {
    let v: [S_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([1]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([24]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([47]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([70]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([93]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([116]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([19]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([42]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([65]) },
        unsafe { std::mem::transmute::<[u8; 1], S_i8>([88]) },
    ]);
    let mut out = [0u8; 23];
    unsafe {
        let got = c_S_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(10), 1);
    }
    show("c_S_i8", 1, &[(0, 1)], &out);
    let mut out = [0u8; 23];
    unsafe { call_S_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8", 1, &[(0, 1)], &out);
}

fn test_S_i8_i8() {
    let v: [S_i8_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([1, 4]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([24, 27]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([47, 50]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([70, 73]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([93, 96]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([116, 119]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([19, 22]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([42, 45]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([65, 68]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i8_i8>([88, 91]) },
    ]);
    let mut out = [0u8; 34];
    unsafe {
        let got = c_S_i8_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(20), 2);
    }
    show("c_S_i8_i8", 2, &[(0, 1), (1, 1)], &out);
    let mut out = [0u8; 34];
    unsafe { call_S_i8_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8_i8", 2, &[(0, 1), (1, 1)], &out);
}

fn test_S_i8_i8_i8() {
    let v: [S_i8_i8_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([1, 4, 7]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([24, 27, 30]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([47, 50, 53]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([70, 73, 76]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([93, 96, 99]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([116, 119, 2]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([19, 22, 25]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([42, 45, 48]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([65, 68, 71]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8_i8_i8>([88, 91, 94]) },
    ]);
    let mut out = [0u8; 45];
    unsafe {
        let got = c_S_i8_i8_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(30), 3);
    }
    show("c_S_i8_i8_i8", 3, &[(0, 1), (1, 1), (2, 1)], &out);
    let mut out = [0u8; 45];
    unsafe { call_S_i8_i8_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8_i8_i8", 3, &[(0, 1), (1, 1), (2, 1)], &out);
}

fn test_S_i8_i8_i8_i8() {
    let v: [S_i8_i8_i8_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_i8_i8_i8>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_i8_i8_i8_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_i8_i8_i8_i8", 4, &[(0, 1), (1, 1), (2, 1), (3, 1)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_i8_i8_i8_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8_i8_i8_i8", 4, &[(0, 1), (1, 1), (2, 1), (3, 1)], &out);
}

fn test_S_i16() {
    let v: [S_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([1, 4]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([24, 27]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([47, 50]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([70, 73]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([93, 96]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([116, 119]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([19, 22]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([42, 45]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([65, 68]) },
        unsafe { std::mem::transmute::<[u8; 2], S_i16>([88, 91]) },
    ]);
    let mut out = [0u8; 34];
    unsafe {
        let got = c_S_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(20), 2);
    }
    show("c_S_i16", 2, &[(0, 2)], &out);
    let mut out = [0u8; 34];
    unsafe { call_S_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i16", 2, &[(0, 2)], &out);
}

fn test_S_i16_i16() {
    let v: [S_i16_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i16_i16>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_i16_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_i16_i16", 4, &[(0, 2), (2, 2)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_i16_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i16_i16", 4, &[(0, 2), (2, 2)], &out);
}

fn test_S_i16_i16_i16() {
    let v: [S_i16_i16_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([1, 4, 7, 10, 13, 16]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([24, 27, 30, 33, 36, 39]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([47, 50, 53, 56, 59, 62]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([70, 73, 76, 79, 82, 85]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([93, 96, 99, 102, 105, 108]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([116, 119, 2, 5, 8, 11]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([19, 22, 25, 28, 31, 34]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([42, 45, 48, 51, 54, 57]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([65, 68, 71, 74, 77, 80]) },
        unsafe { std::mem::transmute::<[u8; 6], S_i16_i16_i16>([88, 91, 94, 97, 100, 103]) },
    ]);
    let mut out = [0u8; 78];
    unsafe {
        let got = c_S_i16_i16_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(60), 6);
    }
    show("c_S_i16_i16_i16", 6, &[(0, 2), (2, 2), (4, 2)], &out);
    let mut out = [0u8; 78];
    unsafe { call_S_i16_i16_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i16_i16_i16", 6, &[(0, 2), (2, 2), (4, 2)], &out);
}

fn test_S_i16_i16_i16_i16() {
    let v: [S_i16_i16_i16_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i16_i16_i16_i16>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_i16_i16_i16_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_i16_i16_i16_i16", 8, &[(0, 2), (2, 2), (4, 2), (6, 2)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_i16_i16_i16_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i16_i16_i16_i16", 8, &[(0, 2), (2, 2), (4, 2), (6, 2)], &out);
}

fn test_S_i32() {
    let v: [S_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i32>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_i32", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i32", 4, &[(0, 4)], &out);
}

fn test_S_i32_i32() {
    let v: [S_i32_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_i32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_i32_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_i32_i32", 8, &[(0, 4), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_i32_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i32_i32", 8, &[(0, 4), (4, 4)], &out);
}

fn test_S_i32_i32_i32() {
    let v: [S_i32_i32_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98]) },
        unsafe { std::mem::transmute::<[u8; 12], S_i32_i32_i32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1]) },
    ]);
    let mut out = [0u8; 144];
    unsafe {
        let got = c_S_i32_i32_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(120), 12);
    }
    show("c_S_i32_i32_i32", 12, &[(0, 4), (4, 4), (8, 4)], &out);
    let mut out = [0u8; 144];
    unsafe { call_S_i32_i32_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i32_i32_i32", 12, &[(0, 4), (4, 4), (8, 4)], &out);
}

fn test_S_i32_i32_i32_i32() {
    let v: [S_i32_i32_i32_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i32_i32_i32_i32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_i32_i32_i32_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_i32_i32_i32_i32", 16, &[(0, 4), (4, 4), (8, 4), (12, 4)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_i32_i32_i32_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i32_i32_i32_i32", 16, &[(0, 4), (4, 4), (8, 4), (12, 4)], &out);
}

fn test_S_i64() {
    let v: [S_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i64>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_i64", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64", 8, &[(0, 8)], &out);
}

fn test_S_i64_i64() {
    let v: [S_i64_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_i64_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_i64_i64", 16, &[(0, 8), (8, 8)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_i64_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64_i64", 16, &[(0, 8), (8, 8)], &out);
}

fn test_S_i64_i64_i64() {
    let v: [S_i64_i64_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i64_i64_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37]) },
    ]);
    let mut out = [0u8; 276];
    unsafe {
        let got = c_S_i64_i64_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(240), 24);
    }
    show("c_S_i64_i64_i64", 24, &[(0, 8), (8, 8), (16, 8)], &out);
    let mut out = [0u8; 276];
    unsafe { call_S_i64_i64_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64_i64_i64", 24, &[(0, 8), (8, 8), (16, 8)], &out);
}

fn test_S_i64_i64_i64_i64() {
    let v: [S_i64_i64_i64_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64_i64_i64_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_S_i64_i64_i64_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_S_i64_i64_i64_i64", 32, &[(0, 8), (8, 8), (16, 8), (24, 8)], &out);
    let mut out = [0u8; 364];
    unsafe { call_S_i64_i64_i64_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64_i64_i64_i64", 32, &[(0, 8), (8, 8), (16, 8), (24, 8)], &out);
}

fn test_S_f16() {
    let v: [S_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([1, 4]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([24, 27]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([47, 50]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([70, 73]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([93, 96]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([116, 119]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([19, 22]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([42, 45]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([65, 68]) },
        unsafe { std::mem::transmute::<[u8; 2], S_f16>([88, 91]) },
    ]);
    let mut out = [0u8; 34];
    unsafe {
        let got = c_S_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(20), 2);
    }
    show("c_S_f16", 2, &[(0, 2)], &out);
    let mut out = [0u8; 34];
    unsafe { call_S_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16", 2, &[(0, 2)], &out);
}

fn test_S_f16_f16() {
    let v: [S_f16_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_f16>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_f16_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_f16_f16", 4, &[(0, 2), (2, 2)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_f16_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_f16", 4, &[(0, 2), (2, 2)], &out);
}

fn test_S_f16_f16_f16() {
    let v: [S_f16_f16_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([1, 4, 7, 10, 13, 16]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([24, 27, 30, 33, 36, 39]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([47, 50, 53, 56, 59, 62]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([70, 73, 76, 79, 82, 85]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([93, 96, 99, 102, 105, 108]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([116, 119, 2, 5, 8, 11]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([19, 22, 25, 28, 31, 34]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([42, 45, 48, 51, 54, 57]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([65, 68, 71, 74, 77, 80]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16_f16_f16>([88, 91, 94, 97, 100, 103]) },
    ]);
    let mut out = [0u8; 78];
    unsafe {
        let got = c_S_f16_f16_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(60), 6);
    }
    show("c_S_f16_f16_f16", 6, &[(0, 2), (2, 2), (4, 2)], &out);
    let mut out = [0u8; 78];
    unsafe { call_S_f16_f16_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_f16_f16", 6, &[(0, 2), (2, 2), (4, 2)], &out);
}

fn test_S_f16_f16_f16_f16() {
    let v: [S_f16_f16_f16_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f16_f16>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f16_f16_f16_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f16_f16_f16_f16", 8, &[(0, 2), (2, 2), (4, 2), (6, 2)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f16_f16_f16_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_f16_f16_f16", 8, &[(0, 2), (2, 2), (4, 2), (6, 2)], &out);
}

fn test_S_f32() {
    let v: [S_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f32>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_f32", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32", 4, &[(0, 4)], &out);
}

fn test_S_f32_f32() {
    let v: [S_f32_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f32_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f32_f32", 8, &[(0, 4), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f32_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32_f32", 8, &[(0, 4), (4, 4)], &out);
}

fn test_S_f32_f32_f32() {
    let v: [S_f32_f32_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32_f32_f32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1]) },
    ]);
    let mut out = [0u8; 144];
    unsafe {
        let got = c_S_f32_f32_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(120), 12);
    }
    show("c_S_f32_f32_f32", 12, &[(0, 4), (4, 4), (8, 4)], &out);
    let mut out = [0u8; 144];
    unsafe { call_S_f32_f32_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32_f32_f32", 12, &[(0, 4), (4, 4), (8, 4)], &out);
}

fn test_S_f32_f32_f32_f32() {
    let v: [S_f32_f32_f32_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f32_f32_f32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_f32_f32_f32_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_f32_f32_f32_f32", 16, &[(0, 4), (4, 4), (8, 4), (12, 4)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_f32_f32_f32_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32_f32_f32_f32", 16, &[(0, 4), (4, 4), (8, 4), (12, 4)], &out);
}

fn test_S_f64() {
    let v: [S_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f64>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f64", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64", 8, &[(0, 8)], &out);
}

fn test_S_f64_f64() {
    let v: [S_f64_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_f64_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_f64_f64", 16, &[(0, 8), (8, 8)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_f64_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64_f64", 16, &[(0, 8), (8, 8)], &out);
}

fn test_S_f64_f64_f64() {
    let v: [S_f64_f64_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64_f64_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37]) },
    ]);
    let mut out = [0u8; 276];
    unsafe {
        let got = c_S_f64_f64_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(240), 24);
    }
    show("c_S_f64_f64_f64", 24, &[(0, 8), (8, 8), (16, 8)], &out);
    let mut out = [0u8; 276];
    unsafe { call_S_f64_f64_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64_f64_f64", 24, &[(0, 8), (8, 8), (16, 8)], &out);
}

fn test_S_f64_f64_f64_f64() {
    let v: [S_f64_f64_f64_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], S_f64_f64_f64_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_S_f64_f64_f64_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_S_f64_f64_f64_f64", 32, &[(0, 8), (8, 8), (16, 8), (24, 8)], &out);
    let mut out = [0u8; 364];
    unsafe { call_S_f64_f64_f64_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64_f64_f64_f64", 32, &[(0, 8), (8, 8), (16, 8), (24, 8)], &out);
}

fn test_S_f16_f32() {
    let v: [S_f16_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f16_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f16_f32", 8, &[(0, 2), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f16_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_f32", 8, &[(0, 2), (4, 4)], &out);
}

fn test_S_f32_f16() {
    let v: [S_f32_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_f16>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f32_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f32_f16", 8, &[(0, 4), (4, 2)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f32_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32_f16", 8, &[(0, 4), (4, 2)], &out);
}

fn test_S_f16_f16_f32() {
    let v: [S_f16_f16_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_f16_f32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f16_f16_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f16_f16_f32", 8, &[(0, 2), (2, 2), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f16_f16_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_f16_f32", 8, &[(0, 2), (2, 2), (4, 4)], &out);
}

fn test_S_f16_i16() {
    let v: [S_f16_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_f16_i16>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_f16_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_f16_i16", 4, &[(0, 2), (2, 2)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_f16_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_i16", 4, &[(0, 2), (2, 2)], &out);
}

fn test_S_f16_i32() {
    let v: [S_f16_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f16_i32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f16_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f16_i32", 8, &[(0, 2), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f16_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16_i32", 8, &[(0, 2), (4, 4)], &out);
}

fn test_S_i8_f16() {
    let v: [S_i8_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], S_i8_f16>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_S_i8_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_S_i8_f16", 4, &[(0, 1), (2, 2)], &out);
    let mut out = [0u8; 56];
    unsafe { call_S_i8_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8_f16", 4, &[(0, 1), (2, 2)], &out);
}

fn test_S_f32_i32() {
    let v: [S_f32_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_f32_i32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_f32_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_f32_i32", 8, &[(0, 4), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_f32_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32_i32", 8, &[(0, 4), (4, 4)], &out);
}

fn test_S_i32_f32() {
    let v: [S_i32_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_i32_f32>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_i32_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_i32_f32", 8, &[(0, 4), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_i32_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i32_f32", 8, &[(0, 4), (4, 4)], &out);
}

fn test_S_f64_i64() {
    let v: [S_f64_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_f64_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_f64_i64", 16, &[(0, 8), (8, 8)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_f64_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64_i64", 16, &[(0, 8), (8, 8)], &out);
}

fn test_S_i64_f64() {
    let v: [S_i64_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_i64_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_i64_f64", 16, &[(0, 8), (8, 8)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_i64_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64_f64", 16, &[(0, 8), (8, 8)], &out);
}

fn test_S_f64_f32() {
    let v: [S_f64_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f64_f32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_f64_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_f64_f32", 16, &[(0, 8), (8, 4)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_f64_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64_f32", 16, &[(0, 8), (8, 4)], &out);
}

fn test_S_f32_f64() {
    let v: [S_f32_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f32_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_f32_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_f32_f64", 16, &[(0, 4), (8, 8)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_f32_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32_f64", 16, &[(0, 4), (8, 8)], &out);
}

fn test_S_i8_i64() {
    let v: [S_i8_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i8_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_i8_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_i8_i64", 16, &[(0, 1), (8, 8)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_i8_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8_i64", 16, &[(0, 1), (8, 8)], &out);
}

fn test_S_i64_i8() {
    let v: [S_i64_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i64_i8>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_i64_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_i64_i8", 16, &[(0, 8), (8, 1)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_i64_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64_i8", 16, &[(0, 8), (8, 1)], &out);
}

fn test_S_i32_i64_i32() {
    let v: [S_i32_i64_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14]) },
        unsafe { std::mem::transmute::<[u8; 24], S_i32_i64_i32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37]) },
    ]);
    let mut out = [0u8; 276];
    unsafe {
        let got = c_S_i32_i64_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(240), 24);
    }
    show("c_S_i32_i64_i32", 24, &[(0, 4), (8, 8), (16, 4)], &out);
    let mut out = [0u8; 276];
    unsafe { call_S_i32_i64_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i32_i64_i32", 24, &[(0, 4), (8, 8), (16, 4)], &out);
}

fn test_S_i8_i128() {
    let v: [S_i8_i128; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i8_i128>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_S_i8_i128(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_S_i8_i128", 32, &[(0, 1), (16, 16)], &out);
    let mut out = [0u8; 364];
    unsafe { call_S_i8_i128(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8_i128", 32, &[(0, 1), (16, 16)], &out);
}

fn test_S_i128() {
    let v: [S_i128; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_i128>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_i128(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_i128", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_i128(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i128", 16, &[(0, 16)], &out);
}

fn test_S_bool_f32() {
    let v: [S_bool_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([0, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([1, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([0, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([1, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([0, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([1, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([0, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([1, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([0, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], S_bool_f32>([1, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_S_bool_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_S_bool_f32", 8, &[(0, 1), (4, 4)], &out);
    let mut out = [0u8; 100];
    unsafe { call_S_bool_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_bool_f32", 8, &[(0, 1), (4, 4)], &out);
}

fn test_S_i8x3() {
    let v: [S_i8x3; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([1, 4, 7]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([24, 27, 30]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([47, 50, 53]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([70, 73, 76]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([93, 96, 99]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([116, 119, 2]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([19, 22, 25]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([42, 45, 48]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([65, 68, 71]) },
        unsafe { std::mem::transmute::<[u8; 3], S_i8x3>([88, 91, 94]) },
    ]);
    let mut out = [0u8; 45];
    unsafe {
        let got = c_S_i8x3(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(30), 3);
    }
    show("c_S_i8x3", 3, &[(0, 1), (1, 1), (2, 1)], &out);
    let mut out = [0u8; 45];
    unsafe { call_S_i8x3(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8x3", 3, &[(0, 1), (1, 1), (2, 1)], &out);
}

fn test_S_i8x17() {
    let v: [S_i8x17; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113]) },
        unsafe { std::mem::transmute::<[u8; 17], S_i8x17>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16]) },
    ]);
    let mut out = [0u8; 199];
    unsafe {
        let got = c_S_i8x17(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(170), 17);
    }
    show("c_S_i8x17", 17, &[(0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1), (10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (15, 1), (16, 1)], &out);
    let mut out = [0u8; 199];
    unsafe { call_S_i8x17(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i8x17", 17, &[(0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1), (10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (15, 1), (16, 1)], &out);
}

fn test_S_f16x3() {
    let v: [S_f16x3; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([1, 4, 7, 10, 13, 16]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([24, 27, 30, 33, 36, 39]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([47, 50, 53, 56, 59, 62]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([70, 73, 76, 79, 82, 85]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([93, 96, 99, 102, 105, 108]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([116, 119, 2, 5, 8, 11]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([19, 22, 25, 28, 31, 34]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([42, 45, 48, 51, 54, 57]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([65, 68, 71, 74, 77, 80]) },
        unsafe { std::mem::transmute::<[u8; 6], S_f16x3>([88, 91, 94, 97, 100, 103]) },
    ]);
    let mut out = [0u8; 78];
    unsafe {
        let got = c_S_f16x3(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(60), 6);
    }
    show("c_S_f16x3", 6, &[(0, 2), (2, 2), (4, 2)], &out);
    let mut out = [0u8; 78];
    unsafe { call_S_f16x3(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16x3", 6, &[(0, 2), (2, 2), (4, 2)], &out);
}

fn test_S_f16x5() {
    let v: [S_f16x5; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 10], S_f16x5>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
    ]);
    let mut out = [0u8; 122];
    unsafe {
        let got = c_S_f16x5(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(100), 10);
    }
    show("c_S_f16x5", 10, &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2)], &out);
    let mut out = [0u8; 122];
    unsafe { call_S_f16x5(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16x5", 10, &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2)], &out);
}

fn test_S_f16x8() {
    let v: [S_f16x8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], S_f16x8>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_S_f16x8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_S_f16x8", 16, &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2), (10, 2), (12, 2), (14, 2)], &out);
    let mut out = [0u8; 188];
    unsafe { call_S_f16x8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16x8", 16, &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2), (10, 2), (12, 2), (14, 2)], &out);
}

fn test_S_f16x9() {
    let v: [S_f16x9; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116]) },
        unsafe { std::mem::transmute::<[u8; 18], S_f16x9>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19]) },
    ]);
    let mut out = [0u8; 210];
    unsafe {
        let got = c_S_f16x9(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(180), 18);
    }
    show("c_S_f16x9", 18, &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2), (10, 2), (12, 2), (14, 2), (16, 2)], &out);
    let mut out = [0u8; 210];
    unsafe { call_S_f16x9(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f16x9", 18, &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2), (10, 2), (12, 2), (14, 2), (16, 2)], &out);
}

fn test_S_f32x3() {
    let v: [S_f32x3; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98]) },
        unsafe { std::mem::transmute::<[u8; 12], S_f32x3>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1]) },
    ]);
    let mut out = [0u8; 144];
    unsafe {
        let got = c_S_f32x3(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(120), 12);
    }
    show("c_S_f32x3", 12, &[(0, 4), (4, 4), (8, 4)], &out);
    let mut out = [0u8; 144];
    unsafe { call_S_f32x3(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32x3", 12, &[(0, 4), (4, 4), (8, 4)], &out);
}

fn test_S_f32x5() {
    let v: [S_f32x5; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2]) },
        unsafe { std::mem::transmute::<[u8; 20], S_f32x5>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25]) },
    ]);
    let mut out = [0u8; 232];
    unsafe {
        let got = c_S_f32x5(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(200), 20);
    }
    show("c_S_f32x5", 20, &[(0, 4), (4, 4), (8, 4), (12, 4), (16, 4)], &out);
    let mut out = [0u8; 232];
    unsafe { call_S_f32x5(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f32x5", 20, &[(0, 4), (4, 4), (8, 4), (12, 4), (16, 4)], &out);
}

fn test_S_f64x3() {
    let v: [S_f64x3; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14]) },
        unsafe { std::mem::transmute::<[u8; 24], S_f64x3>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37]) },
    ]);
    let mut out = [0u8; 276];
    unsafe {
        let got = c_S_f64x3(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(240), 24);
    }
    show("c_S_f64x3", 24, &[(0, 8), (8, 8), (16, 8)], &out);
    let mut out = [0u8; 276];
    unsafe { call_S_f64x3(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_f64x3", 24, &[(0, 8), (8, 8), (16, 8)], &out);
}

fn test_S_i64x4() {
    let v: [S_i64x4; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64, 67, 70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38]) },
        unsafe { std::mem::transmute::<[u8; 32], S_i64x4>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61]) },
    ]);
    let mut out = [0u8; 364];
    unsafe {
        let got = c_S_i64x4(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(320), 32);
    }
    show("c_S_i64x4", 32, &[(0, 8), (8, 8), (16, 8), (24, 8)], &out);
    let mut out = [0u8; 364];
    unsafe { call_S_i64x4(v.as_ptr(), out.as_mut_ptr()) };
    show("r_S_i64x4", 32, &[(0, 8), (8, 8), (16, 8), (24, 8)], &out);
}

fn test_U_f32_i32() {
    let v: [U_f32_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([1, 4, 7, 10]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([24, 27, 30, 33]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([47, 50, 53, 56]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([70, 73, 76, 79]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([93, 96, 99, 102]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([116, 119, 2, 5]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([19, 22, 25, 28]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([42, 45, 48, 51]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([65, 68, 71, 74]) },
        unsafe { std::mem::transmute::<[u8; 4], U_f32_i32>([88, 91, 94, 97]) },
    ]);
    let mut out = [0u8; 56];
    unsafe {
        let got = c_U_f32_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(40), 4);
    }
    show("c_U_f32_i32", 4, &[(0, 4)], &out);
    let mut out = [0u8; 56];
    unsafe { call_U_f32_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_U_f32_i32", 4, &[(0, 4)], &out);
}

fn test_U_f64_f16x4() {
    let v: [U_f64_f16x4; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([1, 4, 7, 10, 13, 16, 19, 22]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([24, 27, 30, 33, 36, 39, 42, 45]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([47, 50, 53, 56, 59, 62, 65, 68]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([70, 73, 76, 79, 82, 85, 88, 91]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([93, 96, 99, 102, 105, 108, 111, 114]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([116, 119, 2, 5, 8, 11, 14, 17]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([19, 22, 25, 28, 31, 34, 37, 40]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([42, 45, 48, 51, 54, 57, 60, 63]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([65, 68, 71, 74, 77, 80, 83, 86]) },
        unsafe { std::mem::transmute::<[u8; 8], U_f64_f16x4>([88, 91, 94, 97, 100, 103, 106, 109]) },
    ]);
    let mut out = [0u8; 100];
    unsafe {
        let got = c_U_f64_f16x4(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(80), 8);
    }
    show("c_U_f64_f16x4", 8, &[(0, 8)], &out);
    let mut out = [0u8; 100];
    unsafe { call_U_f64_f16x4(v.as_ptr(), out.as_mut_ptr()) };
    show("r_U_f64_f16x4", 8, &[(0, 8)], &out);
}

fn test_V16_i8() {
    let v: [V16_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V16_i8>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V16_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V16_i8", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V16_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V16_i8", 16, &[(0, 16)], &out);
}

fn test_V8_i16() {
    let v: [V8_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_i16>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V8_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V8_i16", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V8_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V8_i16", 16, &[(0, 16)], &out);
}

fn test_V4_i32() {
    let v: [V4_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_i32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V4_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V4_i32", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V4_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_i32", 16, &[(0, 16)], &out);
}

fn test_V2_i64() {
    let v: [V2_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V2_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V2_i64", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V2_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V2_i64", 16, &[(0, 16)], &out);
}

fn test_V8_f16() {
    let v: [V8_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V8_f16>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V8_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V8_f16", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V8_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V8_f16", 16, &[(0, 16)], &out);
}

fn test_V4_f32() {
    let v: [V4_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V4_f32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V4_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V4_f32", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V4_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V4_f32", 16, &[(0, 16)], &out);
}

fn test_V2_f64() {
    let v: [V2_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], V2_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_V2_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_V2_f64", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_V2_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_V2_f64", 16, &[(0, 16)], &out);
}

fn test_W_V16_i8() {
    let v: [W_V16_i8; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V16_i8>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V16_i8(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V16_i8", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V16_i8(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V16_i8", 16, &[(0, 16)], &out);
}

fn test_W_V8_i16() {
    let v: [W_V8_i16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_i16>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V8_i16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V8_i16", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V8_i16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V8_i16", 16, &[(0, 16)], &out);
}

fn test_W_V4_i32() {
    let v: [W_V4_i32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_i32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V4_i32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V4_i32", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V4_i32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V4_i32", 16, &[(0, 16)], &out);
}

fn test_W_V2_i64() {
    let v: [W_V2_i64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_i64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V2_i64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V2_i64", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V2_i64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V2_i64", 16, &[(0, 16)], &out);
}

fn test_W_V8_f16() {
    let v: [W_V8_f16; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V8_f16>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V8_f16(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V8_f16", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V8_f16(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V8_f16", 16, &[(0, 16)], &out);
}

fn test_W_V4_f32() {
    let v: [W_V4_f32; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V4_f32>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V4_f32(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V4_f32", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V4_f32(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V4_f32", 16, &[(0, 16)], &out);
}

fn test_W_V2_f64() {
    let v: [W_V2_f64; 10] = black_box([
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80, 83, 86, 89, 92]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([70, 73, 76, 79, 82, 85, 88, 91, 94, 97, 100, 103, 106, 109, 112, 115]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([93, 96, 99, 102, 105, 108, 111, 114, 117, 0, 3, 6, 9, 12, 15, 18]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([116, 119, 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 41]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61, 64]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([65, 68, 71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110]) },
        unsafe { std::mem::transmute::<[u8; 16], W_V2_f64>([88, 91, 94, 97, 100, 103, 106, 109, 112, 115, 118, 1, 4, 7, 10, 13]) },
    ]);
    let mut out = [0u8; 188];
    unsafe {
        let got = c_W_V2_f64(out.as_mut_ptr(), 7, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add(160), 16);
    }
    show("c_W_V2_f64", 16, &[(0, 16)], &out);
    let mut out = [0u8; 188];
    unsafe { call_W_V2_f64(v.as_ptr(), out.as_mut_ptr()) };
    show("r_W_V2_f64", 16, &[(0, 16)], &out);
}

fn test_variadic() {
    let mut out = [0u8; 240];
    unsafe { c_variadic(out.as_mut_ptr(), 10, black_box(0i32), black_box(0.5f64), black_box(0000000000i64), black_box(1i32), black_box(1.5f64), black_box(1000000000i64), black_box(2i32), black_box(2.5f64), black_box(2000000000i64), black_box(3i32), black_box(3.5f64), black_box(3000000000i64), black_box(4i32), black_box(4.5f64), black_box(4000000000i64), black_box(5i32), black_box(5.5f64), black_box(5000000000i64), black_box(6i32), black_box(6.5f64), black_box(6000000000i64), black_box(7i32), black_box(7.5f64), black_box(7000000000i64), black_box(8i32), black_box(8.5f64), black_box(8000000000i64), black_box(9i32), black_box(9.5f64), black_box(9000000000i64)) };
    println!("variadic: {out:?}");
}

fn main() {
    test_bool();
    test_i8();
    test_u8();
    test_i16();
    test_u16();
    test_i32();
    test_u32();
    test_i64();
    test_u64();
    test_i128();
    test_u128();
    test_isize();
    test_usize();
    test_f16();
    test_f32();
    test_f64();
    test_char();
    test_ptr();
    test_S_i8();
    test_S_i8_i8();
    test_S_i8_i8_i8();
    test_S_i8_i8_i8_i8();
    test_S_i16();
    test_S_i16_i16();
    test_S_i16_i16_i16();
    test_S_i16_i16_i16_i16();
    test_S_i32();
    test_S_i32_i32();
    test_S_i32_i32_i32();
    test_S_i32_i32_i32_i32();
    test_S_i64();
    test_S_i64_i64();
    test_S_i64_i64_i64();
    test_S_i64_i64_i64_i64();
    test_S_f16();
    test_S_f16_f16();
    test_S_f16_f16_f16();
    test_S_f16_f16_f16_f16();
    test_S_f32();
    test_S_f32_f32();
    test_S_f32_f32_f32();
    test_S_f32_f32_f32_f32();
    test_S_f64();
    test_S_f64_f64();
    test_S_f64_f64_f64();
    test_S_f64_f64_f64_f64();
    test_S_f16_f32();
    test_S_f32_f16();
    test_S_f16_f16_f32();
    test_S_f16_i16();
    test_S_f16_i32();
    test_S_i8_f16();
    test_S_f32_i32();
    test_S_i32_f32();
    test_S_f64_i64();
    test_S_i64_f64();
    test_S_f64_f32();
    test_S_f32_f64();
    test_S_i8_i64();
    test_S_i64_i8();
    test_S_i32_i64_i32();
    test_S_i8_i128();
    test_S_i128();
    test_S_bool_f32();
    test_S_i8x3();
    test_S_i8x17();
    test_S_f16x3();
    test_S_f16x5();
    test_S_f16x8();
    test_S_f16x9();
    test_S_f32x3();
    test_S_f32x5();
    test_S_f64x3();
    test_S_i64x4();
    test_U_f32_i32();
    test_U_f64_f16x4();
    test_V16_i8();
    test_V8_i16();
    test_V4_i32();
    test_V2_i64();
    test_V8_f16();
    test_V4_f32();
    test_V2_f64();
    test_W_V16_i8();
    test_W_V8_i16();
    test_W_V4_i32();
    test_W_V2_i64();
    test_W_V8_f16();
    test_W_V4_f32();
    test_W_V2_f64();
    test_variadic();
}
