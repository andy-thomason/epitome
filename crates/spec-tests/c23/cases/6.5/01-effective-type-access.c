// clause: 6.5
// expect: run
// gcc: yes
// 6.5: an object's stored value may be accessed through an lvalue of its
// own type, a qualified or signedness-differing version, an aggregate that
// contains it, or a character type.
#include <string.h>
struct W { int i; };
int main(void) {
  int x = -5;
  unsigned *u = (unsigned *)&x;                     // the unsigned version
  if (*u != (unsigned)-5) return __LINE__;
  const int *c = &x;
  if (*c != -5) return __LINE__;
  struct W w = { 9 };
  if (*(int *)&w != 9) return __LINE__;             // the member through a pointer to the structure's address
  unsigned char *bytes = (unsigned char *)&x;       // a character type reaches any object
  if (bytes[0] != 0xFB || bytes[3] != 0xFF) return __LINE__;
  return 0;
}
