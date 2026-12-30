// clause: 6.7.2.1
// expect: run
// gcc: yes
// 6.7.2.1: an anonymous structure or union member; a flexible array
// member as the last member, which adds no size but can be used with
// allocated storage.
#include <stdlib.h>
#include <string.h>
struct V { int n; union { int i; float f; }; struct { char a, b; }; char data[]; };
int main(void) {
  if (sizeof(struct V) != 12) return __LINE__;
  struct V *v = malloc(sizeof(struct V) + 5);
  v->n = 5; v->i = 7; v->a = 'a'; v->b = 'b';
  memcpy(v->data, "hello", 5);
  if (v->n != 5 || v->i != 7 || v->b != 'b' || v->data[4] != 'o') return __LINE__;
  free(v);
  return 0;
}
