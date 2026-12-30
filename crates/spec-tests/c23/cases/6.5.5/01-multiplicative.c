// clause: 6.5.5
// expect: run
// gcc: yes
// 6.5.5: division truncates toward zero; (a/b)*b + a%b == a.
int main(void) {
  if (-7 / 2 != -3 || -7 % 2 != -1 || 7 / -2 != -3 || 7 % -2 != 1 || -7 % -2 != -1) return __LINE__;
  for (int a = -9; a <= 9; a++) for (int b = -4; b <= 4; b++) if (b && (a / b) * b + a % b != a) return __LINE__;
  if (7 / 2.0 != 3.5 || 7.5 / 2 != 3.75 || 3 * 4 != 12 || 1.5 * 4 != 6.0) return __LINE__;
  if (10u / 3 != 3 || 10u % 3 != 1 || -1 / 2u != 2147483647u) return __LINE__;
  if (sizeof(1 * 1L) != 8 || sizeof(1 / 2.0f) != 4) return __LINE__;
  return 0;
}
