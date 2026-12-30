// clause: 6.7.12.2
// expect: run
// gcc: yes
// 6.7.12.2: nodiscard asks for a diagnostic where the result is discarded;
// a result that is used, or a cast to void, is fine. (The diagnostic is a
// warning: this checks that the code compiles and runs.)
[[nodiscard]] int compute(int x) { return x + 1; }
[[nodiscard("check the result")]] int checked(void) { return 3; }
struct [[nodiscard]] Status { int code; };
struct Status make(void) { return (struct Status){ 7 }; }
int main(void) {
  int a = compute(1);
  (void)compute(2);
  if (checked() != 3) return __LINE__;
  struct Status s = make();
  (void)make();
  return a == 2 && s.code == 7 ? 0 : __LINE__;
}
