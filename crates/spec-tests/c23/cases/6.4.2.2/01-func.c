// clause: 6.4.2.2
// expect: run
// gcc: yes
// 6.4.2.2: __func__ is as if static const char __func__[] = "name"; had
// been declared at the start of each function.
#include <string.h>
static const char *name_of(void) { return __func__; }
int main(void) {
  if (strcmp(__func__, "main") != 0) return __LINE__;
  if (strcmp(name_of(), "name_of") != 0) return __LINE__;
  if (sizeof(__func__) != 5) return __LINE__;
  const char *p = __func__;
  return p == __func__ ? 0 : __LINE__;
}
