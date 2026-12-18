//! More x86 intrinsics: AES, carry-less multiply, string compare, dot
//! products, permutes, gathers, masked moves, BMI2, F16C.
use std::arch::x86_64::*;

fn i8s(v: __m128i) -> [u8; 16] { unsafe { std::mem::transmute(v) } }
fn i32s(v: __m128i) -> [i32; 4] { unsafe { std::mem::transmute(v) } }
fn i32s8(v: __m256i) -> [i32; 8] { unsafe { std::mem::transmute(v) } }
fn f32s(v: __m128) -> [f32; 4] { unsafe { std::mem::transmute(v) } }
fn f32s8(v: __m256) -> [f32; 8] { unsafe { std::mem::transmute(v) } }
fn f64s(v: __m128d) -> [f64; 2] { unsafe { std::mem::transmute(v) } }

fn main() {
    if !(is_x86_feature_detected!("sse4.2") && is_x86_feature_detected!("avx2") && is_x86_feature_detected!("aes") && is_x86_feature_detected!("pclmulqdq") && is_x86_feature_detected!("bmi2") && is_x86_feature_detected!("f16c")) {
        println!("skipped: this CPU lacks a feature");
        return;
    }
    unsafe {
        let key = _mm_set_epi32(0x0f0e0d0c, 0x0b0a0908, 0x07060504, 0x03020100);
        let st = _mm_set_epi32(0x00112233, 0x44556677, 0x8899aabbu32 as i32, 0xccddeeffu32 as i32);
        println!("aesenc {:?}", i8s(_mm_aesenc_si128(st, key)));
        println!("aesenclast {:?}", i8s(_mm_aesenclast_si128(st, key)));
        println!("aesdec {:?}", i8s(_mm_aesdec_si128(st, key)));
        println!("aesdeclast {:?}", i8s(_mm_aesdeclast_si128(st, key)));
        println!("aesimc {:?}", i8s(_mm_aesimc_si128(st)));
        println!("aeskeygen {:?}", i8s(_mm_aeskeygenassist_si128::<0x1b>(st)));
        let a = _mm_set_epi64x(0x1234_5678_9abc_def0, 0x0fed_cba9_8765_4321);
        let b = _mm_set_epi64x(0x7777_8888_9999_aaaa, 0x1357_9bdf_2468_ace0);
        println!("clmul00 {:?}", i8s(_mm_clmulepi64_si128::<0x00>(a, b)));
        println!("clmul11 {:?}", i8s(_mm_clmulepi64_si128::<0x11>(a, b)));
        println!("clmul01 {:?}", i8s(_mm_clmulepi64_si128::<0x01>(a, b)));

        let hay = _mm_setr_epi8(b'a' as i8, b'b' as i8, b'c' as i8, b'd' as i8, b'a' as i8, b'b' as i8, b'x' as i8, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        let needle = _mm_setr_epi8(b'b' as i8, b'c' as i8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        println!("istri any {}", _mm_cmpistri::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay));
        println!("istri ordered {}", _mm_cmpistri::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ORDERED }>(needle, hay));
        println!("istri each {}", _mm_cmpistri::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_EACH | _SIDD_NEGATIVE_POLARITY }>(needle, hay));
        println!("istri ranges {}", _mm_cmpistri::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_RANGES | _SIDD_MOST_SIGNIFICANT }>(_mm_setr_epi8(b'a' as i8, b'c' as i8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), hay));
        println!("estri {}", _mm_cmpestri::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ORDERED }>(needle, 2, hay, 7));
        println!("istrc {} istrz {} istrs {} istro {} istra {}",
            _mm_cmpistrc::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay),
            _mm_cmpistrz::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay),
            _mm_cmpistrs::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay),
            _mm_cmpistro::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay),
            _mm_cmpistra::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay));
        println!("istrm bits {:?}", i8s(_mm_cmpistrm::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY }>(needle, hay)));
        println!("istrm bytes {:?}", i8s(_mm_cmpistrm::<{ _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY | _SIDD_UNIT_MASK }>(needle, hay)));
        let w = _mm_setr_epi16(1, 2, 3, 4, 5, 6, 7, 8);
        println!("istri words {}", _mm_cmpistri::<{ _SIDD_UWORD_OPS | _SIDD_CMP_EQUAL_ANY }>(_mm_setr_epi16(4, 5, 0, 0, 0, 0, 0, 0), w));

        println!("dpps {:?}", f32s(_mm_dp_ps::<0x7f>(_mm_set_ps(4.0, 3.0, 2.0, 1.0), _mm_set_ps(0.5, 1.5, 2.5, 3.5))));
        println!("dppd {:?}", f64s(_mm_dp_pd::<0x31>(_mm_set_pd(2.0, 1.0), _mm_set_pd(4.0, 3.0))));
        println!("dpps256 {:?}", f32s8(_mm256_dp_ps::<0xf1>(_mm256_set_ps(8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0), _mm256_set1_ps(0.5))));
        println!("insertps {:?}", f32s(_mm_insert_ps::<0x9c>(_mm_set_ps(4.0, 3.0, 2.0, 1.0), _mm_set_ps(8.0, 7.0, 6.0, 5.0))));
        println!("mpsadbw {:?}", i32s(_mm_mpsadbw_epu8::<5>(_mm_setr_epi8(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16), _mm_setr_epi8(4, 3, 2, 1, 8, 7, 6, 5, 0, 0, 0, 0, 0, 0, 0, 0))));
        println!("phminpos {:?}", i32s(_mm_minpos_epu16(_mm_setr_epi16(9, 5, 7, 5, 8, 6, 4, 12))));

        let v8 = _mm256_setr_epi32(10, 20, 30, 40, 50, 60, 70, 80);
        println!("permd {:?}", i32s8(_mm256_permutevar8x32_epi32(v8, _mm256_setr_epi32(7, 0, 6, 1, 5, 2, 4, 3))));
        println!("permps {:?}", f32s8(_mm256_permutevar8x32_ps(_mm256_cvtepi32_ps(v8), _mm256_setr_epi32(0, 0, 1, 1, 2, 2, 3, 3))));
        println!("permilvar {:?}", f32s(_mm_permutevar_ps(_mm_set_ps(4.0, 3.0, 2.0, 1.0), _mm_set_epi32(0, 1, 2, 3))));
        println!("permilvar256 {:?}", f32s8(_mm256_permutevar_ps(_mm256_cvtepi32_ps(v8), _mm256_setr_epi32(3, 2, 1, 0, 0, 0, 1, 1))));
        println!("permilvar pd {:?}", f64s(_mm_permutevar_pd(_mm_set_pd(2.0, 1.0), _mm_set_epi64x(0, 2))));
        println!("vtestz {} {}", _mm_testz_ps(_mm_set1_ps(-1.0), _mm_set1_ps(1.0)), _mm_testz_ps(_mm_set1_ps(-1.0), _mm_set1_ps(-2.0)));
        println!("vtestc {} {}", _mm256_testc_ps(_mm256_set1_ps(-1.0), _mm256_set1_ps(-2.0)), _mm256_testc_ps(_mm256_set1_ps(1.0), _mm256_set1_ps(-2.0)));
        println!("vtestnzc {}", _mm_testnzc_pd(_mm_set_pd(-1.0, 1.0), _mm_set_pd(-2.0, -2.0)));

        let data = [1.5f32, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5];
        let idx = _mm_set_epi32(7, 0, 3, 5);
        println!("gather {:?}", f32s(_mm_i32gather_ps::<4>(data.as_ptr(), idx)));
        let mask = _mm_castsi128_ps(_mm_set_epi32(-1, 0, -1, 0));
        println!("gather mask {:?}", f32s(_mm_mask_i32gather_ps::<4>(_mm_set1_ps(-9.0), data.as_ptr(), idx, mask)));
        let d64 = [10i64, 20, 30, 40, 50, 60];
        let r = _mm256_i32gather_epi64::<8>(d64.as_ptr(), _mm_set_epi32(5, 0, 2, 4));
        println!("gather64 {:?}", std::mem::transmute::<__m256i, [i64; 4]>(r));
        let m = _mm_setr_epi32(-1, 0, -1, 0);
        println!("maskload {:?}", i32s(_mm_maskload_epi32(data.as_ptr() as *const i32, m)));
        let mut out = [7i32; 4];
        _mm_maskstore_epi32(out.as_mut_ptr(), m, _mm_set1_epi32(99));
        println!("maskstore {:?}", out);
        println!("maskloadps256 {:?}", f32s8(_mm256_maskload_ps(data.as_ptr(), _mm256_setr_epi32(-1, 0, 0, -1, -1, 0, -1, 0))));
        let mut outb = [0u8; 16];
        _mm_maskmoveu_si128(_mm_set1_epi8(5), _mm_setr_epi8(-1, 0, -1, 0, -1, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, -1), outb.as_mut_ptr() as *mut i8);
        println!("maskmov {:?}", outb);
        println!("lddqu {:?}", i32s(_mm_lddqu_si128(data.as_ptr() as *const __m128i)));

        println!("pdep {:#x} {:#x}", _pdep_u32(0b1011, 0xf0f0), _pdep_u64(0xdead_beef, 0x0f0f_0f0f_0f0f_0f0f));
        println!("pext {:#x} {:#x}", _pext_u32(0xabcd_1234, 0xff00_ff00), _pext_u64(0x0123_4567_89ab_cdef, 0x00ff_00ff_00ff_00ff));
        println!("bzhi {:#x} {:#x} {:#x}", _bzhi_u32(0xffff_ffff, 12), _bzhi_u32(0x1234, 40), _bzhi_u64(u64::MAX, 3));
        let h = _mm_cvtps_ph::<_MM_FROUND_TO_NEAREST_INT>(_mm_set_ps(4.5, -3.25, 100.0, 0.1));
        println!("cvtps_ph {:?}", i32s(h));
        println!("cvtph_ps {:?}", f32s(_mm_cvtph_ps(h)));
        println!("crc {:#x} {:#x} {:#x} {:#x}", _mm_crc32_u8(0, 0x61), _mm_crc32_u16(0x1234, 0xbeef), _mm_crc32_u32(0xffff_ffff, 0x1234_5678), _mm_crc32_u64(7, 0x0123_4567_89ab_cdef));
    }
}
