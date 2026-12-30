// clause: 6.4.8
// expect: run
// gcc: yes
// 6.4.8: a preprocessing number takes in letters, digits, periods and
// e+ e- p+ p-, so 0x1e+1 is one token (even though it is not a valid
// constant), and 1.2.3 is a token too.
#include <string.h>
#define STR(x) #x
#define XSTR(x) STR(x)
int main(void) {
  if (strcmp(STR(0x1e+1), "0x1e+1") != 0) return __LINE__;
  if (strcmp(STR(1.2.3), "1.2.3") != 0) return __LINE__;
  if (strcmp(STR(12abc_def), "12abc_def") != 0) return __LINE__;
  if (strcmp(STR(1e+2 + 3), "1e+2 + 3") != 0) return __LINE__;
  if (strcmp(XSTR(.5p-1), ".5p-1") != 0) return __LINE__;
  return 0;
}
