// clause: 6.5.3.2
// expect: run
// gcc: yes
// 6.5.3.2: &*p is p and *&x is x; & of a subscript or member; & and * of a
// function; & of an array gives a pointer to the array.
struct S { int a; double b; } s = { 1, 2.0 };
int fn(void) { return 3; }
int main(void) {
  int x = 7; int *p = &x;
  if (&*p != p || *&x != 7 || &*&x != &x) return __LINE__;
  int a[4] = { 1, 2, 3, 4 };
  if (&a[2] != a + 2 || &*(a + 1) != &a[1]) return __LINE__;
  if (&s.b != (double *)((char *)&s + 8) || *&s.a != 1) return __LINE__;
  int (*f1)(void) = &fn, (*f2)(void) = *fn;
  if (f1 != f2 || (*f1)() != 3) return __LINE__;
  int (*pa)[4] = &a;
  if (**pa != 1) return __LINE__;
  int *null = 0;
  if (&*null != 0) return __LINE__;           // &* cancel without evaluating the indirection
  return 0;
}
