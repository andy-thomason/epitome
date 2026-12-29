// Written by gen_abi.py: change that, not this.
#include <stdarg.h>
#include <stdint.h>
#include <string.h>


_Bool c_bool(unsigned char *out, int i, _Bool a0, double x, _Bool a1, _Bool a2, _Bool a3, _Bool a4, _Bool a5, _Bool a6, _Bool a7, _Bool a8, _Bool a9) {
    memcpy(out + 0, &a0, 1);
    memcpy(out + 1, &a1, 1);
    memcpy(out + 2, &a2, 1);
    memcpy(out + 3, &a3, 1);
    memcpy(out + 4, &a4, 1);
    memcpy(out + 5, &a5, 1);
    memcpy(out + 6, &a6, 1);
    memcpy(out + 7, &a7, 1);
    memcpy(out + 8, &a8, 1);
    memcpy(out + 9, &a9, 1);
    memcpy(out + 11, &i, 4);
    memcpy(out + 15, &x, 8);
    return a9;
}
_Bool r_bool(unsigned char *out, int i, _Bool a0, double x, _Bool a1, _Bool a2, _Bool a3, _Bool a4, _Bool a5, _Bool a6, _Bool a7, _Bool a8, _Bool a9);
void call_bool(_Bool const *v, unsigned char *out) {
    _Bool got = r_bool(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 10, &got, 1);
}


int8_t c_i8(unsigned char *out, int i, int8_t a0, double x, int8_t a1, int8_t a2, int8_t a3, int8_t a4, int8_t a5, int8_t a6, int8_t a7, int8_t a8, int8_t a9) {
    memcpy(out + 0, &a0, 1);
    memcpy(out + 1, &a1, 1);
    memcpy(out + 2, &a2, 1);
    memcpy(out + 3, &a3, 1);
    memcpy(out + 4, &a4, 1);
    memcpy(out + 5, &a5, 1);
    memcpy(out + 6, &a6, 1);
    memcpy(out + 7, &a7, 1);
    memcpy(out + 8, &a8, 1);
    memcpy(out + 9, &a9, 1);
    memcpy(out + 11, &i, 4);
    memcpy(out + 15, &x, 8);
    return a9;
}
int8_t r_i8(unsigned char *out, int i, int8_t a0, double x, int8_t a1, int8_t a2, int8_t a3, int8_t a4, int8_t a5, int8_t a6, int8_t a7, int8_t a8, int8_t a9);
void call_i8(int8_t const *v, unsigned char *out) {
    int8_t got = r_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 10, &got, 1);
}


uint8_t c_u8(unsigned char *out, int i, uint8_t a0, double x, uint8_t a1, uint8_t a2, uint8_t a3, uint8_t a4, uint8_t a5, uint8_t a6, uint8_t a7, uint8_t a8, uint8_t a9) {
    memcpy(out + 0, &a0, 1);
    memcpy(out + 1, &a1, 1);
    memcpy(out + 2, &a2, 1);
    memcpy(out + 3, &a3, 1);
    memcpy(out + 4, &a4, 1);
    memcpy(out + 5, &a5, 1);
    memcpy(out + 6, &a6, 1);
    memcpy(out + 7, &a7, 1);
    memcpy(out + 8, &a8, 1);
    memcpy(out + 9, &a9, 1);
    memcpy(out + 11, &i, 4);
    memcpy(out + 15, &x, 8);
    return a9;
}
uint8_t r_u8(unsigned char *out, int i, uint8_t a0, double x, uint8_t a1, uint8_t a2, uint8_t a3, uint8_t a4, uint8_t a5, uint8_t a6, uint8_t a7, uint8_t a8, uint8_t a9);
void call_u8(uint8_t const *v, unsigned char *out) {
    uint8_t got = r_u8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 10, &got, 1);
}


int16_t c_i16(unsigned char *out, int i, int16_t a0, double x, int16_t a1, int16_t a2, int16_t a3, int16_t a4, int16_t a5, int16_t a6, int16_t a7, int16_t a8, int16_t a9) {
    memcpy(out + 0, &a0, 2);
    memcpy(out + 2, &a1, 2);
    memcpy(out + 4, &a2, 2);
    memcpy(out + 6, &a3, 2);
    memcpy(out + 8, &a4, 2);
    memcpy(out + 10, &a5, 2);
    memcpy(out + 12, &a6, 2);
    memcpy(out + 14, &a7, 2);
    memcpy(out + 16, &a8, 2);
    memcpy(out + 18, &a9, 2);
    memcpy(out + 22, &i, 4);
    memcpy(out + 26, &x, 8);
    return a9;
}
int16_t r_i16(unsigned char *out, int i, int16_t a0, double x, int16_t a1, int16_t a2, int16_t a3, int16_t a4, int16_t a5, int16_t a6, int16_t a7, int16_t a8, int16_t a9);
void call_i16(int16_t const *v, unsigned char *out) {
    int16_t got = r_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 20, &got, 2);
}


uint16_t c_u16(unsigned char *out, int i, uint16_t a0, double x, uint16_t a1, uint16_t a2, uint16_t a3, uint16_t a4, uint16_t a5, uint16_t a6, uint16_t a7, uint16_t a8, uint16_t a9) {
    memcpy(out + 0, &a0, 2);
    memcpy(out + 2, &a1, 2);
    memcpy(out + 4, &a2, 2);
    memcpy(out + 6, &a3, 2);
    memcpy(out + 8, &a4, 2);
    memcpy(out + 10, &a5, 2);
    memcpy(out + 12, &a6, 2);
    memcpy(out + 14, &a7, 2);
    memcpy(out + 16, &a8, 2);
    memcpy(out + 18, &a9, 2);
    memcpy(out + 22, &i, 4);
    memcpy(out + 26, &x, 8);
    return a9;
}
uint16_t r_u16(unsigned char *out, int i, uint16_t a0, double x, uint16_t a1, uint16_t a2, uint16_t a3, uint16_t a4, uint16_t a5, uint16_t a6, uint16_t a7, uint16_t a8, uint16_t a9);
void call_u16(uint16_t const *v, unsigned char *out) {
    uint16_t got = r_u16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 20, &got, 2);
}


