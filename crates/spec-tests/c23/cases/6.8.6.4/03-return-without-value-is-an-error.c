// clause: 6.8.6.4
// expect: error
// gcc: yes
// 6.8.6.4: a function returning a value does not have a return without one.
int f(void) { return; }
int main(void) { return 0; }
