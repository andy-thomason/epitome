// clause: 6.5.2.5
// expect: run
// gcc: yes
// 6.5.2.5: a compound literal is an unnamed object with the type and
// initialiser given, an lvalue, and (in a block) of automatic storage.
struct P { int x, y; };
static int sum(const int *v, int n) { int s = 0; while (n--) s += *v++; return s; }
int main(void) {
  struct P p = (struct P){ .y = 2, .x = 1 };
  if (p.x != 1 || p.y != 2) return __LINE__;
  int *q = (int[]){ 4, 5, 6 };
  if (sum(q, 3) != 15 || sizeof((int[]){ 1, 2, 3, 4 }) != 16) return __LINE__;
  (struct P){ 0, 0 }.x = 3;                     // a modifiable lvalue
  struct P *pp = &(struct P){ 8, 9 };
  pp->x++;
  if (pp->x != 9) return __LINE__;
  const char *s = (const char[]){ "str" };
  if (s[2] != 'r') return __LINE__;
  if ((int){ 5 } != 5 || (struct P){ 1 }.y != 0) return __LINE__;
  return 0;
}
