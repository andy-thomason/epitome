// clause: 6.2.5
// expect: run
// gcc: yes
// 6.2.5: the complex types have the same representation as an array of two
// of the corresponding real type.
#include <complex.h>
int main(void) {
  if (sizeof(float _Complex) != 2 * sizeof(float)) return __LINE__;
  if (sizeof(double _Complex) != 2 * sizeof(double)) return __LINE__;
  double complex z = 3.0 + 4.0 * I;
  if (creal(z) != 3.0 || cimag(z) != 4.0) return __LINE__;
  return 0;
}
