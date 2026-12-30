// clause: 5.1.2.2.1
// expect: run
// gcc: yes
// 5.1.2.2.1: int main(void) is a permitted form; objects with static
// storage duration are initialised before it starts.
static int a = 5;
static int b[3] = {1, 2, 3};
static const char *s = "start";
int main(void) {
  if (a != 5 || b[2] != 3 || s[0] != 's') return __LINE__;
  return 0;
}
