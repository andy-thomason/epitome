// clause: 6.5.1
// expect: run
// gcc: yes
// 6.5.1: an identifier (an lvalue if it is an object), a constant, a string
// literal, a parenthesised expression (an lvalue if its operand is).
int main(void) {
  int x = 1;
  (x) = 2;
  ((x)) += 3;
  if (x != 5) return __LINE__;
  int *p = &(x);
  if (*p != 5) return __LINE__;
  if ((1 + 2) * 3 != 9 || (("ab"))[1] != 'b') return __LINE__;
  if (sizeof(x) != sizeof((x)) || sizeof("abc") != 4) return __LINE__;
  return 0;
}
