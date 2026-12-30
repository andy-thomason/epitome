// clause: 6.9.2
// expect: error
// gcc: yes
// 6.9.2: an object with external linkage has at most one definition (here
// two initialisers).
int x = 1;
int x = 2;
int main(void) { return x; }
