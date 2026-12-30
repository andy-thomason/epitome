// clause: 6.7.3
// expect: run
// gcc: yes
// 6.7.3 (C23): qualifiers on an array's element type qualify the array
// type too: a typedef'd array of const gives a const array.
typedef int Row[3];
int sum(const Row r) { return r[0] + r[1] + r[2]; }
int main(void) {
  const int a[3] = { 1, 2, 3 };
  if (sum(a) != 6) return __LINE__;
  Row b = { 4, 5, 6 };
  if (sum(b) != 15) return __LINE__;
  return 0;
}
