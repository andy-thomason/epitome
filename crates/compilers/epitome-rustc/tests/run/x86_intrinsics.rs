//! x86 intrinsics that core_arch declares through `llvm.x86.*` names.
use std::arch::x86_64::*;

fn show_i32(label: &str, v: __m128i) {
    let mut o = [0i32; 4];
    unsafe { _mm_storeu_si128(o.as_mut_ptr() as *mut __m128i, v) };
    println!("{label} {:?}", o);
}
fn show_i16(label: &str, v: __m128i) {
    let mut o = [0i16; 8];
    unsafe { _mm_storeu_si128(o.as_mut_ptr() as *mut __m128i, v) };
    println!("{label} {:?}", o);
}
fn show_i8(label: &str, v: __m128i) {
    let mut o = [0i8; 16];
    unsafe { _mm_storeu_si128(o.as_mut_ptr() as *mut __m128i, v) };
    println!("{label} {:?}", o);
}
fn show_f32(label: &str, v: __m128) {
    let mut o = [0f32; 4];
    unsafe { _mm_storeu_ps(o.as_mut_ptr(), v) };
    println!("{label} {:?}", o);
}
fn show_f64(label: &str, v: __m128d) {
    let mut o = [0f64; 2];
    unsafe { _mm_storeu_pd(o.as_mut_ptr(), v) };
    println!("{label} {:?}", o);
}

fn main() {
    if !(is_x86_feature_detected!("sse4.2") && is_x86_feature_detected!("ssse3") && is_x86_feature_detected!("pclmulqdq") && is_x86_feature_detected!("aes") && is_x86_feature_detected!("popcnt")) {
        println!("skipped: this CPU lacks a feature");
        return;
    }
    unsafe {
        let a16 = _mm_set_epi16(8, -7, 6, -5, 4, -3, 2, -1);
        let b16 = _mm_set_epi16(1, 2, 3, 4, 5, 6, 7, 8);
        show_i32("madd", _mm_madd_epi16(a16, b16));
        show_i8("packs32", _mm_packs_epi16(a16, b16));
        show_i16("packs", _mm_packs_epi32(_mm_set_epi32(70000, -70000, 5, -5), _mm_set1_epi32(3)));
        show_i8("packus", _mm_packus_epi16(a16, b16));
        let a8 = _mm_set_epi8(16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1);
        show_i32("sad", _mm_sad_epu8(a8, _mm_set1_epi8(3)));
        show_i8("avg", _mm_avg_epu8(a8, _mm_set1_epi8(4)));
        show_i16("mulhi", _mm_mulhi_epi16(a16, _mm_set1_epi16(1000)));
        show_i16("mulhiu", _mm_mulhi_epu16(a16, _mm_set1_epi16(1000)));
        show_i16("adds", _mm_adds_epi16(a16, _mm_set1_epi16(32767)));
        show_i16("subs", _mm_subs_epu16(a16, _mm_set1_epi16(3)));
        show_i16("sll", _mm_sll_epi16(a16, _mm_cvtsi32_si128(2)));
        show_i32("srl", _mm_srl_epi32(_mm_set1_epi32(-1), _mm_cvtsi32_si128(28)));
        show_i32("cvtps", _mm_cvtps_epi32(_mm_set_ps(2.5, 1.5, -0.5, 3.7)));
        show_i32("cvttps", _mm_cvttps_epi32(_mm_set_ps(2.5, 1.5, -0.5, 3.7)));
        show_f32("cvtepi32", _mm_cvtepi32_ps(_mm_set_epi32(4, -3, 2, -1)));
        println!("movemask_ps {:#x}", _mm_movemask_ps(_mm_set_ps(-1.0, 1.0, -1.0, 1.0)));
        println!("movemask_pd {:#x}", _mm_movemask_pd(_mm_set_pd(-1.0, 1.0)));
        show_f32("sqrt", _mm_sqrt_ps(_mm_set_ps(16.0, 9.0, 4.0, 1.0)));
        show_f32("min", _mm_min_ps(_mm_set_ps(1.0, 5.0, 3.0, 2.0), _mm_set1_ps(2.5)));
        show_f64("max", _mm_max_pd(_mm_set_pd(1.0, 5.0), _mm_set1_pd(2.5)));
        show_f64("sqrtpd", _mm_sqrt_pd(_mm_set_pd(16.0, 9.0)));
        show_f32("cmplt", _mm_cmplt_ps(_mm_set_ps(1.0, 5.0, 3.0, 2.0), _mm_set1_ps(2.5)));
        show_f64("cvtps_pd", _mm_cvtps_pd(_mm_set_ps(4.0, 3.0, 2.0, 1.0)));
        show_f32("cvtpd_ps", _mm_cvtpd_ps(_mm_set_pd(2.0, 1.0)));
        show_i32("cvtpd_epi32", _mm_cvtpd_epi32(_mm_set_pd(2.5, 1.5)));
        show_i8("shuffle8", _mm_shuffle_epi8(a8, _mm_set_epi8(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15)));
        show_i16("maddubs", _mm_maddubs_epi16(a8, _mm_set1_epi8(2)));
        show_i16("mulhrs", _mm_mulhrs_epi16(a16, _mm_set1_epi16(8192)));
        show_i8("abs8", _mm_abs_epi8(_mm_set_epi8(-8, 7, -6, 5, -4, 3, -2, 1, 0, 0, 0, 0, 0, 0, 0, -128)));
        show_i16("hadd", _mm_hadd_epi16(a16, b16));
        show_i32("hsub32", _mm_hsub_epi32(_mm_set_epi32(4, 3, 2, 1), _mm_set_epi32(8, 7, 6, 5)));
        show_i8("blendv", _mm_blendv_epi8(a8, _mm_set1_epi8(0), _mm_set_epi8(-1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0)));
        show_f32("floor", _mm_floor_ps(_mm_set_ps(-1.5, 1.5, -0.5, 2.7)));
        show_f32("ceil", _mm_ceil_ps(_mm_set_ps(-1.5, 1.5, -0.5, 2.7)));
        show_f32("round", _mm_round_ps::<{ _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC }>(_mm_set_ps(-1.5, 1.5, 0.5, 2.7)));
        show_i32("min_epi32", _mm_min_epi32(_mm_set_epi32(4, -3, 2, -1), _mm_set1_epi32(0)));
        show_i32("mullo32", _mm_mullo_epi32(_mm_set_epi32(4, -3, 2, -1), _mm_set1_epi32(7)));
        show_i32("mul_epi32", _mm_mul_epi32(_mm_set_epi32(4, -3, 2, -1), _mm_set1_epi32(7)));
        show_i32("cvtepi8", _mm_cvtepi8_epi32(a8));
        show_i16("packus32", _mm_packus_epi32(_mm_set_epi32(70000, -70000, 5, -5), _mm_set1_epi32(3)));
        println!("testz {}", _mm_testz_si128(a8, _mm_set1_epi8(1)));
        println!("testc {}", _mm_testc_si128(a8, _mm_set1_epi8(0)));
        show_i32("crc", _mm_cvtsi32_si128(_mm_crc32_u32(0, 0x12345678) as i32));
    }
}
