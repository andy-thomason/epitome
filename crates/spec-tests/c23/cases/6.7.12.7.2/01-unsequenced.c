// clause: 6.7.12.7.2
// expect: run
// gcc: no: gcc 13 has no reproducible or unsequenced attribute
// 6.7.12.7.2: unsequenced on a function type says that the result depends
// only on the arguments and the function has no effects but its result.
int square(int x) [[unsequenced]];
int square(int x) { return x * x; }
int main(void) {
  return square(3) + square(3) == 18 ? 0 : __LINE__;
}
