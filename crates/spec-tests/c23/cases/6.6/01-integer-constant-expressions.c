// clause: 6.6
// expect: run
// gcc: yes
// 6.6: integer constant expressions are allowed for array sizes, case
// labels, enumerator values, bit-field widths and static assertions;
// they may contain integer constants, sizeof, casts to integer types,
// enumeration constants, and floating constants that are cast at once.
enum { K = 3 };
struct B { unsigned f : K + 1; };
static int arr[K * 2 + sizeof(int)];
static_assert(sizeof arr == (6 + 4) * sizeof(int), "array size");
static_assert((int)3.9 == 3 && (1 ? 2 : 3) == 2 && (0 || 1) && alignof(int) == 4, "operators");
static_assert(sizeof(char[(int)2.5]) == 2 && -7 / 2 == -3, "casts and division");
int main(void) {
  switch (2 * K) { case K + K: break; case 'a' - 'a' + 7: return __LINE__; default: return __LINE__; }
  struct B b = { 15 };
  if (b.f != 15 || sizeof arr != 40 * 1) return __LINE__;
  return 0;
}
