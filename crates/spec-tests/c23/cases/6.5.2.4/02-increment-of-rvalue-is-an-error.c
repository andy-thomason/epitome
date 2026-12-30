// clause: 6.5.2.4
// expect: error
// gcc: yes
// 6.5.2.4: the operand must be a modifiable lvalue.
int main(void) {
  int x = 1;
  return (x + 1)++;
}
