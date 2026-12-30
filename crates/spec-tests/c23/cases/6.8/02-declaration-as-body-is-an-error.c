// clause: 6.8
// expect: error
// gcc: yes
// 6.8: the body of if is a statement; a declaration is not a statement.
int main(void) {
  if (1) int x = 1;
  return 0;
}
