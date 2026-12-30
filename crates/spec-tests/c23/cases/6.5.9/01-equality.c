// clause: 6.5.9
// expect: run
// gcc: yes
// 6.5.9: ==, != give int 0 or 1; pointers are equal if they point to the
// same object (or both null); a function pointer equals the same function;
// 0.0 == -0.0; a NaN is not equal to anything, itself included.
int f(void) { return 0; }
int main(void) {
  int x, y; int *p = &x, *q = &x, *r = &y;
  if (p != q || p == r || !(p == &x) || p == 0 || !(0 == (int *)0)) return __LINE__;
  if ((void *)p != (void *)&x || (char *)p != (char *)&x) return __LINE__;
  if (f != &f || (int (*)(void))f != f) return __LINE__;
  if (0.0 != -0.0 || 1 == 2 || 1 != 1 || sizeof(1 == 1) != sizeof(int)) return __LINE__;
  volatile double zero = 0.0; double nan = zero / zero;
  if (nan == nan || !(nan != nan) || nan == 0) return __LINE__;
  if ('a' != 97 || 3u != 3 || -1 == 0xFFFFFFFFu == 0) return __LINE__;
  return 0;
}
