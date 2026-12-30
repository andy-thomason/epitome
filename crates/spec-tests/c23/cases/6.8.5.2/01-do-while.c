// clause: 6.8.5.2
// expect: run
// gcc: yes
// 6.8.5.2: do runs the body first, then tests; continue goes to the test.
int main(void) {
  int n = 0;
  do n++; while (0);
  if (n != 1) return __LINE__;
  int i = 0, sum = 0;
  do { i++; if (i % 2) continue; sum += i; } while (i < 6);
  return sum == 12 && i == 6 ? 0 : __LINE__;
}
