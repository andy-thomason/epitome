//! AVX-512 masked conversions, compress and expand, permutes, narrowing
//! moves, VNNI, IFMA, BF16, GFNI, SHA, the carries and the streaming moves.
#![feature(stdarch_x86_avx512, avx512_target_feature, sse4a_target_feature, stdarch_x86_avx512_bf16)]
use std::arch::x86_64::*;
use std::mem::transmute as t;

macro_rules! p {
    ($name:expr, $v:expr, $ty:ty) => {
        println!("{} {:?}", $name, unsafe { t::<_, $ty>($v) })
    };
}

fn round3(x: f32) -> f32 {
    (x * 1000.0).round() / 1000.0
}

#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512cd,avx512vl,avx512vbmi,avx512vbmi2,avx512ifma,avx512vnni,avx512bitalg,avx512bf16,gfni,sha,avx2,sse4.1,ssse3")]
unsafe fn run() {
    let ai: __m512i = t([1i32, -2, 3, -4, 5, -6, 7, -8, 90000, -90000, 11, -12, 13, -14, 2000000000, -2000000000]);
    let bi: __m512i = t([10i32, 20, 30, 40, 50, 60, 70, 80, 9, 8, 7, 6, 5, 4, 3, 2]);
    let af: __m512 = t([1.5f32, -2.5, 3.25, -4.75, 5.5, 6.5, -7.5, 8.5, 1e10, -1e10, 0.0, 12.0, 13.5, f32::NAN, 1e-3, 3.0e9]);
    let bf: __m512 = t([0.5f32, 4.0, -8.0, 0.25, 5.5, 7.0, -7.5, 9.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    let ad: __m512d = t([1.5f64, -2.5, 3.25, -4.75, 1e300, 6.5e-3, 7.0, 9.0e18]);
    let bd: __m512d = t([0.5f64, 4.0, -8.0, 0.25, 3.0, 2.0, 7.0, 10.0]);
    let aq: __m512i = t([1i64, -2, 3_000_000_000_000, -4, i64::MAX, i64::MIN, 7, 8]);
    let bytes: [u8; 64] = std::array::from_fn(|i| (i as u8).wrapping_mul(7).wrapping_add(3));
    let a8: __m512i = t(bytes);
    let b8: __m512i = t(std::array::from_fn::<u8, 64, _>(|i| (i as u8).wrapping_mul(13).wrapping_add(1)));
    let words: __m512i = t(std::array::from_fn::<i16, 32, _>(|i| (i as i16).wrapping_mul(1001) - 5000));
    let k16: __mmask16 = 0b1010_0110_1100_0011;
    let k8: __mmask8 = 0b1011_0101;
    let k64: __mmask64 = 0x0f0f_f0f0_1234_8765;
    let k32: __mmask32 = 0x8000_ffff;

    // Comparisons into masks.
    println!("cmp_ps {:#x}", _mm512_cmp_ps_mask::<_CMP_LT_OS>(af, bf));
    println!("cmp_ps_nan {:#x}", _mm512_cmp_ps_mask::<_CMP_NEQ_UQ>(af, bf));
    println!("mcmp_pd {:#x}", _mm512_mask_cmp_pd_mask::<_CMP_GE_OQ>(k8, ad, bd));

    // Compress and expand.
    p!("compress_d", _mm512_mask_compress_epi32(bi, k16, ai), [i32; 16]);
    p!("maskz_compress_q", _mm512_maskz_compress_epi64(k8, aq), [i64; 8]);
    p!("compress_ps", _mm512_mask_compress_ps(bf, k16, af), [f32; 16]);
    p!("compress_pd", _mm512_maskz_compress_pd(k8, ad), [f64; 8]);
    p!("compress_b", _mm512_maskz_compress_epi8(k64, a8), [u8; 64]);
    p!("compress_w", _mm512_mask_compress_epi16(words, k32, words), [i16; 32]);
    p!("compress_256", _mm256_mask_compress_epi32(_mm512_castsi512_si256(bi), 0b0101_0110, _mm512_castsi512_si256(ai)), [i32; 8]);
    p!("compress_128", _mm_maskz_compress_epi32(0b1010, _mm512_castsi512_si128(ai)), [i32; 4]);
    let mut out = [0i32; 20];
    _mm512_mask_compressstoreu_epi32(out.as_mut_ptr() as *mut i32, k16, ai);
    println!("compressstore {:?}", out);
    let mut outb = [0u8; 70];
    _mm512_mask_compressstoreu_epi8(outb.as_mut_ptr() as *mut i8, k64, a8);
    println!("compressstore_b {:?}", &outb[..40]);
    p!("expand_d", _mm512_mask_expand_epi32(bi, k16, ai), [i32; 16]);
    p!("expand_ps", _mm512_maskz_expand_ps(k16, af), [f32; 16]);
    p!("expand_q", _mm512_maskz_expand_epi64(k8, aq), [i64; 8]);
    p!("expand_b", _mm512_mask_expand_epi8(b8, k64, a8), [u8; 64]);
    p!("expand_w", _mm512_maskz_expand_epi16(k32, words), [i16; 32]);
    let src32: [i32; 20] = std::array::from_fn(|i| i as i32 * 11 + 1);
    p!("expandload_d", _mm512_mask_expandloadu_epi32(bi, k16, src32.as_ptr()), [i32; 16]);
    p!("expandload_ps", _mm512_maskz_expandloadu_ps(k16, src32.as_ptr() as *const f32), [u32; 16]);
    p!("expandload_b", _mm512_maskz_expandloadu_epi8(k64, bytes.as_ptr() as *const i8), [u8; 64]);

    // Narrowing moves.
    p!("cvtepi32_epi8", _mm512_cvtepi32_epi8(ai), [i8; 16]);
    p!("mask_cvtepi32_epi8", _mm512_mask_cvtepi32_epi8(_mm_set1_epi8(7), k16, ai), [i8; 16]);
    p!("cvtsepi32_epi8", _mm512_cvtsepi32_epi8(ai), [i8; 16]);
    p!("cvtusepi32_epi8", _mm512_cvtusepi32_epi8(ai), [u8; 16]);
    p!("cvtepi32_epi16", _mm512_cvtepi32_epi16(ai), [i16; 16]);
    p!("cvtsepi32_epi16", _mm512_cvtsepi32_epi16(ai), [i16; 16]);
    p!("cvtusepi32_epi16", _mm512_cvtusepi32_epi16(ai), [u16; 16]);
    p!("cvtepi64_epi32", _mm512_cvtepi64_epi32(aq), [i32; 8]);
    p!("cvtsepi64_epi32", _mm512_cvtsepi64_epi32(aq), [i32; 8]);
    p!("cvtusepi64_epi32", _mm512_cvtusepi64_epi32(aq), [u32; 8]);
    p!("cvtepi64_epi16", _mm512_cvtepi64_epi16(aq), [i16; 8]);
    p!("cvtsepi64_epi8", _mm512_cvtsepi64_epi8(aq), [i8; 16]);
    p!("cvtepi16_epi8", _mm512_cvtepi16_epi8(words), [i8; 32]);
    p!("cvtsepi16_epi8", _mm512_cvtsepi16_epi8(words), [i8; 32]);
    p!("cvtusepi16_epi8", _mm512_cvtusepi16_epi8(words), [u8; 32]);
    p!("cvtepi32_epi8_128", _mm_cvtepi32_epi8(_mm512_castsi512_si128(ai)), [i8; 16]);
    p!("cvtepi64_epi32_256", _mm256_cvtepi64_epi32(_mm512_castsi512_si256(aq)), [i32; 4]);
    p!("cvtsepi32_epi16_256", _mm256_cvtsepi32_epi16(_mm512_castsi512_si256(ai)), [i16; 8]);
    let mut m8 = [0xeeu8; 24];
    _mm512_mask_cvtepi32_storeu_epi8(m8.as_mut_ptr() as *mut i8, k16, ai);
    println!("cvtepi32_store_b {:?}", m8);
    let mut m16 = [0x7777u16; 12];
    _mm512_mask_cvtsepi32_storeu_epi16(m16.as_mut_ptr() as *mut i16, k16, ai);
    println!("cvtsepi32_store_w {:?}", m16);

    // Conversions.
    p!("cvtps_epi32", _mm512_cvtps_epi32(af), [i32; 16]);
    p!("cvttps_epi32", _mm512_cvttps_epi32(af), [i32; 16]);
    p!("cvt_roundps_epi32 down", _mm512_cvt_roundps_epi32::<{ _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC }>(af), [i32; 16]);
    p!("cvt_roundps_epi32 up", _mm512_cvt_roundps_epi32::<{ _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC }>(af), [i32; 16]);
    p!("cvt_roundps_epi32 zero", _mm512_cvt_roundps_epi32::<{ _MM_FROUND_TO_ZERO | _MM_FROUND_NO_EXC }>(af), [i32; 16]);
    p!("cvtps_epu32", _mm512_cvtps_epu32(af), [u32; 16]);
    p!("cvttps_epu32", _mm512_cvttps_epu32(af), [u32; 16]);
    p!("mask_cvtps_epi32", _mm512_mask_cvtps_epi32(bi, k16, af), [i32; 16]);
    p!("cvtpd_epi32", _mm512_cvtpd_epi32(ad), [i32; 8]);
    p!("cvttpd_epi32", _mm512_cvttpd_epi32(ad), [i32; 8]);
    p!("cvtpd_epu32", _mm512_cvtpd_epu32(ad), [u32; 8]);
    p!("cvtpd_ps", _mm512_cvtpd_ps(ad), [f32; 8]);
    p!("cvt_roundpd_ps down", _mm512_cvt_roundpd_ps::<{ _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC }>(_mm512_set1_pd(0.1)), [u32; 8]);
    p!("cvt_roundpd_ps up", _mm512_cvt_roundpd_ps::<{ _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC }>(_mm512_set1_pd(0.1)), [u32; 8]);
    p!("cvtps_pd", _mm512_cvtps_pd(_mm512_castps512_ps256(af)), [f64; 8]);
    p!("cvtpd_epi64", _mm512_cvtpd_epi64(ad), [i64; 8]);
    p!("cvttpd_epu64", _mm512_cvttpd_epu64(ad), [u64; 8]);
    p!("cvtps_epi64", _mm512_cvtps_epi64(_mm512_castps512_ps256(af)), [i64; 8]);
    p!("cvttps_epu64", _mm512_cvttps_epu64(_mm512_castps512_ps256(af)), [u64; 8]);
    p!("cvtepi64_pd", _mm512_cvtepi64_pd(aq), [f64; 8]);
    p!("cvtepu64_pd", _mm512_cvtepu64_pd(aq), [f64; 8]);
    p!("cvtepi64_ps", _mm512_cvtepi64_ps(aq), [f32; 8]);
    p!("cvtepu64_ps", _mm512_cvtepu64_ps(aq), [f32; 8]);
    p!("cvt_roundepi64_ps down", _mm512_cvt_roundepi64_ps::<{ _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC }>(_mm512_set1_epi64(16777217)), [u32; 8]);
    p!("cvt_roundepi64_ps up", _mm512_cvt_roundepi64_ps::<{ _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC }>(_mm512_set1_epi64(16777217)), [u32; 8]);
    p!("cvtepi64_ps_256", _mm256_cvtepi64_ps(_mm512_castsi512_si256(aq)), [f32; 4]);
    p!("cvtepu64_pd_128", _mm_cvtepu64_pd(_mm512_castsi512_si128(aq)), [f64; 2]);
    p!("cvtps_epu32_256", _mm256_cvtps_epu32(_mm512_castps512_ps256(af)), [u32; 8]);
    p!("cvttpd_epu32_128", _mm_cvttpd_epu32(_mm512_castpd512_pd128(ad)), [u32; 4]);
    p!("cvtpd_epi64_256", _mm256_cvtpd_epi64(_mm512_castpd512_pd256(ad)), [i64; 4]);
    p!("cvtph_ps", _mm512_cvtph_ps(_mm256_set_epi16(0x3c00, 0x4000, -0x4000, 0x7bff, 0x0001, 0x7c00, 0x3555, 0, 1, 2, 3, 4, 5, 6, 7, 8)), [u32; 16]);
    println!("cvtsd_u32 {} {}", _mm_cvtsd_u32(_mm_set_sd(3.5)), _mm_cvttsd_u32(_mm_set_sd(-1.5)));
    println!("cvtss_u64 {} {}", _mm_cvtss_u64(_mm_set_ss(2.5e10)), _mm_cvttss_u64(_mm_set_ss(7.9)));
    println!("cvt_roundsd_si32 {} {}", _mm_cvt_roundsd_i32::<{ _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC }>(_mm_set_sd(2.7)), _mm_cvt_roundsd_i32::<{ _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC }>(_mm_set_sd(2.2)));
    println!("cvt_roundss_u32 {}", _mm_cvt_roundss_u32::<{ _MM_FROUND_TO_ZERO | _MM_FROUND_NO_EXC }>(_mm_set_ss(9.99)));

    // Exponents, scaling, estimates, scalar operations.
    p!("getexp_ps", _mm512_getexp_ps(af), [f32; 16]);
    p!("getexp_pd", _mm512_getexp_pd(ad), [f64; 8]);
    p!("getexp_ss", _mm_getexp_ss(_mm512_castps512_ps128(af), _mm512_castps512_ps128(bf)), [f32; 4]);
    p!("getexp_sd", _mm_getexp_sd(_mm512_castpd512_pd128(ad), _mm512_castpd512_pd128(bd)), [f64; 2]);
    p!("scalef_ps", _mm512_scalef_ps(af, bf), [f32; 16]);
    p!("scalef_pd", _mm512_scalef_pd(ad, bd), [f64; 8]);
    p!("scalef_ss", _mm_scalef_ss(_mm512_castps512_ps128(af), _mm512_castps512_ps128(bf)), [f32; 4]);
    p!("mask_scalef_ps", _mm512_mask_scalef_ps(bf, k16, af, bf), [f32; 16]);
    let r: [f32; 16] = t(_mm512_rcp14_ps(bf));
    println!("rcp14 {:?}", r.iter().map(|&x| round3(x)).collect::<Vec<_>>());
    let r: [f32; 16] = t(_mm512_rsqrt14_ps(_mm512_abs_ps(bf)));
    println!("rsqrt14 {:?}", r.iter().map(|&x| round3(x)).collect::<Vec<_>>());
    let r: [f64; 8] = t(_mm512_rcp14_pd(bd));
    println!("rcp14_pd {:?}", r.iter().map(|&x| (x * 1000.0).round() / 1000.0).collect::<Vec<_>>());
    let r: [f32; 4] = t(_mm_rcp14_ss(_mm512_castps512_ps128(af), _mm512_castps512_ps128(bf)));
    println!("rcp14_ss {:?}", r.iter().map(|&x| round3(x)).collect::<Vec<_>>());
    p!("mask_sqrt_ss", _mm_mask_sqrt_round_ss::<{ _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC }>(_mm_set1_ps(-1.0), 0b1, _mm_set1_ps(5.0), _mm_set1_ps(2.0)), [f32; 4]);
    p!("max_round_ss", _mm_max_round_ss::<_MM_FROUND_NO_EXC>(_mm_set_ss(1.5), _mm_set_ss(2.5)), [f32; 4]);
    p!("min_round_sd", _mm_min_round_sd::<_MM_FROUND_NO_EXC>(_mm_set_sd(1.5), _mm_set_sd(f64::NAN)), [f64; 2]);
    p!("cvt_roundsd_ss", _mm_cvt_roundsd_ss::<{ _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC }>(_mm_set1_ps(9.0), _mm_set_sd(0.1)), [u32; 4]);
    p!("cvt_roundss_sd", _mm_cvt_roundss_sd::<_MM_FROUND_NO_EXC>(_mm_set1_pd(9.0), _mm_set_ss(0.1)), [f64; 2]);

    // Permutes.
    let idx: __m512i = t([15i32, 0, 14, 1, 13, 2, 12, 3, 11, 4, 10, 5, 9, 6, 8, 7]);
    p!("permutexvar_epi32", _mm512_permutexvar_epi32(idx, ai), [i32; 16]);
    p!("permutexvar_ps", _mm512_permutexvar_ps(idx, af), [f32; 16]);
    p!("permutexvar_pd", _mm512_permutexvar_pd(_mm512_set_epi64(0, 1, 2, 3, 4, 5, 6, 7), ad), [f64; 8]);
    p!("permutexvar_epi16", _mm512_permutexvar_epi16(_mm512_set1_epi16(5), words), [i16; 32]);
    p!("permutexvar_epi8", _mm512_permutexvar_epi8(b8, a8), [u8; 64]);
    p!("permutexvar_pd_256", _mm256_permutexvar_pd(_mm256_set_epi64x(0, 1, 2, 3), _mm512_castpd512_pd256(ad)), [f64; 4]);
    p!("permutex2var_epi32", _mm512_permutex2var_epi32(ai, idx, bi), [i32; 16]);
    p!("permutex2var_ps", _mm512_permutex2var_ps(af, _mm512_add_epi32(idx, _mm512_set1_epi32(16)), bf), [f32; 16]);
    p!("permutex2var_epi8", _mm512_permutex2var_epi8(a8, b8, words), [u8; 64]);
    p!("permutex2var_epi16", _mm512_permutex2var_epi16(words, _mm512_set1_epi16(37), words), [i16; 32]);
    p!("permutex2var_pd", _mm512_permutex2var_pd(ad, _mm512_set_epi64(9, 1, 10, 3, 12, 5, 14, 7), bd), [f64; 8]);
    p!("multishift", _mm512_multishift_epi64_epi8(b8, a8), [u8; 64]);
    p!("sra_epi64", _mm512_sra_epi64(aq, _mm_set_epi64x(0, 3)), [i64; 8]);
    p!("sra_epi64_big", _mm512_sra_epi64(aq, _mm_set_epi64x(0, 100)), [i64; 8]);
    p!("sra_epi64_128", _mm_sra_epi64(_mm512_castsi512_si128(aq), _mm_set_epi64x(0, 5)), [i64; 2]);
    p!("permutevar_ps", _mm512_permutevar_ps(af, idx), [f32; 16]);
    p!("permutevar_pd", _mm512_permutevar_pd(ad, _mm512_set_epi64(0, 2, 1, 3, 0, 2, 1, 3)), [f64; 8]);

    // Dot products and multiply-adds.
    p!("dpbusd", _mm512_dpbusd_epi32(bi, a8, b8), [i32; 16]);
    p!("dpbusds", _mm512_dpbusds_epi32(_mm512_set1_epi32(i32::MAX - 100), a8, b8), [i32; 16]);
    p!("dpwssd", _mm512_dpwssd_epi32(bi, words, words), [i32; 16]);
    p!("dpwssds", _mm512_dpwssds_epi32(_mm512_set1_epi32(i32::MAX - 100), words, words), [i32; 16]);
    p!("madd52lo", _mm512_madd52lo_epu64(aq, _mm512_set1_epi64(0x000f_ffff_ffff_ffff), _mm512_set1_epi64(0x000a_bcde_f012_3456)), [u64; 8]);
    p!("madd52hi", _mm512_madd52hi_epu64(aq, _mm512_set1_epi64(0x000f_ffff_ffff_ffff), _mm512_set1_epi64(0x000a_bcde_f012_3456)), [u64; 8]);
    p!("conflict_d", _mm512_conflict_epi32(_mm512_set_epi32(1, 2, 1, 2, 3, 1, 1, 2, 3, 3, 0, 0, 7, 7, 7, 7)), [u32; 16]);
    p!("conflict_q", _mm512_conflict_epi64(_mm512_set_epi64(5, 5, 6, 5, 6, 7, 7, 7)), [u64; 8]);
    println!("bitshuffle {:#x}", _mm512_bitshuffle_epi64_mask(aq, b8));
    p!("gf2p8mul", _mm512_gf2p8mul_epi8(a8, b8), [u8; 64]);
    p!("gf2p8mul_128", _mm_gf2p8mul_epi8(_mm_set1_epi8(0x53), _mm_set1_epi8(-54)), [u8; 16]);
    p!("cvtneps_pbh", _mm512_cvtneps_pbh(af), [u16; 16]);
    p!("cvtne2ps_pbh", _mm512_cvtne2ps_pbh(af, bf), [u16; 32]);
    p!("dpbf16", _mm512_dpbf16_ps(bf, _mm512_cvtne2ps_pbh(af, bf), _mm512_cvtne2ps_pbh(bf, af)), [f32; 16]);
    p!("hadds", _mm_hadds_epi16(_mm512_castsi512_si128(words), _mm_set1_epi16(32767)), [i16; 8]);
    p!("hsubs", _mm256_hsubs_epi16(_mm512_castsi512_si256(words), _mm256_set1_epi16(-32768)), [i16; 16]);

    // SHA.
    let s1: __m128i = t([0x0123_4567u32, 0x89ab_cdef, 0xfedc_ba98, 0x7654_3210]);
    let s2: __m128i = t([0x0f1e_2d3cu32, 0x4b5a_6978, 0x8796_a5b4, 0xc3d2_e1f0]);
    let s3: __m128i = t([0x1111_1111u32, 0x2222_2222, 0x3333_3333, 0x4444_4444]);
    p!("sha1nexte", _mm_sha1nexte_epu32(s1, s2), [u32; 4]);
    p!("sha1msg1", _mm_sha1msg1_epu32(s1, s2), [u32; 4]);
    p!("sha1msg2", _mm_sha1msg2_epu32(s1, s2), [u32; 4]);
    p!("sha1rnds4_0", _mm_sha1rnds4_epu32::<0>(s1, s2), [u32; 4]);
    p!("sha1rnds4_1", _mm_sha1rnds4_epu32::<1>(s1, s2), [u32; 4]);
    p!("sha1rnds4_2", _mm_sha1rnds4_epu32::<2>(s1, s2), [u32; 4]);
    p!("sha1rnds4_3", _mm_sha1rnds4_epu32::<3>(s1, s2), [u32; 4]);
    p!("sha256msg1", _mm_sha256msg1_epu32(s1, s2), [u32; 4]);
    p!("sha256msg2", _mm_sha256msg2_epu32(s1, s2), [u32; 4]);
    p!("sha256rnds2", _mm_sha256rnds2_epu32(s1, s2, s3), [u32; 4]);

    // Carries.
    let (mut o32, mut o64) = (0u32, 0u64);
    println!("addcarry {} {} {}", _addcarry_u32(1, u32::MAX, 0, &mut o32), o32, {
        let c = _addcarry_u64(0, u64::MAX, 5, &mut o64);
        format!("{c} {o64}")
    });
    println!("subborrow {} {} {}", _subborrow_u32(1, 0, 0, &mut o32), o32, {
        let c = _subborrow_u64(0, 3, 5, &mut o64);
        format!("{c} {o64}")
    });

    // SSE4A.
    if is_x86_feature_detected!("sse4a") {
        sse4a();
    }

    // Streaming and masked scalar moves.
    #[repr(align(64))]
    struct A64([i32; 16]);
    let mut a64 = A64([0; 16]);
    let buf = &mut a64.0;
    _mm_stream_si128(buf.as_mut_ptr() as *mut __m128i, _mm512_castsi512_si128(ai));
    _mm512_stream_si512(buf.as_mut_ptr() as *mut _, ai);
    println!("stream {:?}", buf);
    #[repr(align(32))]
    struct A32([f32; 8]);
    let mut fb = A32([0.0; 8]);
    _mm256_stream_ps(fb.0.as_mut_ptr(), _mm512_castps512_ps256(af));
    println!("stream_ps {:?}", fb.0);
    p!("stream_load", _mm_stream_load_si128(buf.as_ptr() as *const __m128i), [i32; 4]);
    let xs = [3.5f32, 4.5];
    p!("mask_load_ss", _mm_mask_load_ss(_mm_set1_ps(9.0), 1, xs.as_ptr()), [f32; 4]);
    p!("mask_load_ss0", _mm_mask_load_ss(_mm_set1_ps(9.0), 0, xs.as_ptr()), [f32; 4]);
    p!("maskz_load_ss", _mm_maskz_load_ss(0, xs.as_ptr()), [f32; 4]);
    let ys = [8.5f64, 1.0];
    p!("maskz_load_sd", _mm_maskz_load_sd(1, ys.as_ptr()), [f64; 2]);
    let mut st = [0f32; 2];
    _mm_mask_store_ss(st.as_mut_ptr(), 1, _mm_set1_ps(6.5));
    _mm_mask_store_ss(st.as_mut_ptr().add(1), 0, _mm_set1_ps(6.5));
    println!("mask_store_ss {:?}", st);
}

#[target_feature(enable = "sse4a")]
unsafe fn sse4a() {
    let x = _mm_set_epi64x(0x1111, 0x0123_4567_89ab_cdef);
    p!("extracti", _mm_extracti_si64::<12, 20>(x), [u64; 2]);
    p!("extract", _mm_extract_si64(x, _mm_set_epi64x(0, (20 << 8) | 12)), [u64; 2]);
    p!("insert", _mm_inserti_si64::<8, 4>(x, _mm_set_epi64x(0, 0xf5)), [u64; 2]);
    p!("insert_reg", _mm_insert_si64(x, _mm_set_epi64x((4 << 8) | 8, 0xf5)), [u64; 2]);
}

fn main() {
    if !(is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512vl")
        && is_x86_feature_detected!("avx512vbmi")
        && is_x86_feature_detected!("avx512vbmi2")
        && is_x86_feature_detected!("avx512ifma")
        && is_x86_feature_detected!("avx512vnni")
        && is_x86_feature_detected!("avx512bitalg")
        && is_x86_feature_detected!("avx512bf16")
        && is_x86_feature_detected!("gfni")
        && is_x86_feature_detected!("sha"))
    {
        println!("skipped: this CPU lacks a feature");
        return;
    }
    unsafe { run() }
}
