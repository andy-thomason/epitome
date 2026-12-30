// clause: 6.10.6
// expect: run
// gcc: yes
// 6.10.6: a skipped group's #error is not processed.
#if 0
#error never seen
#endif
int main(void) { return 0; }
