// clause: 6.10.4.2
// expect: run
// gcc: yes
// 6.10.4.2: #param is the argument's spelling as a string literal: white
// space between tokens becomes one space (none at the ends), \ and " in
// strings and character constants are escaped, and it is not expanded.
#include <string.h>
#define STR(x) #x
#define XSTR(x) STR(x)
#define AA 55
int main(void) {
  if (strcmp(STR(  a   +   b  ), "a + b") != 0) return __LINE__;
  if (strcmp(STR(AA), "AA") != 0 || strcmp(XSTR(AA), "55") != 0) return __LINE__;
  if (strcmp(STR("a\n"), "\"a\\n\"") != 0) return __LINE__;
  if (strcmp(STR('"'), "'\"'") != 0 || strcmp(STR('\\'), "'\\\\'") != 0) return __LINE__;
  if (strcmp(STR(), "") != 0) return __LINE__;
  if (strcmp(STR(x/**/y), "x y") != 0) return __LINE__;
  if (strcmp(STR(f(1,2)), "f(1,2)") != 0) return __LINE__;
  return 0;
}
