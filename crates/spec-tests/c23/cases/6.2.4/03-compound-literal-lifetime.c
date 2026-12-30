// clause: 6.2.4
// expect: run
// gcc: yes
// 6.2.4: a compound literal in a block has automatic storage for the
// enclosing block; one at file scope has static storage.
struct P { int a, b; };
static struct P *const fileP = &(struct P){ 7, 8 };
int sum(const int *p, int n) { int s = 0; for (int i = 0; i < n; i++) s += p[i]; return s; }
int main(void) {
  if (fileP->a != 7 || fileP->b != 8) return __LINE__;
  int s = 0;
  for (int i = 0; i < 3; i++) {
    int *p = (int[]){ i, i + 1, i + 2 };
    s += sum(p, 3);
  }
  return s == 3 + 6 + 9 ? 0 : __LINE__;
}
