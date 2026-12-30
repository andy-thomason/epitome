// clause: 6.7.5
// expect: error
// gcc: yes
// 6.7.5: a valid alignment is a power of two.
alignas(3) char c;
int main(void) { return c; }
