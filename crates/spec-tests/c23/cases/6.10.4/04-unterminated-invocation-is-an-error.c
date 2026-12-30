// clause: 6.10.4
// expect: error
// gcc: yes
// 6.10.4: an invocation's argument list is closed.
#define ID(x) x
int main(void) { return ID(1; }
