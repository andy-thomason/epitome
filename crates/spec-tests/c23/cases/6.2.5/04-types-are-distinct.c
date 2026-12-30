// clause: 6.2.5
// expect: run
// gcc: yes
// 6.2.5: char, signed char and unsigned char are three different types, and
// so are int and long even where they have the same size.
int main(void) {
  int k1 = _Generic((char)0, char: 1, signed char: 2, unsigned char: 3, default: 0);
  int k2 = _Generic((signed char)0, char: 1, signed char: 2, unsigned char: 3, default: 0);
  int k3 = _Generic((unsigned char)0, char: 1, signed char: 2, unsigned char: 3, default: 0);
  if (k1 != 1 || k2 != 2 || k3 != 3) return __LINE__;
  int k4 = _Generic(0L, int: 1, long: 2, long long: 3, default: 0);
  int k5 = _Generic(0LL, int: 1, long: 2, long long: 3, default: 0);
  if (k4 != 2 || k5 != 3) return __LINE__;
  return 0;
}
