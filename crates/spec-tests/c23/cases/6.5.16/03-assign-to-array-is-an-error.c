// clause: 6.5.16
// expect: error
// gcc: yes
// 6.5.16: an array is not a modifiable lvalue.
int main(void) {
  int a[2], b[2] = { 1, 2 };
  a = b;
  return a[0];
}
