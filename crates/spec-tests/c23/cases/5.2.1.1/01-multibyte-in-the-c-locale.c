// clause: 5.2.1.1
// expect: run
// gcc: yes
// 5.2.1.1: in the "C" locale a multibyte character is one byte, the
// shift state is initial, and the null character is a one-byte character.
#include <stdlib.h>
int main(void) {
  if (mblen("a", 1) != 1) return __LINE__;
  if (mblen("", 1) != 0) return __LINE__;
  if (mblen(0, 0) != 0) return __LINE__;
  return 0;
}
