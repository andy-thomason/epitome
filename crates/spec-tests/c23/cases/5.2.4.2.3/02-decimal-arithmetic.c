// clause: 5.2.4.2.3
// expect: run
// gcc: yes
// 5.2.4.2.3 and 6.2.5: the decimal floating types represent 0.1 exactly.
int main(void) {
  _Decimal64 a = 0.1dd, b = 0.2dd, c = 0.3dd;
  if (a + b != c) return __LINE__;
  _Decimal32 d = 1.5df;
  if (d * 2 != 3.0df) return __LINE__;
  return 0;
}
