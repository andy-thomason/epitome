// clause: 5.1.1.2
// expect: run
// gcc: yes
// 5.1.1.2 phases 2 and 6: a backslash and a newline are removed (even in
// the middle of a token), and adjacent string literals are one.
int main(void) {
  int val\
ue = 3;
  if (value != 3) return __LINE__;
  const char *s = "ab" "cd" "ef";
  if (s[0] != 'a' || s[5] != 'f' || s[6] != 0) return __LINE__;
  if (sizeof("ab" "cd") != 5) return __LINE__;
  char c = '\
x';
  (void)c;
  return 0;
}
