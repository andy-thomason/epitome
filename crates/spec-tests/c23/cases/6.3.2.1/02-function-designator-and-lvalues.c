// clause: 6.3.2.1
// expect: run
// gcc: yes
// 6.3.2.1: a function designator becomes a pointer to the function; an
// lvalue becomes the value stored, losing its qualifiers; a modifiable
// lvalue is not an array, incomplete or const.
int inc(int x) { return x + 1; }
int main(void) {
  int (*f1)(int) = inc, (*f2)(int) = &inc;
  if (f1 != f2 || (*f1)(1) != 2 || (**f2)(2) != 3 || inc(3) != 4) return __LINE__;
  const int c = 9; volatile int v = 4;
  int x = c + v;
  if (x != 13) return __LINE__;
  int y = 1;
  (y) = 2;
  if (y != 2) return __LINE__;
  return 0;
}
