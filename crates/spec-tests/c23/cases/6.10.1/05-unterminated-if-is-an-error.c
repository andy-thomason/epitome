// clause: 6.10.1
// expect: error
// gcc: yes
// 6.10.1: every #if is closed by an #endif.
#if 1
int main(void) { return 0; }
