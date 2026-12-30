// clause: 6.7.2.1
// expect: error
// gcc: yes
// 6.7.2.1: member names in one structure are distinct.
struct S { int a; char a; };
int main(void) { return 0; }
