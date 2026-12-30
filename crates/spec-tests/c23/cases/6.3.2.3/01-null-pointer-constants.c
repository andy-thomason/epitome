// clause: 6.3.2.3
// expect: run
// gcc: yes
// 6.3.2.3: an integer constant expression with value 0, such a value cast
// to void *, and (C23) nullptr are null pointer constants; a null pointer
// compares unequal to a pointer to any object or function.
int f(void) { return 0; }
int main(void) {
  int x;
  int *p = 0; char *q = (void *)0; void (*fp)(void) = (void *)0;
  if (p || q || fp) return __LINE__;
  if (p != 0 || p != (void *)0 || !((void *)p == (void *)q)) return __LINE__;
  if (&x == 0 || f == 0) return __LINE__;
  int *n = nullptr;
  if (n != nullptr || n) return __LINE__;
  int z = 0; int *notconst = (int *)(long)z;   // not a constant, still null here
  if (notconst != 0) return __LINE__;
  return 0;
}
