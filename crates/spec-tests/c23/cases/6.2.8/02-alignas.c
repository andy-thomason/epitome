// clause: 6.2.8
// expect: run
// gcc: yes
// 6.2.8: an alignment specifier strengthens an object's alignment (an
// extended alignment); the address is a multiple of it.
#include <stdint.h>
alignas(64) static char big[10];
struct A { char c; alignas(16) int x; };
int main(void) {
  alignas(32) char local[3];
  alignas(8) char eight;
  if ((uintptr_t)big % 64 != 0) return __LINE__;
  if ((uintptr_t)local % 32 != 0) return __LINE__;
  if ((uintptr_t)&eight % 8 != 0) return __LINE__;
  if (alignof(struct A) != 16 || sizeof(struct A) != 32) return __LINE__;
  return 0;
}
