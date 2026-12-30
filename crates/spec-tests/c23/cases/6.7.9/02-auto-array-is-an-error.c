// clause: 6.7.9
// expect: error
// gcc: yes
// 6.7.9 (C23): the declarator of an auto declaration is a plain identifier.
int main(void) {
  auto a[] = { 1, 2 };
  return a[0];
}
