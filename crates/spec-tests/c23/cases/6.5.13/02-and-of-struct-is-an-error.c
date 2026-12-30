// clause: 6.5.13
// expect: error
// gcc: yes
// 6.5.13: each operand has scalar type.
struct S { int a; };
int main(void) {
  struct S s = { 1 };
  return s && 1;
}
