// clause: 6.8.6.4
// expect: run
// gcc: yes
// 6.8.6.4: return converts the value to the function's return type; in a
// void function it has no expression.
static double half(int x) { return x / 2; }               // int division, then to double
static unsigned char low(int x) { return x; }
static long wide(int x) { return x; }
static void nothing(int *p) { if (*p) return; *p = 7; }
static const char *name(void) { return "name"; }
struct S { int a; };
static struct S mk(void) { return (struct S){ 4 }; }
int main(void) {
  if (half(5) != 2.0 || low(300) != 44 || wide(-1) != -1L) return __LINE__;
  int v = 0; nothing(&v); nothing(&v);
  if (v != 7 || name()[0] != 'n' || mk().a != 4) return __LINE__;
  return 0;
}
