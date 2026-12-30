// clause: 6.10.9.2
// expect: run
// gcc: yes
// 6.10.9.2: __STDC_UTF_16__ and __STDC_UTF_32__ say that char16_t and
// char32_t hold UTF-16 and UTF-32; __STDC_IEC_559__ says the floating
// types follow IEC 60559.
#ifndef __STDC_UTF_16__
#error utf16
#endif
#ifndef __STDC_UTF_32__
#error utf32
#endif
#include <uchar.h>
#if __STDC_UTF_16__ != 1 || __STDC_UTF_32__ != 1
#error value
#endif
int main(void) {
#ifdef __STDC_IEC_559__
  if (__STDC_IEC_559__ != 1) return __LINE__;
  if (sizeof(float) != 4 || sizeof(double) != 8) return __LINE__;
#endif
  return u'x' == 'x' && U'x' == 'x' ? 0 : __LINE__;
}
