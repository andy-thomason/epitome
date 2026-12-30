// clause: 6.7.2.1
// expect: error
// gcc: yes
// 6.7.2.1: a flexible array member is the last member.
struct S { int a[]; int b; };
int main(void) { return 0; }
