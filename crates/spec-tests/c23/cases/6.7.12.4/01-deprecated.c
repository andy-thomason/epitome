// clause: 6.7.12.4
// expect: run
// gcc: yes
// 6.7.12.4: deprecated, with or without a reason, on a function, object,
// type, member or enumerator: uses still work (and may warn).
[[deprecated]] static int old_var = 4;
[[deprecated("use new_fn")]] static int old_fn(void) { return 5; }
struct [[deprecated]] OldS { int a; };
typedef int OldT [[deprecated("typedef")]];
enum E { Fine, Gone [[deprecated]] };
int main(void) {
  struct OldS s = { 1 };
  OldT t = 2;
  return old_var + old_fn() + s.a + t + Gone + Fine == 4 + 5 + 1 + 2 + 1 + 0 ? 0 : __LINE__;
}
