// clause: 6.7.2.1
// expect: run
// gcc: yes
// 6.7.2.1: a structure can contain a pointer to itself (it is incomplete
// until the closing brace); a union and structure nest.
struct Node { int v; struct Node *next; };
struct Tree { struct Tree *l, *r; union { int leaf; long both; } u; };
int main(void) {
  struct Node c = { 3, 0 }, b = { 2, &c }, a = { 1, &b };
  int s = 0;
  for (struct Node *p = &a; p; p = p->next) s += p->v;
  struct Tree t = { 0, 0, { .leaf = 4 } };
  return s == 6 && t.u.leaf == 4 ? 0 : __LINE__;
}
