// clause: 5.2.2
// expect: run
// gcc: yes
// 5.2.2: the values of the single-character escape sequences (the
// execution character set here is ASCII-compatible).
int main(void) {
  if ('\a' != 7 || '\b' != 8 || '\t' != 9 || '\n' != 10) return __LINE__;
  if ('\v' != 11 || '\f' != 12 || '\r' != 13) return __LINE__;
  if ('\\' != 92 || '\'' != 39 || '\"' != 34 || '\?' != 63) return __LINE__;
  return 0;
}
