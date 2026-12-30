// clause: 6.5.2.2
// expect: run
// gcc: yes
// 6.5.2.2: with a prototype the arguments convert as if by assignment to
// the parameter types; the call is through a pointer to function.
static double half(double x) { return x / 2; }
static long wide(long a, unsigned char b) { return a + b; }
static int apply(int (*f)(int), int v) { return f(v); }
static int sq(int x) { return x * x; }
int main(void) {
  if (half(3) != 1.5 || half('\2') != 1.0) return __LINE__;           // int and char to double
  if (wide(-1, 300) != 43) return __LINE__;                            // 300 becomes unsigned char 44
  if (apply(sq, 7) != 49 || apply(&sq, 3) != 9 || (*sq)(4) != 16) return __LINE__;
  int (*table[2])(int) = { sq, sq };
  return table[1](5) == 25 ? 0 : __LINE__;
}
