// clause: 6.8.2
// expect: error
// gcc: yes
// 6.8.2 and 6.8.6.1: a goto does not jump into the scope of a variable
// length array.
int main(void) {
  int n = 3;
  goto inside;
  {
    int vla[n];
inside:
    vla[0] = 1;
  }
  return 0;
}
