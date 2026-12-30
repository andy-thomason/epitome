// clause: 6.5.2.2
// expect: run
// gcc: yes
// 6.5.2.2: structures are passed and returned by value: the callee works
// on a copy.
struct S { int a; double b; char name[8]; };
static struct S make(int a) { struct S s = { a, a * 0.5, "nm" }; return s; }
static struct S change(struct S s) { s.a += 100; s.name[0] = 'X'; return s; }
int main(void) {
  struct S s = make(4);
  struct S t = change(s);
  if (s.a != 4 || s.name[0] != 'n' || t.a != 104 || t.name[0] != 'X' || t.b != 2.0) return __LINE__;
  if (make(6).a != 6 || change(make(1)).a != 101) return __LINE__;
  return 0;
}
