// clause: 6.7.10
// expect: run
// gcc: yes
// 6.7.10: scalars, aggregates with braces (and elided braces), the rest
// zero; designators; strings; a union initialises its first member; the
// empty initializer {} (C23).
struct P { int x, y; };
struct L { struct P a, b; int tail[3]; };
union U { int i; char c; };
int main(void) {
  int s = { 3 };
  int a[5] = { 1, 2 };
  int b[] = { [3] = 7, 8, [0] = 1 };
  char str[] = "abc"; char fixed[3] = "abc"; char big[6] = "abc";
  struct P p = { .y = 5 };
  struct L l = { 1, 2, 3, 4, { 5 } };               // braces elided
  struct L l2 = { .b.x = 9, .tail[1] = 8 };
  union U u = { 65 };
  int zero[4] = {};
  struct P e = {};
  double d = 3;
  if (s != 3 || a[1] != 2 || a[4] != 0 || sizeof b != 5 * sizeof(int) || b[3] != 7 || b[4] != 8 || b[0] != 1 || b[1] != 0) return __LINE__;
  if (sizeof str != 4 || sizeof fixed != 3 || fixed[2] != 'c' || big[3] != 0 || big[5] != 0) return __LINE__;
  if (p.x != 0 || p.y != 5 || l.a.y != 2 || l.b.x != 3 || l.b.y != 4 || l.tail[0] != 5 || l.tail[2] != 0) return __LINE__;
  if (l2.b.x != 9 || l2.tail[1] != 8 || l2.a.x != 0 || u.c != 'A' || zero[3] != 0 || e.y != 0 || d != 3.0) return __LINE__;
  return 0;
}
