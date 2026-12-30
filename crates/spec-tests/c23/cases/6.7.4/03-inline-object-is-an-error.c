// clause: 6.7.4
// expect: error
// gcc: yes
// 6.7.4: the function specifier inline applies to functions only.
inline int x;
int main(void) { return 0; }
