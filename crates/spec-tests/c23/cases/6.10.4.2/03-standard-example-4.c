// clause: 6.10.4.2
// expect: run
// gcc: yes
// 6.10.4.2 and 6.10.4.3 (the standard's EXAMPLE 4): # ## # as a macro,
// and the variable arguments of the stringizing operator.
#include <string.h>
#define hash_hash # ## #
#define mkstr(a) # a
#define in_between(a) mkstr(a)
#define join(c, d) in_between(c hash_hash d)
#define str_va(...) #__VA_ARGS__
char p[] = join(x, y);
int main(void) {
  if (strcmp(p, "x ## y") != 0) return __LINE__;
  const char *s = str_va(The first, second, and third items.);
  if (strcmp(s, "The first, second, and third items.") != 0) return __LINE__;
  return 0;
}
