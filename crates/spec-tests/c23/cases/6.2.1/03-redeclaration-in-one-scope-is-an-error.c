// clause: 6.2.1
// expect: error
// gcc: yes
// 6.2.1 and 6.7: an identifier with no linkage declared twice in one scope.
int main(void) {
  int a = 1;
  int a = 2;
  return a;
}
