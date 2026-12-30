// clause: 6.5.2.5
// expect: run
// gcc: no: gcc 13 does not take storage-class specifiers in compound literals
// 6.5.2.5 (C23): a compound literal may have storage-class specifiers
// (static, constexpr, register).
int *counter(void) { return &(static int){ 0 }; }
int main(void) {
  int *a = counter(), *b = counter();
  if (a != b) return __LINE__;
  constexpr struct { int v; } k = (constexpr struct { int v; }){ 7 };
  return k.v == 7 ? 0 : __LINE__;
}
