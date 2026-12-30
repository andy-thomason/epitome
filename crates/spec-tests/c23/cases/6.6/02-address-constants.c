// clause: 6.6
// expect: run
// gcc: yes
// 6.6: an address constant (the address of an object with static storage
// duration, plus an integer constant offset; a string literal) may
// initialise an object with static storage duration.
int g;
int tab[4];
struct S { int a[3]; int b; } sv;
static int *p1 = &g;
static int *p2 = &tab[2];
static int *p3 = tab + 3;
static char *p4 = (char *)&sv + 4;
static int *p5 = &sv.a[1];
static const char *p6 = "str";
static int (*f)(void) = 0;
static int (*pt)[4] = &tab;
int main(void) {
  if (p1 != &g || p2 != tab + 2 || p3 != &tab[3] || p5 != &sv.a[1]) return __LINE__;
  if ((char *)p4 - (char *)&sv != 4 || p6[1] != 't' || f || pt != &tab) return __LINE__;
  return 0;
}
