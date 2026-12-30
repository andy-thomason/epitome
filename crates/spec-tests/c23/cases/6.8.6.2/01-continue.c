// clause: 6.8.6.2
// expect: run
// gcc: yes
// 6.8.6.2: continue skips the rest of the loop body; in a for the step
// still runs, in while and do the condition is tested next.
int main(void) {
  int sum = 0;
  for (int i = 0; i < 6; i++) { if (i % 2) continue; sum += i; }
  if (sum != 6) return __LINE__;
  int n = 0, odd = 0;
  while (n < 6) { n++; if (n % 2 == 0) continue; odd++; }
  if (odd != 3) return __LINE__;
  int outer = 0;
  for (int i = 0; i < 3; i++) { for (int j = 0; j < 3; j++) { if (j == 1) continue; outer++; } }
  return outer == 6 ? 0 : __LINE__;
}
