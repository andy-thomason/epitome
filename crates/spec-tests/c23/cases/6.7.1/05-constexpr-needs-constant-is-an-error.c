// clause: 6.7.1
// expect: error
// gcc: yes
// 6.7.1 (C23): the initialiser of a constexpr object must be constant.
int f(void) { return 1; }
int main(void) {
  constexpr int x = f();
  return x;
}
