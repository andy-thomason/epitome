// clause: 6.5.8
// expect: error
// gcc: yes
// 6.5.8: both operands are real, or both are pointers to compatible
// object types.
int main(void) {
  int x = 0;
  int *p = &x;
  return p < 1;
}
