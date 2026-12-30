// clause: 6.5.4
// expect: error
// gcc: yes
// 6.5.4: unless the type is void, both the type and the operand are scalar.
struct S { int a; };
int main(void) {
  int x = 1;
  struct S s = (struct S)x;
  return s.a;
}
