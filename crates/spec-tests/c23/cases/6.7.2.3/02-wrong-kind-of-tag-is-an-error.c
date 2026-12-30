// clause: 6.7.2.3
// expect: error
// gcc: yes
// 6.7.2.3: a tag declared as a structure is not then a union.
struct T { int a; };
union T { int b; };
int main(void) { return 0; }
