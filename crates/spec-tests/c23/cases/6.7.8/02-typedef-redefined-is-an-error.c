// clause: 6.7.8
// expect: error
// gcc: yes
// 6.7.8: a typedef name is not redeclared as a different type in one scope.
typedef int T;
typedef long T;
int main(void) { return 0; }
