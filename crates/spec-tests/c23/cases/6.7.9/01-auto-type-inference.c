// clause: 6.7.9
// expect: run
// gcc: yes
// 6.7.9 (C23): auto takes the type of the initialiser (as after lvalue
// conversion): not the qualifiers it had, but those written.
int main(void) {
  auto a = 5;                          // int
  auto b = 1.5f;                       // float
  auto c = 'x';                        // int
  auto d = 7ul;                        // unsigned long
  const int k = 3;
  auto e = k; e++;                     // int, not const
  auto p = &a;                         // int *
  const auto f = 2;                    // const int
  auto s = "str";                      // char *
  auto x = 1;
  auto y = x;                          // the type of x
  if (sizeof a != 4 || sizeof b != 4 || sizeof c != 4 || sizeof d != 8 || e != 4 || *p != 5 || f != 2 || s[0] != 's') return __LINE__;
  if (_Generic(b, float: 1, default: 0) != 1 || _Generic(d, unsigned long: 1, default: 0) != 1) return __LINE__;
  if (x + y != 2) return __LINE__;
  return 0;
}
