// clause: 6.8.2
// expect: run
// gcc: yes
// 6.8.2: declarations and statements mix; a block can be empty; a jump
// past a declaration is permitted (but the object is not initialised).
int main(void) {
  {}
  int a = 1;
  a++;
  int b = a * 2;
  { int a = 100; b += a; }
  if (a != 2 || b != 104) return __LINE__;
  goto skip;
  int unused = 5;
skip:
  (void)0;
  return 0;
}
