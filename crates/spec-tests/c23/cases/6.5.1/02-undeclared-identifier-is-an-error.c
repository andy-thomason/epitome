// clause: 6.5.1
// expect: error
// gcc: yes
// 6.5.1: an identifier must have been declared.
int main(void) {
  return undeclared_name + 1;
}
