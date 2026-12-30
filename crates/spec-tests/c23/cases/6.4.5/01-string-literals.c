// clause: 6.4.5
// expect: run
// gcc: yes
// 6.4.5: a string literal has static storage, an array of char with a
// null added; adjacent ones are concatenated, escape sequences are processed.
#include <string.h>
int main(void) {
  if (sizeof("abc") != 4 || sizeof("") != 1) return __LINE__;
  if (sizeof("a\0b") != 4 || strlen("a\0b") != 1) return __LINE__;
  if (strcmp("ab" "cd" "ef", "abcdef") != 0) return __LINE__;
  if (strcmp("\x41" "B", "AB") != 0 || strcmp("\101\102", "AB") != 0) return __LINE__;
  if (strcmp("tab\there", "tab" "\t" "here") != 0) return __LINE__;
  const char *p = "static"; const char *q = "static";
  if (strcmp(p, q) != 0) return __LINE__;
  if (*"xyz" != 'x' || "xyz"[2] != 'z') return __LINE__;
  return 0;
}
