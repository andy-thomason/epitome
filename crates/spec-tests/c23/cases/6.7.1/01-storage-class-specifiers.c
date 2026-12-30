// clause: 6.7.1
// expect: run
// gcc: yes
// 6.7.1: typedef (a name for a type), extern, static, thread_local, auto,
// register; the keyword thread_local is C23.
typedef unsigned long ulong_t;
static int s = 3;
extern int e;
int e = 4;
thread_local int t = 5;
static thread_local int st = 6;
int main(void) {
  register int r = 7;
  auto int a = 8;
  static int local = 9;
  ulong_t u = 10;
  extern int e;
  if (s + e + t + st + r + a + local + (int)u != 3 + 4 + 5 + 6 + 7 + 8 + 9 + 10) return __LINE__;
  return 0;
}
