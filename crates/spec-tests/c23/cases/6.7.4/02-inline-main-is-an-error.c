// clause: 6.7.4
// expect: error
// gcc: yes
// 6.7.4: main is not an inline function.
inline int main(void) { return 0; }
