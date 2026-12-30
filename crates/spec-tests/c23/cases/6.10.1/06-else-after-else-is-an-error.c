// clause: 6.10.1
// expect: error
// gcc: yes
// 6.10.1: no #else or #elif after an #else.
#if 1
#else
#else
#endif
int main(void) { return 0; }
