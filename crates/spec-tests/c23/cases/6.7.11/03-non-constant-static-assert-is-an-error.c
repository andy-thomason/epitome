// clause: 6.7.11
// expect: error
// gcc: yes
// 6.7.11: the expression is constant.
int main(void) {
  int n = 1;
  static_assert(n == 1, "not constant");
  return 0;
}
