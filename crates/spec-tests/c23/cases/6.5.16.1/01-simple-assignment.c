// clause: 6.5.16.1
// expect: run
// gcc: yes
// 6.5.16.1: the right operand converts to the type of the left: arithmetic
// types, pointer to void and back, null pointer constant, structures of
// the same type, to bool.
struct S { int a; char b[4]; };
int main(void) {
  unsigned char uc = 511; short s = 70000; float f = 16777217; double d = 1.0f / 3;
  if (uc != 255 || s != 4464 || f != 16777216.0f || d == 1.0 / 3) return __LINE__;
  int x = 3; void *v = &x; int *p = v; char *c = 0;
  if (p != &x || c) return __LINE__;
  struct S a = { 1, "abc" }, b; b = a; a.b[0] = 'X';
  if (b.a != 1 || b.b[0] != 'a') return __LINE__;
  bool t = 7, u = 0.0, w = p;
  if (t != 1 || u != 0 || w != 1) return __LINE__;
  const int *cp = &x; int *const q = &x; const int *const cq = q;
  (void)cp; (void)cq;
  return 0;
}
