// clause: 5.1.1.1
// expect: run
// gcc: yes
// 5.1.1.1: a program is made of translation units; an identifier with
// external linkage that is declared and never needs a definition does not
// have to be defined (here it is only the operand of sizeof).
extern int never_defined;
extern int never_called(void);
int main(void) {
  if (sizeof never_defined != sizeof(int)) return __LINE__;
  if (sizeof(never_called()) != sizeof(int)) return __LINE__;
  return 0;
}
