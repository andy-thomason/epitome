// clause: 6.5.3.4
// expect: run
// gcc: yes
// 6.5.3.4: sizeof gives the size in bytes, as size_t; the operand is not
// evaluated (unless a variable length array); alignof takes a type.
#include <stddef.h>
int side(void) { static int n; return ++n; }
void takes(int a[10], int (*p)[10]) { if (sizeof a != sizeof(int *) || sizeof *p != 10 * sizeof(int)) __builtin_trap(); }
struct S { char c; int i; };
int main(void) {
  int n = 0;
  size_t s1 = sizeof(n++), s2 = sizeof n;
  if (n != 0 || s1 != 4 || s2 != 4) return __LINE__;
  if (sizeof(side()) != 4) return __LINE__;
  if (sizeof(int[10]) != 40 || sizeof(struct S) != 8 || sizeof(char) != 1) return __LINE__;
  if (_Generic(sizeof 0, size_t: 1, default: 0) != 1) return __LINE__;
  if (alignof(int) != 4 || alignof(struct S) != 4 || alignof(double) != 8) return __LINE__;
  int arr[10]; takes(arr, &arr);
  if (sizeof "abc" != 4 || sizeof(arr) / sizeof(arr[0]) != 10) return __LINE__;
  return 0;
}
