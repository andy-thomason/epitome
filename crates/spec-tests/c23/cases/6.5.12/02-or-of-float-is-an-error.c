// clause: 6.5.12
// expect: error
// gcc: yes
// 6.5.12: both operands have integer type.
int main(void) {
  float f = 1.0f;
  return (int)(f | 1);
}
