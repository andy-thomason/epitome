// clause: 6.7.6
// expect: run
// gcc: yes
// 6.7.6: declarators bind as in the expression: [] and () before *, so
// int *a[3] is an array of pointers and int (*a)[3] a pointer to an array.
int one(int x) { return x + 1; }
int *g(void) { static int v = 8; return &v; }
int main(void) {
  int *ap[3]; int (*pa)[3]; int arr[3] = { 1, 2, 3 };
  int (*fp)(int) = one;
  int *(*gp)(void) = g;
  int (*(*fpp)(void))(int) = 0;
  int (*table[2])(int) = { one, one };
  int *(*arrp)[2];
  (void)fpp; (void)arrp;
  if (sizeof ap != 3 * sizeof(int *) || sizeof pa != sizeof(void *) || sizeof *pa != sizeof arr) return __LINE__;
  pa = &arr; ap[0] = &arr[1];
  if ((*pa)[2] != 3 || *ap[0] != 2 || fp(1) != 2 || *gp() != 8 || table[1](5) != 6) return __LINE__;
  return 0;
}
