// clause: 6.2.5
// expect: run
// gcc: yes
// 6.2.5 (C23): bool, true and false are keywords; a bool holds 0 or 1.
int main(void) {
  bool b = 5;
  if (b != 1 || b != true) return __LINE__;
  b = false;
  if (b || b != 0) return __LINE__;
  if (sizeof(bool) != 1) return __LINE__;
  if (true != 1 || false != 0) return __LINE__;
  return 0;
}
