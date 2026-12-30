// clause: 6.10.5
// expect: run
// gcc: yes
// 6.10.5: #line n makes the next line number n; #line n "file" also
// changes __FILE__; the argument can come from macro expansion.
#include <string.h>
#define FILE_NAME "renamed.c"
int main(void) {
#line 1000
  if (__LINE__ != 1000) return 1;
  if (__LINE__ != 1001) return 2;
#line 50 "other.c"
  if (__LINE__ != 50 || strcmp(__FILE__, "other.c") != 0) return 3;
#define NUM 700
#line NUM FILE_NAME
  if (__LINE__ != 700 || strcmp(__FILE__, "renamed.c") != 0) return 4;
  return 0;
}
