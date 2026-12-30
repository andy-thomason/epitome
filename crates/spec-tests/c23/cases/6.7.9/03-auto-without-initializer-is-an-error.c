// clause: 6.7.9
// expect: error
// gcc: yes
// 6.7.9 (C23): the type is deduced from the initialiser, so there must be one.
int main(void) {
  auto x;
  return 0;
}
