// clause: 5.2.4.2.2
// expect: run
// gcc: yes
// 5.2.4.2.2 (C23): the smallest subnormal and the largest normal values,
// and whether the types are IEC 60559.
#include <float.h>
int main(void) {
  if (FLT_TRUE_MIN != 1.40129846432481707092e-45F) return __LINE__;
  if (DBL_TRUE_MIN != 4.9406564584124654e-324) return __LINE__;
  if (FLT_NORM_MAX != FLT_MAX || DBL_NORM_MAX != DBL_MAX) return __LINE__;
  if (FLT_HAS_SUBNORM != 1 || DBL_HAS_SUBNORM != 1) return __LINE__;
  return 0;
}
