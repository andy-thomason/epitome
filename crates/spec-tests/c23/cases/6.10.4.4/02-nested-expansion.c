// clause: 6.10.4.4
// expect: run
// gcc: yes
// 6.10.4.4: an argument that is itself a macro call is expanded; a
// function-like macro name at the end of an expansion picks up the
// arguments that follow in the source.
#define A(x) x + 1
#define B A
#define C(x) x
#define LPAREN (
#define APPLY(f, a) f a
#define IDENT(x) x
int main(void) {
  if (A(A(A(1))) != 4) return __LINE__;
  if (B(5) != 6) return __LINE__;                            // B expands to A, which then takes (5)
  if (C(C(C(7))) != 7) return __LINE__;
  if (APPLY(IDENT, (3)) != 3) return __LINE__;
  return 0;
}
