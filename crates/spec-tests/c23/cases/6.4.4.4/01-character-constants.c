// clause: 6.4.4.4
// expect: run
// gcc: yes
// 6.4.4.4: a character constant has type int and the value of the
// character (as char, so signed here); escapes: simple, octal, hexadecimal.
int main(void) {
  if ('a' != 97 || 'A' != 65 || '0' != 48 || ' ' != 32) return __LINE__;
  if (sizeof('a') != sizeof(int)) return __LINE__;
  if ('\n' != 10 || '\0' != 0 || '\\' != 92 || '\'' != 39 || '\"' != 34) return __LINE__;
  if ('\101' != 'A' || '\x41' != 'A' || '\7' != 7 || '\x7' != 7 || '\177' != 127) return __LINE__;
  if ('\xff' != -1) return __LINE__;                       // char is signed here
  return 0;
}
