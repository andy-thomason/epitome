// clause: 6.10.5
// expect: error
// gcc: yes
// 6.10.5: the line number is greater than zero.
#line 0
int main(void) { return 0; }
