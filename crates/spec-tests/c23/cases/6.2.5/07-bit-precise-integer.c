// clause: 6.2.5
// expect: run
// gcc: no: gcc 13 has no _BitInt
// 6.2.5 (C23): _BitInt(N) is an integer type of exactly N bits.
int main(void) {
  unsigned _BitInt(7) u = 127;
  u = u + 1;                          // wraps at 7 bits
  if (u != 0) return __LINE__;
  _BitInt(5) s = 15;
  s = s + 1;                          // signed overflow of a 5-bit type is not done: promoted? no: stays _BitInt(5)
  (void)s;
  if (sizeof(_BitInt(8)) != 1) return __LINE__;
  return 0;
}
