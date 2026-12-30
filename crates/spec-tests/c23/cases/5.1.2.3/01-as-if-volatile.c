// clause: 5.1.2.3
// expect: run
// gcc: yes
// 5.1.2.3: accesses to volatile objects are side effects, evaluated as
// the abstract machine says: each one happens, in order.
volatile int v;
int order[4];
int n;
int note(int k) { order[n++] = k; return k; }
int main(void) {
  v = note(1);
  v = v + note(2);
  int x = v;
  if (x != 3) return __LINE__;
  if (n != 2 || order[0] != 1 || order[1] != 2) return __LINE__;
  return 0;
}
