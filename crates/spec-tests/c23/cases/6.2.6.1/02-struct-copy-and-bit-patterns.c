// clause: 6.2.6.1
// expect: run
// gcc: yes
// 6.2.6.1: assignment of a structure copies its members; an object of
// unsigned char type has no padding bits and every pattern is a value.
struct S { char c; int i; double d; };
int main(void) {
  struct S a = { 'x', 42, 2.5 }, b;
  b = a;
  if (b.c != 'x' || b.i != 42 || b.d != 2.5) return __LINE__;
  for (int v = 0; v < 256; v++) { unsigned char u = (unsigned char)v; if (u != v) return __LINE__; }
  return 0;
}
