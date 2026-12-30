// clause: 6.5.7
// expect: error
// gcc: yes
// 6.5.7: each operand has integer type.
int main(void) {
  double d = 2.0;
  return (int)(d << 1);
}
