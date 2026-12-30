// clause: 6.5.7
// expect: run
// gcc: yes
// 6.5.7: the result has the promoted type of the left operand; left shift
// multiplies by a power of two; right shift of a nonnegative value divides.
#include <limits.h>
int main(void) {
  if ((1 << 4) != 16 || (0xFF >> 4) != 0xF || (1u << 31) != 2147483648u) return __LINE__;
  if (sizeof(1 << 1L) != sizeof(int) || sizeof(1L << 1) != sizeof(long)) return __LINE__;
  unsigned char c = 0x81;
  if ((c << 1) != 0x102 || sizeof(c << 1) != sizeof(int)) return __LINE__;
  if ((-16 >> 2) != -4) return __LINE__;                     // implementation-defined: arithmetic
  if ((1ull << 40) != 1099511627776ull || (-1u >> 28) != 15) return __LINE__;
  int sh = 3;
  if ((5 << sh) != 40 || (40 >> sh) != 5) return __LINE__;
  return 0;
}
