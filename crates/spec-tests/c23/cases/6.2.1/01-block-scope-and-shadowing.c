// clause: 6.2.1
// expect: run
// gcc: yes
// 6.2.1: an identifier declared in a block has block scope, ends at the
// closing brace, and hides an outer one; its scope begins just after its
// declarator (so the size in its own declarator is the outer object's).
int x = 1;
int main(void) {
  if (x != 1) return __LINE__;
  {
    int x = 2;
    if (x != 2) return __LINE__;
    { int x = 3; if (x != 3) return __LINE__; }
    if (x != 2) return __LINE__;
  }
  if (x != 1) return __LINE__;
  long long sz;
  {
    char sz[sizeof sz];
    if (sizeof sz != sizeof(long long)) return __LINE__;
  }
  for (int i = 0; i < 2; i++) { int x = i; (void)x; }
  if (x != 1) return __LINE__;
  return 0;
}
