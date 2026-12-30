// clause: 6.5.8
// expect: run
// gcc: yes
// 6.5.8: the result is int 0 or 1; operands undergo the usual arithmetic
// conversions; pointers into the same array compare by position; a NaN
// compares false.
int main(void) {
  if (!(1 < 2) || (2 < 1) || !(2 <= 2) || !(3 > 2) || !(3 >= 3) || (1 > 1)) return __LINE__;
  if (sizeof(1 < 2) != sizeof(int) || (1 < 2) + (2 < 3) != 2) return __LINE__;
  if (-1 < 0u) return __LINE__;                              // unsigned comparison
  int a[4]; int *p = a, *q = a + 3, *end = a + 4;
  if (!(p < q) || !(q <= end) || !(end > p) || (q >= end)) return __LINE__;
  double nan = 0.0 / (volatile double){ 0.0 };
  if (nan < 1 || nan > 1 || nan <= 1 || nan >= 1 || nan == nan || !(nan != nan)) return __LINE__;
  if ((1 < 2) < 3 != 1 || (3 > 2 > 1) != 0) return __LINE__;
  return 0;
}
