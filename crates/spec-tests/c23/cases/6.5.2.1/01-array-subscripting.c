// clause: 6.5.2.1
// expect: run
// gcc: yes
// 6.5.2.1: E1[E2] is *((E1)+(E2)), so the operands commute; arrays of
// arrays subscript in turn; a negative subscript is fine within the object.
int main(void) {
  int a[5] = { 10, 20, 30, 40, 50 };
  if (a[2] != 30 || *(a + 2) != 30 || 2[a] != 30) return __LINE__;
  int *p = a + 3;
  if (p[0] != 40 || p[-1] != 30 || p[1] != 50) return __LINE__;
  int m[3][4];
  for (int i = 0; i < 3; i++) for (int j = 0; j < 4; j++) m[i][j] = i * 10 + j;
  if (m[1][2] != 12 || m[2][3] != 23 || (*(m + 1))[3] != 13) return __LINE__;
  if (sizeof(m[0]) != 4 * sizeof(int) || sizeof m != 12 * sizeof(int)) return __LINE__;
  if ("hello"[1] != 'e') return __LINE__;
  return 0;
}
