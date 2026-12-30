// clause: 6.3.1.2
// expect: run
// gcc: yes
// 6.3.1.2: any scalar converts to bool as 0 if it compares equal to 0, else 1.
int main(void) {
  int x = 5; int *p = &x, *q = 0;
  if ((bool)256 != 1 || (bool)0.1 != 1 || (bool)0.0 != 0 || (bool)-1 != 1) return __LINE__;
  bool b1 = p, b2 = q;
  if (b1 != 1 || b2 != 0) return __LINE__;
  bool b3 = 0.5f;
  if (b3 != 1) return __LINE__;
  if ((bool)(unsigned char)128 != 1) return __LINE__;
  return 0;
}
