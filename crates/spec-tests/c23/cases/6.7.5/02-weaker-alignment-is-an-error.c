// clause: 6.7.5
// expect: error
// gcc: yes
// 6.7.5: an alignment specifier does not weaken the alignment.
alignas(1) int x;
int main(void) { return x; }
