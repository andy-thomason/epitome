// clause: 6.3.2.1
// expect: run
// gcc: yes
// 6.3.2.1: an array that is not the operand of sizeof, alignof or & becomes
// a pointer to its first element.
int main(void) {
  int a[4] = { 1, 2, 3, 4 };
  int *p = a;
  if (p != &a[0] || *a != 1 || *(a + 3) != 4) return __LINE__;
  if (sizeof a != 4 * sizeof(int) || sizeof(a + 0) != sizeof(int *)) return __LINE__;
  int (*pa)[4] = &a;
  if ((void *)pa != (void *)a || sizeof *pa != sizeof a) return __LINE__;
  const char *s = "abc";
  if (s[1] != 'b' || sizeof "abc" != 4) return __LINE__;
  if (*"xyz" != 'x') return __LINE__;
  return 0;
}
