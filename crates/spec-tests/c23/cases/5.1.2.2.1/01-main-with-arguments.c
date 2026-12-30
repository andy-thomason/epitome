// clause: 5.1.2.2.1
// expect: run
// gcc: yes
// 5.1.2.2.1: main(int argc, char *argv[]): argc is not negative, argv[argc]
// is a null pointer, and argv[0] (if argc > 0) is the program name.
int main(int argc, char *argv[]) {
  if (argc < 1) return __LINE__;
  if (argv[argc] != 0) return __LINE__;
  if (argv[0] == 0 || argv[0][0] == 0) return __LINE__;
  // The parameters may be modified.
  argc = 7;
  argv = 0;
  if (argc != 7 || argv) return __LINE__;
  return 0;
}
