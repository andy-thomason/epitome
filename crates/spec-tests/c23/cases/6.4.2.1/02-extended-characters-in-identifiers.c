// clause: 6.4.2.1
// expect: run
// gcc: yes
// 6.4.2.1: universal character names and the same characters written in
// UTF-8 spell the same identifier.
int main(void) {
  int caf\u00e9 = 5;
  if (café != 5) return __LINE__;
  int π = 3;
  if (\u03c0 != 3) return __LINE__;
  int 变量 = 7;
  return 变量 == 7 ? 0 : __LINE__;
}
