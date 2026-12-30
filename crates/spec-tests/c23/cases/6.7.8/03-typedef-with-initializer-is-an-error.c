// clause: 6.7.8
// expect: error
// gcc: yes
// 6.7.8: a typedef declaration has no initialiser.
typedef int T = 5;
int main(void) { return 0; }
