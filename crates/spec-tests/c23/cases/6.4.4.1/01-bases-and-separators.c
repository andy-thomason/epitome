// clause: 6.4.4.1
// expect: run
// gcc: no: gcc 13 does not take binary constants or digit separators in C23 mode without a warning
// 6.4.4.1: decimal, octal, hexadecimal and (C23) binary constants, and
// (C23) digit separators.
int main(void) {
  if (0 != 00 || 017 != 15 || 0x1F != 31 || 0Xff != 255 || 0b101 != 5 || 0B11 != 3) return __LINE__;
  if (1'000'000 != 1000000 || 0xFF'FF != 65535 || 0b1'0 != 2 || 1'2'3 != 123) return __LINE__;
  return 0;
}
