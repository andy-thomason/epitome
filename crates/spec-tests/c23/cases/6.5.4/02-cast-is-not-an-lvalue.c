// clause: 6.5.4
// expect: error
// gcc: yes
// 6.5.4: the result of a cast is not an lvalue.
int main(void) {
  int x = 1;
  (int)x = 2;
  return x;
}
