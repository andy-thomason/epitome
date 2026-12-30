// clause: 6.4.6
// expect: run
// gcc: yes
// 6.4.6: the operators and punctuators, including ... and (C23) ::.
#include <stdarg.h>
int sum(int n, ...) { va_list ap; va_start(ap, n); int s = 0; while (n--) s += va_arg(ap, int); va_end(ap); return s; }
struct P { int x; } pt = { 2 }, *pp = &pt;
int main(void) {
  int a = 6, b = 3;
  a += b; a -= b; a *= b; a /= b; a %= 5; a <<= 2; a >>= 1; a &= 7; a |= 8; a ^= 1;
  if (a != 11) return __LINE__;
  if (!((a > b) && (a >= b) && (b < a) && (b <= a) && (a != b) && !(a == b))) return __LINE__;
  if (pp->x != 2 || (*pp).x != 2 || ((a ? 1 : 2) != 1)) return __LINE__;
  if (sum(3, 1, 2, 3) != 6) return __LINE__;
  [[maybe_unused]] int unused;
  return (a++, --b, a + b) == 14 ? 0 : __LINE__;
}
