// clause: 6.2.4
// expect: run
// gcc: yes
// 6.2.4: allocated storage lives until freed; a thread-local object has a
// separate instance in each thread.
#include <stdlib.h>
#include <threads.h>
static _Thread_local int tl = 1;
static int seen_in_thread;
static int worker(void *arg) { (void)arg; tl += 10; seen_in_thread = tl; return 0; }
int main(void) {
  int *p = malloc(100 * sizeof(int));
  if (!p) return __LINE__;
  for (int i = 0; i < 100; i++) p[i] = i;
  int s = 0; for (int i = 0; i < 100; i++) s += p[i];
  free(p);
  if (s != 4950) return __LINE__;
  thrd_t t; int r;
  tl = 5;
  if (thrd_create(&t, worker, 0) != thrd_success || thrd_join(t, &r) != thrd_success) return __LINE__;
  if (seen_in_thread != 11 || tl != 5) return __LINE__;
  return 0;
}
