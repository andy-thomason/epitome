// clause: 5.1.2.1
// expect: run
// gcc: no: gcc 13 has neither stdbit.h nor stdckdint.h
// 5.1.2.1 (C23): <stdbit.h> and <stdckdint.h> are freestanding headers.
#include <stdbit.h>
#include <stdckdint.h>
int main(void) {
  int r;
  if (ckd_add(&r, 1, 2) || r != 3) return __LINE__;
  if (stdc_count_ones((unsigned)7) != 3) return __LINE__;
  return 0;
}
