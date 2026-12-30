// clause: 5.2.3
// expect: run
// gcc: yes
// 5.2.3: a signal handler runs when the signal is raised; it can set an
// object of type volatile sig_atomic_t.
#include <signal.h>
static volatile sig_atomic_t got;
static void handler(int sig) { got = sig; }
int main(void) {
  if (signal(SIGINT, handler) == SIG_ERR) return __LINE__;
  if (raise(SIGINT)) return __LINE__;
  if (got != SIGINT) return __LINE__;
  return 0;
}
