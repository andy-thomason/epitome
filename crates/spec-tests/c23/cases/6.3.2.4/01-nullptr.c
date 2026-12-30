// clause: 6.3.2.4
// expect: run
// gcc: no: gcc 13 has no nullptr_t in <stddef.h>
// 6.3.2.4 (C23): nullptr has type nullptr_t; it converts to any pointer
// type (as a null pointer), to bool as false, and compares equal to null.
#include <stddef.h>
int main(void) {
  nullptr_t n = nullptr;
  int *p = n; char *q = nullptr; void (*f)(void) = nullptr;
  bool b = nullptr;
  if (p || q || f || b || n != nullptr) return __LINE__;
  if (sizeof(nullptr_t) != sizeof(void *)) return __LINE__;
  if (!(nullptr == (void *)0) || !(p == nullptr)) return __LINE__;
  if (_Generic(nullptr, nullptr_t: 1, default: 0) != 1) return __LINE__;
  return 0;
}
