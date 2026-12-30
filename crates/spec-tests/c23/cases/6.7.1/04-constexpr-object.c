// clause: 6.7.1
// expect: run
// gcc: yes
// 6.7.1 (C23): constexpr declares an object whose initialiser is a constant
// expression and that is const-qualified; it cannot be changed.
constexpr int a = 3;
int main(void) {
  constexpr int b = a * 2;
  constexpr char c = 'x';
  static constexpr double d = 1.5;
  if (b != 6 || c != 'x' || d != 1.5) return __LINE__;
  return 0;
}
