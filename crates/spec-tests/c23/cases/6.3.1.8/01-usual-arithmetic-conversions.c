// clause: 6.3.1.8
// expect: run
// gcc: yes
// 6.3.1.8: the common type of the operands: int with unsigned is unsigned;
// long with unsigned int is long (it holds all values); any floating type
// wins over an integer; the wider floating type wins.
int main(void) {
  if (-1 < 1u) return __LINE__;                  // -1 becomes UINT_MAX
  if (!(-1 > 0u)) return __LINE__;
  if (!(-1L < 1u)) return __LINE__;
  if (-1L < 1ul) return __LINE__;                // same rank: unsigned wins
  if (sizeof(1 + 1.0f) != sizeof(float)) return __LINE__;
  if (sizeof(1.0f + 1.0) != sizeof(double)) return __LINE__;
  if (sizeof('a' + 1L) != sizeof(long)) return __LINE__;
  if (sizeof(1.0f * 2) != sizeof(float) || sizeof(1u + 1ll) != sizeof(long long)) return __LINE__;
  if (sizeof(1.0 + 1.0L) != sizeof(long double)) return __LINE__;
  return 0;
}
