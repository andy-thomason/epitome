// clause: 6.3.1.3
// expect: run
// gcc: yes
// 6.3.1.3: converting to an unsigned type reduces modulo 2^N; to a signed
// type that cannot hold the value is implementation-defined (wraps here).
#include <limits.h>
int main(void) {
  if ((unsigned char)300 != 44 || (unsigned char)-1 != 255) return __LINE__;
  if ((unsigned)-1 != UINT_MAX || (unsigned)-5 != UINT_MAX - 4) return __LINE__;
  if ((unsigned short)70000 != 4464) return __LINE__;
  if ((unsigned long long)-1 != ULLONG_MAX) return __LINE__;
  if ((signed char)200 != -56 || (int)3000000000u != -1294967296) return __LINE__;
  if ((short)65535 != -1) return __LINE__;
  return 0;
}
