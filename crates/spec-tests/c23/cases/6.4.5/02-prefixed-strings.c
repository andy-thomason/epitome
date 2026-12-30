// clause: 6.4.5
// expect: run
// gcc: yes
// 6.4.5: u8, u, U and L prefixes give UTF-8, char16_t, char32_t and
// wchar_t strings; adjacent strings, one prefixed, take the prefix.
#include <wchar.h>
#include <uchar.h>
int main(void) {
  if (sizeof(u8"abc") != 4) return __LINE__;
  if (sizeof(u"abc") != 4 * sizeof(char16_t) || sizeof(U"abc") != 4 * sizeof(char32_t)) return __LINE__;
  if (sizeof(L"abc") != 4 * sizeof(wchar_t)) return __LINE__;
  if (sizeof(u"ab" "cd") != 5 * sizeof(char16_t)) return __LINE__;
  if (sizeof(L"ab" "cd") != 5 * sizeof(wchar_t)) return __LINE__;
  const char32_t *s = U"xyz";
  if (s[0] != 'x' || s[3] != 0) return __LINE__;
  const wchar_t *w = L"w\u00e9";
  if (w[1] != 0xE9 || w[2] != 0) return __LINE__;
  return 0;
}
