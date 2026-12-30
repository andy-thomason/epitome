// clause: 6.4.1
// expect: error
// gcc: yes
// 6.4.1: a keyword cannot be used as an identifier.
int main(void) {
  int while = 1;
  return while;
}
