// clause: 6.8.4
// expect: run
// gcc: yes
// 6.8.4: a selection statement is a block: a compound literal in its
// controlling expression lasts to its end, and the controlling expression
// is a full expression.
int main(void) {
  int x = 1;
  if (x == 1) int_ok: x = 2;
  if (((int[]){ 5, 6 })[1] == 6) x += 10;
  switch (((struct { int v; }){ 3 }).v) { case 3: x += 100; }
  return x == 112 ? 0 : __LINE__;
}
