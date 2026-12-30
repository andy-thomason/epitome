// clause: 6.8.6
// expect: run
// gcc: yes
// 6.8.6: goto, continue, break and return transfer control.
int find(const int *a, int n, int want) {
  for (int i = 0; i < n; i++) { if (a[i] == want) return i; }
  return -1;
}
int main(void) {
  int a[5] = { 3, 1, 4, 1, 5 };
  if (find(a, 5, 4) != 2 || find(a, 5, 9) != -1) return __LINE__;
  int hits = 0;
  for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) { if (j == 2) break; if (i == 1) continue; hits++; }
  if (hits != 6) return __LINE__;
  return 0;
}
