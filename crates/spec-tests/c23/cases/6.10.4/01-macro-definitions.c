// clause: 6.10.4
// expect: run
// gcc: yes
// 6.10.4: object-like and function-like macros; a function-like macro name
// not followed by ( is not an invocation; an identical redefinition is
// permitted; the arguments are separated by commas outside parentheses.
#define N 10
#define SQUARE(x) ((x) * (x))
#define ADD(a, b) ((a) + (b))
#define ZERO() 0
#define fn(x) ((x) + 1)
#define N 10
#define PAIR(a, b) a, b
#define FIRST(a, b) a
int fn = 5;
int main(void) {
  if (N != 10 || SQUARE(1 + 2) != 9 || ADD(1, 2) != 3 || ZERO() != 0) return __LINE__;
  if (fn != 5 || fn(1) != 2) return __LINE__;
  if (ADD((1, 2), 3) != 5) return __LINE__;                  // the comma in () is part of the argument
  int arr[] = { PAIR(7, 8) };                                // expands to two initialisers
  if (sizeof arr != 2 * sizeof(int) || arr[1] != 8 || FIRST(5, 6) != 5) return __LINE__;
  return 0;
}
