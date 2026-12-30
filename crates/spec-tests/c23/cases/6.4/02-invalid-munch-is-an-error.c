// clause: 6.4
// expect: error
// gcc: yes
// 6.4: a+++++b is a++ ++ + b, and ++ needs an lvalue.
int main(void) {
  int a = 1, b = 2;
  return a+++++b;
}
