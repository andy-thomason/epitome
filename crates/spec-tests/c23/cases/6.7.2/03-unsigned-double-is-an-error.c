// clause: 6.7.2
// expect: error
// gcc: yes
// 6.7.2: unsigned applies to integer types only.
unsigned double d;
int main(void) { return 0; }
