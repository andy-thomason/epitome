// clause: 6.8.6.2
// expect: error
// gcc: yes
// 6.8.6.2: continue appears only in a loop body.
int main(void) {
  continue;
  return 0;
}
