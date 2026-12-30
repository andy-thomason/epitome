// clause: 6.8.1
// expect: error
// gcc: yes
// 6.8.1: a label name is declared once in a function.
int main(void) {
dup: ;
dup: ;
  return 0;
}
