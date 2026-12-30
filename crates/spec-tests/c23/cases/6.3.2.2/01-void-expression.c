// clause: 6.3.2.2
// expect: run
// gcc: yes
// 6.3.2.2: the value of a void expression does not exist; it can be cast
// to void or be an expression statement or the operand of a comma.
void nothing(void) {}
int main(void) {
  nothing();
  (void)5;
  (void)nothing();
  int x = (nothing(), 3);
  return x == 3 ? 0 : __LINE__;
}
