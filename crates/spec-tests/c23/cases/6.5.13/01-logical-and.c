// clause: 6.5.13
// expect: run
// gcc: yes
// 6.5.13: && gives int 1 if both are nonzero, else 0; the second operand
// is evaluated only if the first is nonzero, after a sequence point.
int n;
int bump(void) { n++; return 1; }
int main(void) {
  if ((1 && 2) != 1 || (1 && 0) != 0 || (0 && 1) != 0 || (5 && 0.5) != 1) return __LINE__;
  if (sizeof(1 && 1) != sizeof(int)) return __LINE__;
  if (0 && bump()) return __LINE__;
  if (n != 0) return __LINE__;
  if (!(1 && bump()) || n != 1) return __LINE__;
  int *p = 0;
  if (p && *p) return __LINE__;            // the guard keeps *p from being evaluated
  return 0;
}
