// clause: 6.7.6.2
// expect: error
// gcc: yes
// 6.7.6.2: the size of an array is greater than zero.
int a[-1];
int main(void) { return 0; }
