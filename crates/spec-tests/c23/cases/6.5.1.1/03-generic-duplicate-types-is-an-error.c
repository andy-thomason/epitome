// clause: 6.5.1.1
// expect: error
// gcc: yes
// 6.5.1.1: no two associations may have compatible types.
int main(void) {
  return _Generic(1, int: 1, int: 2);
}
