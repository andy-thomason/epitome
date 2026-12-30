// clause: 6.5.11
// expect: error
// gcc: yes
// 6.5.11: both operands have integer type.
int main(void) {
  int x = 0;
  int *p = &x;
  return (int)(long)(p ^ 1);
}
