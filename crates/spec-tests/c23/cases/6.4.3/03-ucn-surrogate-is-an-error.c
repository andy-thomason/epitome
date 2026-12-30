// clause: 6.4.3
// expect: error
// gcc: yes
// 6.4.3: nor a surrogate code point.
int main(void) {
  const char *s = "\ud800";
  return s[0];
}
