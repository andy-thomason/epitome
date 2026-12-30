// clause: 6.10.4.4
// expect: run
// gcc: yes
// 6.10.4.4: the replacement is rescanned for more macros; a macro's own name
// is not replaced again within its own expansion; the examples of the
// standard.
#include <string.h>
#define XSTR(x) STR(x)
#define STR(x) #x
static int same(const char *a, const char *b) {          // equal but for spaces
  for (;;) {
    while (*a == ' ') a++;
    while (*b == ' ') b++;
    if (*a != *b) return 0;
    if (!*a) return 1;
    a++; b++;
  }
}
#define foo foo + 1
#define x 3
#define f(a) f(x * (a))
#undef x
#define x 2
#define g f
#define z z[0]
#define h g(~
#define m(a) a(w)
#define w 0,1
#define t(a) a
#define str(x) # x
#define xstr(x) str(x)
int main(void) {
  if (!same(xstr(foo), "foo + 1")) return __LINE__;
  if (!same(xstr(f(y+1) + f(f(z)) % t(t(g)(0) + t)(1);), "f(2 * (y+1)) + f(2 * (f(2 * (z[0])))) % f(2 * (0)) + t(1);")) return __LINE__;
  return 0;
}
