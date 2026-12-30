// clause: 6.7.12.6
// expect: run
// gcc: yes
// 6.7.12.6: noreturn says that a function does not return to its caller;
// _Noreturn (deprecated spelling) is the same.
#include <stdlib.h>
[[noreturn]] static void quit(int status) { exit(status); }
_Noreturn static void old_quit(void) { exit(0); }
[[noreturn]] void declared_first(void);
int main(void) {
  if (0) { declared_first(); }
  if (0) old_quit();
  quit(0);
}
