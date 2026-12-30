// clause: 6.9.2
// expect: run
// gcc: yes
// 6.9.2: an object declaration with an initialiser defines it; extern
// without one only declares; a tentative definition with internal linkage
// is a definition too (zero-initialised).
int a = 5;
extern int b;
int b = 6;
static int c;
static int c;
extern int c;
int d[3] = { 1, 2, 3 };
const int k = 4;
int main(void) {
  extern int a;
  if (a != 5 || b != 6 || c != 0 || d[2] != 3 || k != 4) return __LINE__;
  return 0;
}
