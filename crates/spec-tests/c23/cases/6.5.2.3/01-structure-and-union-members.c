// clause: 6.5.2.3
// expect: run
// gcc: yes
// 6.5.2.3: . and ->; members of a union overlay each other; an
// anonymous structure or union's members are members of the outer one; a
// flexible array member; a member of a returned structure.
#include <stdlib.h>
struct In { int x, y; };
struct Out { struct In in; union { int i; float f; }; struct { char c; short s; }; int tail[]; };
static struct In pt(void) { return (struct In){ 3, 4 }; }
int main(void) {
  struct Out o = { .in = { 1, 2 }, .i = 7, .c = 'q', .s = 9 };
  struct Out *p = &o;
  if (o.in.x != 1 || p->in.y != 2 || (*p).i != 7 || o.c != 'q' || p->s != 9) return __LINE__;
  union U { int i; unsigned char b[4]; } u = { 0x01020304 };
  if (u.b[0] != 4) return __LINE__;
  if (pt().x != 3 || pt().y != 4) return __LINE__;
  struct Out *h = malloc(sizeof(struct Out) + 3 * sizeof(int));
  h->tail[2] = 5;
  if (h->tail[2] != 5 || sizeof(struct Out) % alignof(struct Out) != 0) return __LINE__;
  free(h);
  return 0;
}
