// clause: 6.2.7
// expect: run
// gcc: no: gcc 13 does not implement C23 tag compatibility
// 6.2.7 (C23): structure types with the same tag and members, declared in
// different scopes of one translation unit, are compatible.
struct T { int a; double b; };
int main(void) {
  struct T outer = { 1, 2.0 };
  {
    struct T { int a; double b; };
    struct T inner = outer;           // needs compatible types
    if (inner.a != 1 || inner.b != 2.0) return __LINE__;
  }
  return 0;
}
