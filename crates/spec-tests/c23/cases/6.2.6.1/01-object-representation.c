// clause: 6.2.6.1
// expect: run
// gcc: yes
// 6.2.6.1: an object is a sequence of bytes; copying them with an
// unsigned char array (or memcpy) copies the value; a union shows the
// bytes (little-endian on this target).
#include <string.h>
union IU { unsigned i; unsigned char c[4]; };
int main(void) {
  double d = 3.25, e = 0;
  unsigned char bytes[sizeof d];
  memcpy(bytes, &d, sizeof d);
  memcpy(&e, bytes, sizeof e);
  if (d != e) return __LINE__;
  unsigned char *p = (unsigned char *)&d;
  unsigned char copy[sizeof d];
  for (unsigned i = 0; i < sizeof d; i++) copy[i] = p[i];
  if (memcmp(copy, bytes, sizeof d) != 0) return __LINE__;
  union IU u = { 0x01020304u };
  if (u.c[0] != 4 || u.c[3] != 1) return __LINE__;
  return 0;
}
