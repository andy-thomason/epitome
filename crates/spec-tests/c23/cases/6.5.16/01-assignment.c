// clause: 6.5.16
// expect: run
// gcc: yes
// 6.5.16: the value of an assignment is that of the left operand after it,
// and it is not an lvalue; assignments chain to the right.
int main(void) {
  int a, b, c;
  a = b = c = 7;
  if (a != 7 || b != 7 || c != 7) return __LINE__;
  int x;
  if ((x = 5) != 5 || x != 5) return __LINE__;
  char ch;
  if ((ch = 300) != 44) return __LINE__;                     // the value of ch, converted
  double d; int i;
  d = i = 2.9;
  if (i != 2 || d != 2.0) return __LINE__;
  int arr[3];
  int k = 0;
  arr[k] = k = 2;                                            // unsequenced: avoided in real code
  (void)arr;
  return 0;
}
