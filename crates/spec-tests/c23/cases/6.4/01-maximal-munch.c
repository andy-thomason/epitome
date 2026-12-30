// clause: 6.4
// expect: run
// gcc: yes
// 6.4: the preprocessing token is the longest sequence of characters that
// can be one: a+++b is a++ + b; x-->y is x-- > y; <<= and >>= are one token.
int main(void) {
  int a = 1, b = 2;
  int r = a+++b;
  if (r != 3 || a != 2) return __LINE__;
  int x = 3, y = 1;
  if (!(x-->y) || x != 2) return __LINE__;
  int s = 1;
  s <<= 3; s >>= 1;
  if (s != 4) return __LINE__;
  int t = 8, u = 2;
  t = t/u;      // not the start of a comment
  if (t != 4) return __LINE__;
  return 0;
}
