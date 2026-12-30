// clause: 6.9.1
// expect: error
// gcc: yes
// 6.9.1: a function is defined once.
int f(void) { return 1; }
int f(void) { return 2; }
int main(void) { return 0; }
