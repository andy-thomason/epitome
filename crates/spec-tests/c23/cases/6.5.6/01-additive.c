// clause: 6.5.6
// expect: run
// gcc: yes
// 6.5.6: pointer plus integer scales by the element size; the difference of
// two pointers into one array is the number of elements, a ptrdiff_t.
#include <stddef.h>
int main(void) {
  int a[6] = { 0, 1, 2, 3, 4, 5 };
  int *p = a + 2, *q = a + 5;
  if (*(p + 1) != 3 || *(q - 2) != 3 || 1 + p != a + 3) return __LINE__;
  if (q - p != 3 || p - q != -3 || (char *)q - (char *)p != 12) return __LINE__;
  if (_Generic(q - p, ptrdiff_t: 1, default: 0) != 1) return __LINE__;
  int *end = a + 6;                         // one past the end
  if (end - a != 6 || !(end > q)) return __LINE__;
  if (5 - 3 != 2 || 1.5 + 2 != 3.5 || 'a' + 1 != 'b') return __LINE__;
  double d[3] = { 1, 2, 3 }; double *dp = d;
  if (*(dp + 2) != 3.0 || (dp + 2) - dp != 2) return __LINE__;
  return 0;
}
