// clause: 6.5.16
// expect: error
// gcc: yes
// 6.5.16: the left operand must be a modifiable lvalue.
int f(void) { return 1; }
int main(void) {
  f() = 2;
  return 0;
}
