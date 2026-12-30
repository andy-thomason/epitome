// clause: 5.1.1.2
// expect: run
// gcc: no: gcc -std=c2x still replaces trigraphs (it is an ISO mode); C23 removed them
// 5.1.1.2 (C23): trigraph sequences are no longer replaced.
int main(void) {
  const char *s = "??=";
  if (s[0] != '?' || s[1] != '?' || s[2] != '=' || s[3] != 0) return __LINE__;
  return 0;
}
