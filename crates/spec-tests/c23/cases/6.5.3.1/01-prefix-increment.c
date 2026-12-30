// clause: 6.5.3.1
// expect: run
// gcc: yes
// 6.5.3.1: ++x is x += 1; its value is the new value of the operand.
int main(void) {
  int x = 5;
  int y = ++x;
  if (x != 6 || y != 6) return __LINE__;
  int a[2] = { 10, 20 }; int *p = a;
  if (*++p != 20 || p != a + 1) return __LINE__;
  if (--p != a) return __LINE__;
  float f = 1.0f;
  if (++f != 2.0f) return __LINE__;
  unsigned u = 0;
  if (--u != 0xFFFFFFFFu) return __LINE__;
  bool b = false;
  if (++b != true) return __LINE__;
  return 0;
}
