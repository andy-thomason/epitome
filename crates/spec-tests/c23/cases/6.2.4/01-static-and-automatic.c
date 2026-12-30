// clause: 6.2.4
// expect: run
// gcc: yes
// 6.2.4: static storage duration: initialised once, keeps its value;
// automatic: a new object each time the block is entered.
int next(void) { static int n = 10; return n++; }
int fresh(void) { int n = 10; return n++; }
int main(void) {
  if (next() != 10 || next() != 11 || next() != 12) return __LINE__;
  if (fresh() != 10 || fresh() != 10) return __LINE__;
  static int zero;                  // zero-initialised
  static int *np; static double d;
  if (zero != 0 || np != 0 || d != 0.0) return __LINE__;
  int *p1, *p2;
  for (int i = 0; i < 2; i++) { int local = i; if (i == 0) p1 = &local; else p2 = &local; }
  return 0;
}
