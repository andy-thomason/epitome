// clause: 6.2.6.2
// expect: run
// gcc: yes
// 6.2.6.2 (C23): signed integers are two's complement.
#include <limits.h>
int main(void) {
  if (-1 != ~0) return __LINE__;
  if (INT_MIN != -INT_MAX - 1) return __LINE__;
  if ((unsigned)-1 != UINT_MAX) return __LINE__;
  if ((-1 & 0xFF) != 0xFF) return __LINE__;
  signed char c = -128;
  if ((unsigned char)c != 128) return __LINE__;
  if ((long long)(-1) >> 1 != -1) return __LINE__;   // arithmetic shift on this target
  return 0;
}
