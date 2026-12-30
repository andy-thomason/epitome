// clause: 6.4.4.1
// expect: run
// gcc: yes
// 6.4.4.1: the type of an integer constant: decimal without suffix: int,
// long, long long; octal or hex: also unsigned int and unsigned long; the
// suffixes u, l, ul, ll, ull select the smallest.
int main(void) {
  if (sizeof(0x7fffffff) != 4 || sizeof(0x80000000) != 4 || sizeof(0xFFFFFFFF) != 4) return __LINE__;
  if (0x80000000 < 0 || 0xFFFFFFFF < 0) return __LINE__;           // unsigned int
  if (sizeof(0x100000000) != 8 || sizeof(0xFFFFFFFFFFFFFFFF) != 8) return __LINE__;
  if (0xFFFFFFFFFFFFFFFF < 0) return __LINE__;                     // unsigned long
  if (sizeof(1u) != 4 || sizeof(1l) != 8 || sizeof(1ul) != 8 || sizeof(1ll) != 8 || sizeof(1ULL) != 8) return __LINE__;
  if (-1 < 1u) return __LINE__;
  if (sizeof(4294967295u) != 4 || sizeof(4294967296u) != 8) return __LINE__;
  if (sizeof(017777777777) != 4 || sizeof(020000000000) != 4) return __LINE__;
  if (020000000000 < 0) return __LINE__;
  return 0;
}
