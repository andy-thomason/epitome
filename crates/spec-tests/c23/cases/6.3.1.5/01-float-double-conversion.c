// clause: 6.3.1.5
// expect: run
// gcc: yes
// 6.3.1.5: a promotion keeps the value; a demotion rounds (Annex F).
#include <math.h>
int main(void) {
  float f = 0.1f;
  double d = f;
  if (d == 0.1) return __LINE__;                 // 0.1f is not 0.1
  if ((float)d != f) return __LINE__;
  if ((float)0.1 != 0.1f) return __LINE__;
  if ((float)1e300 != INFINITY) return __LINE__;
  if ((double)3.5f != 3.5) return __LINE__;
  return 0;
}
