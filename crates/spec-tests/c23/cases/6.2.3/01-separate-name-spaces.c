// clause: 6.2.3
// expect: run
// gcc: yes
// 6.2.3: labels, tags, members, and ordinary identifiers are in different
// name spaces, so one name can be all of them.
struct tag { int tag; };
union other { int tag; float other; };
enum kind { kind = 4 };
int tag = 3;
int main(void) {
  struct tag t = { 5 };
  union other u = { 6 };
  int total = 0;
  goto tag;
  total = 1000;
tag:
  total += tag + t.tag + u.tag + kind;
  return total == 3 + 5 + 6 + 4 ? 0 : __LINE__;
}
