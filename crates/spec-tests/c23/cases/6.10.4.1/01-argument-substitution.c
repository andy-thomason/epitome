// clause: 6.10.4.1
// expect: run
// gcc: yes
// 6.10.4.1: an argument is fully macro-expanded before it replaces the
// parameter, except next to # or ##; variadic macros and __VA_OPT__.
#define INNER 5
#define ID(x) x
#define TWICE(x) (x + x)
#define CALLS(f, ...) f(__VA_ARGS__)
#define SUM3(a, b, c) ((a) + (b) + (c))
#define OPT(a, ...) a __VA_OPT__(+ __VA_ARGS__)
#define EMPTYARG(a, b) (a b 1)
static int add(int a, int b) { return a + b; }
int main(void) {
  if (ID(INNER) != 5 || TWICE(INNER) != 10 || TWICE(ID(ID(2))) != 4) return __LINE__;
  if (CALLS(add, 1, 2) != 3 || SUM3(1, 2, 3) != 6) return __LINE__;
  if (OPT(4) != 4 || OPT(4, 6) != 10 || OPT(4, 1) != 5) return __LINE__;
  if (EMPTYARG(, ) != 1 || EMPTYARG(2, +) != 3) return __LINE__;
  return 0;
}
