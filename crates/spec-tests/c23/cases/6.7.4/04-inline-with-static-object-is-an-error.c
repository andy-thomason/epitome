// clause: 6.7.4
// expect: error
// gcc: yes
// 6.7.4: an inline function with external linkage does not define a
// modifiable object with static storage duration.
inline int counter(void) { static int n; return ++n; }
int main(void) { return counter() - 1; }
