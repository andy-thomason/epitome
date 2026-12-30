// clause: 6.5.5
// expect: error
// gcc: yes
// 6.5.5: the operands of % have integer type.
int main(void) {
  double d = 5.0;
  return (int)(d % 2);
}
