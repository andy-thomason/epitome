// clause: 6.5.1.1
// expect: error
// gcc: yes
// 6.5.1.1: if no association matches and there is no default, the
// program is invalid.
int main(void) {
  return _Generic(1.5, int: 1, long: 2);
}
