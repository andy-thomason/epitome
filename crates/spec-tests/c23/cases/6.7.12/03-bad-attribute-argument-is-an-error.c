// clause: 6.7.12
// expect: error
// gcc: yes
// 6.7.12: a standard attribute with the wrong kind of argument is invalid.
[[deprecated(1)]] int x;
int main(void) { return 0; }
