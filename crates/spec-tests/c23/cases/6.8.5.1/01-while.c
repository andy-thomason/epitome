// clause: 6.8.5.1
// expect: run
// gcc: yes
// 6.8.5.1: while tests before each iteration; a false condition at the
// start means the body never runs.
int main(void) {
  int n = 0;
  while (n < 5) n++;
  if (n != 5) return __LINE__;
  while (0) return __LINE__;
  int k = 3, steps = 0;
  while (k--) steps++;
  if (steps != 3 || k != -1) return __LINE__;
  while (1) { if (++n > 7) break; }
  return n == 8 ? 0 : __LINE__;
}
