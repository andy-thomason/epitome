// clause: 6.5.14
// expect: run
// gcc: yes
// 6.5.14: || gives int 1 if either is nonzero, else 0; the second operand
// is evaluated only if the first is zero.
int n;
int bump(void) { n++; return 0; }
int main(void) {
  if ((0 || 2) != 1 || (0 || 0) != 0 || (1 || 0) != 1 || (0.0 || 0.5) != 1) return __LINE__;
  if (sizeof(0 || 1) != sizeof(int)) return __LINE__;
  if (!(1 || bump()) || n != 0) return __LINE__;
  if ((0 || bump()) != 0 || n != 1) return __LINE__;
  int *p = 0; int x = 3;
  if (!(p || &x)) return __LINE__;
  return 0;
}
