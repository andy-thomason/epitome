// Drives reductions_across_calls.ll.
#include <stdio.h>
#include <string.h>
void f(const void *, unsigned long long *);
__attribute__((noinline)) void clobber(void) {
#ifdef __aarch64__
  __asm__ volatile("movi v0.2d, #0\n movi v8.2d, #0\n movi v16.2d, #0\n movi v29.2d, #0\n movi v30.2d, #0\n"
                   "movi v31.2d, #0\n" ::: "v0", "v8", "v16", "v29", "v30", "v31", "memory");
#endif
}
int main(void) {
  _Alignas(16) unsigned char in[16] = {1, 0x92, 7, 0x40, 0xff, 0x13, 0x85, 0xc1, 9, 0x77, 0xa0, 0x3f, 0, 0x80, 0x5b, 0x42};
  unsigned long long out[32] = {0};
  f(in, out);
  for (int i = 0; i < 32; i++) printf("%llx\n", out[i]);
  return 0;
}
