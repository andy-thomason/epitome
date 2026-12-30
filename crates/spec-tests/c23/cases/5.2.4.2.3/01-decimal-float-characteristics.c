// clause: 5.2.4.2.3
// expect: run
// gcc: yes
// 5.2.4.2.3: <float.h>: the characteristics of the decimal floating types.
#include <float.h>
int main(void) {
  if (DEC32_MANT_DIG != 7 || DEC64_MANT_DIG != 16 || DEC128_MANT_DIG != 34) return __LINE__;
  if (DEC32_MAX_EXP != 97 || DEC64_MAX_EXP != 385 || DEC128_MAX_EXP != 6145) return __LINE__;
  if (DEC32_MIN_EXP != -94 || DEC64_MIN_EXP != -382 || DEC128_MIN_EXP != -6142) return __LINE__;
  return 0;
}
