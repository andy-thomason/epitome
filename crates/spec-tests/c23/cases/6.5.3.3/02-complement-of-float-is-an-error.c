// clause: 6.5.3.3
// expect: error
// gcc: yes
// 6.5.3.3: the operand of ~ has integer type.
int main(void) {
  double d = 1.5;
  return (int)~d;
}
