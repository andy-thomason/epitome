// clause: 6.10.9.2
// expect: run
// gcc: no: gcc 13 defines __STDC_IEC_60559_BFP__ as 201404L, not the C23 value
// 6.10.9.2 (C23): __STDC_IEC_60559_BFP__ is 202311L where the binary
// floating types follow IEC 60559, and __STDC_IEC_60559_COMPLEX__ likewise.
#if !defined(__STDC_IEC_60559_BFP__) || __STDC_IEC_60559_BFP__ != 202311L
#error bfp
#endif
int main(void) { return 0; }
