// clause: 6.6
// expect: error
// gcc: yes
// 6.6: the initialiser of an object with static storage duration is a
// constant expression.
int x = 1;
static int y = x + 1;
int main(void) { return y; }
