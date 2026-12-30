// clause: 6.5.2.1
// expect: error
// gcc: yes
// 6.5.2.1: one operand must be a pointer, the other an integer.
int main(void) {
  int x = 3;
  return x[1];
}
