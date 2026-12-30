// clause: 6.5.15
// expect: run
// gcc: yes
// 6.5.15: only one of the second and third operands is evaluated; the
// result type is the common type; a null pointer constant and a pointer
// give the pointer; void and void; the result is not an lvalue.
int n;
int bump(void) { return ++n; }
struct S { int x; };
int main(void) {
  int r = 1 ? bump() : bump() + 10;
  if (r != 1 || n != 1) return __LINE__;
  if (sizeof(1 ? 1 : 2.0) != sizeof(double) || sizeof(0 ? (char)1 : (char)2) != sizeof(int)) return __LINE__;
  if ((0 ? -1 : 1u) != 1u || (1 ? -1 : 0u) != 0xFFFFFFFFu) return __LINE__;
  int x = 5; int *p = 1 ? &x : 0;
  if (p != &x || (0 ? &x : 0) != 0) return __LINE__;
  void *vp = 1 ? (void *)&x : &x;
  (void)(n ? (void)0 : (void)0);
  struct S a = { 1 }, b = { 2 };
  if ((n ? a : b).x != 1) return __LINE__;
  if ((x > 3 ? x < 10 ? 1 : 2 : 3) != 1) return __LINE__;
  (void)vp;
  return 0;
}
