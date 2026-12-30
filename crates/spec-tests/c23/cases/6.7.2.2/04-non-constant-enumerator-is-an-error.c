// clause: 6.7.2.2
// expect: error
// gcc: yes
// 6.7.2.2: the value of an enumerator is a constant expression.
int n = 3;
enum E { A = 1, B = n };
int main(void) { return 0; }
