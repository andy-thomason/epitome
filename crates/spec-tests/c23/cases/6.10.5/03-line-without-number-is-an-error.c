// clause: 6.10.5
// expect: error
// gcc: yes
// 6.10.5: #line has a digit sequence.
#line abc
int main(void) { return 0; }
