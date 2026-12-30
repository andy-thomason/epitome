// clause: 6.4.3
// expect: run
// gcc: yes
// 6.4.3: a universal character name in a string literal stands for the
// character, here encoded in UTF-8 (1 to 4 bytes).
int main(void) {
  const unsigned char *a = (const unsigned char *)"\u00e9";
  if (a[0] != 0xC3 || a[1] != 0xA9 || a[2] != 0) return __LINE__;
  const unsigned char *b = (const unsigned char *)"\u20ac";
  if (b[0] != 0xE2 || b[1] != 0x82 || b[2] != 0xAC || b[3] != 0) return __LINE__;
  const unsigned char *c = (const unsigned char *)"\U0001F600";
  if (c[0] != 0xF0 || c[1] != 0x9F || c[2] != 0x98 || c[3] != 0x80 || c[4] != 0) return __LINE__;
  if (u'\u00e9' != 0xE9 || U'\U0001F600' != 0x1F600) return __LINE__;
  if (sizeof(u"\u00e9") != 4 || sizeof(U"\u00e9") != 8) return __LINE__;
  return 0;
}
