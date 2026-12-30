// clause: 6.5.3.1
// expect: error
// gcc: yes
// 6.5.3.1: the operand must be a modifiable lvalue.
int main(void) {
  const int c = 1;
  ++c;
  return 0;
}
