// Drives constant_masks.ll.
#include <stdio.h>
#include <string.h>
void f0(const void *, const void *, void *), f1(const void *, const void *, void *), f2(const void *, const void *, void *), f3(const void *, const void *, void *), f4(const void *, const void *, void *), f5(const void *, const void *, void *), f6(const void *, const void *, void *), f7(const void *, const void *, void *), f8(const void *, const void *, void *), f9(const void *, const void *, void *), f10(const void *, const void *, void *), f11(const void *, const void *, void *), f12(const void *, const void *, void *), f13(const void *, const void *, void *), f14(const void *, const void *, void *), f15(const void *, const void *, void *), f16(const void *, const void *, void *), f17(const void *, const void *, void *), f18(const void *, const void *, void *), f19(const void *, const void *, void *), f20(const void *, const void *, void *), f21(const void *, const void *, void *), f22(const void *, const void *, void *), f23(const void *, const void *, void *), f24(const void *, const void *, void *), f25(const void *, const void *, void *), f26(const void *, const void *, void *), f27(const void *, const void *, void *), f28(const void *, const void *, void *), f29(const void *, const void *, void *), f30(const void *, const void *, void *), f31(const void *, const void *, void *), f32(const void *, const void *, void *), f33(const void *, const void *, void *), f34(const void *, const void *, void *), f35(const void *, const void *, void *), f36(const void *, const void *, void *);
static void (*const fs[])(const void *, const void *, void *) = {f0, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11, f12, f13, f14, f15, f16, f17, f18, f19, f20, f21, f22, f23, f24, f25, f26, f27, f28, f29, f30, f31, f32, f33, f34, f35, f36};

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
