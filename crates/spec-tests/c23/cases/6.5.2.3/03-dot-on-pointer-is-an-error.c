// clause: 6.5.2.3
// expect: error
// gcc: yes
// 6.5.2.3: . needs a structure or union, -> a pointer to one.
struct S { int a; };
int main(void) {
  struct S s = { 1 };
  struct S *p = &s;
  return p.a;
}
