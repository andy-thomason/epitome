// clause: 6.7.6.3
// expect: run
// gcc: yes
// 6.7.6.3: parameter types adjust (array to pointer, function to pointer);
// f(void) has none; an ellipsis; (C23) f() has none too and an unnamed
// parameter may appear in a definition.
#include <stdarg.h>
static int adjust(int a[10], int g(int), int (*h)(int)) { return sizeof a == sizeof(int *) && g == h; }
static int id(int x) { return x; }
static int none() { return 4; }
static int unnamed(int, double) { return 5; }
static int var(int n, ...) { va_list ap; va_start(ap, n); int s = 0; while (n--) s += va_arg(ap, int); va_end(ap); return s; }
static int only_dots(...) { return 6; }
int main(void) {
  int arr[10];
  if (!adjust(arr, id, id)) return __LINE__;
  if (none() != 4 || unnamed(1, 2.0) != 5 || var(3, 1, 2, 3) != 6 || only_dots() != 6) return __LINE__;
  return 0;
}
