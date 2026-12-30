// clause: 6.5.17
// expect: error
// gcc: yes
// 6.5.17: the result of a comma expression is not an lvalue.
int main(void) {
  int a = 1, b = 2;
  (a, b) = 3;
  return b;
}
