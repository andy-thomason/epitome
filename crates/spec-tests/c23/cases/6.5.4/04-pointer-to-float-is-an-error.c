// clause: 6.5.4
// expect: error
// gcc: yes
// 6.5.4: a pointer does not convert to a floating type.
int main(void) {
  int x = 1;
  double d = (double)&x;
  return (int)d;
}
