// clause: 6.7.10
// expect: error
// gcc: yes
// 6.7.10: a designator names a member of the type.
struct P { int x; };
int main(void) {
  struct P p = { .z = 1 };
  return p.x;
}
