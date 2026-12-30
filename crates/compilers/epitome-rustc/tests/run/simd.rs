//! SIMD: x86 SSE2 intrinsics from `core::arch`, portable `core::simd`
//! (lane arithmetic, comparisons, masks, shuffles, reductions, gathers),
//! and `str::contains`, which takes a vector path on x86-64.
#![feature(portable_simd)]

use std::arch::x86_64::*;
use std::simd::prelude::*;

fn main() {
    unsafe {
        let a = _mm_set_epi32(4, 3, 2, 1);
        let b = _mm_set1_epi32(10);
        let c = _mm_add_epi32(a, b);
        let mut out = [0i32; 4];
        _mm_storeu_si128(out.as_mut_ptr() as *mut __m128i, c);
        println!("add {:?}", out);
        println!("movemask {:#x}", _mm_movemask_epi8(_mm_cmpeq_epi8(a, a)));
        println!("movemask2 {:#x}", _mm_movemask_epi8(_mm_cmpgt_epi8(a, _mm_set1_epi8(1))));
        let s = _mm_sub_epi16(_mm_set1_epi16(5), _mm_set1_epi16(7));
        let mut o16 = [0i16; 8];
        _mm_storeu_si128(o16.as_mut_ptr() as *mut __m128i, s);
        println!("sub16 {:?}", o16);
        let x = _mm_and_si128(_mm_set1_epi32(0xf0f0), _mm_set1_epi32(0x0ff0));
        println!("and {:#x}", _mm_cvtsi128_si32(x));
        let f = _mm_mul_ps(_mm_set_ps(4.0, 3.0, 2.0, 1.0), _mm_set1_ps(0.5));
        let mut of = [0f32; 4];
        _mm_storeu_ps(of.as_mut_ptr(), f);
        println!("mulps {:?}", of);
    }

    let x = f32x4::from_array([1.0, 2.0, 3.0, 4.0]);
    let y = x * x + f32x4::splat(0.5);
    println!("fma {:?}", y.to_array());
    println!("sum {}", y.reduce_sum());
    println!("max {}", y.reduce_max());
    let m = x.simd_gt(f32x4::splat(2.0));
    println!("mask {:?} {:#b}", m.to_array(), m.to_bitmask());
    println!("select {:?}", m.select(x, f32x4::splat(-1.0)).to_array());
    println!("swizzle {:?}", simd_swizzle!(x, [3, 2, 1, 0]).to_array());

    let u = u8x16::from_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
    let v = u8x16::splat(8);
    println!("lt {:#x}", u.simd_lt(v).to_bitmask());
    println!("sat {:?}", u.saturating_add(u8x16::splat(250)).to_array());
    println!("shr {:?}", (u << u8x16::splat(3)).to_array());
    println!("popcnt {:?}", u8x4::from_array([1, 3, 7, 255]).count_ones().to_array());

    let i = i32x8::from_array([-4, -3, -2, -1, 0, 1, 2, 3]);
    println!("abs {:?}", i.abs().to_array());
    println!("min {} max {}", i.reduce_min(), i.reduce_max());
    println!("cast {:?}", i.cast::<f32>().to_array());
    let data = [10u32, 20, 30, 40, 50, 60];
    let idx = usizex4::from_array([5, 0, 3, 100]);
    let g = u32x4::gather_or(&data, idx, u32x4::splat(7));
    println!("gather {:?}", g.to_array());

    let hay = "the quick brown fox jumps over the lazy dog";
    println!("contains {} {} {}", hay.contains("fox j"), hay.contains("cat"), hay.contains("dog"));
    println!("ascii {}", hay.is_ascii());
}
