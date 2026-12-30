// clause: 6.7.6.2
// expect: error
// gcc: yes
// 6.7.6.2: a variable length array has block or prototype scope.
int n = 3;
int a[n];
int main(void) { return 0; }
