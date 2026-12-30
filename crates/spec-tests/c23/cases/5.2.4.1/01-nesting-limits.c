// clause: 5.2.4.1
// expect: run
// gcc: yes
// 5.2.4.1: at least 63 levels of nested compound statements, 63 nested
// parentheses in an expression, and 12 declarators modifying a type.
int main(void) {
  int n = 0;
  { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { { n = 1; } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } } }
  if (n != 1) return __LINE__;
  int p = (((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((2)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
  if (p != 2) return __LINE__;
  int (*(*(*(*(*(*q)[2])[2])[2])[2])[2])[2];
  (void)q;
  return 0;
}
