// clause: 6.8.6.4
// expect: error
// gcc: yes
// 6.8.6.4: a function returning void has no return with an expression.
void f(void) { return 1; }
int main(void) { f(); return 0; }
