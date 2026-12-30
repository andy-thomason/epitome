// clause: 6.7
// expect: error
// gcc: yes
// 6.7: all declarations of one object in a scope have compatible types.
extern int x;
extern long x;
int main(void) { return 0; }
