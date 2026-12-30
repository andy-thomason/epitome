// clause: 6.10.4.3
// expect: error
// gcc: yes
// 6.10.4.3: the paste must give a valid token (+ and - do not).
#define CAT(a, b) a ## b
int main(void) { return 1 CAT(+, -) 2; }
