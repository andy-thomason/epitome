// clause: 5.2.1
// expect: run
// gcc: yes
// 5.2.1: the basic character set, and in the execution set: the digits are
// contiguous and in order, a basic character has a nonnegative value, and
// the null character has the value 0.
int main(void) {
  const char *basic = "abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789 !\"#%&'()*+,-./:;<=>?[\\]^_{|}~";
  for (const char *p = basic; *p; p++) if (*p <= 0) return __LINE__;
  for (int d = 0; d < 10; d++) if ('0' + d != "0123456789"[d]) return __LINE__;
  if ('9' - '0' != 9) return __LINE__;
  if ('\0' != 0 || sizeof('a') != sizeof(int)) return __LINE__;
  if ('\t' <= 0 || '\n' <= 0 || '\v' <= 0 || '\f' <= 0 || '\r' <= 0) return __LINE__;
  return 0;
}
