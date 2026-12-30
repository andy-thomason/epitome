// clause: 6.5.12
// expect: run
// gcc: yes
// 6.5.12: | on the converted operands, bit by bit.
int main(void) {
  if ((0xF0 | 0x0F) != 0xFF || (5 | 2) != 7 || (0 | 0) != 0 || (-256 | 0xFF) != -1) return __LINE__;
  unsigned flags = 0;
  flags |= 1u << 3; flags |= 1u << 0;
  if (flags != 9) return __LINE__;
  if (sizeof((short)1 | (short)2) != sizeof(int)) return __LINE__;
  return 0;
}
