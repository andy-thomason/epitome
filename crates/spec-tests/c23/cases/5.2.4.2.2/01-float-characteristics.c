// clause: 5.2.4.2.2
// expect: run
// gcc: yes
// 5.2.4.2.2: <float.h>: radix, precision, and the IEC 60559 values.
#include <float.h>
int main(void) {
  if (FLT_RADIX != 2) return __LINE__;
  if (FLT_MANT_DIG != 24 || DBL_MANT_DIG != 53) return __LINE__;
  if (FLT_DIG < 6 || DBL_DIG < 10 || FLT_DIG != 6 || DBL_DIG != 15) return __LINE__;
  if (FLT_MAX_EXP != 128 || FLT_MIN_EXP != -125 || DBL_MAX_EXP != 1024 || DBL_MIN_EXP != -1021) return __LINE__;
  if (FLT_EPSILON != 1.19209289550781250000e-07F) return __LINE__;
  if (DBL_EPSILON != 2.2204460492503131e-16) return __LINE__;
  if (FLT_MAX != 3.40282346638528859812e+38F) return __LINE__;
  if (DBL_MAX != 1.7976931348623157e+308) return __LINE__;
  if (FLT_MIN != 1.17549435082228750797e-38F || DBL_MIN != 2.2250738585072014e-308) return __LINE__;
  if (FLT_DECIMAL_DIG != 9 || DBL_DECIMAL_DIG != 17) return __LINE__;
  if (FLT_EVAL_METHOD != 0) return __LINE__;
  return 0;
}
