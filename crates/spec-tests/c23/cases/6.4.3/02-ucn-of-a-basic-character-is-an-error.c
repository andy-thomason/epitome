// clause: 6.4.3
// expect: error
// gcc: yes
// 6.4.3: a universal character name must not designate a character of the
// basic character set (here A) or a control character.
int main(void) {
  const char *s = "\u0041";
  return s[0];
}
