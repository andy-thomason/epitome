// clause: 5.1.2.4
// expect: run
// gcc: yes
// 5.1.2.4: threads that update an atomic object without a data race.
#include <stdatomic.h>
#include <threads.h>
static atomic_int counter;
static int worker(void *arg) {
  (void)arg;
  for (int i = 0; i < 1000; i++) atomic_fetch_add(&counter, 1);
  return 0;
}
int main(void) {
  thrd_t t[4];
  for (int i = 0; i < 4; i++) if (thrd_create(&t[i], worker, 0) != thrd_success) return __LINE__;
  for (int i = 0; i < 4; i++) { int r; if (thrd_join(t[i], &r) != thrd_success || r != 0) return __LINE__; }
  return atomic_load(&counter) == 4000 ? 0 : __LINE__;
}
