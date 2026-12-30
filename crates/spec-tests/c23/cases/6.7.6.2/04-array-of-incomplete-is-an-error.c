// clause: 6.7.6.2
// expect: error
// gcc: yes
// 6.7.6.2: nor an incomplete type.
struct S;
struct S a[3];
int main(void) { return 0; }
