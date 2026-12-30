// clause: 6.5.3.4
// expect: run
// gcc: yes
// 6.5.3.4: for a variable length array the operand is evaluated, and the
// size is that at run time.
int main(void) {
  int n = 5;
  int v[n];
  if (sizeof v != 5 * sizeof(int)) return __LINE__;
  int m = 3;
  if (sizeof(int[m][n]) != 15 * sizeof(int)) return __LINE__;
  int k = 0;
  (void)sizeof(int[++k]);
  if (k != 1) return __LINE__;
  return 0;
}
