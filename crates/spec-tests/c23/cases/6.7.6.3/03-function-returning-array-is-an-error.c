// clause: 6.7.6.3
// expect: error
// gcc: yes
// 6.7.6.3: a function does not return a function or an array.
int f(void)[3];
int main(void) { return 0; }
