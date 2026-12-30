// clause: 6.7.11
// expect: run
// gcc: yes
// 6.7.11: static_assert(constant-expression, message) at file scope, in a
// block, and in a structure; (C23) the message is optional.
static_assert(sizeof(int) >= 2, "int is at least 16 bits");
static_assert(1);
struct S {
  int a;
  static_assert(sizeof(int) == 4, "in a struct");
};
int main(void) {
  static_assert(sizeof(long) == 8, "long");
  static_assert((1 << 3) == 8);
  { static_assert(alignof(double) == 8, "nested"); }
  return 0;
}
