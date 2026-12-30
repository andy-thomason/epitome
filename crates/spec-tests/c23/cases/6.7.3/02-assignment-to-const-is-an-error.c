// clause: 6.7.3
// expect: error
// gcc: yes
// 6.7.3: the object is not modified through a const-qualified lvalue.
int main(void) {
  const int x = 1;
  int *const p = (int *)&x;
  p = 0;
  return x;
}
