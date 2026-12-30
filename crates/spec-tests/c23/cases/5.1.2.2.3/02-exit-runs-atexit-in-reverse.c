// clause: 5.1.2.2.3
// expect: run
// gcc: yes
// 5.1.2.2.3: returning from main is calling exit; the functions registered
// by atexit are called in the reverse of the order they were registered.
#include <stdlib.h>
static int seen;
static void first(void) { if (seen != 2) _Exit(1); _Exit(0); }
static void second(void) { if (seen != 1) _Exit(2); seen = 2; }
static void third(void) { if (seen != 0) _Exit(3); seen = 1; }
int main(void) {
  if (atexit(first) || atexit(second) || atexit(third)) return __LINE__;
  return 5;
}
