// clause: 5.2.4.1
// expect: run
// gcc: yes
// 5.2.4.1: the first 63 characters of an internal identifier are
// significant: these two differ in the 63rd; both must be accepted as
// different identifiers (and longer ones as different from shorter).
int main(void) {
  int aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = 1;
  int aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab = 2;
  return aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab == 3 ? 0 : __LINE__;
}
