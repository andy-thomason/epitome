// clause: 6.2.3
// expect: run
// gcc: yes
// 6.2.3: each structure or union has its own name space for members.
struct a { int x; };
struct b { char x; long y; };
int main(void) {
  struct a p = { 1 };
  struct b q = { 'c', 2 };
  return p.x == 1 && q.x == 'c' && q.y == 2 ? 0 : __LINE__;
}