int32_t c_i32(unsigned char *out, int i, int32_t a0, double x, int32_t a1, int32_t a2, int32_t a3, int32_t a4, int32_t a5, int32_t a6, int32_t a7, int32_t a8, int32_t a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
int32_t r_i32(unsigned char *out, int i, int32_t a0, double x, int32_t a1, int32_t a2, int32_t a3, int32_t a4, int32_t a5, int32_t a6, int32_t a7, int32_t a8, int32_t a9);
void call_i32(int32_t const *v, unsigned char *out) {
    int32_t got = r_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}


uint32_t c_u32(unsigned char *out, int i, uint32_t a0, double x, uint32_t a1, uint32_t a2, uint32_t a3, uint32_t a4, uint32_t a5, uint32_t a6, uint32_t a7, uint32_t a8, uint32_t a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
uint32_t r_u32(unsigned char *out, int i, uint32_t a0, double x, uint32_t a1, uint32_t a2, uint32_t a3, uint32_t a4, uint32_t a5, uint32_t a6, uint32_t a7, uint32_t a8, uint32_t a9);
void call_u32(uint32_t const *v, unsigned char *out) {
    uint32_t got = r_u32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}


int64_t c_i64(unsigned char *out, int i, int64_t a0, double x, int64_t a1, int64_t a2, int64_t a3, int64_t a4, int64_t a5, int64_t a6, int64_t a7, int64_t a8, int64_t a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
int64_t r_i64(unsigned char *out, int i, int64_t a0, double x, int64_t a1, int64_t a2, int64_t a3, int64_t a4, int64_t a5, int64_t a6, int64_t a7, int64_t a8, int64_t a9);
void call_i64(int64_t const *v, unsigned char *out) {
    int64_t got = r_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}


uint64_t c_u64(unsigned char *out, int i, uint64_t a0, double x, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4, uint64_t a5, uint64_t a6, uint64_t a7, uint64_t a8, uint64_t a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
uint64_t r_u64(unsigned char *out, int i, uint64_t a0, double x, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4, uint64_t a5, uint64_t a6, uint64_t a7, uint64_t a8, uint64_t a9);
void call_u64(uint64_t const *v, unsigned char *out) {
    uint64_t got = r_u64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}


__int128 c_i128(unsigned char *out, int i, __int128 a0, double x, __int128 a1, __int128 a2, __int128 a3, __int128 a4, __int128 a5, __int128 a6, __int128 a7, __int128 a8, __int128 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
__int128 r_i128(unsigned char *out, int i, __int128 a0, double x, __int128 a1, __int128 a2, __int128 a3, __int128 a4, __int128 a5, __int128 a6, __int128 a7, __int128 a8, __int128 a9);
void call_i128(__int128 const *v, unsigned char *out) {
    __int128 got = r_i128(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}


unsigned __int128 c_u128(unsigned char *out, int i, unsigned __int128 a0, double x, unsigned __int128 a1, unsigned __int128 a2, unsigned __int128 a3, unsigned __int128 a4, unsigned __int128 a5, unsigned __int128 a6, unsigned __int128 a7, unsigned __int128 a8, unsigned __int128 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
unsigned __int128 r_u128(unsigned char *out, int i, unsigned __int128 a0, double x, unsigned __int128 a1, unsigned __int128 a2, unsigned __int128 a3, unsigned __int128 a4, unsigned __int128 a5, unsigned __int128 a6, unsigned __int128 a7, unsigned __int128 a8, unsigned __int128 a9);
void call_u128(unsigned __int128 const *v, unsigned char *out) {
    unsigned __int128 got = r_u128(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}


intptr_t c_isize(unsigned char *out, int i, intptr_t a0, double x, intptr_t a1, intptr_t a2, intptr_t a3, intptr_t a4, intptr_t a5, intptr_t a6, intptr_t a7, intptr_t a8, intptr_t a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
intptr_t r_isize(unsigned char *out, int i, intptr_t a0, double x, intptr_t a1, intptr_t a2, intptr_t a3, intptr_t a4, intptr_t a5, intptr_t a6, intptr_t a7, intptr_t a8, intptr_t a9);
void call_isize(intptr_t const *v, unsigned char *out) {
    intptr_t got = r_isize(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}


uintptr_t c_usize(unsigned char *out, int i, uintptr_t a0, double x, uintptr_t a1, uintptr_t a2, uintptr_t a3, uintptr_t a4, uintptr_t a5, uintptr_t a6, uintptr_t a7, uintptr_t a8, uintptr_t a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
uintptr_t r_usize(unsigned char *out, int i, uintptr_t a0, double x, uintptr_t a1, uintptr_t a2, uintptr_t a3, uintptr_t a4, uintptr_t a5, uintptr_t a6, uintptr_t a7, uintptr_t a8, uintptr_t a9);
void call_usize(uintptr_t const *v, unsigned char *out) {
    uintptr_t got = r_usize(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}


_Float16 c_f16(unsigned char *out, int i, _Float16 a0, double x, _Float16 a1, _Float16 a2, _Float16 a3, _Float16 a4, _Float16 a5, _Float16 a6, _Float16 a7, _Float16 a8, _Float16 a9) {
    memcpy(out + 0, &a0, 2);
    memcpy(out + 2, &a1, 2);
    memcpy(out + 4, &a2, 2);
    memcpy(out + 6, &a3, 2);
    memcpy(out + 8, &a4, 2);
    memcpy(out + 10, &a5, 2);
    memcpy(out + 12, &a6, 2);
    memcpy(out + 14, &a7, 2);
    memcpy(out + 16, &a8, 2);
    memcpy(out + 18, &a9, 2);
    memcpy(out + 22, &i, 4);
    memcpy(out + 26, &x, 8);
    return a9;
}
_Float16 r_f16(unsigned char *out, int i, _Float16 a0, double x, _Float16 a1, _Float16 a2, _Float16 a3, _Float16 a4, _Float16 a5, _Float16 a6, _Float16 a7, _Float16 a8, _Float16 a9);
void call_f16(_Float16 const *v, unsigned char *out) {
    _Float16 got = r_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 20, &got, 2);
}


float c_f32(unsigned char *out, int i, float a0, double x, float a1, float a2, float a3, float a4, float a5, float a6, float a7, float a8, float a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
float r_f32(unsigned char *out, int i, float a0, double x, float a1, float a2, float a3, float a4, float a5, float a6, float a7, float a8, float a9);
void call_f32(float const *v, unsigned char *out) {
    float got = r_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}


double c_f64(unsigned char *out, int i, double a0, double x, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
double r_f64(unsigned char *out, int i, double a0, double x, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9);
void call_f64(double const *v, unsigned char *out) {
    double got = r_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}


uint32_t c_char(unsigned char *out, int i, uint32_t a0, double x, uint32_t a1, uint32_t a2, uint32_t a3, uint32_t a4, uint32_t a5, uint32_t a6, uint32_t a7, uint32_t a8, uint32_t a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
uint32_t r_char(unsigned char *out, int i, uint32_t a0, double x, uint32_t a1, uint32_t a2, uint32_t a3, uint32_t a4, uint32_t a5, uint32_t a6, uint32_t a7, uint32_t a8, uint32_t a9);
void call_char(uint32_t const *v, unsigned char *out) {
    uint32_t got = r_char(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}


const uint8_t * c_ptr(unsigned char *out, int i, const uint8_t * a0, double x, const uint8_t * a1, const uint8_t * a2, const uint8_t * a3, const uint8_t * a4, const uint8_t * a5, const uint8_t * a6, const uint8_t * a7, const uint8_t * a8, const uint8_t * a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
const uint8_t * r_ptr(unsigned char *out, int i, const uint8_t * a0, double x, const uint8_t * a1, const uint8_t * a2, const uint8_t * a3, const uint8_t * a4, const uint8_t * a5, const uint8_t * a6, const uint8_t * a7, const uint8_t * a8, const uint8_t * a9);
void call_ptr(const uint8_t * const *v, unsigned char *out) {
    const uint8_t * got = r_ptr(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int8_t a; } S_i8;
S_i8 c_S_i8(unsigned char *out, int i, S_i8 a0, double x, S_i8 a1, S_i8 a2, S_i8 a3, S_i8 a4, S_i8 a5, S_i8 a6, S_i8 a7, S_i8 a8, S_i8 a9) {
    memcpy(out + 0, &a0, 1);
    memcpy(out + 1, &a1, 1);
    memcpy(out + 2, &a2, 1);
    memcpy(out + 3, &a3, 1);
    memcpy(out + 4, &a4, 1);
    memcpy(out + 5, &a5, 1);
    memcpy(out + 6, &a6, 1);
    memcpy(out + 7, &a7, 1);
    memcpy(out + 8, &a8, 1);
    memcpy(out + 9, &a9, 1);
    memcpy(out + 11, &i, 4);
    memcpy(out + 15, &x, 8);
    return a9;
}
S_i8 r_S_i8(unsigned char *out, int i, S_i8 a0, double x, S_i8 a1, S_i8 a2, S_i8 a3, S_i8 a4, S_i8 a5, S_i8 a6, S_i8 a7, S_i8 a8, S_i8 a9);
void call_S_i8(S_i8 const *v, unsigned char *out) {
    S_i8 got = r_S_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 10, &got, 1);
}

typedef struct { int8_t a; int8_t b; } S_i8_i8;
S_i8_i8 c_S_i8_i8(unsigned char *out, int i, S_i8_i8 a0, double x, S_i8_i8 a1, S_i8_i8 a2, S_i8_i8 a3, S_i8_i8 a4, S_i8_i8 a5, S_i8_i8 a6, S_i8_i8 a7, S_i8_i8 a8, S_i8_i8 a9) {
    memcpy(out + 0, &a0, 2);
    memcpy(out + 2, &a1, 2);
    memcpy(out + 4, &a2, 2);
    memcpy(out + 6, &a3, 2);
    memcpy(out + 8, &a4, 2);
    memcpy(out + 10, &a5, 2);
    memcpy(out + 12, &a6, 2);
    memcpy(out + 14, &a7, 2);
    memcpy(out + 16, &a8, 2);
    memcpy(out + 18, &a9, 2);
    memcpy(out + 22, &i, 4);
    memcpy(out + 26, &x, 8);
    return a9;
}
S_i8_i8 r_S_i8_i8(unsigned char *out, int i, S_i8_i8 a0, double x, S_i8_i8 a1, S_i8_i8 a2, S_i8_i8 a3, S_i8_i8 a4, S_i8_i8 a5, S_i8_i8 a6, S_i8_i8 a7, S_i8_i8 a8, S_i8_i8 a9);
void call_S_i8_i8(S_i8_i8 const *v, unsigned char *out) {
    S_i8_i8 got = r_S_i8_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 20, &got, 2);
}

typedef struct { int8_t a; int8_t b; int8_t c; } S_i8_i8_i8;
S_i8_i8_i8 c_S_i8_i8_i8(unsigned char *out, int i, S_i8_i8_i8 a0, double x, S_i8_i8_i8 a1, S_i8_i8_i8 a2, S_i8_i8_i8 a3, S_i8_i8_i8 a4, S_i8_i8_i8 a5, S_i8_i8_i8 a6, S_i8_i8_i8 a7, S_i8_i8_i8 a8, S_i8_i8_i8 a9) {
    memcpy(out + 0, &a0, 3);
    memcpy(out + 3, &a1, 3);
    memcpy(out + 6, &a2, 3);
    memcpy(out + 9, &a3, 3);
    memcpy(out + 12, &a4, 3);
    memcpy(out + 15, &a5, 3);
    memcpy(out + 18, &a6, 3);
    memcpy(out + 21, &a7, 3);
    memcpy(out + 24, &a8, 3);
    memcpy(out + 27, &a9, 3);
    memcpy(out + 33, &i, 4);
    memcpy(out + 37, &x, 8);
    return a9;
}
S_i8_i8_i8 r_S_i8_i8_i8(unsigned char *out, int i, S_i8_i8_i8 a0, double x, S_i8_i8_i8 a1, S_i8_i8_i8 a2, S_i8_i8_i8 a3, S_i8_i8_i8 a4, S_i8_i8_i8 a5, S_i8_i8_i8 a6, S_i8_i8_i8 a7, S_i8_i8_i8 a8, S_i8_i8_i8 a9);
void call_S_i8_i8_i8(S_i8_i8_i8 const *v, unsigned char *out) {
    S_i8_i8_i8 got = r_S_i8_i8_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 30, &got, 3);
}

typedef struct { int8_t a; int8_t b; int8_t c; int8_t d; } S_i8_i8_i8_i8;
S_i8_i8_i8_i8 c_S_i8_i8_i8_i8(unsigned char *out, int i, S_i8_i8_i8_i8 a0, double x, S_i8_i8_i8_i8 a1, S_i8_i8_i8_i8 a2, S_i8_i8_i8_i8 a3, S_i8_i8_i8_i8 a4, S_i8_i8_i8_i8 a5, S_i8_i8_i8_i8 a6, S_i8_i8_i8_i8 a7, S_i8_i8_i8_i8 a8, S_i8_i8_i8_i8 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_i8_i8_i8_i8 r_S_i8_i8_i8_i8(unsigned char *out, int i, S_i8_i8_i8_i8 a0, double x, S_i8_i8_i8_i8 a1, S_i8_i8_i8_i8 a2, S_i8_i8_i8_i8 a3, S_i8_i8_i8_i8 a4, S_i8_i8_i8_i8 a5, S_i8_i8_i8_i8 a6, S_i8_i8_i8_i8 a7, S_i8_i8_i8_i8 a8, S_i8_i8_i8_i8 a9);
void call_S_i8_i8_i8_i8(S_i8_i8_i8_i8 const *v, unsigned char *out) {
    S_i8_i8_i8_i8 got = r_S_i8_i8_i8_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { int16_t a; } S_i16;
S_i16 c_S_i16(unsigned char *out, int i, S_i16 a0, double x, S_i16 a1, S_i16 a2, S_i16 a3, S_i16 a4, S_i16 a5, S_i16 a6, S_i16 a7, S_i16 a8, S_i16 a9) {
    memcpy(out + 0, &a0, 2);
    memcpy(out + 2, &a1, 2);
    memcpy(out + 4, &a2, 2);
    memcpy(out + 6, &a3, 2);
    memcpy(out + 8, &a4, 2);
    memcpy(out + 10, &a5, 2);
    memcpy(out + 12, &a6, 2);
    memcpy(out + 14, &a7, 2);
    memcpy(out + 16, &a8, 2);
    memcpy(out + 18, &a9, 2);
    memcpy(out + 22, &i, 4);
    memcpy(out + 26, &x, 8);
    return a9;
}
S_i16 r_S_i16(unsigned char *out, int i, S_i16 a0, double x, S_i16 a1, S_i16 a2, S_i16 a3, S_i16 a4, S_i16 a5, S_i16 a6, S_i16 a7, S_i16 a8, S_i16 a9);
void call_S_i16(S_i16 const *v, unsigned char *out) {
    S_i16 got = r_S_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 20, &got, 2);
}

typedef struct { int16_t a; int16_t b; } S_i16_i16;
S_i16_i16 c_S_i16_i16(unsigned char *out, int i, S_i16_i16 a0, double x, S_i16_i16 a1, S_i16_i16 a2, S_i16_i16 a3, S_i16_i16 a4, S_i16_i16 a5, S_i16_i16 a6, S_i16_i16 a7, S_i16_i16 a8, S_i16_i16 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_i16_i16 r_S_i16_i16(unsigned char *out, int i, S_i16_i16 a0, double x, S_i16_i16 a1, S_i16_i16 a2, S_i16_i16 a3, S_i16_i16 a4, S_i16_i16 a5, S_i16_i16 a6, S_i16_i16 a7, S_i16_i16 a8, S_i16_i16 a9);
void call_S_i16_i16(S_i16_i16 const *v, unsigned char *out) {
    S_i16_i16 got = r_S_i16_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { int16_t a; int16_t b; int16_t c; } S_i16_i16_i16;
S_i16_i16_i16 c_S_i16_i16_i16(unsigned char *out, int i, S_i16_i16_i16 a0, double x, S_i16_i16_i16 a1, S_i16_i16_i16 a2, S_i16_i16_i16 a3, S_i16_i16_i16 a4, S_i16_i16_i16 a5, S_i16_i16_i16 a6, S_i16_i16_i16 a7, S_i16_i16_i16 a8, S_i16_i16_i16 a9) {
    memcpy(out + 0, &a0, 6);
    memcpy(out + 6, &a1, 6);
    memcpy(out + 12, &a2, 6);
    memcpy(out + 18, &a3, 6);
    memcpy(out + 24, &a4, 6);
    memcpy(out + 30, &a5, 6);
    memcpy(out + 36, &a6, 6);
    memcpy(out + 42, &a7, 6);
    memcpy(out + 48, &a8, 6);
    memcpy(out + 54, &a9, 6);
    memcpy(out + 66, &i, 4);
    memcpy(out + 70, &x, 8);
    return a9;
}
S_i16_i16_i16 r_S_i16_i16_i16(unsigned char *out, int i, S_i16_i16_i16 a0, double x, S_i16_i16_i16 a1, S_i16_i16_i16 a2, S_i16_i16_i16 a3, S_i16_i16_i16 a4, S_i16_i16_i16 a5, S_i16_i16_i16 a6, S_i16_i16_i16 a7, S_i16_i16_i16 a8, S_i16_i16_i16 a9);
void call_S_i16_i16_i16(S_i16_i16_i16 const *v, unsigned char *out) {
    S_i16_i16_i16 got = r_S_i16_i16_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 60, &got, 6);
}

typedef struct { int16_t a; int16_t b; int16_t c; int16_t d; } S_i16_i16_i16_i16;
S_i16_i16_i16_i16 c_S_i16_i16_i16_i16(unsigned char *out, int i, S_i16_i16_i16_i16 a0, double x, S_i16_i16_i16_i16 a1, S_i16_i16_i16_i16 a2, S_i16_i16_i16_i16 a3, S_i16_i16_i16_i16 a4, S_i16_i16_i16_i16 a5, S_i16_i16_i16_i16 a6, S_i16_i16_i16_i16 a7, S_i16_i16_i16_i16 a8, S_i16_i16_i16_i16 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_i16_i16_i16_i16 r_S_i16_i16_i16_i16(unsigned char *out, int i, S_i16_i16_i16_i16 a0, double x, S_i16_i16_i16_i16 a1, S_i16_i16_i16_i16 a2, S_i16_i16_i16_i16 a3, S_i16_i16_i16_i16 a4, S_i16_i16_i16_i16 a5, S_i16_i16_i16_i16 a6, S_i16_i16_i16_i16 a7, S_i16_i16_i16_i16 a8, S_i16_i16_i16_i16 a9);
void call_S_i16_i16_i16_i16(S_i16_i16_i16_i16 const *v, unsigned char *out) {
    S_i16_i16_i16_i16 got = r_S_i16_i16_i16_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int32_t a; } S_i32;
S_i32 c_S_i32(unsigned char *out, int i, S_i32 a0, double x, S_i32 a1, S_i32 a2, S_i32 a3, S_i32 a4, S_i32 a5, S_i32 a6, S_i32 a7, S_i32 a8, S_i32 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_i32 r_S_i32(unsigned char *out, int i, S_i32 a0, double x, S_i32 a1, S_i32 a2, S_i32 a3, S_i32 a4, S_i32 a5, S_i32 a6, S_i32 a7, S_i32 a8, S_i32 a9);
void call_S_i32(S_i32 const *v, unsigned char *out) {
    S_i32 got = r_S_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { int32_t a; int32_t b; } S_i32_i32;
S_i32_i32 c_S_i32_i32(unsigned char *out, int i, S_i32_i32 a0, double x, S_i32_i32 a1, S_i32_i32 a2, S_i32_i32 a3, S_i32_i32 a4, S_i32_i32 a5, S_i32_i32 a6, S_i32_i32 a7, S_i32_i32 a8, S_i32_i32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_i32_i32 r_S_i32_i32(unsigned char *out, int i, S_i32_i32 a0, double x, S_i32_i32 a1, S_i32_i32 a2, S_i32_i32 a3, S_i32_i32 a4, S_i32_i32 a5, S_i32_i32 a6, S_i32_i32 a7, S_i32_i32 a8, S_i32_i32 a9);
void call_S_i32_i32(S_i32_i32 const *v, unsigned char *out) {
    S_i32_i32 got = r_S_i32_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int32_t a; int32_t b; int32_t c; } S_i32_i32_i32;
S_i32_i32_i32 c_S_i32_i32_i32(unsigned char *out, int i, S_i32_i32_i32 a0, double x, S_i32_i32_i32 a1, S_i32_i32_i32 a2, S_i32_i32_i32 a3, S_i32_i32_i32 a4, S_i32_i32_i32 a5, S_i32_i32_i32 a6, S_i32_i32_i32 a7, S_i32_i32_i32 a8, S_i32_i32_i32 a9) {
    memcpy(out + 0, &a0, 12);
    memcpy(out + 12, &a1, 12);
    memcpy(out + 24, &a2, 12);
    memcpy(out + 36, &a3, 12);
    memcpy(out + 48, &a4, 12);
    memcpy(out + 60, &a5, 12);
    memcpy(out + 72, &a6, 12);
    memcpy(out + 84, &a7, 12);
    memcpy(out + 96, &a8, 12);
    memcpy(out + 108, &a9, 12);
    memcpy(out + 132, &i, 4);
    memcpy(out + 136, &x, 8);
    return a9;
}
S_i32_i32_i32 r_S_i32_i32_i32(unsigned char *out, int i, S_i32_i32_i32 a0, double x, S_i32_i32_i32 a1, S_i32_i32_i32 a2, S_i32_i32_i32 a3, S_i32_i32_i32 a4, S_i32_i32_i32 a5, S_i32_i32_i32 a6, S_i32_i32_i32 a7, S_i32_i32_i32 a8, S_i32_i32_i32 a9);
void call_S_i32_i32_i32(S_i32_i32_i32 const *v, unsigned char *out) {
    S_i32_i32_i32 got = r_S_i32_i32_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 120, &got, 12);
}

typedef struct { int32_t a; int32_t b; int32_t c; int32_t d; } S_i32_i32_i32_i32;
S_i32_i32_i32_i32 c_S_i32_i32_i32_i32(unsigned char *out, int i, S_i32_i32_i32_i32 a0, double x, S_i32_i32_i32_i32 a1, S_i32_i32_i32_i32 a2, S_i32_i32_i32_i32 a3, S_i32_i32_i32_i32 a4, S_i32_i32_i32_i32 a5, S_i32_i32_i32_i32 a6, S_i32_i32_i32_i32 a7, S_i32_i32_i32_i32 a8, S_i32_i32_i32_i32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_i32_i32_i32_i32 r_S_i32_i32_i32_i32(unsigned char *out, int i, S_i32_i32_i32_i32 a0, double x, S_i32_i32_i32_i32 a1, S_i32_i32_i32_i32 a2, S_i32_i32_i32_i32 a3, S_i32_i32_i32_i32 a4, S_i32_i32_i32_i32 a5, S_i32_i32_i32_i32 a6, S_i32_i32_i32_i32 a7, S_i32_i32_i32_i32 a8, S_i32_i32_i32_i32 a9);
void call_S_i32_i32_i32_i32(S_i32_i32_i32_i32 const *v, unsigned char *out) {
    S_i32_i32_i32_i32 got = r_S_i32_i32_i32_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { int64_t a; } S_i64;
S_i64 c_S_i64(unsigned char *out, int i, S_i64 a0, double x, S_i64 a1, S_i64 a2, S_i64 a3, S_i64 a4, S_i64 a5, S_i64 a6, S_i64 a7, S_i64 a8, S_i64 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_i64 r_S_i64(unsigned char *out, int i, S_i64 a0, double x, S_i64 a1, S_i64 a2, S_i64 a3, S_i64 a4, S_i64 a5, S_i64 a6, S_i64 a7, S_i64 a8, S_i64 a9);
void call_S_i64(S_i64 const *v, unsigned char *out) {
    S_i64 got = r_S_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int64_t a; int64_t b; } S_i64_i64;
S_i64_i64 c_S_i64_i64(unsigned char *out, int i, S_i64_i64 a0, double x, S_i64_i64 a1, S_i64_i64 a2, S_i64_i64 a3, S_i64_i64 a4, S_i64_i64 a5, S_i64_i64 a6, S_i64_i64 a7, S_i64_i64 a8, S_i64_i64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_i64_i64 r_S_i64_i64(unsigned char *out, int i, S_i64_i64 a0, double x, S_i64_i64 a1, S_i64_i64 a2, S_i64_i64 a3, S_i64_i64 a4, S_i64_i64 a5, S_i64_i64 a6, S_i64_i64 a7, S_i64_i64 a8, S_i64_i64 a9);
void call_S_i64_i64(S_i64_i64 const *v, unsigned char *out) {
    S_i64_i64 got = r_S_i64_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { int64_t a; int64_t b; int64_t c; } S_i64_i64_i64;
S_i64_i64_i64 c_S_i64_i64_i64(unsigned char *out, int i, S_i64_i64_i64 a0, double x, S_i64_i64_i64 a1, S_i64_i64_i64 a2, S_i64_i64_i64 a3, S_i64_i64_i64 a4, S_i64_i64_i64 a5, S_i64_i64_i64 a6, S_i64_i64_i64 a7, S_i64_i64_i64 a8, S_i64_i64_i64 a9) {
    memcpy(out + 0, &a0, 24);
    memcpy(out + 24, &a1, 24);
    memcpy(out + 48, &a2, 24);
    memcpy(out + 72, &a3, 24);
    memcpy(out + 96, &a4, 24);
    memcpy(out + 120, &a5, 24);
    memcpy(out + 144, &a6, 24);
    memcpy(out + 168, &a7, 24);
    memcpy(out + 192, &a8, 24);
    memcpy(out + 216, &a9, 24);
    memcpy(out + 264, &i, 4);
    memcpy(out + 268, &x, 8);
    return a9;
}
S_i64_i64_i64 r_S_i64_i64_i64(unsigned char *out, int i, S_i64_i64_i64 a0, double x, S_i64_i64_i64 a1, S_i64_i64_i64 a2, S_i64_i64_i64 a3, S_i64_i64_i64 a4, S_i64_i64_i64 a5, S_i64_i64_i64 a6, S_i64_i64_i64 a7, S_i64_i64_i64 a8, S_i64_i64_i64 a9);
void call_S_i64_i64_i64(S_i64_i64_i64 const *v, unsigned char *out) {
    S_i64_i64_i64 got = r_S_i64_i64_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 240, &got, 24);
}

typedef struct { int64_t a; int64_t b; int64_t c; int64_t d; } S_i64_i64_i64_i64;
S_i64_i64_i64_i64 c_S_i64_i64_i64_i64(unsigned char *out, int i, S_i64_i64_i64_i64 a0, double x, S_i64_i64_i64_i64 a1, S_i64_i64_i64_i64 a2, S_i64_i64_i64_i64 a3, S_i64_i64_i64_i64 a4, S_i64_i64_i64_i64 a5, S_i64_i64_i64_i64 a6, S_i64_i64_i64_i64 a7, S_i64_i64_i64_i64 a8, S_i64_i64_i64_i64 a9) {
    memcpy(out + 0, &a0, 32);
    memcpy(out + 32, &a1, 32);
    memcpy(out + 64, &a2, 32);
    memcpy(out + 96, &a3, 32);
    memcpy(out + 128, &a4, 32);
    memcpy(out + 160, &a5, 32);
    memcpy(out + 192, &a6, 32);
    memcpy(out + 224, &a7, 32);
    memcpy(out + 256, &a8, 32);
    memcpy(out + 288, &a9, 32);
    memcpy(out + 352, &i, 4);
    memcpy(out + 356, &x, 8);
    return a9;
}
S_i64_i64_i64_i64 r_S_i64_i64_i64_i64(unsigned char *out, int i, S_i64_i64_i64_i64 a0, double x, S_i64_i64_i64_i64 a1, S_i64_i64_i64_i64 a2, S_i64_i64_i64_i64 a3, S_i64_i64_i64_i64 a4, S_i64_i64_i64_i64 a5, S_i64_i64_i64_i64 a6, S_i64_i64_i64_i64 a7, S_i64_i64_i64_i64 a8, S_i64_i64_i64_i64 a9);
void call_S_i64_i64_i64_i64(S_i64_i64_i64_i64 const *v, unsigned char *out) {
    S_i64_i64_i64_i64 got = r_S_i64_i64_i64_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef struct { _Float16 a; } S_f16;
S_f16 c_S_f16(unsigned char *out, int i, S_f16 a0, double x, S_f16 a1, S_f16 a2, S_f16 a3, S_f16 a4, S_f16 a5, S_f16 a6, S_f16 a7, S_f16 a8, S_f16 a9) {
    memcpy(out + 0, &a0, 2);
    memcpy(out + 2, &a1, 2);
    memcpy(out + 4, &a2, 2);
    memcpy(out + 6, &a3, 2);
    memcpy(out + 8, &a4, 2);
    memcpy(out + 10, &a5, 2);
    memcpy(out + 12, &a6, 2);
    memcpy(out + 14, &a7, 2);
    memcpy(out + 16, &a8, 2);
    memcpy(out + 18, &a9, 2);
    memcpy(out + 22, &i, 4);
    memcpy(out + 26, &x, 8);
    return a9;
}
S_f16 r_S_f16(unsigned char *out, int i, S_f16 a0, double x, S_f16 a1, S_f16 a2, S_f16 a3, S_f16 a4, S_f16 a5, S_f16 a6, S_f16 a7, S_f16 a8, S_f16 a9);
void call_S_f16(S_f16 const *v, unsigned char *out) {
    S_f16 got = r_S_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 20, &got, 2);
}

typedef struct { _Float16 a; _Float16 b; } S_f16_f16;
S_f16_f16 c_S_f16_f16(unsigned char *out, int i, S_f16_f16 a0, double x, S_f16_f16 a1, S_f16_f16 a2, S_f16_f16 a3, S_f16_f16 a4, S_f16_f16 a5, S_f16_f16 a6, S_f16_f16 a7, S_f16_f16 a8, S_f16_f16 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_f16_f16 r_S_f16_f16(unsigned char *out, int i, S_f16_f16 a0, double x, S_f16_f16 a1, S_f16_f16 a2, S_f16_f16 a3, S_f16_f16 a4, S_f16_f16 a5, S_f16_f16 a6, S_f16_f16 a7, S_f16_f16 a8, S_f16_f16 a9);
void call_S_f16_f16(S_f16_f16 const *v, unsigned char *out) {
    S_f16_f16 got = r_S_f16_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { _Float16 a; _Float16 b; _Float16 c; } S_f16_f16_f16;
S_f16_f16_f16 c_S_f16_f16_f16(unsigned char *out, int i, S_f16_f16_f16 a0, double x, S_f16_f16_f16 a1, S_f16_f16_f16 a2, S_f16_f16_f16 a3, S_f16_f16_f16 a4, S_f16_f16_f16 a5, S_f16_f16_f16 a6, S_f16_f16_f16 a7, S_f16_f16_f16 a8, S_f16_f16_f16 a9) {
    memcpy(out + 0, &a0, 6);
    memcpy(out + 6, &a1, 6);
    memcpy(out + 12, &a2, 6);
    memcpy(out + 18, &a3, 6);
    memcpy(out + 24, &a4, 6);
    memcpy(out + 30, &a5, 6);
    memcpy(out + 36, &a6, 6);
    memcpy(out + 42, &a7, 6);
    memcpy(out + 48, &a8, 6);
    memcpy(out + 54, &a9, 6);
    memcpy(out + 66, &i, 4);
    memcpy(out + 70, &x, 8);
    return a9;
}
S_f16_f16_f16 r_S_f16_f16_f16(unsigned char *out, int i, S_f16_f16_f16 a0, double x, S_f16_f16_f16 a1, S_f16_f16_f16 a2, S_f16_f16_f16 a3, S_f16_f16_f16 a4, S_f16_f16_f16 a5, S_f16_f16_f16 a6, S_f16_f16_f16 a7, S_f16_f16_f16 a8, S_f16_f16_f16 a9);
void call_S_f16_f16_f16(S_f16_f16_f16 const *v, unsigned char *out) {
    S_f16_f16_f16 got = r_S_f16_f16_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 60, &got, 6);
}

typedef struct { _Float16 a; _Float16 b; _Float16 c; _Float16 d; } S_f16_f16_f16_f16;
S_f16_f16_f16_f16 c_S_f16_f16_f16_f16(unsigned char *out, int i, S_f16_f16_f16_f16 a0, double x, S_f16_f16_f16_f16 a1, S_f16_f16_f16_f16 a2, S_f16_f16_f16_f16 a3, S_f16_f16_f16_f16 a4, S_f16_f16_f16_f16 a5, S_f16_f16_f16_f16 a6, S_f16_f16_f16_f16 a7, S_f16_f16_f16_f16 a8, S_f16_f16_f16_f16 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f16_f16_f16_f16 r_S_f16_f16_f16_f16(unsigned char *out, int i, S_f16_f16_f16_f16 a0, double x, S_f16_f16_f16_f16 a1, S_f16_f16_f16_f16 a2, S_f16_f16_f16_f16 a3, S_f16_f16_f16_f16 a4, S_f16_f16_f16_f16 a5, S_f16_f16_f16_f16 a6, S_f16_f16_f16_f16 a7, S_f16_f16_f16_f16 a8, S_f16_f16_f16_f16 a9);
void call_S_f16_f16_f16_f16(S_f16_f16_f16_f16 const *v, unsigned char *out) {
    S_f16_f16_f16_f16 got = r_S_f16_f16_f16_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { float a; } S_f32;
S_f32 c_S_f32(unsigned char *out, int i, S_f32 a0, double x, S_f32 a1, S_f32 a2, S_f32 a3, S_f32 a4, S_f32 a5, S_f32 a6, S_f32 a7, S_f32 a8, S_f32 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_f32 r_S_f32(unsigned char *out, int i, S_f32 a0, double x, S_f32 a1, S_f32 a2, S_f32 a3, S_f32 a4, S_f32 a5, S_f32 a6, S_f32 a7, S_f32 a8, S_f32 a9);
void call_S_f32(S_f32 const *v, unsigned char *out) {
    S_f32 got = r_S_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { float a; float b; } S_f32_f32;
S_f32_f32 c_S_f32_f32(unsigned char *out, int i, S_f32_f32 a0, double x, S_f32_f32 a1, S_f32_f32 a2, S_f32_f32 a3, S_f32_f32 a4, S_f32_f32 a5, S_f32_f32 a6, S_f32_f32 a7, S_f32_f32 a8, S_f32_f32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f32_f32 r_S_f32_f32(unsigned char *out, int i, S_f32_f32 a0, double x, S_f32_f32 a1, S_f32_f32 a2, S_f32_f32 a3, S_f32_f32 a4, S_f32_f32 a5, S_f32_f32 a6, S_f32_f32 a7, S_f32_f32 a8, S_f32_f32 a9);
void call_S_f32_f32(S_f32_f32 const *v, unsigned char *out) {
    S_f32_f32 got = r_S_f32_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { float a; float b; float c; } S_f32_f32_f32;
S_f32_f32_f32 c_S_f32_f32_f32(unsigned char *out, int i, S_f32_f32_f32 a0, double x, S_f32_f32_f32 a1, S_f32_f32_f32 a2, S_f32_f32_f32 a3, S_f32_f32_f32 a4, S_f32_f32_f32 a5, S_f32_f32_f32 a6, S_f32_f32_f32 a7, S_f32_f32_f32 a8, S_f32_f32_f32 a9) {
    memcpy(out + 0, &a0, 12);
    memcpy(out + 12, &a1, 12);
    memcpy(out + 24, &a2, 12);
    memcpy(out + 36, &a3, 12);
    memcpy(out + 48, &a4, 12);
    memcpy(out + 60, &a5, 12);
    memcpy(out + 72, &a6, 12);
    memcpy(out + 84, &a7, 12);
    memcpy(out + 96, &a8, 12);
    memcpy(out + 108, &a9, 12);
    memcpy(out + 132, &i, 4);
    memcpy(out + 136, &x, 8);
    return a9;
}
S_f32_f32_f32 r_S_f32_f32_f32(unsigned char *out, int i, S_f32_f32_f32 a0, double x, S_f32_f32_f32 a1, S_f32_f32_f32 a2, S_f32_f32_f32 a3, S_f32_f32_f32 a4, S_f32_f32_f32 a5, S_f32_f32_f32 a6, S_f32_f32_f32 a7, S_f32_f32_f32 a8, S_f32_f32_f32 a9);
void call_S_f32_f32_f32(S_f32_f32_f32 const *v, unsigned char *out) {
    S_f32_f32_f32 got = r_S_f32_f32_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 120, &got, 12);
}

typedef struct { float a; float b; float c; float d; } S_f32_f32_f32_f32;
S_f32_f32_f32_f32 c_S_f32_f32_f32_f32(unsigned char *out, int i, S_f32_f32_f32_f32 a0, double x, S_f32_f32_f32_f32 a1, S_f32_f32_f32_f32 a2, S_f32_f32_f32_f32 a3, S_f32_f32_f32_f32 a4, S_f32_f32_f32_f32 a5, S_f32_f32_f32_f32 a6, S_f32_f32_f32_f32 a7, S_f32_f32_f32_f32 a8, S_f32_f32_f32_f32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_f32_f32_f32_f32 r_S_f32_f32_f32_f32(unsigned char *out, int i, S_f32_f32_f32_f32 a0, double x, S_f32_f32_f32_f32 a1, S_f32_f32_f32_f32 a2, S_f32_f32_f32_f32 a3, S_f32_f32_f32_f32 a4, S_f32_f32_f32_f32 a5, S_f32_f32_f32_f32 a6, S_f32_f32_f32_f32 a7, S_f32_f32_f32_f32 a8, S_f32_f32_f32_f32 a9);
void call_S_f32_f32_f32_f32(S_f32_f32_f32_f32 const *v, unsigned char *out) {
    S_f32_f32_f32_f32 got = r_S_f32_f32_f32_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { double a; } S_f64;
S_f64 c_S_f64(unsigned char *out, int i, S_f64 a0, double x, S_f64 a1, S_f64 a2, S_f64 a3, S_f64 a4, S_f64 a5, S_f64 a6, S_f64 a7, S_f64 a8, S_f64 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f64 r_S_f64(unsigned char *out, int i, S_f64 a0, double x, S_f64 a1, S_f64 a2, S_f64 a3, S_f64 a4, S_f64 a5, S_f64 a6, S_f64 a7, S_f64 a8, S_f64 a9);
void call_S_f64(S_f64 const *v, unsigned char *out) {
    S_f64 got = r_S_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { double a; double b; } S_f64_f64;
S_f64_f64 c_S_f64_f64(unsigned char *out, int i, S_f64_f64 a0, double x, S_f64_f64 a1, S_f64_f64 a2, S_f64_f64 a3, S_f64_f64 a4, S_f64_f64 a5, S_f64_f64 a6, S_f64_f64 a7, S_f64_f64 a8, S_f64_f64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_f64_f64 r_S_f64_f64(unsigned char *out, int i, S_f64_f64 a0, double x, S_f64_f64 a1, S_f64_f64 a2, S_f64_f64 a3, S_f64_f64 a4, S_f64_f64 a5, S_f64_f64 a6, S_f64_f64 a7, S_f64_f64 a8, S_f64_f64 a9);
void call_S_f64_f64(S_f64_f64 const *v, unsigned char *out) {
    S_f64_f64 got = r_S_f64_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { double a; double b; double c; } S_f64_f64_f64;
S_f64_f64_f64 c_S_f64_f64_f64(unsigned char *out, int i, S_f64_f64_f64 a0, double x, S_f64_f64_f64 a1, S_f64_f64_f64 a2, S_f64_f64_f64 a3, S_f64_f64_f64 a4, S_f64_f64_f64 a5, S_f64_f64_f64 a6, S_f64_f64_f64 a7, S_f64_f64_f64 a8, S_f64_f64_f64 a9) {
    memcpy(out + 0, &a0, 24);
    memcpy(out + 24, &a1, 24);
    memcpy(out + 48, &a2, 24);
    memcpy(out + 72, &a3, 24);
    memcpy(out + 96, &a4, 24);
    memcpy(out + 120, &a5, 24);
    memcpy(out + 144, &a6, 24);
    memcpy(out + 168, &a7, 24);
    memcpy(out + 192, &a8, 24);
    memcpy(out + 216, &a9, 24);
    memcpy(out + 264, &i, 4);
    memcpy(out + 268, &x, 8);
    return a9;
}
S_f64_f64_f64 r_S_f64_f64_f64(unsigned char *out, int i, S_f64_f64_f64 a0, double x, S_f64_f64_f64 a1, S_f64_f64_f64 a2, S_f64_f64_f64 a3, S_f64_f64_f64 a4, S_f64_f64_f64 a5, S_f64_f64_f64 a6, S_f64_f64_f64 a7, S_f64_f64_f64 a8, S_f64_f64_f64 a9);
void call_S_f64_f64_f64(S_f64_f64_f64 const *v, unsigned char *out) {
    S_f64_f64_f64 got = r_S_f64_f64_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 240, &got, 24);
}

typedef struct { double a; double b; double c; double d; } S_f64_f64_f64_f64;
S_f64_f64_f64_f64 c_S_f64_f64_f64_f64(unsigned char *out, int i, S_f64_f64_f64_f64 a0, double x, S_f64_f64_f64_f64 a1, S_f64_f64_f64_f64 a2, S_f64_f64_f64_f64 a3, S_f64_f64_f64_f64 a4, S_f64_f64_f64_f64 a5, S_f64_f64_f64_f64 a6, S_f64_f64_f64_f64 a7, S_f64_f64_f64_f64 a8, S_f64_f64_f64_f64 a9) {
    memcpy(out + 0, &a0, 32);
    memcpy(out + 32, &a1, 32);
    memcpy(out + 64, &a2, 32);
    memcpy(out + 96, &a3, 32);
    memcpy(out + 128, &a4, 32);
    memcpy(out + 160, &a5, 32);
    memcpy(out + 192, &a6, 32);
    memcpy(out + 224, &a7, 32);
    memcpy(out + 256, &a8, 32);
    memcpy(out + 288, &a9, 32);
    memcpy(out + 352, &i, 4);
    memcpy(out + 356, &x, 8);
    return a9;
}
S_f64_f64_f64_f64 r_S_f64_f64_f64_f64(unsigned char *out, int i, S_f64_f64_f64_f64 a0, double x, S_f64_f64_f64_f64 a1, S_f64_f64_f64_f64 a2, S_f64_f64_f64_f64 a3, S_f64_f64_f64_f64 a4, S_f64_f64_f64_f64 a5, S_f64_f64_f64_f64 a6, S_f64_f64_f64_f64 a7, S_f64_f64_f64_f64 a8, S_f64_f64_f64_f64 a9);
void call_S_f64_f64_f64_f64(S_f64_f64_f64_f64 const *v, unsigned char *out) {
    S_f64_f64_f64_f64 got = r_S_f64_f64_f64_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef struct { _Float16 a; float b; } S_f16_f32;
S_f16_f32 c_S_f16_f32(unsigned char *out, int i, S_f16_f32 a0, double x, S_f16_f32 a1, S_f16_f32 a2, S_f16_f32 a3, S_f16_f32 a4, S_f16_f32 a5, S_f16_f32 a6, S_f16_f32 a7, S_f16_f32 a8, S_f16_f32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f16_f32 r_S_f16_f32(unsigned char *out, int i, S_f16_f32 a0, double x, S_f16_f32 a1, S_f16_f32 a2, S_f16_f32 a3, S_f16_f32 a4, S_f16_f32 a5, S_f16_f32 a6, S_f16_f32 a7, S_f16_f32 a8, S_f16_f32 a9);
void call_S_f16_f32(S_f16_f32 const *v, unsigned char *out) {
    S_f16_f32 got = r_S_f16_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { float a; _Float16 b; } S_f32_f16;
S_f32_f16 c_S_f32_f16(unsigned char *out, int i, S_f32_f16 a0, double x, S_f32_f16 a1, S_f32_f16 a2, S_f32_f16 a3, S_f32_f16 a4, S_f32_f16 a5, S_f32_f16 a6, S_f32_f16 a7, S_f32_f16 a8, S_f32_f16 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f32_f16 r_S_f32_f16(unsigned char *out, int i, S_f32_f16 a0, double x, S_f32_f16 a1, S_f32_f16 a2, S_f32_f16 a3, S_f32_f16 a4, S_f32_f16 a5, S_f32_f16 a6, S_f32_f16 a7, S_f32_f16 a8, S_f32_f16 a9);
void call_S_f32_f16(S_f32_f16 const *v, unsigned char *out) {
    S_f32_f16 got = r_S_f32_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { _Float16 a; _Float16 b; float c; } S_f16_f16_f32;
S_f16_f16_f32 c_S_f16_f16_f32(unsigned char *out, int i, S_f16_f16_f32 a0, double x, S_f16_f16_f32 a1, S_f16_f16_f32 a2, S_f16_f16_f32 a3, S_f16_f16_f32 a4, S_f16_f16_f32 a5, S_f16_f16_f32 a6, S_f16_f16_f32 a7, S_f16_f16_f32 a8, S_f16_f16_f32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f16_f16_f32 r_S_f16_f16_f32(unsigned char *out, int i, S_f16_f16_f32 a0, double x, S_f16_f16_f32 a1, S_f16_f16_f32 a2, S_f16_f16_f32 a3, S_f16_f16_f32 a4, S_f16_f16_f32 a5, S_f16_f16_f32 a6, S_f16_f16_f32 a7, S_f16_f16_f32 a8, S_f16_f16_f32 a9);
void call_S_f16_f16_f32(S_f16_f16_f32 const *v, unsigned char *out) {
    S_f16_f16_f32 got = r_S_f16_f16_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { _Float16 a; int16_t b; } S_f16_i16;
S_f16_i16 c_S_f16_i16(unsigned char *out, int i, S_f16_i16 a0, double x, S_f16_i16 a1, S_f16_i16 a2, S_f16_i16 a3, S_f16_i16 a4, S_f16_i16 a5, S_f16_i16 a6, S_f16_i16 a7, S_f16_i16 a8, S_f16_i16 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_f16_i16 r_S_f16_i16(unsigned char *out, int i, S_f16_i16 a0, double x, S_f16_i16 a1, S_f16_i16 a2, S_f16_i16 a3, S_f16_i16 a4, S_f16_i16 a5, S_f16_i16 a6, S_f16_i16 a7, S_f16_i16 a8, S_f16_i16 a9);
void call_S_f16_i16(S_f16_i16 const *v, unsigned char *out) {
    S_f16_i16 got = r_S_f16_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { _Float16 a; int32_t b; } S_f16_i32;
S_f16_i32 c_S_f16_i32(unsigned char *out, int i, S_f16_i32 a0, double x, S_f16_i32 a1, S_f16_i32 a2, S_f16_i32 a3, S_f16_i32 a4, S_f16_i32 a5, S_f16_i32 a6, S_f16_i32 a7, S_f16_i32 a8, S_f16_i32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f16_i32 r_S_f16_i32(unsigned char *out, int i, S_f16_i32 a0, double x, S_f16_i32 a1, S_f16_i32 a2, S_f16_i32 a3, S_f16_i32 a4, S_f16_i32 a5, S_f16_i32 a6, S_f16_i32 a7, S_f16_i32 a8, S_f16_i32 a9);
void call_S_f16_i32(S_f16_i32 const *v, unsigned char *out) {
    S_f16_i32 got = r_S_f16_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int8_t a; _Float16 b; } S_i8_f16;
S_i8_f16 c_S_i8_f16(unsigned char *out, int i, S_i8_f16 a0, double x, S_i8_f16 a1, S_i8_f16 a2, S_i8_f16 a3, S_i8_f16 a4, S_i8_f16 a5, S_i8_f16 a6, S_i8_f16 a7, S_i8_f16 a8, S_i8_f16 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
S_i8_f16 r_S_i8_f16(unsigned char *out, int i, S_i8_f16 a0, double x, S_i8_f16 a1, S_i8_f16 a2, S_i8_f16 a3, S_i8_f16 a4, S_i8_f16 a5, S_i8_f16 a6, S_i8_f16 a7, S_i8_f16 a8, S_i8_f16 a9);
void call_S_i8_f16(S_i8_f16 const *v, unsigned char *out) {
    S_i8_f16 got = r_S_i8_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef struct { float a; int32_t b; } S_f32_i32;
S_f32_i32 c_S_f32_i32(unsigned char *out, int i, S_f32_i32 a0, double x, S_f32_i32 a1, S_f32_i32 a2, S_f32_i32 a3, S_f32_i32 a4, S_f32_i32 a5, S_f32_i32 a6, S_f32_i32 a7, S_f32_i32 a8, S_f32_i32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_f32_i32 r_S_f32_i32(unsigned char *out, int i, S_f32_i32 a0, double x, S_f32_i32 a1, S_f32_i32 a2, S_f32_i32 a3, S_f32_i32 a4, S_f32_i32 a5, S_f32_i32 a6, S_f32_i32 a7, S_f32_i32 a8, S_f32_i32 a9);
void call_S_f32_i32(S_f32_i32 const *v, unsigned char *out) {
    S_f32_i32 got = r_S_f32_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int32_t a; float b; } S_i32_f32;
S_i32_f32 c_S_i32_f32(unsigned char *out, int i, S_i32_f32 a0, double x, S_i32_f32 a1, S_i32_f32 a2, S_i32_f32 a3, S_i32_f32 a4, S_i32_f32 a5, S_i32_f32 a6, S_i32_f32 a7, S_i32_f32 a8, S_i32_f32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_i32_f32 r_S_i32_f32(unsigned char *out, int i, S_i32_f32 a0, double x, S_i32_f32 a1, S_i32_f32 a2, S_i32_f32 a3, S_i32_f32 a4, S_i32_f32 a5, S_i32_f32 a6, S_i32_f32 a7, S_i32_f32 a8, S_i32_f32 a9);
void call_S_i32_f32(S_i32_f32 const *v, unsigned char *out) {
    S_i32_f32 got = r_S_i32_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { double a; int64_t b; } S_f64_i64;
S_f64_i64 c_S_f64_i64(unsigned char *out, int i, S_f64_i64 a0, double x, S_f64_i64 a1, S_f64_i64 a2, S_f64_i64 a3, S_f64_i64 a4, S_f64_i64 a5, S_f64_i64 a6, S_f64_i64 a7, S_f64_i64 a8, S_f64_i64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_f64_i64 r_S_f64_i64(unsigned char *out, int i, S_f64_i64 a0, double x, S_f64_i64 a1, S_f64_i64 a2, S_f64_i64 a3, S_f64_i64 a4, S_f64_i64 a5, S_f64_i64 a6, S_f64_i64 a7, S_f64_i64 a8, S_f64_i64 a9);
void call_S_f64_i64(S_f64_i64 const *v, unsigned char *out) {
    S_f64_i64 got = r_S_f64_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { int64_t a; double b; } S_i64_f64;
S_i64_f64 c_S_i64_f64(unsigned char *out, int i, S_i64_f64 a0, double x, S_i64_f64 a1, S_i64_f64 a2, S_i64_f64 a3, S_i64_f64 a4, S_i64_f64 a5, S_i64_f64 a6, S_i64_f64 a7, S_i64_f64 a8, S_i64_f64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_i64_f64 r_S_i64_f64(unsigned char *out, int i, S_i64_f64 a0, double x, S_i64_f64 a1, S_i64_f64 a2, S_i64_f64 a3, S_i64_f64 a4, S_i64_f64 a5, S_i64_f64 a6, S_i64_f64 a7, S_i64_f64 a8, S_i64_f64 a9);
void call_S_i64_f64(S_i64_f64 const *v, unsigned char *out) {
    S_i64_f64 got = r_S_i64_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { double a; float b; } S_f64_f32;
S_f64_f32 c_S_f64_f32(unsigned char *out, int i, S_f64_f32 a0, double x, S_f64_f32 a1, S_f64_f32 a2, S_f64_f32 a3, S_f64_f32 a4, S_f64_f32 a5, S_f64_f32 a6, S_f64_f32 a7, S_f64_f32 a8, S_f64_f32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_f64_f32 r_S_f64_f32(unsigned char *out, int i, S_f64_f32 a0, double x, S_f64_f32 a1, S_f64_f32 a2, S_f64_f32 a3, S_f64_f32 a4, S_f64_f32 a5, S_f64_f32 a6, S_f64_f32 a7, S_f64_f32 a8, S_f64_f32 a9);
void call_S_f64_f32(S_f64_f32 const *v, unsigned char *out) {
    S_f64_f32 got = r_S_f64_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { float a; double b; } S_f32_f64;
S_f32_f64 c_S_f32_f64(unsigned char *out, int i, S_f32_f64 a0, double x, S_f32_f64 a1, S_f32_f64 a2, S_f32_f64 a3, S_f32_f64 a4, S_f32_f64 a5, S_f32_f64 a6, S_f32_f64 a7, S_f32_f64 a8, S_f32_f64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_f32_f64 r_S_f32_f64(unsigned char *out, int i, S_f32_f64 a0, double x, S_f32_f64 a1, S_f32_f64 a2, S_f32_f64 a3, S_f32_f64 a4, S_f32_f64 a5, S_f32_f64 a6, S_f32_f64 a7, S_f32_f64 a8, S_f32_f64 a9);
void call_S_f32_f64(S_f32_f64 const *v, unsigned char *out) {
    S_f32_f64 got = r_S_f32_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { int8_t a; int64_t b; } S_i8_i64;
S_i8_i64 c_S_i8_i64(unsigned char *out, int i, S_i8_i64 a0, double x, S_i8_i64 a1, S_i8_i64 a2, S_i8_i64 a3, S_i8_i64 a4, S_i8_i64 a5, S_i8_i64 a6, S_i8_i64 a7, S_i8_i64 a8, S_i8_i64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_i8_i64 r_S_i8_i64(unsigned char *out, int i, S_i8_i64 a0, double x, S_i8_i64 a1, S_i8_i64 a2, S_i8_i64 a3, S_i8_i64 a4, S_i8_i64 a5, S_i8_i64 a6, S_i8_i64 a7, S_i8_i64 a8, S_i8_i64 a9);
void call_S_i8_i64(S_i8_i64 const *v, unsigned char *out) {
    S_i8_i64 got = r_S_i8_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { int64_t a; int8_t b; } S_i64_i8;
S_i64_i8 c_S_i64_i8(unsigned char *out, int i, S_i64_i8 a0, double x, S_i64_i8 a1, S_i64_i8 a2, S_i64_i8 a3, S_i64_i8 a4, S_i64_i8 a5, S_i64_i8 a6, S_i64_i8 a7, S_i64_i8 a8, S_i64_i8 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_i64_i8 r_S_i64_i8(unsigned char *out, int i, S_i64_i8 a0, double x, S_i64_i8 a1, S_i64_i8 a2, S_i64_i8 a3, S_i64_i8 a4, S_i64_i8 a5, S_i64_i8 a6, S_i64_i8 a7, S_i64_i8 a8, S_i64_i8 a9);
void call_S_i64_i8(S_i64_i8 const *v, unsigned char *out) {
    S_i64_i8 got = r_S_i64_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { int32_t a; int64_t b; int32_t c; } S_i32_i64_i32;
S_i32_i64_i32 c_S_i32_i64_i32(unsigned char *out, int i, S_i32_i64_i32 a0, double x, S_i32_i64_i32 a1, S_i32_i64_i32 a2, S_i32_i64_i32 a3, S_i32_i64_i32 a4, S_i32_i64_i32 a5, S_i32_i64_i32 a6, S_i32_i64_i32 a7, S_i32_i64_i32 a8, S_i32_i64_i32 a9) {
    memcpy(out + 0, &a0, 24);
    memcpy(out + 24, &a1, 24);
    memcpy(out + 48, &a2, 24);
    memcpy(out + 72, &a3, 24);
    memcpy(out + 96, &a4, 24);
    memcpy(out + 120, &a5, 24);
    memcpy(out + 144, &a6, 24);
    memcpy(out + 168, &a7, 24);
    memcpy(out + 192, &a8, 24);
    memcpy(out + 216, &a9, 24);
    memcpy(out + 264, &i, 4);
    memcpy(out + 268, &x, 8);
    return a9;
}
S_i32_i64_i32 r_S_i32_i64_i32(unsigned char *out, int i, S_i32_i64_i32 a0, double x, S_i32_i64_i32 a1, S_i32_i64_i32 a2, S_i32_i64_i32 a3, S_i32_i64_i32 a4, S_i32_i64_i32 a5, S_i32_i64_i32 a6, S_i32_i64_i32 a7, S_i32_i64_i32 a8, S_i32_i64_i32 a9);
void call_S_i32_i64_i32(S_i32_i64_i32 const *v, unsigned char *out) {
    S_i32_i64_i32 got = r_S_i32_i64_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 240, &got, 24);
}

typedef struct { int8_t a; __int128 b; } S_i8_i128;
S_i8_i128 c_S_i8_i128(unsigned char *out, int i, S_i8_i128 a0, double x, S_i8_i128 a1, S_i8_i128 a2, S_i8_i128 a3, S_i8_i128 a4, S_i8_i128 a5, S_i8_i128 a6, S_i8_i128 a7, S_i8_i128 a8, S_i8_i128 a9) {
    memcpy(out + 0, &a0, 32);
    memcpy(out + 32, &a1, 32);
    memcpy(out + 64, &a2, 32);
    memcpy(out + 96, &a3, 32);
    memcpy(out + 128, &a4, 32);
    memcpy(out + 160, &a5, 32);
    memcpy(out + 192, &a6, 32);
    memcpy(out + 224, &a7, 32);
    memcpy(out + 256, &a8, 32);
    memcpy(out + 288, &a9, 32);
    memcpy(out + 352, &i, 4);
    memcpy(out + 356, &x, 8);
    return a9;
}
S_i8_i128 r_S_i8_i128(unsigned char *out, int i, S_i8_i128 a0, double x, S_i8_i128 a1, S_i8_i128 a2, S_i8_i128 a3, S_i8_i128 a4, S_i8_i128 a5, S_i8_i128 a6, S_i8_i128 a7, S_i8_i128 a8, S_i8_i128 a9);
void call_S_i8_i128(S_i8_i128 const *v, unsigned char *out) {
    S_i8_i128 got = r_S_i8_i128(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef struct { __int128 a; } S_i128;
S_i128 c_S_i128(unsigned char *out, int i, S_i128 a0, double x, S_i128 a1, S_i128 a2, S_i128 a3, S_i128 a4, S_i128 a5, S_i128 a6, S_i128 a7, S_i128 a8, S_i128 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_i128 r_S_i128(unsigned char *out, int i, S_i128 a0, double x, S_i128 a1, S_i128 a2, S_i128 a3, S_i128 a4, S_i128 a5, S_i128 a6, S_i128 a7, S_i128 a8, S_i128 a9);
void call_S_i128(S_i128 const *v, unsigned char *out) {
    S_i128 got = r_S_i128(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { _Bool a; float b; } S_bool_f32;
S_bool_f32 c_S_bool_f32(unsigned char *out, int i, S_bool_f32 a0, double x, S_bool_f32 a1, S_bool_f32 a2, S_bool_f32 a3, S_bool_f32 a4, S_bool_f32 a5, S_bool_f32 a6, S_bool_f32 a7, S_bool_f32 a8, S_bool_f32 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
S_bool_f32 r_S_bool_f32(unsigned char *out, int i, S_bool_f32 a0, double x, S_bool_f32 a1, S_bool_f32 a2, S_bool_f32 a3, S_bool_f32 a4, S_bool_f32 a5, S_bool_f32 a6, S_bool_f32 a7, S_bool_f32 a8, S_bool_f32 a9);
void call_S_bool_f32(S_bool_f32 const *v, unsigned char *out) {
    S_bool_f32 got = r_S_bool_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef struct { int8_t a[3]; } S_i8x3;
S_i8x3 c_S_i8x3(unsigned char *out, int i, S_i8x3 a0, double x, S_i8x3 a1, S_i8x3 a2, S_i8x3 a3, S_i8x3 a4, S_i8x3 a5, S_i8x3 a6, S_i8x3 a7, S_i8x3 a8, S_i8x3 a9) {
    memcpy(out + 0, &a0, 3);
    memcpy(out + 3, &a1, 3);
    memcpy(out + 6, &a2, 3);
    memcpy(out + 9, &a3, 3);
    memcpy(out + 12, &a4, 3);
    memcpy(out + 15, &a5, 3);
    memcpy(out + 18, &a6, 3);
    memcpy(out + 21, &a7, 3);
    memcpy(out + 24, &a8, 3);
    memcpy(out + 27, &a9, 3);
    memcpy(out + 33, &i, 4);
    memcpy(out + 37, &x, 8);
    return a9;
}
S_i8x3 r_S_i8x3(unsigned char *out, int i, S_i8x3 a0, double x, S_i8x3 a1, S_i8x3 a2, S_i8x3 a3, S_i8x3 a4, S_i8x3 a5, S_i8x3 a6, S_i8x3 a7, S_i8x3 a8, S_i8x3 a9);
void call_S_i8x3(S_i8x3 const *v, unsigned char *out) {
    S_i8x3 got = r_S_i8x3(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 30, &got, 3);
}

typedef struct { int8_t a[17]; } S_i8x17;
S_i8x17 c_S_i8x17(unsigned char *out, int i, S_i8x17 a0, double x, S_i8x17 a1, S_i8x17 a2, S_i8x17 a3, S_i8x17 a4, S_i8x17 a5, S_i8x17 a6, S_i8x17 a7, S_i8x17 a8, S_i8x17 a9) {
    memcpy(out + 0, &a0, 17);
    memcpy(out + 17, &a1, 17);
    memcpy(out + 34, &a2, 17);
    memcpy(out + 51, &a3, 17);
    memcpy(out + 68, &a4, 17);
    memcpy(out + 85, &a5, 17);
    memcpy(out + 102, &a6, 17);
    memcpy(out + 119, &a7, 17);
    memcpy(out + 136, &a8, 17);
    memcpy(out + 153, &a9, 17);
    memcpy(out + 187, &i, 4);
    memcpy(out + 191, &x, 8);
    return a9;
}
S_i8x17 r_S_i8x17(unsigned char *out, int i, S_i8x17 a0, double x, S_i8x17 a1, S_i8x17 a2, S_i8x17 a3, S_i8x17 a4, S_i8x17 a5, S_i8x17 a6, S_i8x17 a7, S_i8x17 a8, S_i8x17 a9);
void call_S_i8x17(S_i8x17 const *v, unsigned char *out) {
    S_i8x17 got = r_S_i8x17(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 170, &got, 17);
}

typedef struct { _Float16 a[3]; } S_f16x3;
S_f16x3 c_S_f16x3(unsigned char *out, int i, S_f16x3 a0, double x, S_f16x3 a1, S_f16x3 a2, S_f16x3 a3, S_f16x3 a4, S_f16x3 a5, S_f16x3 a6, S_f16x3 a7, S_f16x3 a8, S_f16x3 a9) {
    memcpy(out + 0, &a0, 6);
    memcpy(out + 6, &a1, 6);
    memcpy(out + 12, &a2, 6);
    memcpy(out + 18, &a3, 6);
    memcpy(out + 24, &a4, 6);
    memcpy(out + 30, &a5, 6);
    memcpy(out + 36, &a6, 6);
    memcpy(out + 42, &a7, 6);
    memcpy(out + 48, &a8, 6);
    memcpy(out + 54, &a9, 6);
    memcpy(out + 66, &i, 4);
    memcpy(out + 70, &x, 8);
    return a9;
}
S_f16x3 r_S_f16x3(unsigned char *out, int i, S_f16x3 a0, double x, S_f16x3 a1, S_f16x3 a2, S_f16x3 a3, S_f16x3 a4, S_f16x3 a5, S_f16x3 a6, S_f16x3 a7, S_f16x3 a8, S_f16x3 a9);
void call_S_f16x3(S_f16x3 const *v, unsigned char *out) {
    S_f16x3 got = r_S_f16x3(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 60, &got, 6);
}

typedef struct { _Float16 a[5]; } S_f16x5;
S_f16x5 c_S_f16x5(unsigned char *out, int i, S_f16x5 a0, double x, S_f16x5 a1, S_f16x5 a2, S_f16x5 a3, S_f16x5 a4, S_f16x5 a5, S_f16x5 a6, S_f16x5 a7, S_f16x5 a8, S_f16x5 a9) {
    memcpy(out + 0, &a0, 10);
    memcpy(out + 10, &a1, 10);
    memcpy(out + 20, &a2, 10);
    memcpy(out + 30, &a3, 10);
    memcpy(out + 40, &a4, 10);
    memcpy(out + 50, &a5, 10);
    memcpy(out + 60, &a6, 10);
    memcpy(out + 70, &a7, 10);
    memcpy(out + 80, &a8, 10);
    memcpy(out + 90, &a9, 10);
    memcpy(out + 110, &i, 4);
    memcpy(out + 114, &x, 8);
    return a9;
}
S_f16x5 r_S_f16x5(unsigned char *out, int i, S_f16x5 a0, double x, S_f16x5 a1, S_f16x5 a2, S_f16x5 a3, S_f16x5 a4, S_f16x5 a5, S_f16x5 a6, S_f16x5 a7, S_f16x5 a8, S_f16x5 a9);
void call_S_f16x5(S_f16x5 const *v, unsigned char *out) {
    S_f16x5 got = r_S_f16x5(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 100, &got, 10);
}

typedef struct { _Float16 a[8]; } S_f16x8;
S_f16x8 c_S_f16x8(unsigned char *out, int i, S_f16x8 a0, double x, S_f16x8 a1, S_f16x8 a2, S_f16x8 a3, S_f16x8 a4, S_f16x8 a5, S_f16x8 a6, S_f16x8 a7, S_f16x8 a8, S_f16x8 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
S_f16x8 r_S_f16x8(unsigned char *out, int i, S_f16x8 a0, double x, S_f16x8 a1, S_f16x8 a2, S_f16x8 a3, S_f16x8 a4, S_f16x8 a5, S_f16x8 a6, S_f16x8 a7, S_f16x8 a8, S_f16x8 a9);
void call_S_f16x8(S_f16x8 const *v, unsigned char *out) {
    S_f16x8 got = r_S_f16x8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { _Float16 a[9]; } S_f16x9;
S_f16x9 c_S_f16x9(unsigned char *out, int i, S_f16x9 a0, double x, S_f16x9 a1, S_f16x9 a2, S_f16x9 a3, S_f16x9 a4, S_f16x9 a5, S_f16x9 a6, S_f16x9 a7, S_f16x9 a8, S_f16x9 a9) {
    memcpy(out + 0, &a0, 18);
    memcpy(out + 18, &a1, 18);
    memcpy(out + 36, &a2, 18);
    memcpy(out + 54, &a3, 18);
    memcpy(out + 72, &a4, 18);
    memcpy(out + 90, &a5, 18);
    memcpy(out + 108, &a6, 18);
    memcpy(out + 126, &a7, 18);
    memcpy(out + 144, &a8, 18);
    memcpy(out + 162, &a9, 18);
    memcpy(out + 198, &i, 4);
    memcpy(out + 202, &x, 8);
    return a9;
}
S_f16x9 r_S_f16x9(unsigned char *out, int i, S_f16x9 a0, double x, S_f16x9 a1, S_f16x9 a2, S_f16x9 a3, S_f16x9 a4, S_f16x9 a5, S_f16x9 a6, S_f16x9 a7, S_f16x9 a8, S_f16x9 a9);
void call_S_f16x9(S_f16x9 const *v, unsigned char *out) {
    S_f16x9 got = r_S_f16x9(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 180, &got, 18);
}

typedef struct { float a[3]; } S_f32x3;
S_f32x3 c_S_f32x3(unsigned char *out, int i, S_f32x3 a0, double x, S_f32x3 a1, S_f32x3 a2, S_f32x3 a3, S_f32x3 a4, S_f32x3 a5, S_f32x3 a6, S_f32x3 a7, S_f32x3 a8, S_f32x3 a9) {
    memcpy(out + 0, &a0, 12);
    memcpy(out + 12, &a1, 12);
    memcpy(out + 24, &a2, 12);
    memcpy(out + 36, &a3, 12);
    memcpy(out + 48, &a4, 12);
    memcpy(out + 60, &a5, 12);
    memcpy(out + 72, &a6, 12);
    memcpy(out + 84, &a7, 12);
    memcpy(out + 96, &a8, 12);
    memcpy(out + 108, &a9, 12);
    memcpy(out + 132, &i, 4);
    memcpy(out + 136, &x, 8);
    return a9;
}
S_f32x3 r_S_f32x3(unsigned char *out, int i, S_f32x3 a0, double x, S_f32x3 a1, S_f32x3 a2, S_f32x3 a3, S_f32x3 a4, S_f32x3 a5, S_f32x3 a6, S_f32x3 a7, S_f32x3 a8, S_f32x3 a9);
void call_S_f32x3(S_f32x3 const *v, unsigned char *out) {
    S_f32x3 got = r_S_f32x3(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 120, &got, 12);
}

typedef struct { float a[5]; } S_f32x5;
S_f32x5 c_S_f32x5(unsigned char *out, int i, S_f32x5 a0, double x, S_f32x5 a1, S_f32x5 a2, S_f32x5 a3, S_f32x5 a4, S_f32x5 a5, S_f32x5 a6, S_f32x5 a7, S_f32x5 a8, S_f32x5 a9) {
    memcpy(out + 0, &a0, 20);
    memcpy(out + 20, &a1, 20);
    memcpy(out + 40, &a2, 20);
    memcpy(out + 60, &a3, 20);
    memcpy(out + 80, &a4, 20);
    memcpy(out + 100, &a5, 20);
    memcpy(out + 120, &a6, 20);
    memcpy(out + 140, &a7, 20);
    memcpy(out + 160, &a8, 20);
    memcpy(out + 180, &a9, 20);
    memcpy(out + 220, &i, 4);
    memcpy(out + 224, &x, 8);
    return a9;
}
S_f32x5 r_S_f32x5(unsigned char *out, int i, S_f32x5 a0, double x, S_f32x5 a1, S_f32x5 a2, S_f32x5 a3, S_f32x5 a4, S_f32x5 a5, S_f32x5 a6, S_f32x5 a7, S_f32x5 a8, S_f32x5 a9);
void call_S_f32x5(S_f32x5 const *v, unsigned char *out) {
    S_f32x5 got = r_S_f32x5(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 200, &got, 20);
}

typedef struct { double a[3]; } S_f64x3;
S_f64x3 c_S_f64x3(unsigned char *out, int i, S_f64x3 a0, double x, S_f64x3 a1, S_f64x3 a2, S_f64x3 a3, S_f64x3 a4, S_f64x3 a5, S_f64x3 a6, S_f64x3 a7, S_f64x3 a8, S_f64x3 a9) {
    memcpy(out + 0, &a0, 24);
    memcpy(out + 24, &a1, 24);
    memcpy(out + 48, &a2, 24);
    memcpy(out + 72, &a3, 24);
    memcpy(out + 96, &a4, 24);
    memcpy(out + 120, &a5, 24);
    memcpy(out + 144, &a6, 24);
    memcpy(out + 168, &a7, 24);
    memcpy(out + 192, &a8, 24);
    memcpy(out + 216, &a9, 24);
    memcpy(out + 264, &i, 4);
    memcpy(out + 268, &x, 8);
    return a9;
}
S_f64x3 r_S_f64x3(unsigned char *out, int i, S_f64x3 a0, double x, S_f64x3 a1, S_f64x3 a2, S_f64x3 a3, S_f64x3 a4, S_f64x3 a5, S_f64x3 a6, S_f64x3 a7, S_f64x3 a8, S_f64x3 a9);
void call_S_f64x3(S_f64x3 const *v, unsigned char *out) {
    S_f64x3 got = r_S_f64x3(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 240, &got, 24);
}

typedef struct { int64_t a[4]; } S_i64x4;
S_i64x4 c_S_i64x4(unsigned char *out, int i, S_i64x4 a0, double x, S_i64x4 a1, S_i64x4 a2, S_i64x4 a3, S_i64x4 a4, S_i64x4 a5, S_i64x4 a6, S_i64x4 a7, S_i64x4 a8, S_i64x4 a9) {
    memcpy(out + 0, &a0, 32);
    memcpy(out + 32, &a1, 32);
    memcpy(out + 64, &a2, 32);
    memcpy(out + 96, &a3, 32);
    memcpy(out + 128, &a4, 32);
    memcpy(out + 160, &a5, 32);
    memcpy(out + 192, &a6, 32);
    memcpy(out + 224, &a7, 32);
    memcpy(out + 256, &a8, 32);
    memcpy(out + 288, &a9, 32);
    memcpy(out + 352, &i, 4);
    memcpy(out + 356, &x, 8);
    return a9;
}
S_i64x4 r_S_i64x4(unsigned char *out, int i, S_i64x4 a0, double x, S_i64x4 a1, S_i64x4 a2, S_i64x4 a3, S_i64x4 a4, S_i64x4 a5, S_i64x4 a6, S_i64x4 a7, S_i64x4 a8, S_i64x4 a9);
void call_S_i64x4(S_i64x4 const *v, unsigned char *out) {
    S_i64x4 got = r_S_i64x4(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef union { float a; int32_t b; } U_f32_i32;
U_f32_i32 c_U_f32_i32(unsigned char *out, int i, U_f32_i32 a0, double x, U_f32_i32 a1, U_f32_i32 a2, U_f32_i32 a3, U_f32_i32 a4, U_f32_i32 a5, U_f32_i32 a6, U_f32_i32 a7, U_f32_i32 a8, U_f32_i32 a9) {
    memcpy(out + 0, &a0, 4);
    memcpy(out + 4, &a1, 4);
    memcpy(out + 8, &a2, 4);
    memcpy(out + 12, &a3, 4);
    memcpy(out + 16, &a4, 4);
    memcpy(out + 20, &a5, 4);
    memcpy(out + 24, &a6, 4);
    memcpy(out + 28, &a7, 4);
    memcpy(out + 32, &a8, 4);
    memcpy(out + 36, &a9, 4);
    memcpy(out + 44, &i, 4);
    memcpy(out + 48, &x, 8);
    return a9;
}
U_f32_i32 r_U_f32_i32(unsigned char *out, int i, U_f32_i32 a0, double x, U_f32_i32 a1, U_f32_i32 a2, U_f32_i32 a3, U_f32_i32 a4, U_f32_i32 a5, U_f32_i32 a6, U_f32_i32 a7, U_f32_i32 a8, U_f32_i32 a9);
void call_U_f32_i32(U_f32_i32 const *v, unsigned char *out) {
    U_f32_i32 got = r_U_f32_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef union { double a; _Float16 b[4]; } U_f64_f16x4;
U_f64_f16x4 c_U_f64_f16x4(unsigned char *out, int i, U_f64_f16x4 a0, double x, U_f64_f16x4 a1, U_f64_f16x4 a2, U_f64_f16x4 a3, U_f64_f16x4 a4, U_f64_f16x4 a5, U_f64_f16x4 a6, U_f64_f16x4 a7, U_f64_f16x4 a8, U_f64_f16x4 a9) {
    memcpy(out + 0, &a0, 8);
    memcpy(out + 8, &a1, 8);
    memcpy(out + 16, &a2, 8);
    memcpy(out + 24, &a3, 8);
    memcpy(out + 32, &a4, 8);
    memcpy(out + 40, &a5, 8);
    memcpy(out + 48, &a6, 8);
    memcpy(out + 56, &a7, 8);
    memcpy(out + 64, &a8, 8);
    memcpy(out + 72, &a9, 8);
    memcpy(out + 88, &i, 4);
    memcpy(out + 92, &x, 8);
    return a9;
}
U_f64_f16x4 r_U_f64_f16x4(unsigned char *out, int i, U_f64_f16x4 a0, double x, U_f64_f16x4 a1, U_f64_f16x4 a2, U_f64_f16x4 a3, U_f64_f16x4 a4, U_f64_f16x4 a5, U_f64_f16x4 a6, U_f64_f16x4 a7, U_f64_f16x4 a8, U_f64_f16x4 a9);
void call_U_f64_f16x4(U_f64_f16x4 const *v, unsigned char *out) {
    U_f64_f16x4 got = r_U_f64_f16x4(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef int8_t V16_i8 __attribute__((vector_size(16)));
V16_i8 c_V16_i8(unsigned char *out, int i, V16_i8 a0, double x, V16_i8 a1, V16_i8 a2, V16_i8 a3, V16_i8 a4, V16_i8 a5, V16_i8 a6, V16_i8 a7, V16_i8 a8, V16_i8 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V16_i8 r_V16_i8(unsigned char *out, int i, V16_i8 a0, double x, V16_i8 a1, V16_i8 a2, V16_i8 a3, V16_i8 a4, V16_i8 a5, V16_i8 a6, V16_i8 a7, V16_i8 a8, V16_i8 a9);
void call_V16_i8(V16_i8 const *v, unsigned char *out) {
    V16_i8 got = r_V16_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef int16_t V8_i16 __attribute__((vector_size(16)));
V8_i16 c_V8_i16(unsigned char *out, int i, V8_i16 a0, double x, V8_i16 a1, V8_i16 a2, V8_i16 a3, V8_i16 a4, V8_i16 a5, V8_i16 a6, V8_i16 a7, V8_i16 a8, V8_i16 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V8_i16 r_V8_i16(unsigned char *out, int i, V8_i16 a0, double x, V8_i16 a1, V8_i16 a2, V8_i16 a3, V8_i16 a4, V8_i16 a5, V8_i16 a6, V8_i16 a7, V8_i16 a8, V8_i16 a9);
void call_V8_i16(V8_i16 const *v, unsigned char *out) {
    V8_i16 got = r_V8_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef int32_t V4_i32 __attribute__((vector_size(16)));
V4_i32 c_V4_i32(unsigned char *out, int i, V4_i32 a0, double x, V4_i32 a1, V4_i32 a2, V4_i32 a3, V4_i32 a4, V4_i32 a5, V4_i32 a6, V4_i32 a7, V4_i32 a8, V4_i32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V4_i32 r_V4_i32(unsigned char *out, int i, V4_i32 a0, double x, V4_i32 a1, V4_i32 a2, V4_i32 a3, V4_i32 a4, V4_i32 a5, V4_i32 a6, V4_i32 a7, V4_i32 a8, V4_i32 a9);
void call_V4_i32(V4_i32 const *v, unsigned char *out) {
    V4_i32 got = r_V4_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef int64_t V2_i64 __attribute__((vector_size(16)));
V2_i64 c_V2_i64(unsigned char *out, int i, V2_i64 a0, double x, V2_i64 a1, V2_i64 a2, V2_i64 a3, V2_i64 a4, V2_i64 a5, V2_i64 a6, V2_i64 a7, V2_i64 a8, V2_i64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V2_i64 r_V2_i64(unsigned char *out, int i, V2_i64 a0, double x, V2_i64 a1, V2_i64 a2, V2_i64 a3, V2_i64 a4, V2_i64 a5, V2_i64 a6, V2_i64 a7, V2_i64 a8, V2_i64 a9);
void call_V2_i64(V2_i64 const *v, unsigned char *out) {
    V2_i64 got = r_V2_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef _Float16 V8_f16 __attribute__((vector_size(16)));
V8_f16 c_V8_f16(unsigned char *out, int i, V8_f16 a0, double x, V8_f16 a1, V8_f16 a2, V8_f16 a3, V8_f16 a4, V8_f16 a5, V8_f16 a6, V8_f16 a7, V8_f16 a8, V8_f16 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V8_f16 r_V8_f16(unsigned char *out, int i, V8_f16 a0, double x, V8_f16 a1, V8_f16 a2, V8_f16 a3, V8_f16 a4, V8_f16 a5, V8_f16 a6, V8_f16 a7, V8_f16 a8, V8_f16 a9);
void call_V8_f16(V8_f16 const *v, unsigned char *out) {
    V8_f16 got = r_V8_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef float V4_f32 __attribute__((vector_size(16)));
V4_f32 c_V4_f32(unsigned char *out, int i, V4_f32 a0, double x, V4_f32 a1, V4_f32 a2, V4_f32 a3, V4_f32 a4, V4_f32 a5, V4_f32 a6, V4_f32 a7, V4_f32 a8, V4_f32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V4_f32 r_V4_f32(unsigned char *out, int i, V4_f32 a0, double x, V4_f32 a1, V4_f32 a2, V4_f32 a3, V4_f32 a4, V4_f32 a5, V4_f32 a6, V4_f32 a7, V4_f32 a8, V4_f32 a9);
void call_V4_f32(V4_f32 const *v, unsigned char *out) {
    V4_f32 got = r_V4_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef double V2_f64 __attribute__((vector_size(16)));
V2_f64 c_V2_f64(unsigned char *out, int i, V2_f64 a0, double x, V2_f64 a1, V2_f64 a2, V2_f64 a3, V2_f64 a4, V2_f64 a5, V2_f64 a6, V2_f64 a7, V2_f64 a8, V2_f64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
V2_f64 r_V2_f64(unsigned char *out, int i, V2_f64 a0, double x, V2_f64 a1, V2_f64 a2, V2_f64 a3, V2_f64 a4, V2_f64 a5, V2_f64 a6, V2_f64 a7, V2_f64 a8, V2_f64 a9);
void call_V2_f64(V2_f64 const *v, unsigned char *out) {
    V2_f64 got = r_V2_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V16_i8 v; } W_V16_i8;
W_V16_i8 c_W_V16_i8(unsigned char *out, int i, W_V16_i8 a0, double x, W_V16_i8 a1, W_V16_i8 a2, W_V16_i8 a3, W_V16_i8 a4, W_V16_i8 a5, W_V16_i8 a6, W_V16_i8 a7, W_V16_i8 a8, W_V16_i8 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V16_i8 r_W_V16_i8(unsigned char *out, int i, W_V16_i8 a0, double x, W_V16_i8 a1, W_V16_i8 a2, W_V16_i8 a3, W_V16_i8 a4, W_V16_i8 a5, W_V16_i8 a6, W_V16_i8 a7, W_V16_i8 a8, W_V16_i8 a9);
void call_W_V16_i8(W_V16_i8 const *v, unsigned char *out) {
    W_V16_i8 got = r_W_V16_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V8_i16 v; } W_V8_i16;
W_V8_i16 c_W_V8_i16(unsigned char *out, int i, W_V8_i16 a0, double x, W_V8_i16 a1, W_V8_i16 a2, W_V8_i16 a3, W_V8_i16 a4, W_V8_i16 a5, W_V8_i16 a6, W_V8_i16 a7, W_V8_i16 a8, W_V8_i16 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V8_i16 r_W_V8_i16(unsigned char *out, int i, W_V8_i16 a0, double x, W_V8_i16 a1, W_V8_i16 a2, W_V8_i16 a3, W_V8_i16 a4, W_V8_i16 a5, W_V8_i16 a6, W_V8_i16 a7, W_V8_i16 a8, W_V8_i16 a9);
void call_W_V8_i16(W_V8_i16 const *v, unsigned char *out) {
    W_V8_i16 got = r_W_V8_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V4_i32 v; } W_V4_i32;
W_V4_i32 c_W_V4_i32(unsigned char *out, int i, W_V4_i32 a0, double x, W_V4_i32 a1, W_V4_i32 a2, W_V4_i32 a3, W_V4_i32 a4, W_V4_i32 a5, W_V4_i32 a6, W_V4_i32 a7, W_V4_i32 a8, W_V4_i32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V4_i32 r_W_V4_i32(unsigned char *out, int i, W_V4_i32 a0, double x, W_V4_i32 a1, W_V4_i32 a2, W_V4_i32 a3, W_V4_i32 a4, W_V4_i32 a5, W_V4_i32 a6, W_V4_i32 a7, W_V4_i32 a8, W_V4_i32 a9);
void call_W_V4_i32(W_V4_i32 const *v, unsigned char *out) {
    W_V4_i32 got = r_W_V4_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V2_i64 v; } W_V2_i64;
W_V2_i64 c_W_V2_i64(unsigned char *out, int i, W_V2_i64 a0, double x, W_V2_i64 a1, W_V2_i64 a2, W_V2_i64 a3, W_V2_i64 a4, W_V2_i64 a5, W_V2_i64 a6, W_V2_i64 a7, W_V2_i64 a8, W_V2_i64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V2_i64 r_W_V2_i64(unsigned char *out, int i, W_V2_i64 a0, double x, W_V2_i64 a1, W_V2_i64 a2, W_V2_i64 a3, W_V2_i64 a4, W_V2_i64 a5, W_V2_i64 a6, W_V2_i64 a7, W_V2_i64 a8, W_V2_i64 a9);
void call_W_V2_i64(W_V2_i64 const *v, unsigned char *out) {
    W_V2_i64 got = r_W_V2_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V8_f16 v; } W_V8_f16;
W_V8_f16 c_W_V8_f16(unsigned char *out, int i, W_V8_f16 a0, double x, W_V8_f16 a1, W_V8_f16 a2, W_V8_f16 a3, W_V8_f16 a4, W_V8_f16 a5, W_V8_f16 a6, W_V8_f16 a7, W_V8_f16 a8, W_V8_f16 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V8_f16 r_W_V8_f16(unsigned char *out, int i, W_V8_f16 a0, double x, W_V8_f16 a1, W_V8_f16 a2, W_V8_f16 a3, W_V8_f16 a4, W_V8_f16 a5, W_V8_f16 a6, W_V8_f16 a7, W_V8_f16 a8, W_V8_f16 a9);
void call_W_V8_f16(W_V8_f16 const *v, unsigned char *out) {
    W_V8_f16 got = r_W_V8_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V4_f32 v; } W_V4_f32;
W_V4_f32 c_W_V4_f32(unsigned char *out, int i, W_V4_f32 a0, double x, W_V4_f32 a1, W_V4_f32 a2, W_V4_f32 a3, W_V4_f32 a4, W_V4_f32 a5, W_V4_f32 a6, W_V4_f32 a7, W_V4_f32 a8, W_V4_f32 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V4_f32 r_W_V4_f32(unsigned char *out, int i, W_V4_f32 a0, double x, W_V4_f32 a1, W_V4_f32 a2, W_V4_f32 a3, W_V4_f32 a4, W_V4_f32 a5, W_V4_f32 a6, W_V4_f32 a7, W_V4_f32 a8, W_V4_f32 a9);
void call_W_V4_f32(W_V4_f32 const *v, unsigned char *out) {
    W_V4_f32 got = r_W_V4_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

typedef struct { V2_f64 v; } W_V2_f64;
W_V2_f64 c_W_V2_f64(unsigned char *out, int i, W_V2_f64 a0, double x, W_V2_f64 a1, W_V2_f64 a2, W_V2_f64 a3, W_V2_f64 a4, W_V2_f64 a5, W_V2_f64 a6, W_V2_f64 a7, W_V2_f64 a8, W_V2_f64 a9) {
    memcpy(out + 0, &a0, 16);
    memcpy(out + 16, &a1, 16);
    memcpy(out + 32, &a2, 16);
    memcpy(out + 48, &a3, 16);
    memcpy(out + 64, &a4, 16);
    memcpy(out + 80, &a5, 16);
    memcpy(out + 96, &a6, 16);
    memcpy(out + 112, &a7, 16);
    memcpy(out + 128, &a8, 16);
    memcpy(out + 144, &a9, 16);
    memcpy(out + 176, &i, 4);
    memcpy(out + 180, &x, 8);
    return a9;
}
W_V2_f64 r_W_V2_f64(unsigned char *out, int i, W_V2_f64 a0, double x, W_V2_f64 a1, W_V2_f64 a2, W_V2_f64 a3, W_V2_f64 a4, W_V2_f64 a5, W_V2_f64 a6, W_V2_f64 a7, W_V2_f64 a8, W_V2_f64 a9);
void call_W_V2_f64(W_V2_f64 const *v, unsigned char *out) {
    W_V2_f64 got = r_W_V2_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 160, &got, 16);
}

void c_variadic(unsigned char *out, int n, ...) {
    va_list ap;
    va_start(ap, n);
    for (int k = 0; k < n; k++) {
        int a = va_arg(ap, int);
        double b = va_arg(ap, double);
        int64_t c = va_arg(ap, int64_t);
        memcpy(out + 24 * k, &a, 4);
        memcpy(out + 24 * k + 8, &b, 8);
        memcpy(out + 24 * k + 16, &c, 8);
    }
    va_end(ap);
}
