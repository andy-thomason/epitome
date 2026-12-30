// clause: 6.2.5
// expect: run
// gcc: yes
// 6.2.5: the real floating types: float is a subset of double, which is a
// subset of long double, in their sizes.
int main(void) {
  if (sizeof(float) != 4 || sizeof(double) != 8) return __LINE__;
  if (sizeof(long double) < sizeof(double)) return __LINE__;
  float f = 0.5f; double d = f; long double l = d;
  if (d != 0.5 || l != 0.5L) return __LINE__;
  return 0;
}
