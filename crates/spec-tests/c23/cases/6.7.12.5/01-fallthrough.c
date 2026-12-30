// clause: 6.7.12.5
// expect: run
// gcc: yes
// 6.7.12.5: fallthrough before a case or default label says that the
// fall-through is meant; control goes on into the next statements.
int main(void) {
  int n = 0;
  switch (2) {
  case 1: n += 1; [[fallthrough]];
  case 2: n += 10; [[fallthrough]];
  case 3: n += 100; break;
  default: n += 1000;
  }
  return n == 110 ? 0 : __LINE__;
}
