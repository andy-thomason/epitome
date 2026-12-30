// clause: 6.8.3
// expect: run
// gcc: yes
// 6.8.3: an expression statement evaluates for its side effects; the null
// statement is just a ;.
int n;
int f(void) { return ++n; }
int main(void) {
  f();
  f(), f();
  (void)f();
  n + 1;                         // no effect, still valid
  ;
  for (int i = 0; i < 3; i++) ;
  while (n < 10) n++;
  if (n == 10) ; else return __LINE__;
  return n == 10 ? 0 : __LINE__;
}
