// clause: 6.7.3
// expect: run
// gcc: yes
// 6.7.3: const, volatile, restrict, _Atomic; where a qualifier goes
// decides what it qualifies.
int main(void) {
  int x = 1, y = 2;
  const int *a = &x;               // pointer to const int
  int *const b = &x;               // const pointer to int
  const int *const c = &y;
  int const *d = &x;               // the same as a
  volatile int v = 3;
  int *restrict r = &y;
  *b = 5;                          // allowed
  a = &y;                          // the pointer is not const
  d = a;
  if (*a != 2 || *b != 5 || *c != 2 || *d != 2 || v != 3 || *r != 2 || x != 5) return __LINE__;
  const int arr[2] = { 1, 2 };     // the elements are const
  if (arr[1] != 2) return __LINE__;
  return 0;
}
