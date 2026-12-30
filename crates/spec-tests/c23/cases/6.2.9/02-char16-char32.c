// clause: 6.2.9
// expect: run
// gcc: yes
// 6.2.9: UTF-16 and UTF-32 character constants.
#include <uchar.h>
int main(void) {
  char16_t a = u'\u20ac';       // euro sign
  char32_t b = U'\U0001F600';
  if (a != 0x20AC || b != 0x1F600) return __LINE__;
  if (sizeof(char16_t) != 2 || sizeof(char32_t) != 4) return __LINE__;
  return 0;
}
