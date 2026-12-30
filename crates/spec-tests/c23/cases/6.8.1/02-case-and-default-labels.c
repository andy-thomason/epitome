// clause: 6.8.1
// expect: run
// gcc: yes
// 6.8.1: case and default labels are in a switch only.
int pick(int v) {
  switch (v) { case 1: return 10; case 2: return 20; default: return 0; }
}
int main(void) { return pick(1) + pick(2) + pick(3) == 30 ? 0 : __LINE__; }
