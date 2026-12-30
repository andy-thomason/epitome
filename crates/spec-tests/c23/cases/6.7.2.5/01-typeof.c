// clause: 6.7.2.5
// expect: run
// gcc: yes
// 6.7.2.5 (C23): typeof(expression or type name) names a type; typeof_unqual
// drops the qualifiers (and atomic).
int f(int x) { return x; }
int main(void) {
  int x = 3; const int c = 4; double d = 1.5;
  typeof(x) y = 5;
  typeof(c) z = 6;                      // const int
  typeof_unqual(c) w = 7; w++;          // int: can be modified
  typeof(x + d) r = 2.5;                // double
  typeof(int *) p = &x;
  typeof(x) arr[3] = { 1, 2, 3 };
  typeof(f) *fp = f;                    // pointer to function
  typeof(&x) q = &x;
  if (y != 5 || z != 6 || w != 8 || r != 2.5 || *p != 3 || sizeof arr != 12 || fp != f || q != &x) return __LINE__;
  if (sizeof(typeof(d)) != sizeof(double) || sizeof(typeof(x + 1L)) != sizeof(long)) return __LINE__;
  if (_Generic((typeof_unqual(c))0, int: 1, default: 0) != 1) return __LINE__;
  return 0;
}
