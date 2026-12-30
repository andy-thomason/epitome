// clause: 6.7.12.7.1
// expect: run
// gcc: no: gcc 13 has no reproducible or unsequenced attribute
// 6.7.12.7.1: reproducible on a function type says that two calls with
// the same arguments and the same state of the program give the same
// result and have no effects other than through their results.
int total(const int *p, int n) [[reproducible]];
int total(const int *p, int n) {
  int s = 0;
  for (int i = 0; i < n; i++) s += p[i];
  return s;
}
int main(void) {
  int a[3] = { 1, 2, 3 };
  return total(a, 3) + total(a, 3) == 12 ? 0 : __LINE__;
}
