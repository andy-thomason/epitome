// clause: 5.2.4.2.1
// expect: run
// gcc: yes
// 5.2.4.2.1: <limits.h>: the minimum magnitudes, and the values on this
// (x86-64, two's complement) target.
#include <limits.h>
int main(void) {
  if (CHAR_BIT != 8) return __LINE__;
  if (SCHAR_MIN != -128 || SCHAR_MAX != 127 || UCHAR_MAX != 255) return __LINE__;
  if (SHRT_MIN != -32768 || SHRT_MAX != 32767 || USHRT_MAX != 65535) return __LINE__;
  if (INT_MIN != -2147483647 - 1 || INT_MAX != 2147483647 || UINT_MAX != 4294967295u) return __LINE__;
  if (LONG_MAX != 9223372036854775807L || LONG_MIN != -LONG_MAX - 1) return __LINE__;
  if (LLONG_MAX != 9223372036854775807LL || ULLONG_MAX != 18446744073709551615ULL) return __LINE__;
  if (CHAR_MIN != -128 || CHAR_MAX != 127) return __LINE__;  // plain char is signed here
  if (MB_LEN_MAX < 1) return __LINE__;
  return 0;
}
