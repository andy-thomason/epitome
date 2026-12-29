// Written by gen_abi.py: change that, not this.
#include <stdarg.h>
#include <stdint.h>
#include <string.h>

typedef int8_t V8_i8 __attribute__((vector_size(8)));
V8_i8 c_V8_i8(unsigned char *out, int i, V8_i8 a0, double x, V8_i8 a1, V8_i8 a2, V8_i8 a3, V8_i8 a4, V8_i8 a5, V8_i8 a6, V8_i8 a7, V8_i8 a8, V8_i8 a9) {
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
V8_i8 r_V8_i8(unsigned char *out, int i, V8_i8 a0, double x, V8_i8 a1, V8_i8 a2, V8_i8 a3, V8_i8 a4, V8_i8 a5, V8_i8 a6, V8_i8 a7, V8_i8 a8, V8_i8 a9);
void call_V8_i8(V8_i8 const *v, unsigned char *out) {
    V8_i8 got = r_V8_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef int16_t V4_i16 __attribute__((vector_size(8)));
V4_i16 c_V4_i16(unsigned char *out, int i, V4_i16 a0, double x, V4_i16 a1, V4_i16 a2, V4_i16 a3, V4_i16 a4, V4_i16 a5, V4_i16 a6, V4_i16 a7, V4_i16 a8, V4_i16 a9) {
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
V4_i16 r_V4_i16(unsigned char *out, int i, V4_i16 a0, double x, V4_i16 a1, V4_i16 a2, V4_i16 a3, V4_i16 a4, V4_i16 a5, V4_i16 a6, V4_i16 a7, V4_i16 a8, V4_i16 a9);
void call_V4_i16(V4_i16 const *v, unsigned char *out) {
    V4_i16 got = r_V4_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef int32_t V2_i32 __attribute__((vector_size(8)));
V2_i32 c_V2_i32(unsigned char *out, int i, V2_i32 a0, double x, V2_i32 a1, V2_i32 a2, V2_i32 a3, V2_i32 a4, V2_i32 a5, V2_i32 a6, V2_i32 a7, V2_i32 a8, V2_i32 a9) {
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
V2_i32 r_V2_i32(unsigned char *out, int i, V2_i32 a0, double x, V2_i32 a1, V2_i32 a2, V2_i32 a3, V2_i32 a4, V2_i32 a5, V2_i32 a6, V2_i32 a7, V2_i32 a8, V2_i32 a9);
void call_V2_i32(V2_i32 const *v, unsigned char *out) {
    V2_i32 got = r_V2_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef _Float16 V4_f16 __attribute__((vector_size(8)));
V4_f16 c_V4_f16(unsigned char *out, int i, V4_f16 a0, double x, V4_f16 a1, V4_f16 a2, V4_f16 a3, V4_f16 a4, V4_f16 a5, V4_f16 a6, V4_f16 a7, V4_f16 a8, V4_f16 a9) {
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
V4_f16 r_V4_f16(unsigned char *out, int i, V4_f16 a0, double x, V4_f16 a1, V4_f16 a2, V4_f16 a3, V4_f16 a4, V4_f16 a5, V4_f16 a6, V4_f16 a7, V4_f16 a8, V4_f16 a9);
void call_V4_f16(V4_f16 const *v, unsigned char *out) {
    V4_f16 got = r_V4_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

typedef float V2_f32 __attribute__((vector_size(8)));
V2_f32 c_V2_f32(unsigned char *out, int i, V2_f32 a0, double x, V2_f32 a1, V2_f32 a2, V2_f32 a3, V2_f32 a4, V2_f32 a5, V2_f32 a6, V2_f32 a7, V2_f32 a8, V2_f32 a9) {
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
V2_f32 r_V2_f32(unsigned char *out, int i, V2_f32 a0, double x, V2_f32 a1, V2_f32 a2, V2_f32 a3, V2_f32 a4, V2_f32 a5, V2_f32 a6, V2_f32 a7, V2_f32 a8, V2_f32 a9);
void call_V2_f32(V2_f32 const *v, unsigned char *out) {
    V2_f32 got = r_V2_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 80, &got, 8);
}

