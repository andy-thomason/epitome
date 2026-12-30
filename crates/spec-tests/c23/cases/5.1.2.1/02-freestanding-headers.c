// clause: 5.1.2.1
// expect: run
// gcc: yes
// 5.1.2.1: the headers every implementation provides.
#include <float.h>
#include <iso646.h>
#include <limits.h>
#include <stdalign.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdnoreturn.h>
int main(void) {
  size_t n = sizeof(int32_t);
  ptrdiff_t d = 0;
  bool t = true and not false;
  if (n != 4 || d != 0 || !t) return __LINE__;
  return 0;
}
