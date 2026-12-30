// clause: 6.8.4.1
// expect: run
// gcc: yes
// 6.8.4.1: if (expr) s1 else s2; the expression is scalar and compares
// unequal to 0 for true; an else belongs to the nearest if.
int main(void) {
  int r = 0;
  if (5) r += 1;
  if (0) r += 100; else r += 2;
  if (0.5) r += 4;
  int *p = &r, *q = 0;
  if (p) r += 8;
  if (q) r += 1000;
  if (-1) r += 16;
  if (r != 31) return __LINE__;
  r = 0;
  if (1)
    if (0) r = 1;
    else r = 2;                   // this else goes with if (0)
  if (r != 2) return __LINE__;
  if (r == 1) r = 5; else if (r == 2) r = 6; else r = 7;
  return r == 6 ? 0 : __LINE__;
}
