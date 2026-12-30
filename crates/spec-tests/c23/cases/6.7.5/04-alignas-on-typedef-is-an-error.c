// clause: 6.7.5
// expect: error
// gcc: yes
// 6.7.5: not in a typedef declaration.
typedef alignas(16) int T;
int main(void) { return 0; }
