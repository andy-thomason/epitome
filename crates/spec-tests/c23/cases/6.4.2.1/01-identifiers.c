// clause: 6.4.2.1
// expect: run
// gcc: yes
// 6.4.2.1: letters, digits and underscore; case is significant; a name may
// start with an underscore.
int main(void) {
  int Abc = 1, abc = 2, ABC = 3, _x = 4, x_1 = 5, __y = 6, a1b2 = 7;
  return Abc + abc + ABC + _x + x_1 + __y + a1b2 == 28 && Abc != abc ? 0 : __LINE__;
}
