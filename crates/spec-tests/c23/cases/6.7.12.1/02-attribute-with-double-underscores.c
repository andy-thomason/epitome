// clause: 6.7.12.1
// expect: run
// gcc: yes
// 6.7.12.1: an attribute may be spelled with leading and trailing double
// underscores, the same as without.
[[__deprecated__]] static int old(void) { return 1; }
[[__maybe_unused__]] static int unused;
[[__nodiscard__]] static int must(void) { return 2; }
[[__noreturn__]] static void stop(void) { __builtin_trap(); }
int main(void) {
  if (must() != 2) return __LINE__;
  (void)old;
  if (0) stop();
  return 0;
}
