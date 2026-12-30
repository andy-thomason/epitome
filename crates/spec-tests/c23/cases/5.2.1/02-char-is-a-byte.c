// clause: 5.2.1
// expect: run
// gcc: yes
// 5.2.1 and 6.2.5: a byte holds any member of the basic execution set.
#include <limits.h>
int main(void) {
  if (CHAR_BIT < 8) return __LINE__;
  if (sizeof(char) != 1) return __LINE__;
  char c = 'z';
  if (c != 'z') return __LINE__;
  return 0;
}
