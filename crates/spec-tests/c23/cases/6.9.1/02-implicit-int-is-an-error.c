// clause: 6.9.1
// expect: error
// gcc: yes
// 6.9.1: a function definition has declaration specifiers (no implicit int).
f(void) { return 1; }
int main(void) { return 0; }
