// clause: 6.3.1.1
// expect: run
// gcc: yes
// 6.3.1.1: operands of a type narrower than int are promoted to int.
int main(void) {
  char a = 100, b = 100;
  if (sizeof(a + b) != sizeof(int) || a + b != 200) return __LINE__;
  unsigned char u = 200, v = 100;
  if (u + v != 300) return __LINE__;
  unsigned short us = 65535;
  if (us + us != 131070) return __LINE__;
  if (sizeof(+a) != sizeof(int) || sizeof(-us) != sizeof(int)) return __LINE__;
  if (~(unsigned char)0x0F != -16) return __LINE__;
  return 0;
}
