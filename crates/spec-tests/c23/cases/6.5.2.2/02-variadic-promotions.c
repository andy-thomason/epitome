// clause: 6.5.2.2
// expect: run
// gcc: yes
// 6.5.2.2: the default argument promotions apply to the variable part: a
// char or short passes as int, a float as double.
#include <stdarg.h>
static int check(int n, ...) {
  va_list ap; va_start(ap, n);
  int c = va_arg(ap, int);
  int s = va_arg(ap, int);
  double f = va_arg(ap, double);
  long l = va_arg(ap, long);
  va_end(ap);
  return n == 4 && c == 'x' && s == -2 && f == 1.5 && l == 1234567890123L;
}
int main(void) {
  char c = 'x'; short s = -2; float f = 1.5f;
  return check(4, c, s, f, 1234567890123L) ? 0 : __LINE__;
}
