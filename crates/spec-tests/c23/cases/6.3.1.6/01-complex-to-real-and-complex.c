// clause: 6.3.1.6
// expect: run
// gcc: yes
// 6.3.1.6: converting a complex to a real discards the imaginary part;
// converting between complex types converts both parts.
#include <complex.h>
int main(void) {
  double complex z = 3.5 + 4.5 * I;
  double d = z;
  if (d != 3.5) return __LINE__;
  float complex f = z;
  if (crealf(f) != 3.5f || cimagf(f) != 4.5f) return __LINE__;
  int i = z;
  if (i != 3) return __LINE__;
  return 0;
}
