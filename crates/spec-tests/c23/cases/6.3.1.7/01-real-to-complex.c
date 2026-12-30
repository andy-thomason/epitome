// clause: 6.3.1.7
// expect: run
// gcc: yes
// 6.3.1.7: a real converts to complex with a zero imaginary part.
#include <complex.h>
int main(void) {
  double complex z = 3.0;
  if (creal(z) != 3.0 || cimag(z) != 0.0) return __LINE__;
  float complex w = 2;
  if (crealf(w) != 2.0f || cimagf(w) != 0.0f) return __LINE__;
  return 0;
}
