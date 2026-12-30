// clause: 6.10.8
// expect: run
// gcc: yes
// 6.10.8: a # alone on a line has no effect.
#
  #
/* a comment */ #
int main(void) {
#
  return 0;
}
