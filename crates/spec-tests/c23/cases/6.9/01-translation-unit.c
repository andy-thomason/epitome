// clause: 6.9
// expect: run
// gcc: yes
// 6.9: a translation unit is a sequence of external declarations: function
// definitions and declarations, in any order, with use after declaration.
int later(int);
static int helper(void);
int value = 3;
int main(void) { return later(value) + helper() == 9 + 4 ? 0 : __LINE__; }
int later(int x) { return x * x; }
static int helper(void) { return 4; }
