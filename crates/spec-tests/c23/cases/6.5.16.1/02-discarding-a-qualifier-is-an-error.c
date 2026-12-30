// clause: 6.5.16.1
// expect: error
// gcc: yes
// 6.5.16.1: the pointed-to type of the left operand must have all the
// qualifiers of the one on the right.
int main(void) {
  const int c = 1;
  int *p = &c;
  return *p;
}
