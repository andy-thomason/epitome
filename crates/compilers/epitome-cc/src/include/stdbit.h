/* <stdbit.h> of C23 (7.18): bit utilities. Used where the system has no such header. */
#ifndef _EPITOME_STDBIT_H
#define _EPITOME_STDBIT_H

#define __STDC_VERSION_STDBIT_H__ 202311L

#define __STDC_ENDIAN_LITTLE__ 1234
#define __STDC_ENDIAN_BIG__ 4321
#define __STDC_ENDIAN_NATIVE__ __STDC_ENDIAN_LITTLE__

/* The functions of one type: S names it (uc us ui ul ull) and T is the type. */
#define _STDBIT_FUNCTIONS(T, S) \
static inline unsigned int stdc_leading_zeros_##S(T v) { \
  unsigned int n = 0; \
  for (T m = (T)((T)1 << (sizeof(T) * 8 - 1)); m != 0 && (v & m) == 0; m = (T)(m >> 1)) n++; \
  return n; } \
static inline unsigned int stdc_leading_ones_##S(T v) { return stdc_leading_zeros_##S((T)~v); } \
static inline unsigned int stdc_trailing_zeros_##S(T v) { \
  unsigned int n = 0; \
  if (v == 0) return (unsigned int)(sizeof(T) * 8); \
  while ((v & 1) == 0) { v = (T)(v >> 1); n++; } \
  return n; } \
static inline unsigned int stdc_trailing_ones_##S(T v) { return stdc_trailing_zeros_##S((T)~v); } \
static inline unsigned int stdc_first_leading_zero_##S(T v) { \
  unsigned int n = stdc_leading_ones_##S(v); \
  return n == sizeof(T) * 8 ? 0 : n + 1; } \
static inline unsigned int stdc_first_leading_one_##S(T v) { \
  unsigned int n = stdc_leading_zeros_##S(v); \
  return n == sizeof(T) * 8 ? 0 : n + 1; } \
static inline unsigned int stdc_first_trailing_zero_##S(T v) { \
  unsigned int n = stdc_trailing_ones_##S(v); \
  return n == sizeof(T) * 8 ? 0 : n + 1; } \
static inline unsigned int stdc_first_trailing_one_##S(T v) { \
  unsigned int n = stdc_trailing_zeros_##S(v); \
  return n == sizeof(T) * 8 ? 0 : n + 1; } \
static inline unsigned int stdc_count_ones_##S(T v) { \
  unsigned int n = 0; \
  for (; v != 0; v = (T)(v & (T)(v - 1))) n++; \
  return n; } \
static inline unsigned int stdc_count_zeros_##S(T v) { return (unsigned int)(sizeof(T) * 8) - stdc_count_ones_##S(v); } \
static inline _Bool stdc_has_single_bit_##S(T v) { return v != 0 && (v & (T)(v - 1)) == 0; } \
static inline unsigned int stdc_bit_width_##S(T v) { return (unsigned int)(sizeof(T) * 8) - stdc_leading_zeros_##S(v); } \
static inline T stdc_bit_floor_##S(T v) { return v == 0 ? (T)0 : (T)((T)1 << (stdc_bit_width_##S(v) - 1)); } \
static inline T stdc_bit_ceil_##S(T v) { \
  if (v <= 1) return (T)1; \
  return (T)((T)1 << stdc_bit_width_##S((T)(v - 1))); }
_STDBIT_FUNCTIONS(unsigned char, uc)
_STDBIT_FUNCTIONS(unsigned short, us)
_STDBIT_FUNCTIONS(unsigned int, ui)
_STDBIT_FUNCTIONS(unsigned long, ul)
_STDBIT_FUNCTIONS(unsigned long long, ull)
#undef _STDBIT_FUNCTIONS

/* The type-generic forms, for an argument of an unsigned type other than bool and char. */
#define _STDBIT_GENERIC(name, x) _Generic((x), \
  unsigned char: name##_uc, unsigned short: name##_us, unsigned int: name##_ui, \
  unsigned long: name##_ul, unsigned long long: name##_ull)(x)

#define stdc_leading_zeros(x) _STDBIT_GENERIC(stdc_leading_zeros, (x))
#define stdc_leading_ones(x) _STDBIT_GENERIC(stdc_leading_ones, (x))
#define stdc_trailing_zeros(x) _STDBIT_GENERIC(stdc_trailing_zeros, (x))
#define stdc_trailing_ones(x) _STDBIT_GENERIC(stdc_trailing_ones, (x))
#define stdc_first_leading_zero(x) _STDBIT_GENERIC(stdc_first_leading_zero, (x))
#define stdc_first_leading_one(x) _STDBIT_GENERIC(stdc_first_leading_one, (x))
#define stdc_first_trailing_zero(x) _STDBIT_GENERIC(stdc_first_trailing_zero, (x))
#define stdc_first_trailing_one(x) _STDBIT_GENERIC(stdc_first_trailing_one, (x))
#define stdc_count_zeros(x) _STDBIT_GENERIC(stdc_count_zeros, (x))
#define stdc_count_ones(x) _STDBIT_GENERIC(stdc_count_ones, (x))
#define stdc_has_single_bit(x) _STDBIT_GENERIC(stdc_has_single_bit, (x))
#define stdc_bit_width(x) _STDBIT_GENERIC(stdc_bit_width, (x))
#define stdc_bit_floor(x) _STDBIT_GENERIC(stdc_bit_floor, (x))
#define stdc_bit_ceil(x) _STDBIT_GENERIC(stdc_bit_ceil, (x))

#endif
