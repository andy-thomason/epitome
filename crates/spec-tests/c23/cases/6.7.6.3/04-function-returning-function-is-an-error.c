// clause: 6.7.6.3
// expect: error
// gcc: yes
// 6.7.6.3: nor a function.
int f(void)(void);
int main(void) { return 0; }
