// clause: 6.7.3.1
// expect: run
// gcc: yes
// 6.7.3.1: restrict says an object accessed through the pointer is not also
// accessed through another; used correctly the result is as written.
void add(int n, int *restrict dst, const int *restrict a, const int *restrict b) {
  for (int i = 0; i < n; i++) dst[i] = a[i] + b[i];
}
void copy_halves(int *restrict lo, int *restrict hi, int n) { for (int i = 0; i < n; i++) hi[i] = lo[i]; }
int main(void) {
  int a[4] = { 1, 2, 3, 4 }, b[4] = { 10, 20, 30, 40 }, c[4];
  add(4, c, a, b);
  if (c[0] != 11 || c[3] != 44) return __LINE__;
  int buf[8] = { 1, 2, 3, 4 };
  copy_halves(buf, buf + 4, 4);              // disjoint parts of one array
  if (buf[7] != 4 || buf[4] != 1) return __LINE__;
  return 0;
}
