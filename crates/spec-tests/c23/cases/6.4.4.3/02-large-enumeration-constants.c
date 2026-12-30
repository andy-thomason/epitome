// clause: 6.4.4.3
// expect: run
// gcc: no: gcc 13 does not allow enumeration constants wider than int in C23 mode
// 6.4.4.3 (C23): an enumeration constant that does not fit int gives the
// enumeration a wider type, and the constant has that type.
enum Big { Small = 1, Large = 0x1'0000'0000LL };
int main(void) {
  if (sizeof(Large) != 8 || Large != 4294967296LL) return __LINE__;
  if (sizeof(Small) != 8) return __LINE__;
  return 0;
}
