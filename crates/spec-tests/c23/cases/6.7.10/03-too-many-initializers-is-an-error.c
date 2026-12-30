// clause: 6.7.10
// expect: error
// gcc: yes
// 6.7.10: there are no more initialisers than members or elements.
int main(void) {
  int a[2] = { 1, 2, 3 };
  return a[0];
}
