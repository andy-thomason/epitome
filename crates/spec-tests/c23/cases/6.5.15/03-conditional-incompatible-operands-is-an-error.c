// clause: 6.5.15
// expect: error
// gcc: yes
// 6.5.15: the second and third operands must be of matching kinds.
struct S { int a; };
int main(void) {
  struct S s = { 1 };
  int c = 1;
  return (c ? 1 : s).a;
}
