// clause: 6.8.4.2
// expect: error
// gcc: yes
// 6.8.4.2: at most one default label in a switch.
int main(void) {
  switch (1) { default: return 1; default: return 2; }
}
