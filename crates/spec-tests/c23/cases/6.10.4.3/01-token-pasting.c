// clause: 6.10.4.3
// expect: run
// gcc: yes
// 6.10.4.3: a ## b pastes the last token of a and the first of b into one
// token; an empty argument is a placemarker; the result is rescanned.
#define CAT(a, b) a ## b
#define XCAT(a, b) CAT(a, b)
#define VAR(n) var ## n
#define CALL(f, ...) f ## _impl(__VA_ARGS__)
#define LEN 3
static int LEN0 = 33;
static int sum_impl(int a, int b) { return a + b; }
int main(void) {
  int CAT(a, b) = 1, VAR(1) = 2, VAR(2) = 3;
  if (ab != 1 || var1 != 2 || var2 != 3) return __LINE__;
  if (CAT(1, 2) != 12 || CAT(0x, 1F) != 31 || CAT(1., 5) != 1.5) return __LINE__;
  int CAT(x, ) = 4;
  if (x != 4) return __LINE__;
  if (XCAT(LEN, 0) != 30) return __LINE__;                  // LEN expanded first: 3 ## 0
  if (CAT(LEN, 0) != 33) return __LINE__;                   // LEN ## 0 is the identifier LEN0, not 30
  if (CALL(sum, 1, 2) != 3) return __LINE__;
  return 0;
}
