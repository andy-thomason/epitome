// clause: 6.9.1
// expect: run
// gcc: yes
// 6.9.1: the return type and parameters; parameters are local objects that
// can be modified; an array or function parameter is a pointer; recursion;
// a function declared before use; return of a pointer to a static.
#include <stddef.h>
static unsigned long fact(unsigned n) { return n <= 1 ? 1 : n * fact(n - 1); }
static int is_even(unsigned n); static int is_odd(unsigned n);
static int is_even(unsigned n) { return n == 0 ? 1 : is_odd(n - 1); }
static int is_odd(unsigned n) { return n == 0 ? 0 : is_even(n - 1); }
static int count(int arr[], size_t n) { int c = 0; while (n--) c += arr[n] > 0; return c; }
static int param_modified(int x) { x += 10; return x; }
static int *where(void) { static int s = 42; return &s; }
static int call(int f(int), int v) { return f(v); }
int main(void) {
  int arr[4] = { 1, -1, 2, 0 }, v = 5;
  if (fact(10) != 3628800 || !is_even(10) || is_odd(10) || count(arr, 4) != 2) return __LINE__;
  if (param_modified(v) != 15 || v != 5 || *where() != 42 || call(param_modified, 1) != 11) return __LINE__;
  return 0;
}
