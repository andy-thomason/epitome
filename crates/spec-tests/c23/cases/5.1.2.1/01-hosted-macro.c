// clause: 5.1.2.1
// expect: run
// gcc: yes
// 5.1.2.1: __STDC_HOSTED__ is 1 where the implementation is hosted, else 0.
#if !defined(__STDC_HOSTED__) || (__STDC_HOSTED__ != 0 && __STDC_HOSTED__ != 1)
#error __STDC_HOSTED__
#endif
int main(void) { return 0; }
