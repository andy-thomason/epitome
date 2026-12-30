// clause: 6.4.4.4
// expect: run
// gcc: yes
// 6.4.4.4: u8'x' has type char8_t (C23), u'x' char16_t, U'x' char32_t and
// L'x' wchar_t; the value is that of the character in that encoding.
#include <wchar.h>
#include <uchar.h>
int main(void) {
  if (u8'a' != 97 || u'a' != 97 || U'a' != 97 || L'a' != 97) return __LINE__;
  if (u'\u20ac' != 0x20AC || U'\U0001F600' != 0x1F600 || L'\u20ac' != 0x20AC) return __LINE__;
  if (sizeof(u'a') != 2 || sizeof(U'a') != 4 || sizeof(L'a') != sizeof(wchar_t)) return __LINE__;
  if (u8'a' - 1 != 96) return __LINE__;
  return 0;
}
