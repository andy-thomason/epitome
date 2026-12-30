// clause: 6.7.6.1
// expect: run
// gcc: yes
// 6.7.6.1: * declares a pointer; the qualifiers after it qualify the
// pointer itself; a pointer to a pointer.
int main(void) {
  int x = 1;
  int *p = &x; int **pp = &p; int ***ppp = &pp;
  if (***ppp != 1) return __LINE__;
  int *const cp = &x;
  int *volatile vp = &x;
  const int *const ccp = &x;
  *cp = 2;
  if (*vp != 2 || *ccp != 2) return __LINE__;
  if (sizeof(p) != sizeof(void *) || sizeof(pp) != sizeof(p) || sizeof(char *) != sizeof(double *)) return __LINE__;
  return 0;
}
