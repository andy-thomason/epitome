// clause: 6.2.6.2
// expect: run
// gcc: yes
// 6.2.6.2: unsigned types have no padding here; arithmetic is modulo 2^N.
#include <limits.h>
int main(void) {
  if (UINT_MAX + 1u != 0u || 0u - 1u != UINT_MAX) return __LINE__;
  if ((unsigned char)(250 + 10) != 4) return __LINE__;
  if (ULLONG_MAX + 2ull != 1ull) return __LINE__;
  if (sizeof(unsigned) * CHAR_BIT != 32) return __LINE__;
  return 0;
}
