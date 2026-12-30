// clause: 6.3.1.1
// expect: run
// gcc: yes
// 6.3.1.1: a bit-field narrower than int promotes to int; a bool does too;
// a bit-field as wide as unsigned int stays unsigned.
struct B { unsigned a : 3; unsigned b : 32; signed c : 4; };
int main(void) {
  struct B s = { 7, 4000000000u, -3 };
  if (s.a + 1 != 8 || sizeof(s.a + 1) != sizeof(int)) return __LINE__;
  if (!(s.b + 1 > 0) || sizeof(s.b + 0) != sizeof(unsigned)) return __LINE__;
  if (s.c != -3) return __LINE__;
  bool t = true;
  if (sizeof(t + t) != sizeof(int) || t + t != 2) return __LINE__;
  return 0;
}
