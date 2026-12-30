// clause: 6.7.2.1
// expect: error
// gcc: yes
// 6.7.2.1: a member does not have incomplete type.
struct Later;
struct S { struct Later member; };
int main(void) { return 0; }
