// clause: 6.4.3
// expect: error
// gcc: no: gcc allows a basic-set universal character name inside a string literal; 6.4.3 does not
// 6.4.3: a universal character name must not designate a character of the
// basic character set (here A) or a control character.
int main(void) {
  const char *s = "A";
  return s[0];
}
