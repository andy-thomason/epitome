// clause: 6.5.15
// expect: error
// gcc: yes
// 6.5.15: the result is not an lvalue.
int main(void) {
  int a = 1, b = 2;
  (a ? a : b) = 5;
  return a;
}
