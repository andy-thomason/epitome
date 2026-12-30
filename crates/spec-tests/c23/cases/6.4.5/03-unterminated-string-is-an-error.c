// clause: 6.4.5
// expect: error
// gcc: yes
// 6.4.5: a string literal cannot contain an unescaped newline.
int main(void) {
  const char *s = "abc
  def";
  return s[0];
}
