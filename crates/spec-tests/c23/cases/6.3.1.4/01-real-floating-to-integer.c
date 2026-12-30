// clause: 6.3.1.4
// expect: run
// gcc: yes
// 6.3.1.4: a floating value converts to an integer by truncation toward zero.
int main(void) {
  if ((int)3.99 != 3 || (int)-3.99 != -3 || (int)0.9999 != 0) return __LINE__;
  if ((unsigned char)255.9 != 255) return __LINE__;
  if ((long long)1e18 != 1000000000000000000LL) return __LINE__;
  if ((int)-0.5 != 0) return __LINE__;
  if ((unsigned)4294967295.0 != 4294967295u) return __LINE__;
  return 0;
}
