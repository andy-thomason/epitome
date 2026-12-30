// clause: 6.4.4
// expect: run
// gcc: yes
// 6.4.4: each constant has a type that its value fits in: a decimal
// constant without suffix is int, long or long long.
int main(void) {
  if (sizeof(2147483647) != sizeof(int)) return __LINE__;
  if (sizeof(2147483648) != sizeof(long)) return __LINE__;
  if (sizeof(9223372036854775807) != sizeof(long long)) return __LINE__;
  if (2147483648 < 0 || -2147483648 >= 0) return __LINE__;        // long, so -2147483648 is negative
  if (sizeof('a') != sizeof(int) || sizeof(1.5) != sizeof(double)) return __LINE__;
  return 0;
}
