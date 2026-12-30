// clause: 5.1.2.4
// expect: run
// gcc: yes
// 5.1.2.4: atomic objects: loads, stores and read-modify-write operations
// are indivisible (checked here without threads).
#include <stdatomic.h>
int main(void) {
  _Atomic int a = 1;
  atomic_store(&a, 5);
  if (atomic_load(&a) != 5) return __LINE__;
  if (atomic_fetch_add(&a, 3) != 5 || atomic_load(&a) != 8) return __LINE__;
  int expected = 8;
  if (!atomic_compare_exchange_strong(&a, &expected, 20) || atomic_load(&a) != 20) return __LINE__;
  expected = 1;
  if (atomic_compare_exchange_strong(&a, &expected, 30) || expected != 20) return __LINE__;
  if (atomic_exchange(&a, 7) != 20) return __LINE__;
  return 0;
}
