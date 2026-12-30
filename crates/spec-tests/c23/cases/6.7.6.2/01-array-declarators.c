// clause: 6.7.6.2
// expect: run
// gcc: yes
// 6.7.6.2: the size is a constant expression (or a variable length array);
// an array parameter is adjusted to a pointer, and static says how many
// elements the argument has at least; the size comes from the initialiser.
static int sum(int n, const int a[static 3]) { int s = 0; for (int i = 0; i < n; i++) s += a[i]; return s; }
static int psize(int a[const 10]) { return (int)sizeof a; }
int main(void) {
  int a[] = { 1, 2, 3, 4 };
  char s[] = "hello";
  int m[2][3] = { { 1, 2, 3 }, { 4, 5, 6 } };
  if (sizeof a != 4 * sizeof(int) || sizeof s != 6 || sizeof m != 6 * sizeof(int)) return __LINE__;
  if (sum(4, a) != 10 || psize(a) != sizeof(int *)) return __LINE__;
  int n = 3; int v[n][n];
  v[2][2] = 9;
  if (sizeof v != 9 * sizeof(int) || v[2][2] != 9) return __LINE__;
  return 0;
}
