// clause: 6.7.6.2
// expect: error
// gcc: yes
// 6.7.6.2: the element type is not a function type.
int f[3](void);
int main(void) { return 0; }
