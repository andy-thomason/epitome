// clause: 6.8.6.3
// expect: run
// gcc: yes
// 6.8.6.3: break ends the nearest enclosing loop or switch only.
int main(void) {
  int n = 0;
  for (int i = 0; i < 10; i++) {
    switch (i) { case 3: break; default: n++; }      // this break leaves the switch
    if (i == 6) break;                               // this one the loop
  }
  if (n != 6) return __LINE__;
  int outer = 0;
  for (int i = 0; i < 3; i++) { for (;;) { break; } outer++; }
  return outer == 3 ? 0 : __LINE__;
}
