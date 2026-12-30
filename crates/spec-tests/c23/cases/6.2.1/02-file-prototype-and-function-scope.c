// clause: 6.2.1
// expect: run
// gcc: yes
// 6.2.1: file scope; function prototype scope (a parameter name ends at
// the end of the declarator); function scope for labels, which can be
// used before they are declared.
int p(int param);
int param = 40;
static int file_scope = 2;
int f(int n) {
  if (n == 0) goto done;
  n = 100;
done:
  return n;
}
int g(void) {
  goto done;   // a label of the same name in another function
done:
  return 7;
}
int main(void) {
  if (param + file_scope != 42) return __LINE__;
  if (f(0) != 0 || f(1) != 100 || g() != 7) return __LINE__;
  return 0;
}
int p(int param) { return param; }
