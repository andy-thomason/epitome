// clause: 5.1.1.1
// expect: run
// gcc: yes
// 5.1.1.1: a translation unit is the source after preprocessing; functions
// and objects with internal linkage are private to it.
static int twice(int x) { return 2 * x; }
static int base = 20;
int main(void) { return twice(base) == 40 ? 0 : __LINE__; }
