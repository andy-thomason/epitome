// clause: 6.8.6.1
// expect: error
// gcc: yes
// 6.8.6.1: the label named by goto is in the function.
int main(void) {
  goto nowhere;
  return 0;
}
