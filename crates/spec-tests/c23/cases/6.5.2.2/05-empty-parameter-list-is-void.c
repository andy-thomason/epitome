// clause: 6.5.2.2
// expect: error
// gcc: yes
// 6.5.2.2 and 6.7.6.3 (C23): int f() has no parameters, like f(void).
int f() { return 1; }
int main(void) {
  return f(1);
}
