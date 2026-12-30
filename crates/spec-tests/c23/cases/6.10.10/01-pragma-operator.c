// clause: 6.10.10
// expect: run
// gcc: yes
// 6.10.10: _Pragma("text") is #pragma text, and works inside a macro; an
// unknown pragma is ignored.
#define IGNORED(x) _Pragma(#x)
#define STDC_ON _Pragma("STDC FP_CONTRACT ON")
STDC_ON
IGNORED(some unknown thing)
_Pragma("not_known")
int main(void) {
  _Pragma("STDC FENV_ACCESS OFF") int a = 1;
  IGNORED(also ignored) int b = 2;
  return a + b == 3 ? 0 : __LINE__;
}
