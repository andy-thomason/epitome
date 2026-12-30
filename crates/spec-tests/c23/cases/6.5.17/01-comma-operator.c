// clause: 6.5.17
// expect: run
// gcc: yes
// 6.5.17: the left operand is evaluated as a void expression, then the
// right; the value and type are those of the right; not an lvalue.
int n;
int bump(void) { return ++n; }
int main(void) {
  int x = (bump(), bump(), bump());
  if (x != 3 || n != 3) return __LINE__;
  int a = 1, b = 2;
  int y = (a = 5, b = a + 1, a + b);
  if (y != 11) return __LINE__;
  if (sizeof((1, 2.0)) != sizeof(double) || sizeof((1.0, 'c')) != sizeof(int)) return __LINE__;
  for (int i = 0, j = 10; i < j; i++, j--) if (i > 100) return __LINE__;
  int arr[2] = { (1, 2), 3 };
  if (arr[0] != 2) return __LINE__;
  return 0;
}
