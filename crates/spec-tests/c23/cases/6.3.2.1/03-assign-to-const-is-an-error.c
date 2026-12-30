// clause: 6.3.2.1
// expect: error
// gcc: yes
// 6.3.2.1 and 6.5.16: the left operand of an assignment must be a
// modifiable lvalue; a const object is not.
int main(void) {
  const int c = 1;
  c = 2;
  return 0;
}
