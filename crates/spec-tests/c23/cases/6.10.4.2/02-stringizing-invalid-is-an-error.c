// clause: 6.10.4.2
// expect: error
// gcc: yes
// 6.10.4.2: # in a function-like macro is followed by a parameter.
#define BAD(x) #y
int main(void) { return 0; }
