// clause: 6.2.8
// expect: run
// gcc: yes
// 6.2.8: alignof is a power of two, at least the type's own requirement,
// and the structure's is that of its most aligned member.
#include <stddef.h>
#include <stdint.h>
struct S { char c; double d; };
int main(void) {
  if (alignof(char) != 1 || alignof(short) != 2 || alignof(int) != 4 || alignof(double) != 8) return __LINE__;
  if (alignof(struct S) != alignof(double) || sizeof(struct S) != 16) return __LINE__;
  if (alignof(max_align_t) < alignof(long double) || alignof(max_align_t) < alignof(long long)) return __LINE__;
  if (offsetof(struct S, d) != 8) return __LINE__;
  return 0;
}
