// clause: 6.7.2.3
// expect: error
// gcc: yes
// 6.7.2.3: a tag's content is defined once in its scope (a different
// content is an error; C23 allows a redefinition with the same content).
struct T { int a; };
struct T { long b; };
int main(void) { return 0; }
