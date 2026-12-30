// clause: 6.4.2.1
// expect: error
// gcc: yes
// 6.4.2.1: an identifier does not start with a digit.
int main(void) {
  int 1abc = 1;
  return 1abc;
}
