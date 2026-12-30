// clause: 6.2.5
// expect: run
// gcc: yes
// 6.2.5: array, structure, union, function and pointer types, and a type
// derived from a derived type.
struct S { int a; char b; };
union U { int a; char b; };
typedef int Fn(int);
int twice(int x) { return 2 * x; }
int main(void) {
  int arr[3] = {1, 2, 3};
  int (*parr)[3] = &arr;
  Fn *fp = twice;
  struct S s = { 1, 'x' };
  union U u = { 65 };
  int *ptrs[2] = { &arr[0], &arr[2] };
  if ((*parr)[1] != 2 || fp(4) != 8 || s.b != 'x' || u.b != 'A') return __LINE__;
  if (*ptrs[1] != 3 || sizeof(arr) != 3 * sizeof(int) || sizeof(*parr) != sizeof(arr)) return __LINE__;
  return 0;
}
