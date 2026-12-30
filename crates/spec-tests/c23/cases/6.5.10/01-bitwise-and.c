// clause: 6.5.10
// expect: run
// gcc: yes
// 6.5.10: & on the converted operands, bit by bit.
int main(void) {
  if ((0xF0 & 0x3C) != 0x30 || (-1 & 0xFF) != 0xFF || (6 & 3) != 2 || (5 & 0) != 0) return __LINE__;
  if (sizeof((char)1 & (char)1) != sizeof(int) || sizeof(1L & 1) != sizeof(long)) return __LINE__;
  if ((0x12345678u & 0xFFFF0000u) != 0x12340000u) return __LINE__;
  int flags = 5;
  return (flags & 4) && !(flags & 2) ? 0 : __LINE__;
}
