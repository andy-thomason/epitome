// clause: 6.5.2.3
// expect: error
// gcc: yes
// 6.5.2.3: the member named must exist in the structure.
struct S { int a; };
int main(void) {
  struct S s = { 1 };
  return s.b;
}
