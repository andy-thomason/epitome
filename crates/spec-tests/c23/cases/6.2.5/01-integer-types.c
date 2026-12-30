// clause: 6.2.5
// expect: run
// gcc: yes
// 6.2.5: the standard integer types, their relative sizes, and that signed
// and unsigned versions of a type are the same size.
int main(void) {
  if (sizeof(char) != 1) return __LINE__;
  if (!(sizeof(short) <= sizeof(int) && sizeof(int) <= sizeof(long) && sizeof(long) <= sizeof(long long))) return __LINE__;
  if (sizeof(signed char) != sizeof(unsigned char) || sizeof(short) != sizeof(unsigned short)) return __LINE__;
  if (sizeof(int) != sizeof(unsigned) || sizeof(long) != sizeof(unsigned long) || sizeof(long long) != sizeof(unsigned long long)) return __LINE__;
  if (sizeof(short) < 2 || sizeof(int) < 2 || sizeof(long) < 4 || sizeof(long long) < 8) return __LINE__;
  if ((unsigned char)-1 != 255) return __LINE__;
  if ((unsigned short)-1 != 65535) return __LINE__;
  return 0;
}
