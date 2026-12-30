// clause: 6.7.10
// expect: run
// gcc: yes
// 6.7.10: a static object without an initialiser is zeroed (pointers null,
// floating zero); an automatic one with an initialiser list has unlisted
// members zeroed; an automatic initialiser may be any expression.
struct S { int a; double d; int *p; char c[3]; };
static struct S zs;
int f(int x) { return x * 3; }
int main(void) {
  if (zs.a != 0 || zs.d != 0.0 || zs.p != 0 || zs.c[2] != 0) return __LINE__;
  int k = f(4);
  int arr[3] = { f(1), k, k + 1 };
  struct S local = { f(2) };
  if (arr[0] != 3 || arr[2] != 13 || local.a != 6 || local.d != 0.0 || local.p || local.c[1]) return __LINE__;
  int n = 2;
  struct S two[2] = { [1] = { n } };
  return two[1].a == 2 && two[0].a == 0 ? 0 : __LINE__;
}
