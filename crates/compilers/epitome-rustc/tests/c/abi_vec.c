// Written by gen_abi.py: change that, not this.
#include <stdarg.h>
#include <stdint.h>
#include <string.h>

typedef int8_t V4_i8 __attribute__((vector_size(4)));
V4_i8 c_V4_i8(unsigned char *out, int i, V4_i8 a0, double x, V4_i8 a1, V4_i8 a2, V4_i8 a3, V4_i8 a4, V4_i8 a5, V4_i8 a6, V4_i8 a7, V4_i8 a8, V4_i8 a9) {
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
V4_i8 r_V4_i8(unsigned char *out, int i, V4_i8 a0, double x, V4_i8 a1, V4_i8 a2, V4_i8 a3, V4_i8 a4, V4_i8 a5, V4_i8 a6, V4_i8 a7, V4_i8 a8, V4_i8 a9);
void call_V4_i8(V4_i8 const *v, unsigned char *out) {
    V4_i8 got = r_V4_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef int16_t V2_i16 __attribute__((vector_size(4)));
V2_i16 c_V2_i16(unsigned char *out, int i, V2_i16 a0, double x, V2_i16 a1, V2_i16 a2, V2_i16 a3, V2_i16 a4, V2_i16 a5, V2_i16 a6, V2_i16 a7, V2_i16 a8, V2_i16 a9) {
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
V2_i16 r_V2_i16(unsigned char *out, int i, V2_i16 a0, double x, V2_i16 a1, V2_i16 a2, V2_i16 a3, V2_i16 a4, V2_i16 a5, V2_i16 a6, V2_i16 a7, V2_i16 a8, V2_i16 a9);
void call_V2_i16(V2_i16 const *v, unsigned char *out) {
    V2_i16 got = r_V2_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

typedef _Float16 V2_f16 __attribute__((vector_size(4)));
V2_f16 c_V2_f16(unsigned char *out, int i, V2_f16 a0, double x, V2_f16 a1, V2_f16 a2, V2_f16 a3, V2_f16 a4, V2_f16 a5, V2_f16 a6, V2_f16 a7, V2_f16 a8, V2_f16 a9) {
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
V2_f16 r_V2_f16(unsigned char *out, int i, V2_f16 a0, double x, V2_f16 a1, V2_f16 a2, V2_f16 a3, V2_f16 a4, V2_f16 a5, V2_f16 a6, V2_f16 a7, V2_f16 a8, V2_f16 a9);
void call_V2_f16(V2_f16 const *v, unsigned char *out) {
    V2_f16 got = r_V2_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 40, &got, 4);
}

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

typedef int8_t V32_i8 __attribute__((vector_size(32)));
V32_i8 c_V32_i8(unsigned char *out, int i, V32_i8 a0, double x, V32_i8 a1, V32_i8 a2, V32_i8 a3, V32_i8 a4, V32_i8 a5, V32_i8 a6, V32_i8 a7, V32_i8 a8, V32_i8 a9) {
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
V32_i8 r_V32_i8(unsigned char *out, int i, V32_i8 a0, double x, V32_i8 a1, V32_i8 a2, V32_i8 a3, V32_i8 a4, V32_i8 a5, V32_i8 a6, V32_i8 a7, V32_i8 a8, V32_i8 a9);
void call_V32_i8(V32_i8 const *v, unsigned char *out) {
    V32_i8 got = r_V32_i8(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef int16_t V16_i16 __attribute__((vector_size(32)));
V16_i16 c_V16_i16(unsigned char *out, int i, V16_i16 a0, double x, V16_i16 a1, V16_i16 a2, V16_i16 a3, V16_i16 a4, V16_i16 a5, V16_i16 a6, V16_i16 a7, V16_i16 a8, V16_i16 a9) {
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
V16_i16 r_V16_i16(unsigned char *out, int i, V16_i16 a0, double x, V16_i16 a1, V16_i16 a2, V16_i16 a3, V16_i16 a4, V16_i16 a5, V16_i16 a6, V16_i16 a7, V16_i16 a8, V16_i16 a9);
void call_V16_i16(V16_i16 const *v, unsigned char *out) {
    V16_i16 got = r_V16_i16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef int32_t V8_i32 __attribute__((vector_size(32)));
V8_i32 c_V8_i32(unsigned char *out, int i, V8_i32 a0, double x, V8_i32 a1, V8_i32 a2, V8_i32 a3, V8_i32 a4, V8_i32 a5, V8_i32 a6, V8_i32 a7, V8_i32 a8, V8_i32 a9) {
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
V8_i32 r_V8_i32(unsigned char *out, int i, V8_i32 a0, double x, V8_i32 a1, V8_i32 a2, V8_i32 a3, V8_i32 a4, V8_i32 a5, V8_i32 a6, V8_i32 a7, V8_i32 a8, V8_i32 a9);
void call_V8_i32(V8_i32 const *v, unsigned char *out) {
    V8_i32 got = r_V8_i32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef int64_t V4_i64 __attribute__((vector_size(32)));
V4_i64 c_V4_i64(unsigned char *out, int i, V4_i64 a0, double x, V4_i64 a1, V4_i64 a2, V4_i64 a3, V4_i64 a4, V4_i64 a5, V4_i64 a6, V4_i64 a7, V4_i64 a8, V4_i64 a9) {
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
V4_i64 r_V4_i64(unsigned char *out, int i, V4_i64 a0, double x, V4_i64 a1, V4_i64 a2, V4_i64 a3, V4_i64 a4, V4_i64 a5, V4_i64 a6, V4_i64 a7, V4_i64 a8, V4_i64 a9);
void call_V4_i64(V4_i64 const *v, unsigned char *out) {
    V4_i64 got = r_V4_i64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef _Float16 V16_f16 __attribute__((vector_size(32)));
V16_f16 c_V16_f16(unsigned char *out, int i, V16_f16 a0, double x, V16_f16 a1, V16_f16 a2, V16_f16 a3, V16_f16 a4, V16_f16 a5, V16_f16 a6, V16_f16 a7, V16_f16 a8, V16_f16 a9) {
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
V16_f16 r_V16_f16(unsigned char *out, int i, V16_f16 a0, double x, V16_f16 a1, V16_f16 a2, V16_f16 a3, V16_f16 a4, V16_f16 a5, V16_f16 a6, V16_f16 a7, V16_f16 a8, V16_f16 a9);
void call_V16_f16(V16_f16 const *v, unsigned char *out) {
    V16_f16 got = r_V16_f16(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef float V8_f32 __attribute__((vector_size(32)));
V8_f32 c_V8_f32(unsigned char *out, int i, V8_f32 a0, double x, V8_f32 a1, V8_f32 a2, V8_f32 a3, V8_f32 a4, V8_f32 a5, V8_f32 a6, V8_f32 a7, V8_f32 a8, V8_f32 a9) {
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
V8_f32 r_V8_f32(unsigned char *out, int i, V8_f32 a0, double x, V8_f32 a1, V8_f32 a2, V8_f32 a3, V8_f32 a4, V8_f32 a5, V8_f32 a6, V8_f32 a7, V8_f32 a8, V8_f32 a9);
void call_V8_f32(V8_f32 const *v, unsigned char *out) {
    V8_f32 got = r_V8_f32(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

typedef double V4_f64 __attribute__((vector_size(32)));
V4_f64 c_V4_f64(unsigned char *out, int i, V4_f64 a0, double x, V4_f64 a1, V4_f64 a2, V4_f64 a3, V4_f64 a4, V4_f64 a5, V4_f64 a6, V4_f64 a7, V4_f64 a8, V4_f64 a9) {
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
V4_f64 r_V4_f64(unsigned char *out, int i, V4_f64 a0, double x, V4_f64 a1, V4_f64 a2, V4_f64 a3, V4_f64 a4, V4_f64 a5, V4_f64 a6, V4_f64 a7, V4_f64 a8, V4_f64 a9);
void call_V4_f64(V4_f64 const *v, unsigned char *out) {
    V4_f64 got = r_V4_f64(out, 3, v[0], 1.5, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
    memcpy(out + 320, &got, 32);
}

