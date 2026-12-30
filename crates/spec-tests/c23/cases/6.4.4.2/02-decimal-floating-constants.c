// clause: 6.4.4.2
// expect: run
// gcc: yes
// 6.4.4.2: the suffixes df, dd and dl make _Decimal32, _Decimal64 and
// _Decimal128 constants.
int main(void) {
  if (sizeof(1.0df) != 4 || sizeof(1.0dd) != 8 || sizeof(1.0dl) != 16) return __LINE__;
  if (0.1dd + 0.2dd != 0.3dd) return __LINE__;
  if (1.5DF * 2 != 3.0df) return __LINE__;
  return 0;
}
