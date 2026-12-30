// clause: 6.5.3.2
// expect: error
// gcc: yes
// 6.5.3.2: the operand of & must be a function designator or an lvalue.
int main(void) {
  int x = 1;
  int *p = &(x + 1);
  return p != 0;
}
