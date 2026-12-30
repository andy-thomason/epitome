// clause: 6.3.2.4
// expect: error
// gcc: no: gcc 13 has no nullptr
// 6.3.2.4 (C23): nullptr does not convert to an integer type.
int main(void) {
  int x = nullptr;
  return x;
}
