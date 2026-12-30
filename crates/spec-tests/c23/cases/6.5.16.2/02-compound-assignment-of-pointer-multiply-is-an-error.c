// clause: 6.5.16.2
// expect: error
// gcc: yes
// 6.5.16.2: for *= and /= both operands are arithmetic.
int main(void) {
  int a[2];
  int *p = a;
  p *= 2;
  return 0;
}
