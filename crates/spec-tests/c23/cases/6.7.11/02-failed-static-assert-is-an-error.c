// clause: 6.7.11
// expect: error
// gcc: yes
// 6.7.11: a false constant expression makes the program invalid.
static_assert(sizeof(int) == 3, "an int is not 3 bytes");
int main(void) { return 0; }
