// clause: 6.4.1
// expect: run
// gcc: yes
// 6.4.1: the keywords (C23 adds alignas alignof bool constexpr false nullptr
// static_assert thread_local true typeof typeof_unqual _BitInt as keywords),
// used as the language says.
static_assert(sizeof(int) == 4, "int");
int main(void) {
  auto x = 3;
  register int r = 2;
  signed char sc = -1; unsigned short us = 1; long l = 1; float f = 1; double d = 1;
  const volatile int cv = 1;
  typeof(x) y = x;
  typeof_unqual(cv) z = 1;
  constexpr int k = 4;
  alignas(8) char c = 'c';
  static int s = alignof(int);
  bool t = true && !false;
  int *p = nullptr;
  enum { A } e = A;
  union { int i; } un = { 1 };
  struct { int i; } st = { 1 };
  switch (x) { case 3: break; default: return __LINE__; }
  int n = 0; do { n++; } while (n < 3);
  for (;;) break;
  if (x + r + y + z + k + s + t + un.i + st.i + e + n != 3 + 2 + 3 + 1 + 4 + 4 + 1 + 1 + 1 + 0 + 3) return __LINE__;
  (void)sc; (void)us; (void)l; (void)f; (void)d; (void)c; (void)p;
  goto end;
end:
  return 0;
}
