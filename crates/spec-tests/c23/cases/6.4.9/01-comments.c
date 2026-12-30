// clause: 6.4.9
// expect: run
// gcc: yes
// 6.4.9: /* */ comments do not nest; // runs to the end of the line, even
// over a splice; comment markers in literals are not comments.
#include <string.h>
int main(void) {
  int a = 1; /* a comment /* with another start */ int b = 2;
  if (a + b != 3) return __LINE__;
  int c = 3; // a line comment \
  int d = 100;
  if (c != 3) return __LINE__;
  const char *s = "/* not a comment */ // nor this";
  if (strlen(s) != 31) return __LINE__;
  char q = '/'; char r = '*';
  if (q != 47 || r != 42) return __LINE__;
  int e /* between */ = /* tokens */ 4;
  return e == 4 ? 0 : __LINE__;
}
