// clause: 6.7.12
// expect: run
// gcc: no: gcc reports an ignored attribute (here on a vendor name or a for-init) as an error under -pedantic-errors
// 6.7.12: [[attribute]] before a declaration, after a declarator-id, on a
// type, on a statement, and with a vendor prefix.
[[maybe_unused]] static int before = 1;
static int after [[maybe_unused]] = 2;
struct [[maybe_unused]] S { int a [[maybe_unused]]; };
[[maybe_unused, deprecated]] static int both(void) { return 1; }
int main(void) {
  [[maybe_unused]] int local = 3;
  int arr[2] [[maybe_unused]];
  [[maybe_unused]] struct S s = { 1 };
  [[gnu::unused]] int vendor = 5;
  [[]] int empty_list = 6;
  for ([[maybe_unused]] int i = 0; i < 1; i++) { }
  [[__maybe_unused__]] int dunder = 7;
  return empty_list == 6 ? 0 : __LINE__;
}
