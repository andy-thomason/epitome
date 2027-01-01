// Drives nested_results.ll.
#include <stdio.h>
void f(const void *, void *);
int main(void) {
  _Alignas(16) unsigned char in[128], out[144] = {0};
  for (int i = 0; i < 128; i++) in[i] = i * 7 + 1;
  f(in, out);
  for (int i = 0; i < 144; i++) printf("%02x%s", out[i], i % 16 == 15 ? "\n" : "");
  return 0;
}
