// clause: 6.7.5
// expect: run
// gcc: yes
// 6.7.5: alignas(constant) or alignas(type); it can be on objects and
// members, not weaker than the natural alignment; alignas(0) has no effect.
#include <stdint.h>
alignas(16) int a;
alignas(double) char b;
alignas(0) int c;
struct S { alignas(32) char x; char y; };
int main(void) {
  alignas(64) static char s[3];
  alignas(16) alignas(32) char two;           // the strictest applies
  if ((uintptr_t)&a % 16 || (uintptr_t)&b % alignof(double) || (uintptr_t)s % 64 || (uintptr_t)&two % 32) return __LINE__;
  if (alignof(struct S) != 32 || sizeof(struct S) != 32) return __LINE__;
  if (alignof(typeof(c)) != alignof(int)) return __LINE__;
  return 0;
}
