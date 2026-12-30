// clause: 6.3.1.8
// expect: run
// gcc: yes
// 6.3.1.8: the conversions apply to the operands of arithmetic, relational,
// equality and conditional operators.
int main(void) {
  unsigned u = 3; int i = -4;
  if (i + u != 4294967295u) return __LINE__;     // -4 + 3 as unsigned
  if (i / 2 != -2 || i % 3 != -1) return __LINE__;
  if ((u > i) != 0) return __LINE__;             // i converted to unsigned: big
  long long ll = (1 ? -1 : 0u);                  // int and unsigned: unsigned
  if (ll != 4294967295LL) return __LINE__;
  double d = 7 / 2;                              // integer division first
  if (d != 3.0) return __LINE__;
  if (7 / 2.0 != 3.5) return __LINE__;
  return 0;
}
