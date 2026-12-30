// clause: 6.7.2
// expect: run
// gcc: yes
// 6.7.2: type specifiers in any order: these name the same types.
int main(void) {
  long long unsigned int a = 1;
  unsigned long long b = a;
  int long unsigned c = 2;
  unsigned long d = c;
  short int signed e = -1;
  signed short f = e;
  long int g = 3; long h = g;
  char signed i = -1; signed char j = i;
  unsigned k = 4; unsigned int l = k;
  long double m = 5; double long n = m;
  if (a != b || c != d || e != f || g != h || i != j || k != l || m != n) return __LINE__;
  if (sizeof(long long unsigned) != sizeof(unsigned long long) || sizeof(short int) != sizeof(short)) return __LINE__;
  return 0;
}
