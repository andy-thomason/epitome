// clause: 6.5.16.2
// expect: run
// gcc: yes
// 6.5.16.2: E1 op= E2 is E1 = E1 op (E2) with E1 evaluated only once; the
// result is converted to E1's type.
int n;
int idx(void) { return n++; }
int main(void) {
  int a[3] = { 10, 20, 30 };
  a[idx()] += 5;
  a[idx()] *= 2;
  if (a[0] != 15 || a[1] != 40 || n != 2) return __LINE__;
  char c = 100; c += 100;
  if (c != -56) return __LINE__;
  unsigned u = 5; u -= 6;
  if (u != 0xFFFFFFFFu) return __LINE__;
  int i = 10; i /= 4; if (i != 2) return __LINE__;
  i = 17; i %= 5; if (i != 2) return __LINE__;
  i = 1; i <<= 4; i >>= 2; i |= 3; i &= 6; i ^= 5;
  if (i != 3) return __LINE__;
  int *p = a; p += 2; p -= 1;
  if (p != a + 1) return __LINE__;
  double d = 5; d /= 2; i = 7; i *= 1.5;
  if (d != 2.5 || i != 10) return __LINE__;
  return 0;
}
