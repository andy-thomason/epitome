// clause: 5.1.1.3
// expect: error
// gcc: yes
// 5.1.1.3: so must a violation of a constraint (6.5.16.1: assignment to
// something that is not an lvalue).
int main(void) {
  int a = 1;
  (a + 1) = 2;
  return 0;
}
