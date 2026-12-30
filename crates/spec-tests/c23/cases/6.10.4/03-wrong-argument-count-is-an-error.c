// clause: 6.10.4
// expect: error
// gcc: yes
// 6.10.4: the number of arguments matches the parameters.
#define TWO(a, b) a + b
int main(void) { return TWO(1); }
