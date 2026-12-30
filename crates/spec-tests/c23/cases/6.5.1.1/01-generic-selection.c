// clause: 6.5.1.1
// expect: run
// gcc: yes
// 6.5.1.1: the controlling expression is not evaluated; its type (after
// lvalue conversion: qualifiers dropped, arrays and functions become
// pointers) picks the association, else default.
int count;
int side(void) { count++; return 0; }
int f(void) { return 0; }
int main(void) {
  int i = 0; const int ci = 0; const char *s = "x"; int arr[3]; double d = 0;
  if (_Generic(i, int: 1, long: 2, default: 3) != 1) return __LINE__;
  if (_Generic(ci, int: 1, default: 3) != 1) return __LINE__;         // const dropped
  if (_Generic(arr, int *: 1, int(*)[3]: 2, default: 3) != 1) return __LINE__;
  if (_Generic("abc", char *: 1, default: 3) != 1) return __LINE__;
  if (_Generic(s, const char *: 1, char *: 2, default: 3) != 1) return __LINE__;
  if (_Generic(f, int (*)(void): 1, default: 3) != 1) return __LINE__;
  if (_Generic(d, float: 1, int: 2, default: 3) != 3) return __LINE__;
  if (_Generic(1.0f, float: 1, double: 2) != 1) return __LINE__;
  if (_Generic(side(), int: 1, default: 3) != 1 || count != 0) return __LINE__;
  if (_Generic((char)1, char: 1, int: 2) != 1) return __LINE__;
  return 0;
}
