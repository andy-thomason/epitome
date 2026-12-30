// clause: 6.10.4.4
// expect: run
// gcc: yes
// 6.10.4.4 (the standard's EXAMPLE 3): empty arguments, placemarkers and
// the empty parameter list, in a declaration.
#define p() int
#define q(x) x
#define r(x,y) x ## y
p() i[q()] = { q(1), r(2,3), r(4,), r(,5), r(,) };
int main(void) {
  if (sizeof i != 4 * sizeof(int)) return __LINE__;
  if (i[0] != 1 || i[1] != 23 || i[2] != 4 || i[3] != 5) return __LINE__;
  return 0;
}
