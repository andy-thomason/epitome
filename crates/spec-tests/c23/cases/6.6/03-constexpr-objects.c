// clause: 6.6
// expect: run
// gcc: yes
// 6.6 (C23): a constexpr object is a constant expression.
constexpr int N = 4;
constexpr double PI2 = 2 * 3.14159;
constexpr unsigned char MASK = 0xF0;
int arr[N * 2];
static_assert(N == 4 && MASK == 240, "constexpr values");
int main(void) {
  int local[N];
  if (sizeof arr != 8 * sizeof(int) || sizeof local != 4 * sizeof(int)) return __LINE__;
  if (PI2 < 6.28 || PI2 > 6.29) return __LINE__;
  switch (4) { case N: break; default: return __LINE__; }
  return 0;
}
