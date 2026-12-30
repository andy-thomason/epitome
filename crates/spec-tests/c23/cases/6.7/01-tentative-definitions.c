// clause: 6.7
// expect: run
// gcc: yes
// 6.7: a declaration may be repeated; a file-scope definition without an
// initialiser is tentative and becomes one definition, zero-initialised
// (or taking the initialiser that comes later).
int t;
int t;
int u;
int u = 5;
int v[];
int v[3];
extern int w;
int w = 8;
int main(void) {
  if (t != 0 || u != 5 || v[2] != 0 || w != 8 || sizeof v != 3 * sizeof(int)) return __LINE__;
  return 0;
}
