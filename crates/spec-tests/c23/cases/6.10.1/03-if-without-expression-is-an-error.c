// clause: 6.10.1
// expect: error
// gcc: yes
// 6.10.1: #if has a constant expression.
#if
#endif
int main(void) { return 0; }
