// clause: 6.5.2.5
// expect: run
// gcc: yes
// 6.5.2.5 (C23): a compound literal may have storage-class specifiers
// (static, constexpr, register).
struct K { int v; };
int *counter(void) { return &(static int){ 0 }; }
int main(void) {
  int *a = counter(), *b = counter();
  if (a != b) return __LINE__;
  constexpr struct K k = (constexpr struct K){ 7 };
  return k.v == 7 ? 0 : __LINE__;
}
