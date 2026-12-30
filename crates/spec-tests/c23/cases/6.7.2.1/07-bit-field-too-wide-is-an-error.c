// clause: 6.7.2.1
// expect: error
// gcc: yes
// 6.7.2.1: a bit-field is no wider than its type.
struct S { int f : 40; };
int main(void) { return 0; }
