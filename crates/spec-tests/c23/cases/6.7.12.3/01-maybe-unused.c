// clause: 6.7.12.3
// expect: run
// gcc: yes
// 6.7.12.3: maybe_unused on a function, variable, parameter, member,
// type or label says that it may not be used, with no diagnostic.
[[maybe_unused]] static void helper(void) {}
[[maybe_unused]] static int var;
typedef int Alias [[maybe_unused]];
enum [[maybe_unused]] E { A [[maybe_unused]] };
int f([[maybe_unused]] int unused_param, int used) {
  [[maybe_unused]] int unused_local = 1;
[[maybe_unused]] unused_label: ;
  return used;
}
int main(void) { return f(1, 0); }
