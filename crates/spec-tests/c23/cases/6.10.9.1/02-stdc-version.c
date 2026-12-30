// clause: 6.10.9.1
// expect: run
// gcc: no: gcc 13 gives __STDC_VERSION__ as 202000L in -std=c2x
// 6.10.9.1: __STDC_VERSION__ is 202311L in C23.
#if __STDC_VERSION__ != 202311L
#error version
#endif
int main(void) { return 0; }
