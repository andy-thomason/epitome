// clause: 6.7.2.2
// expect: error
// gcc: yes
// 6.7.2.2: an enumerator name is an ordinary identifier, declared once.
enum E { X, Y, X };
int main(void) { return 0; }
