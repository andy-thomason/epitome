// clause: 6.7.2.1
// expect: run
// gcc: yes
// 6.7.2.1: members are in increasing address order, with padding to satisfy
// alignment; a union's members start at the same address; the size covers
// the largest.
#include <stddef.h>
struct A { char c; int i; char d; };
struct B { char c; char d; int i; };
union U { char c; int i; double d; };
struct N { struct A a; char tail; };
int main(void) {
  if (offsetof(struct A, c) != 0 || offsetof(struct A, i) != 4 || offsetof(struct A, d) != 8 || sizeof(struct A) != 12) return __LINE__;
  if (offsetof(struct B, i) != 4 || sizeof(struct B) != 8) return __LINE__;
  if (sizeof(union U) != 8 || alignof(union U) != 8) return __LINE__;
  union U u; u.d = 0;
  if ((void *)&u.c != (void *)&u.i || (void *)&u.i != (void *)&u.d) return __LINE__;
  if (offsetof(struct N, tail) != 12 || sizeof(struct N) != 16) return __LINE__;
  struct A a = { 'x', 5, 'y' };
  if ((char *)&a.i - (char *)&a != 4) return __LINE__;
  return 0;
}
