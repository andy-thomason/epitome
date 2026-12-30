// clause: 6.3.2.3
// expect: run
// gcc: yes
// 6.3.2.3: void * converts to and from any object pointer type and back
// compares equal; a pointer to an object converts to char * to reach its
// bytes; a pointer converts to an integer and back; a function pointer
// converts to another function pointer type and back.
#include <stdint.h>
int add(int a, int b) { return a + b; }
int main(void) {
  int x = 7;
  void *v = &x; int *ix = v;
  if (ix != &x || *ix != 7) return __LINE__;
  unsigned char *bytes = (unsigned char *)&x;
  if (bytes[0] != 7) return __LINE__;
  uintptr_t u = (uintptr_t)&x;
  if ((int *)u != &x) return __LINE__;
  void (*generic)(void) = (void (*)(void))add;
  int (*back)(int, int) = (int (*)(int, int))generic;
  if (back(2, 3) != 5) return __LINE__;
  const int *cp = &x; int *np = (int *)cp;
  if (np != &x) return __LINE__;
  return 0;
}
