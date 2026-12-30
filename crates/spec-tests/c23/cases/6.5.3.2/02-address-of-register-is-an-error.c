// clause: 6.5.3.2
// expect: error
// gcc: yes
// 6.5.3.2: the operand of & must not be a bit-field or declared register.
int main(void) {
  register int r = 1;
  int *p = &r;
  return *p;
}
