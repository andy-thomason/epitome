// clause: 6.5.3.3
// expect: error
// gcc: yes
// 6.5.3.3: the operand of ! has scalar type.
struct S { int a; };
int main(void) {
  struct S s = { 1 };
  return !s;
}
