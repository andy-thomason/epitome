// clause: 6.5.3.3
// expect: run
// gcc: yes
// 6.5.3.3: + and - promote the operand; ~ complements the bits of the
// promoted operand; ! gives int 0 or 1.
#include <limits.h>
int main(void) {
  unsigned char c = 5;
  if (+c != 5 || -c != -5 || sizeof(-c) != sizeof(int) || sizeof(+c) != sizeof(int)) return __LINE__;
  if (-1u != UINT_MAX || -(unsigned)1 != UINT_MAX || -0.0 != 0.0) return __LINE__;
  if (~0 != -1 || ~0u != UINT_MAX || ~(unsigned char)0 != -1) return __LINE__;
  if (~5 != -6 || ~(long)0 != -1L) return __LINE__;
  if (!5 != 0 || !0 != 1 || !0.0 != 1 || !(char *)0 != 1 || sizeof(!5) != sizeof(int)) return __LINE__;
  if (!!7 != 1) return __LINE__;
  return 0;
}
