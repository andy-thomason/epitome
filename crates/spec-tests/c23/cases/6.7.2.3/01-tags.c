// clause: 6.7.2.3
// expect: run
// gcc: yes
// 6.7.2.3: a tag names a structure, union or enumeration; the type is
// incomplete until its content is declared; a new declaration in an inner
// scope declares a different type.
struct S;
struct S *make(void);
struct S { int v; };
static struct S g = { 4 };
struct S *make(void) { return &g; }
int main(void) {
  struct S *p = make();
  if (p->v != 4) return __LINE__;
  {
    struct S { char c; };            // a different type: hides the outer one
    struct S local = { 'z' };
    if (local.c != 'z' || sizeof(struct S) != 1) return __LINE__;
  }
  if (sizeof(struct S) != sizeof(int)) return __LINE__;
  union Un { int a; } un;
  enum En { E1 } en = E1;
  (void)un; (void)en;
  return 0;
}
