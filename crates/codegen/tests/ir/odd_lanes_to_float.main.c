// Drives odd_lanes_to_float.ll.
#include <stdio.h>
#include <string.h>
void f0(const void *, const void *, void *), f1(const void *, const void *, void *);
static void (*const fs[])(const void *, const void *, void *) = {f0, f1};

int main(void) {
  _Alignas(16) unsigned char a[32], b[32];
  for (int i = 0; i < 32; i++) a[i] = i * 57 + 3, b[i] = i * 101 + 90;
  for (unsigned i = 0; i < sizeof fs / sizeof *fs; i++) {
    _Alignas(16) unsigned char o[32];
    memset(o, 0xa5, sizeof o);
    fs[i](a, b, o);
    printf("%u:", i);
    for (unsigned j = 0; j < sizeof o; j++) printf(" %02x", o[j]);
    printf("\n");
  }
  return 0;
}
