// clause: 6.7.4
// expect: run
// gcc: yes
// 6.7.4: inline suggests a call be fast; an inline definition together
// with an extern declaration is the external definition; a static inline
// function has one address.
static inline int sq(int x) { return x * x; }
inline int cube(int x) { return x * x * x; }
extern int cube(int x);
int main(void) {
  int (*fp)(int) = sq;
  if (sq(3) != 9 || fp(4) != 16 || fp != sq) return __LINE__;
  if (cube(2) != 8) return __LINE__;
  return 0;
}
