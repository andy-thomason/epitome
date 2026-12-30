// clause: 6.8.4.1
// expect: error
// gcc: yes
// 6.8.4.1: the controlling expression has scalar type.
struct S { int a; };
int main(void) {
  struct S s = { 1 };
  if (s) return 1;
  return 0;
}
