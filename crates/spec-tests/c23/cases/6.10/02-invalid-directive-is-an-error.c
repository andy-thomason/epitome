// clause: 6.10
// expect: error
// gcc: yes
// 6.10: an unrecognised directive in a group that is not skipped is an error.
#nonsense
int main(void) { return 0; }
