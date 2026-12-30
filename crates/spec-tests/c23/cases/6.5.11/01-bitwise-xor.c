// clause: 6.5.11
// expect: run
// gcc: yes
// 6.5.11: ^ on the converted operands, bit by bit.
int main(void) {
  if ((0xF0 ^ 0xFF) != 0x0F || (5 ^ 5) != 0 || (6 ^ 3) != 5 || (-1 ^ 0) != -1) return __LINE__;
  int a = 3, b = 9;
  a ^= b; b ^= a; a ^= b;
  if (a != 9 || b != 3) return __LINE__;
  if ((~0u ^ 0xFFu) != 0xFFFFFF00u) return __LINE__;
  return 0;
}
