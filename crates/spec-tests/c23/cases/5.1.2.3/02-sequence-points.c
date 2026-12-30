// clause: 5.1.2.3
// expect: run
// gcc: yes
// 5.1.2.3 and 6.5: sequence points after the first operand of &&, ||, ?:
// and the comma operator, and before a function is called.
int n;
int bump(void) { return ++n; }
int add3(int a, int b, int c) { return a * 100 + b * 10 + c; }
int main(void) {
  int i = 0;
  if (!(0 && bump())) {}
  if (n != 0) return __LINE__;
  if (!(1 || bump())) return __LINE__;
  if (n != 0) return __LINE__;
  if (!(bump() && bump())) return __LINE__;
  if (n != 2) return __LINE__;
  int r = (i = 5, i + 1);
  if (r != 6) return __LINE__;
  n = 0;
  r = n ? bump() : bump() + 10;
  if (r != 11 || n != 1) return __LINE__;
  // All arguments are evaluated before the call, in some order.
  n = 0;
  r = add3(bump() * 0 + 1, 2, 3);
  if (r != 123) return __LINE__;
  return 0;
}
