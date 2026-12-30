// clause: 6.7.2.4
// expect: run
// gcc: yes
// 6.7.2.4: _Atomic(type) is the atomic version of type, the same type as
// the _Atomic qualifier on it.
#include <stdatomic.h>
int main(void) {
  _Atomic(int) a = 1;
  _Atomic int b = 2;
  _Atomic(int) *p = &b;
  atomic_store(&a, 10);
  if (atomic_load(p) != 2 || atomic_load(&a) != 10) return __LINE__;
  if (sizeof(_Atomic(int)) != sizeof(int) || sizeof(_Atomic(long)) != sizeof(long)) return __LINE__;
  if (_Generic(a, int: 1, default: 0) != 1) return __LINE__;
  _Atomic(double) d = 1.5;
  return atomic_load(&d) == 1.5 ? 0 : __LINE__;
}
