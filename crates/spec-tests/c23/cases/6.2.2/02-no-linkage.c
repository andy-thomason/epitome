// clause: 6.2.2
// expect: run
// gcc: yes
// 6.2.2: block-scope objects without extern, parameters and typedef names
// have no linkage: each declaration is a different entity.
int f(int a) { int b = a; { int b = a + 1; a = b; } return a + b; }
int main(void) {
  typedef int T;
  { typedef long T; if (sizeof(T) != sizeof(long)) return __LINE__; }
  if (sizeof(T) != sizeof(int)) return __LINE__;
  return f(1) == 3 ? 0 : __LINE__;
}
