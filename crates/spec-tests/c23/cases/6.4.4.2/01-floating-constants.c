// clause: 6.4.4.2
// expect: run
// gcc: yes
// 6.4.4.2: decimal, exponent and hexadecimal floating constants; the
// suffix f is float and l is long double, none is double.
int main(void) {
  if (1.5 != 3.0 / 2 || .5 != 0.5 || 5. != 5.0 || 1e3 != 1000.0 || 1E-2 != 0.01 || 2.5e+1 != 25.0) return __LINE__;
  if (0x1p4 != 16.0 || 0x1.8p1 != 3.0 || 0x.8p0 != 0.5 || 0xAp-1 != 5.0) return __LINE__;
  if (sizeof(1.0f) != 4 || sizeof(1.0) != 8 || sizeof(1.0L) != 16 || sizeof(1.0F) != 4 || sizeof(1.0l) != 16) return __LINE__;
  if (0.1f == 0.1 || (float)0.1 != 0.1f) return __LINE__;
  return 0;
}
