// clause: 6.10.1
// expect: error
// gcc: yes
// 6.10.1: the expression has integer constants only.
#if 1.5 > 1
#endif
int main(void) { return 0; }
