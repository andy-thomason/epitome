// clause: 6.2.9
// expect: run
// gcc: yes
// 6.2.9 (C23): u8, u and U string literals are in UTF-8, UTF-16 and UTF-32.
#include <uchar.h>
int main(void) {
  const char *s = (const char *)u8"é";       // U+00E9 is C3 A9 in UTF-8
  if ((unsigned char)s[0] != 0xC3 || (unsigned char)s[1] != 0xA9 || s[2] != 0) return __LINE__;
  if (sizeof(u8"é") != 3) return __LINE__;
  if (sizeof(u"\U0001F600") != 2 * sizeof(char16_t) + sizeof(char16_t)) return __LINE__;  // a surrogate pair and a null
  if (sizeof(U"\U0001F600") != 2 * sizeof(char32_t)) return __LINE__;
  return 0;
}
