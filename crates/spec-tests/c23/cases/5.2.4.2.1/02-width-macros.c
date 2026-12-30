// clause: 5.2.4.2.1
// expect: run
// gcc: no: gcc 13's <limits.h> does not define the C23 *_WIDTH macros
// 5.2.4.2.1 (C23): the *_WIDTH macros give the number of value and sign
// bits, and BITINT_MAXWIDTH is at least ULLONG_WIDTH.
#include <limits.h>
int main(void) {
  if (BOOL_WIDTH != 1 || CHAR_WIDTH != 8 || SCHAR_WIDTH != 8 || UCHAR_WIDTH != 8) return __LINE__;
  if (SHRT_WIDTH != 16 || USHRT_WIDTH != 16 || INT_WIDTH != 32 || UINT_WIDTH != 32) return __LINE__;
  if (LONG_WIDTH != 64 || ULONG_WIDTH != 64 || LLONG_WIDTH != 64 || ULLONG_WIDTH != 64) return __LINE__;
  if (BITINT_MAXWIDTH < ULLONG_WIDTH) return __LINE__;
  return 0;
}
