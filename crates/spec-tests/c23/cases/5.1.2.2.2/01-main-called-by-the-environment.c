// clause: 5.1.2.2.2
// expect: run
// gcc: yes
// 5.1.2.2.2: main may be called recursively, and a static object in it
// keeps its value.
int count(int n) { static int calls; calls++; return n ? count(n - 1) : calls; }
int main(void) { return count(4) == 5 ? 0 : __LINE__; }
