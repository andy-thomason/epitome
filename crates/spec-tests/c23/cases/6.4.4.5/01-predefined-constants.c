// clause: 6.4.4.5
// expect: run
// gcc: yes
// 6.4.4.5 (C23): false and true are constants of type bool with values 0
// and 1; nullptr is the null pointer constant.
int main(void) {
  if (false != 0 || true != 1) return __LINE__;
  if (_Generic(true, bool: 1, default: 0) != 1 || _Generic(false, bool: 1, default: 0) != 1) return __LINE__;
  if (_Generic(nullptr, int *: 0, default: 1) != 1) return __LINE__;
  bool b = true;
  b = !b;
  return b == false ? 0 : __LINE__;
}
