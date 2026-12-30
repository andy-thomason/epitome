// clause: 6.8.4.2
// expect: error
// gcc: yes
// 6.8.4.2: no two case constants in a switch have the same value.
int main(void) {
  switch (1) { case 1: return 1; case 1: return 2; }
  return 0;
}
