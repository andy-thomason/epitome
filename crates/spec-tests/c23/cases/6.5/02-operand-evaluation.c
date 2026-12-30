// clause: 6.5
// expect: run
// gcc: yes
// 6.5: the order of evaluation of operands is unspecified, but each is
// evaluated, once, before the operator is applied (except && || ?: ,).
static int calls;
static int one(void) { calls++; return 1; }
static int two(void) { calls += 10; return 2; }
int main(void) {
  int r = one() + two() * one();
  if (r != 3 || calls != 12) return __LINE__;
  calls = 0;
  int arr[3] = { 0, 0, 0 };
  arr[one()] = two();
  if (arr[1] != 2 || calls != 11) return __LINE__;
  return 0;
}
