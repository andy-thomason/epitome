// clause: 6.10.9.1
// expect: run
// gcc: yes
// 6.10.9.1: __DATE__ ("Mmm dd yyyy"), __FILE__, __LINE__, __STDC__ (1),
// __STDC_HOSTED__, __TIME__ ("hh:mm:ss").
#include <string.h>
int main(void) {
  if (__STDC__ != 1) return __LINE__;
  if (__STDC_HOSTED__ != 0 && __STDC_HOSTED__ != 1) return __LINE__;
  const char *d = __DATE__, *t = __TIME__;
  if (strlen(d) != 11 || d[3] != ' ' || d[6] != ' ') return __LINE__;
  if (strlen(t) != 8 || t[2] != ':' || t[5] != ':') return __LINE__;
  if (d[4] != ' ' && (d[4] < '0' || d[4] > '3')) return __LINE__;   // the day: a space or a digit first
  if (strstr(__FILE__, "mandatory-macros.c") == 0) return __LINE__;
  if (__LINE__ != 15) return __LINE__;
  return 0;
}
