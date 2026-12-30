// clause: 6.4.4.2
// expect: error
// gcc: yes
// 6.4.4.2: a hexadecimal floating constant needs the binary exponent.
double d = 0x1.8;
int main(void) { return d > 0; }
