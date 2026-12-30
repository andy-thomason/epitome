// clause: 6.5.4
// expect: run
// gcc: yes
// 6.5.4: a cast converts to the type, or to void; the result is not an
// lvalue; between integers, floating types, and pointers and integers.
#include <stdint.h>
int main(void) {
  double d = 3.9;
  if ((int)d != 3 || (long)-d != -3 || (float)d != 3.9f) return __LINE__;
  if ((unsigned char)257 != 1 || (signed char)255 != -1) return __LINE__;
  int x = 8; void *vp = &x;
  if ((int *)vp != &x || (uintptr_t)(int *)vp != (uintptr_t)&x) return __LINE__;
  (void)x;
  if ((char)'a' != 'a' || (const int)5 != 5 || (int)(char)200 != -56) return __LINE__;
  if (sizeof((char)1) != 1 || sizeof((long)1) != 8) return __LINE__;
  if ((bool)(void *)0 != false) return __LINE__;
  return 0;
}
