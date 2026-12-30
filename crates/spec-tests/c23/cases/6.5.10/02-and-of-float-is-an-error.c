// clause: 6.5.10
// expect: error
// gcc: yes
// 6.5.10: both operands have integer type.
int main(void) {
  double d = 1.0;
  return (int)(d & 1);
}
